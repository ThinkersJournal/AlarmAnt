// SPDX-License-Identifier: MIT OR Apache-2.0
//! The running service: the public routes with the escalation timer wired in, and one timer step.
//!
//! [`public_server`] is `POST /alert` and `POST /ack/:id` through [`crate::wire`] (so a raised alert
//! starts its timer and an acknowledgement ends it), plus `POST /register`, `PUT /device/token` and
//! `GET /pc/alarm`. [`tick_once`] is one timer step: fire what is due, then send the queued second
//! contact pushes. The binary owns the clock and the loop; nothing here sleeps.

use std::sync::{Arc, Mutex};

use httpant_server::Server;
use httpant_server::core::http::StatusCode;
use httpant_server::core::{IntoResponse, PathParams, Request, Response};

use crate::Stage;
use crate::ack::{AckToken, AlertStore, bearer_token};
use crate::channel::{Dispatcher, PcAlarmBoard, PcAlarmConfig, drain_second, pc_alarm_route};
use crate::enroll::EnrollmentStore;
use crate::escalate::Escalator;
use crate::fcm::PushTransport;
use crate::raise::{DeviceRegistry, response};
use crate::ratelimit::{AlertLimiter, Decision};
use crate::register::{DeviceStore, FailureLimiter};
use crate::routes::{
    Clock, MAX_RAISE_BODY_BYTES, RegisterConfig, authorization, device_token_route, json_response,
    register_route,
};
use crate::second::SecondError;
use crate::selftest::{FailureNotifier, Schedule, SelfTestStore, run_loop};
use crate::watchstate::{WatchState, watchdog_step};
use crate::wire::{acknowledge_escalating, raise_escalating};

/// Everything the service shares between its routes and its timer.
pub struct App<T, D> {
    pub api_key: AckToken,
    pub pc_key: AckToken,
    pub devices: Arc<D>,
    pub alerts: Arc<dyn AlertStore>,
    pub enrollments: Arc<dyn EnrollmentStore>,
    pub transport: Arc<T>,
    pub escalator: Arc<Mutex<Escalator>>,
    pub dispatcher: Arc<Dispatcher>,
    pub board: Arc<PcAlarmBoard>,
    pub limiter: Arc<FailureLimiter>,
    /// The cap on `POST /alert` (ROADMAP A10).
    pub alert_limiter: Arc<AlertLimiter>,
    /// The watchdog (observer A), when its key is configured.
    pub watch: Option<Arc<WatchState>>,
    pub clock: Clock,
}

impl<T, D> App<T, D> {
    /// A new app with an in-memory escalator of `minutes` per step.
    #[allow(
        clippy::too_many_arguments,
        reason = "each argument is an injected dependency or setting, passed explicitly so tests can replace it"
    )]
    pub fn new(
        api_key: AckToken,
        pc_key: AckToken,
        devices: Arc<D>,
        alerts: Arc<dyn AlertStore>,
        enrollments: Arc<dyn EnrollmentStore>,
        transport: Arc<T>,
        minutes: u64,
        clock: Clock,
    ) -> Self {
        let board = Arc::new(PcAlarmBoard::default());
        App {
            api_key,
            pc_key,
            devices,
            alerts,
            enrollments,
            transport,
            escalator: Arc::new(Mutex::new(Escalator::new(minutes))),
            dispatcher: Arc::new(Dispatcher::new(Arc::clone(&board))),
            board,
            limiter: Arc::new(FailureLimiter::default()),
            alert_limiter: Arc::new(AlertLimiter::default()),
            watch: None,
            clock,
        }
    }
}

impl<T, D> App<T, D> {
    /// Replaces the caps on `POST /alert` (defaults: 6 an hour, 20 a day per key owner).
    pub fn with_alert_limits(self, limits: crate::ratelimit::RateLimits) -> Self {
        App {
            alert_limiter: Arc::new(AlertLimiter::new(limits)),
            ..self
        }
    }

    /// Turns the watchdog on: `POST /heartbeat` with `key`, and its page step in [`tick_once`].
    pub fn with_watchdog(self, key: AckToken) -> Self {
        let now = (self.clock)();
        App {
            watch: Some(Arc::new(WatchState::new(key, now))),
            ..self
        }
    }

    /// Replaces the in-memory escalator with one backed by `store`: open alerts resume (a timer that
    /// came due while down fires once on the next tick) and every alert already at the PC-alarm
    /// stage goes back on the board, so a restart does not silently end the chain. The second
    /// app's push is not repeated (a call already made is never made twice).
    pub fn with_escalations(
        self,
        minutes: u64,
        store: Box<dyn crate::escalate::EscalationStore>,
    ) -> Self {
        let escalator = Escalator::with_store(minutes, store);
        for id in escalator.at_stage(Stage::PcAlarm) {
            self.board.raise(&id);
        }
        App {
            escalator: Arc::new(Mutex::new(escalator)),
            ..self
        }
    }
}

/// Adds the public routes to a new server.
pub fn public_server<T, D>(app: &App<T, D>) -> Server
where
    T: PushTransport + Send + Sync + 'static,
    D: DeviceRegistry + DeviceStore + 'static,
{
    let server = alert_route(Server::new(), app);
    let server = ack_route(server, app);
    let server = alert_state_route(server, app);
    let server = health_route(server);
    let devices: Arc<dyn DeviceStore> = app.devices.clone();
    let server = register_route(
        server,
        RegisterConfig {
            enrollments: Arc::clone(&app.enrollments),
            devices: Arc::clone(&devices),
            alerts: Arc::clone(&app.alerts),
            limiter: Arc::clone(&app.limiter),
            clock: Arc::clone(&app.clock),
        },
    );
    let server = device_token_route(server, devices);
    let server = pc_ack_route(server, app);
    let server = match &app.watch {
        Some(w) => {
            crate::heartbeat::heartbeat_route(server, w.heartbeat_config(Arc::clone(&app.clock)))
        }
        None => server,
    };
    pc_alarm_route(
        server,
        PcAlarmConfig {
            pc_key: app.pc_key.clone(),
            board: Arc::clone(&app.board),
            alerts: Arc::clone(&app.alerts),
        },
    )
}

fn alert_route<T, D>(server: Server, app: &App<T, D>) -> Server
where
    T: PushTransport + Send + Sync + 'static,
    D: DeviceRegistry + 'static,
{
    let api_key = Arc::new(app.api_key.clone());
    let (devices, transport, alerts, escalator, clock, alert_limiter) = (
        Arc::clone(&app.devices),
        Arc::clone(&app.transport),
        Arc::clone(&app.alerts),
        Arc::clone(&app.escalator),
        Arc::clone(&app.clock),
        Arc::clone(&app.alert_limiter),
    );
    server.post("/alert", move |req: Request| {
        let (api_key, devices, transport, alerts, escalator, clock, alert_limiter) = (
            Arc::clone(&api_key),
            Arc::clone(&devices),
            Arc::clone(&transport),
            Arc::clone(&alerts),
            Arc::clone(&escalator),
            Arc::clone(&clock),
            Arc::clone(&alert_limiter),
        );
        async move {
            let auth = authorization(&req).map(str::to_owned);
            // The rate limit comes AFTER authentication: a stranger's request is the usual 401 and spends
            // nobody's budget; only the key's owner is counted (ROADMAP A10). A refusal sends no push.
            let authenticated = auth
                .as_deref()
                .and_then(bearer_token)
                .is_some_and(|t| api_key.matches(t));
            if authenticated {
                let owner = crate::ratelimit::DEFAULT_OWNER;
                let now = clock();
                if let Decision::Refused {
                    dropped,
                    notice_due,
                    clears_at,
                } = alert_limiter.check(owner, now)
                {
                    // Never a silent loss (pm-ants): the refusal names the owner and the count in the
                    // answer and on stderr, and the first one in an hour pages the human, exempt from the cap.
                    eprintln!("alarmant: alert refused (rate limit) owner={owner} dropped={dropped}");
                    if notice_due {
                        let notice = serde_json::json!({
                            "title": format!("Alerts throttled for key owner {owner}"),
                            "body": format!(
                                "More than the allowed number of alerts came in; later ones are dropped (not sent) until {}. Look at the sender.",
                                crate::ratelimit::utc_hhmm(clears_at)
                            ),
                        })
                        .to_string();
                        let sent = raise_escalating(
                            &escalator,
                            &api_key,
                            auth.as_deref(),
                            &notice,
                            &*devices,
                            &*transport,
                            &*alerts,
                            now,
                        )
                        .await;
                        if response(&sent).0 != 202 {
                            eprintln!("alarmant: the throttle notice could not be raised");
                        }
                    }
                    return json_response(
                        429,
                        &serde_json::json!({
                            "error": "too many alerts; try again later",
                            "owner": owner,
                            "dropped": dropped,
                        }),
                    );
                }
            }
            let Ok(bytes) = req.into_body().bytes(MAX_RAISE_BODY_BYTES).await else {
                return json_response(413, &serde_json::json!({"error": "body too large"}));
            };
            let Ok(text) = std::str::from_utf8(&bytes) else {
                return json_response(400, &serde_json::json!({"error": "body is not UTF-8"}));
            };
            let result = raise_escalating(
                &escalator,
                &api_key,
                auth.as_deref(),
                text,
                &*devices,
                &*transport,
                &*alerts,
                clock(),
            )
            .await;
            let (status, body) = response(&result);
            json_response(status, &body)
        }
    })
}

/// Adds `GET /health` (observer B): no key, fixed text `ok`, and it records and reads nothing, so it
/// cannot be a liveness signal about the PC or the phone (constraint 13).
fn health_route(server: Server) -> Server {
    server.get("/health", |_req: Request| async {
        let mut res = Response::new(httpant_server::core::Body::from_bytes(
            crate::hostwatch::HEALTH_TEXT,
        ));
        res.headers_mut().insert(
            httpant_server::core::http::header::CONTENT_TYPE,
            httpant_server::core::http::header::HeaderValue::from_static("text/plain"),
        );
        res
    })
}

/// Adds `GET /alert/:alert_id`: the sender's read-only view of ONE alert, `{"state":"open"}` or
/// `{"state":"acked"}` and nothing else (never the chain step, never a fetch: constraint 13). Same
/// `Authorization: Bearer <API key>` as `POST /alert`. 401 for a bad key; 404 for an unknown id.
fn alert_state_route<T, D>(server: Server, app: &App<T, D>) -> Server {
    let (key, alerts) = (Arc::new(app.api_key.clone()), Arc::clone(&app.alerts));
    server.get("/alert/:alert_id", move |req: Request| {
        let (key, alerts) = (Arc::clone(&key), Arc::clone(&alerts));
        async move {
            let ok = authorization(&req)
                .and_then(bearer_token)
                .is_some_and(|k| key.matches(k));
            if !ok {
                return StatusCode::UNAUTHORIZED.into_response();
            }
            let record = req
                .extensions()
                .get::<PathParams>()
                .and_then(|p| p.get("alert_id"))
                .and_then(|id| alerts.get(id));
            let Some(record) = record else {
                return StatusCode::NOT_FOUND.into_response();
            };
            let state = if record.state == crate::AlertState::Acked {
                "acked"
            } else {
                "open"
            };
            json_response(200, &serde_json::json!({ "state": state }))
        }
    })
}

fn ack_route<T, D>(server: Server, app: &App<T, D>) -> Server {
    let (alerts, escalator, dispatcher, clock) = (
        Arc::clone(&app.alerts),
        Arc::clone(&app.escalator),
        Arc::clone(&app.dispatcher),
        Arc::clone(&app.clock),
    );
    server.post("/ack/:alert_id", move |req: Request| {
        let (alerts, escalator, dispatcher, clock) = (
            Arc::clone(&alerts),
            Arc::clone(&escalator),
            Arc::clone(&dispatcher),
            Arc::clone(&clock),
        );
        async move {
            let id = req
                .extensions()
                .get::<PathParams>()
                .and_then(|p| p.get("alert_id"))
                .map(str::to_owned);
            let Some(id) = id else {
                return StatusCode::NOT_FOUND.into_response();
            };
            let (outcome, _ended) = acknowledge_escalating(
                &escalator,
                &*dispatcher,
                &*alerts,
                &id,
                authorization(&req),
                clock(),
            );
            let status = StatusCode::from_u16(outcome.status()).unwrap_or(StatusCode::NOT_FOUND);
            let res: Response = status.into_response();
            res
        }
    })
}

/// Adds `POST /pc/ack/:alert_id`: the PC program's Acknowledge (its one outgoing message,
/// constraint 18). `Authorization: Bearer <PC key>`; accepted only for an alert whose PC alarm is
/// sounding, so the PC key cannot touch any other alert. Ends the alert for everyone, like any
/// acknowledgement. 401 for a bad key, 404 for any alert that is not at the PC step.
fn pc_ack_route<T, D>(server: Server, app: &App<T, D>) -> Server {
    let (key, alerts, board, escalator, dispatcher, clock) = (
        Arc::new(app.pc_key.clone()),
        Arc::clone(&app.alerts),
        Arc::clone(&app.board),
        Arc::clone(&app.escalator),
        Arc::clone(&app.dispatcher),
        Arc::clone(&app.clock),
    );
    server.post("/pc/ack/:alert_id", move |req: Request| {
        let (key, alerts, board, escalator, dispatcher, clock) = (
            Arc::clone(&key),
            Arc::clone(&alerts),
            Arc::clone(&board),
            Arc::clone(&escalator),
            Arc::clone(&dispatcher),
            Arc::clone(&clock),
        );
        async move {
            let ok = authorization(&req)
                .and_then(bearer_token)
                .is_some_and(|k| key.matches(k));
            if !ok {
                return StatusCode::UNAUTHORIZED.into_response();
            }
            let id = req
                .extensions()
                .get::<PathParams>()
                .and_then(|p| p.get("alert_id"))
                .map(str::to_owned);
            let Some(id) = id.filter(|id| board.active(&*alerts).contains(id)) else {
                return StatusCode::NOT_FOUND.into_response();
            };
            alerts.mark_acked(&id, clock());
            escalator
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .ack(&id, &*dispatcher);
            let res: Response = StatusCode::OK.into_response();
            res
        }
    })
}

/// The daily self-test on the app's own devices, push client, alert store and clock. It is handed
/// no escalator, dispatcher or PC board, so a test never goes further than the first contact.
pub async fn selftest_loop<T, D, Fut>(
    app: &App<T, D>,
    state: &dyn SelfTestStore,
    notifier: &dyn FailureNotifier,
    schedule: &Schedule,
    sleep: impl Fn(u64) -> Fut,
    stop: &dyn Fn() -> bool,
) -> u64
where
    T: PushTransport,
    D: DeviceRegistry,
    Fut: Future<Output = ()>,
{
    run_loop(
        state,
        notifier,
        &*app.devices,
        &*app.transport,
        &*app.alerts,
        schedule,
        &*app.clock,
        sleep,
        stop,
    )
    .await
}

/// One timer step at `now`: fires every due timeout, then sends the queued second-contact pushes.
/// Returns how each second push went, for the audit trail.
pub async fn tick_once<T, D>(app: &App<T, D>, now: u64) -> Vec<(String, Result<(), SecondError>)>
where
    T: PushTransport + Send + Sync + 'static,
    D: DeviceRegistry + 'static,
{
    {
        let mut e = app.escalator.lock().unwrap_or_else(|p| p.into_inner());
        e.tick(now, &*app.dispatcher);
    }
    if let Some(w) = &app.watch {
        watchdog_step(
            w,
            &*app.devices,
            &*app.transport,
            &*app.alerts,
            &app.escalator,
            now,
        )
        .await;
    }
    drain_second(
        &app.dispatcher,
        &*app.devices,
        &*app.transport,
        &*app.alerts,
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ack::MemoryStore;
    use crate::enroll::MemoryEnrollments;
    use crate::fcm::{AlertMessage, DeviceToken, PushError, PushReceipt};
    use crate::raise::Device;
    use crate::ratelimit::RateLimits;
    use crate::register::MemoryDevices;
    use httpant_client::Client;
    use std::future::Future;
    use std::sync::atomic::{AtomicU64, Ordering};

    #[derive(Default)]
    struct Sent(Mutex<Vec<String>>);
    #[allow(
        clippy::manual_async_fn,
        reason = "the test double keeps the trait's `impl Future + Send` signature as the trait writes it"
    )]
    impl PushTransport for Sent {
        fn send(
            &self,
            t: &DeviceToken,
            m: &AlertMessage,
        ) -> impl Future<Output = Result<PushReceipt, PushError>> + Send {
            self.0
                .lock()
                .unwrap()
                .push(format!("{}:{}", t.expose(), m.alert_id));
            async {
                Ok(PushReceipt {
                    message_name: "m".into(),
                })
            }
        }
    }

    const KEY: &str = "api-key-0123456789-0123456789-0123456789";

    fn app(now: Arc<AtomicU64>) -> App<Sent, MemoryDevices> {
        let devices = Arc::new(MemoryDevices::default());
        devices.set_for(
            crate::enroll::Contact::First,
            Device {
                push_token: DeviceToken::new("p1"),
                ack_token: AckToken::new("ack1"),
            },
        );
        devices.set_for(
            crate::enroll::Contact::Second,
            Device {
                push_token: DeviceToken::new("p2"),
                ack_token: AckToken::new("ack2"),
            },
        );
        App::new(
            AckToken::new(KEY),
            AckToken::new("pc-key-0123456789"),
            devices,
            Arc::new(MemoryStore::default()),
            Arc::new(MemoryEnrollments::default()),
            Arc::new(Sent::default()),
            1,
            Arc::new(move || now.load(Ordering::SeqCst)),
        )
    }

    #[tokio::test]
    async fn health_answers_the_fixed_text_without_a_key() {
        let a = app(Arc::new(AtomicU64::new(5)));
        let srv = public_server(&a).bind("127.0.0.1:0").await.unwrap();
        let res = Client::new()
            .get(format!("http://{}/health", srv.addr()))
            .send()
            .await
            .unwrap();
        assert_eq!(res.status().as_u16(), 200);
        assert_eq!(res.text().await.unwrap(), "ok");
        srv.shutdown().await.unwrap();
    }

    #[tokio::test]
    async fn the_heartbeat_route_exists_only_when_the_watchdog_is_configured() {
        let hb = "heartbeat-key-0123456789-0123456789";
        let body = r#"{"synapse":"up","canary":"ok","bridge":"up"}"#;
        for (watch, want) in [(true, 200), (false, 404)] {
            let mut a = app(Arc::new(AtomicU64::new(5)));
            if watch {
                a = a.with_watchdog(AckToken::new(hb));
            }
            let srv = public_server(&a).bind("127.0.0.1:0").await.unwrap();
            let got = Client::new()
                .post(format!("http://{}/heartbeat", srv.addr()))
                .header("authorization", format!("Bearer {hb}"))
                .body(body)
                .send()
                .await
                .unwrap()
                .status()
                .as_u16();
            assert!(
                got == want || (!watch && got == 405),
                "watch={watch} got {got}"
            );
            // the API key does not open it
            if watch {
                let got = Client::new()
                    .post(format!("http://{}/heartbeat", srv.addr()))
                    .header("authorization", format!("Bearer {KEY}"))
                    .body(body)
                    .send()
                    .await
                    .unwrap()
                    .status()
                    .as_u16();
                assert_eq!(got, 401, "the API key is not the heartbeat key");
            }
            srv.shutdown().await.unwrap();
        }
    }

    #[test]
    fn a_restart_puts_an_alert_already_at_the_pc_stage_back_on_the_board() {
        use crate::AlertState;
        use crate::ack::AlertRecord;
        use crate::escalate::{EscalationRecord, EscalationStore, MemoryEscalationStore};
        let rec = |id: &str, stage| EscalationRecord {
            alert_id: id.into(),
            state: AlertState::Escalated,
            stage,
            due: Some(10),
        };
        let store = Arc::new(MemoryEscalationStore::default());
        store.save(rec("at-pc", Stage::PcAlarm));
        store.save(rec("at-second", Stage::SecondApp));
        let app =
            app(Arc::new(AtomicU64::new(0))).with_escalations(1, Box::new(Arc::clone(&store)));
        let alerts = MemoryStore::default();
        for id in ["at-pc", "at-second"] {
            alerts.insert(AlertRecord {
                alert_id: id.into(),
                state: AlertState::Escalated,
                sent_at: 0,
                acked_at: None,
                ack_token: AckToken::new("ack1"),
                second_ack_token: None,
                text: None,
            });
        }
        assert_eq!(app.board.active(&alerts), vec!["at-pc".to_owned()]);
    }

    async fn call(
        base: &str,
        method: &str,
        path: &str,
        auth: &str,
        body: &str,
    ) -> (u16, serde_json::Value) {
        let c = Client::new();
        let url = format!("{base}{path}");
        let r = if method == "GET" {
            c.get(url)
        } else {
            c.post(url).body(body.to_owned())
        };
        let res = r.header("authorization", auth).send().await.unwrap();
        let st = res.status().as_u16();
        let t = res.text().await.unwrap();
        (
            st,
            serde_json::from_str(&t).unwrap_or(serde_json::Value::Null),
        )
    }

    /// ROADMAP A10: the N+1th alert inside the window is refused with a fixed message and sends no push;
    /// a wrong key neither raises nor spends the budget; the window moves with the clock.
    #[tokio::test]
    async fn the_alert_endpoint_is_rate_limited_per_key() {
        let now = Arc::new(AtomicU64::new(10_000));
        let app = app(Arc::clone(&now));
        let srv = public_server(&app).bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", srv.addr());
        let good = format!("Bearer {KEY}");
        let body = r#"{"title":"t","body":"b"}"#;
        // a stranger's calls are 401 and never spend the owner's budget, however many there are
        for _ in 0..30 {
            assert_eq!(
                call(&base, "POST", "/alert", "Bearer nope", body).await.0,
                401
            );
        }
        let per_hour = RateLimits::default().per_hour;
        for i in 0..per_hour {
            let (st, _) = call(&base, "POST", "/alert", &good, body).await;
            assert_eq!(st, 202, "alert {i} is inside the window");
        }
        let pushes = app.transport.0.lock().unwrap().len();
        let (st, v) = call(&base, "POST", "/alert", &good, body).await;
        assert_eq!(st, 429, "the N+1th alert in the hour is refused");
        assert_eq!(
            v["error"], "too many alerts; try again later",
            "fixed message"
        );
        assert_eq!(v["owner"], "api", "the answer names the key owner");
        assert_eq!(v["dropped"], 1, "and how many were lost");
        // never silent: the FIRST refusal pages the human once (exempt from the cap), and the refused
        // alert itself sends nothing
        assert_eq!(
            app.transport.0.lock().unwrap().len(),
            pushes + 1,
            "one throttle notice"
        );
        // later refusals in the same hour send nothing more but keep counting
        for n in 2..=4 {
            let (st, v) = call(&base, "POST", "/alert", &good, body).await;
            assert_eq!(st, 429);
            assert_eq!(v["dropped"], n);
        }
        assert_eq!(
            app.transport.0.lock().unwrap().len(),
            pushes + 1,
            "the human is paged once, not once per refusal"
        );
        // an hour later the hourly window has moved on
        now.store(10_000 + 3_601, Ordering::SeqCst);
        assert_eq!(call(&base, "POST", "/alert", &good, body).await.0, 202);
    }

    /// `GET /alert/:id` answers open or acked and nothing else; a wrong key is 401, an unknown id 404.
    #[tokio::test]
    async fn the_alert_state_endpoint_answers_open_or_acked_only() {
        let now = Arc::new(AtomicU64::new(1000));
        let app = app(Arc::clone(&now));
        let srv = public_server(&app).bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", srv.addr());
        let good = format!("Bearer {KEY}");
        let (st, v) = call(
            &base,
            "POST",
            "/alert",
            &good,
            r#"{"title":"t","body":"b"}"#,
        )
        .await;
        assert_eq!(st, 202);
        let id = v["alert_id"].as_str().unwrap().to_owned();
        let path = format!("/alert/{id}");
        assert_eq!(call(&base, "GET", &path, "Bearer nope", "").await.0, 401);
        assert_eq!(call(&base, "GET", "/alert/unknown", &good, "").await.0, 404);
        let (st, v) = call(&base, "GET", &path, &good, "").await;
        assert_eq!((st, v), (200, serde_json::json!({"state": "open"})));
        // a step on the chain does not show: still just "open"
        now.store(1000 + 61, Ordering::SeqCst);
        tick_once(&app, 1000 + 61).await;
        let (_, v) = call(&base, "GET", &path, &good, "").await;
        assert_eq!(v, serde_json::json!({"state": "open"}));
        app.alerts.mark_acked(&id, 1100);
        let (st, v) = call(&base, "GET", &path, &good, "").await;
        assert_eq!((st, v), (200, serde_json::json!({"state": "acked"})));
    }

    #[tokio::test]
    async fn timer_escalates_to_second_app_then_pc_and_an_ack_ends_it() {
        let now = Arc::new(AtomicU64::new(1000));
        let app = app(Arc::clone(&now));
        let srv = public_server(&app).bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", srv.addr());
        let bearer = format!("Bearer {KEY}");
        let pc = "Bearer pc-key-0123456789";

        let (st, v) = call(
            &base,
            "POST",
            "/alert",
            &bearer,
            r#"{"title":"t","body":"b"}"#,
        )
        .await;
        assert_eq!(st, 202);
        let id = v["alert_id"].as_str().unwrap().to_owned();
        assert_eq!(app.transport.0.lock().unwrap().len(), 1, "first push");

        // Not yet due.
        now.store(1030, Ordering::SeqCst);
        assert!(tick_once(&app, 1030).await.is_empty());
        // First timeout: second contact's app.
        now.store(1060, Ordering::SeqCst);
        let r = tick_once(&app, 1060).await;
        assert_eq!(r, vec![(id.clone(), Ok(()))]);
        assert_eq!(app.transport.0.lock().unwrap()[1], format!("p2:{id}"));
        let (_, v) = call(&base, "GET", "/pc/alarm", pc, "").await;
        assert_eq!(v["alert_ids"].as_array().unwrap().len(), 0);
        // Second timeout: the PC alarm.
        now.store(1120, Ordering::SeqCst);
        tick_once(&app, 1120).await;
        let (_, v) = call(&base, "GET", "/pc/alarm", pc, "").await;
        assert_eq!(v["alert_ids"][0], id.as_str());
        // Either contact's ack ends it.
        let (st, _) = call(&base, "POST", &format!("/ack/{id}"), "Bearer ack2", "").await;
        assert_eq!(st, 200);
        let (_, v) = call(&base, "GET", "/pc/alarm", pc, "").await;
        assert!(v["alert_ids"].as_array().unwrap().is_empty());
    }

    #[tokio::test]
    async fn an_acked_alert_never_reaches_the_second_contact() {
        let now = Arc::new(AtomicU64::new(1000));
        let app = app(Arc::clone(&now));
        let srv = public_server(&app).bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", srv.addr());
        let (_, v) = call(
            &base,
            "POST",
            "/alert",
            &format!("Bearer {KEY}"),
            r#"{"title":"t","body":"b"}"#,
        )
        .await;
        let id = v["alert_id"].as_str().unwrap().to_owned();
        let (st, _) = call(&base, "POST", &format!("/ack/{id}"), "Bearer ack1", "").await;
        assert_eq!(st, 200);
        now.store(2000, Ordering::SeqCst);
        assert!(tick_once(&app, 2000).await.is_empty());
        assert_eq!(app.transport.0.lock().unwrap().len(), 1);
    }

    #[derive(Default)]
    struct Notes(Mutex<Vec<String>>);
    impl FailureNotifier for Notes {
        fn verdict_failed(&self, v: crate::selftest::Verdict, _: Option<&str>) {
            self.0.lock().unwrap().push(format!("{v:?}"));
        }
        fn raise_failed(&self, e: &crate::raise::RaiseError) {
            self.0.lock().unwrap().push(format!("raise {e:?}"));
        }
    }

    const SCHEDULE: Schedule = Schedule {
        at_secs: 0,
        deadline_secs: 600,
        retry_secs: 300,
    };

    /// `n` steps of the service's self-test loop, running the escalation timer during every sleep.
    async fn self_test_steps<T>(
        app: &App<T, MemoryDevices>,
        now: &Arc<AtomicU64>,
        state: &crate::selftest::MemorySelfTestStore,
        notes: &Notes,
        n: u64,
    ) where
        T: PushTransport + Send + Sync + 'static,
    {
        let slept = AtomicU64::new(0);
        selftest_loop(
            app,
            state,
            notes,
            &SCHEDULE,
            |secs| {
                let t = now.fetch_add(secs, Ordering::SeqCst) + secs;
                slept.fetch_add(1, Ordering::SeqCst);
                async move {
                    assert!(tick_once(app, t).await.is_empty(), "no second push");
                }
            },
            &|| slept.load(Ordering::SeqCst) >= n,
        )
        .await;
    }

    fn assert_never_escalated<T, D>(app: &App<T, D>) {
        let e = app.escalator.lock().unwrap();
        assert_eq!(e.next_due(), None);
        for stage in [Stage::First, Stage::SecondApp, Stage::PcAlarm] {
            assert!(e.at_stage(stage).is_empty());
        }
        assert!(app.board.active(&*app.alerts).is_empty());
    }

    #[tokio::test]
    async fn a_missed_self_test_is_only_noted_and_never_escalates() {
        let now = Arc::new(AtomicU64::new(100_000));
        let app = app(Arc::clone(&now));
        let (state, notes) = Default::default();
        self_test_steps(&app, &now, &state, &notes, 3).await;
        assert_eq!(*notes.0.lock().unwrap(), vec!["NotAcked".to_owned()]);
        let sent = app.transport.0.lock().unwrap();
        assert_eq!(sent.len(), 1);
        assert!(sent[0].starts_with("p1:"), "the first contact only");
        assert_never_escalated(&app);
    }

    /// README: the daily self-test is raised to the first contact's phone only and starts no
    /// escalation timer, so it never reaches the second phone or the PC alarm.
    #[tokio::test]
    async fn a_self_test_pushes_the_first_phone_once_and_starts_no_timer() {
        let now = Arc::new(AtomicU64::new(100_000));
        let app = app(Arc::clone(&now));
        let (state, notes) = Default::default();
        self_test_steps(&app, &now, &state, &notes, 1).await;
        let sent = app.transport.0.lock().unwrap();
        assert_eq!(sent.len(), 1, "exactly one phone is pushed");
        assert!(sent[0].starts_with("p1:"), "the first contact only");
        drop(sent);
        assert_never_escalated(&app);
    }

    struct Down;
    impl PushTransport for Down {
        fn send(
            &self,
            _: &DeviceToken,
            _: &AlertMessage,
        ) -> impl Future<Output = Result<PushReceipt, PushError>> + Send {
            std::future::ready(Err(PushError::Transient("down".into())))
        }
    }

    #[tokio::test]
    async fn a_push_failure_is_only_noted_and_never_escalates() {
        let now = Arc::new(AtomicU64::new(100_000));
        let base = app(Arc::clone(&now));
        let clock = Arc::clone(&base.clock);
        let app = App::new(
            base.api_key,
            base.pc_key,
            base.devices,
            base.alerts,
            base.enrollments,
            Arc::new(Down),
            1,
            clock,
        );
        let (state, notes) = Default::default();
        self_test_steps(&app, &now, &state, &notes, 2).await;
        assert_eq!(
            *notes.0.lock().unwrap(),
            vec!["raise Transient".to_owned(); 2]
        );
        assert_never_escalated(&app);
    }

    #[tokio::test]
    async fn the_phones_acknowledge_passes_the_self_test() {
        let now = Arc::new(AtomicU64::new(100_000));
        let app = app(Arc::clone(&now));
        let srv = public_server(&app).bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", srv.addr());
        let (state, notes) = Default::default();
        // one step without sleeping past the deadline: stop right after the raise
        let raised = std::sync::atomic::AtomicBool::new(false);
        selftest_loop(&app, &state, &notes, &SCHEDULE, |_| async {}, &|| {
            raised.swap(true, Ordering::SeqCst)
        })
        .await;
        let id = app.transport.0.lock().unwrap()[0][3..].to_owned();
        let (st, _) = call(&base, "POST", &format!("/ack/{id}"), "Bearer ack1", "").await;
        assert_eq!(st, 200);
        self_test_steps(&app, &now, &state, &notes, 2).await;
        assert!(notes.0.lock().unwrap().is_empty());
        assert_never_escalated(&app);
    }

    #[tokio::test]
    async fn the_pc_key_acks_only_an_alert_at_the_pc_step() {
        let now = Arc::new(AtomicU64::new(1000));
        let app = app(Arc::clone(&now));
        let srv = public_server(&app).bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", srv.addr());
        let (_, v) = call(
            &base,
            "POST",
            "/alert",
            &format!("Bearer {KEY}"),
            r#"{"title":"t","body":"b"}"#,
        )
        .await;
        let id = v["alert_id"].as_str().unwrap().to_owned();
        let path = format!("/pc/ack/{id}");
        let pc = "Bearer pc-key-0123456789";
        // Not at the PC step yet: refused, and the alert stays open.
        assert_eq!(call(&base, "POST", &path, pc, "").await.0, 404);
        for t in [1060, 1120] {
            now.store(t, Ordering::SeqCst);
            tick_once(&app, t).await;
        }
        assert_eq!(call(&base, "POST", &path, "Bearer wrong", "").await.0, 401);
        assert_eq!(call(&base, "POST", &path, "", "").await.0, 401);
        let (_, v) = call(&base, "GET", "/pc/alarm", pc, "").await;
        assert_eq!(v["alert_ids"][0], id.as_str(), "bad keys changed nothing");
        assert_eq!(call(&base, "POST", &path, pc, "").await.0, 200);
        let (_, v) = call(&base, "GET", "/pc/alarm", pc, "").await;
        assert!(v["alert_ids"].as_array().unwrap().is_empty());
        assert_eq!(app.alerts.get(&id).unwrap().state, crate::AlertState::Acked);
        assert!(app.escalator.lock().unwrap().state(&id).is_none());
    }

    #[tokio::test]
    async fn the_heartbeat_key_opens_no_other_route() {
        let hb = "heartbeat-key-0123456789-0123456789";
        let app = app(Arc::new(AtomicU64::new(5))).with_watchdog(AckToken::new(hb));
        app.alerts
            .insert(crate::ack::AlertRecord::sent("a", 1, AckToken::new("ack1")));
        let srv = public_server(&app).bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", srv.addr());
        let body = r#"{"title":"t","body":"b"}"#;
        for (method, path) in [
            ("POST", "/alert"),
            ("GET", "/alert/a"),
            ("POST", "/ack/a"),
            ("POST", "/pc/ack/a"),
            ("GET", "/pc/alarm"),
            ("PUT", "/device/token"),
        ] {
            let st = Client::new();
            let url = format!("{base}{path}");
            let req = match method {
                "GET" => st.get(url),
                "PUT" => st.put(url),
                _ => st.post(url),
            };
            let got = req
                .header("authorization", format!("Bearer {hb}"))
                .body(body)
                .send()
                .await
                .unwrap()
                .status()
                .as_u16();
            assert_eq!(got, 401, "{method} {path}");
        }
        // Control: the alert the key was refused on takes its own token.
        assert_eq!(
            call(&base, "POST", "/ack/a", "Bearer ack1", "").await.0,
            200
        );
        assert!(
            app.transport.0.lock().unwrap().is_empty(),
            "nothing was pushed"
        );
        srv.shutdown().await.unwrap();
    }
}
