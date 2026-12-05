// SPDX-License-Identifier: MIT OR Apache-2.0
//! The command-line basics all three binaries share: `--help`, `--version`, and refusing what they do not know.

/// What the arguments ask for before the program itself starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Basic {
    /// Print this to stdout and exit 0.
    Print(String),
    /// Print this to stderr and exit 2.
    Refuse(String),
}

/// `--help` / `-h` and `--version` / `-V`, answered when they are the only argument.
pub fn basic(name: &str, usage: &str, args: &[String]) -> Option<Basic> {
    match args {
        [a] if a == "--help" || a == "-h" => Some(Basic::Print(usage.to_owned())),
        [a] if a == "--version" || a == "-V" => Some(Basic::Print(format!(
            "{name} {}",
            env!("CARGO_PKG_VERSION")
        ))),
        _ => None,
    }
}

/// For a program configured by environment variables only: any other argument is refused.
pub fn env_only(name: &str, usage: &str, args: &[String]) -> Option<Basic> {
    basic(name, usage, args).or_else(|| {
        (!args.is_empty()).then(|| {
            Basic::Refuse(format!(
                "{name}: unknown argument
{usage}"
            ))
        })
    })
}

impl Basic {
    /// Print the answer and return the exit status.
    pub fn emit(&self) -> u8 {
        match self {
            Basic::Print(s) => {
                println!("{s}");
                0
            }
            Basic::Refuse(s) => {
                eprintln!("{s}");
                2
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(s: &[&str]) -> Vec<String> {
        s.iter().map(|x| (*x).to_owned()).collect()
    }

    #[test]
    fn help_and_version_print_and_anything_else_is_refused_by_an_env_only_program() {
        for h in ["--help", "-h"] {
            assert_eq!(
                env_only("x", "usage: x", &a(&[h])),
                Some(Basic::Print("usage: x".into()))
            );
        }
        let v = format!("x {}", env!("CARGO_PKG_VERSION"));
        for f in ["--version", "-V"] {
            assert_eq!(env_only("x", "u", &a(&[f])), Some(Basic::Print(v.clone())));
        }
        assert!(matches!(
            env_only("x", "u", &a(&["--nope"])),
            Some(Basic::Refuse(_))
        ));
        assert!(matches!(
            env_only("x", "u", &a(&["-V", "more"])),
            Some(Basic::Refuse(_))
        ));
        assert_eq!(env_only("x", "u", &[]), None);
        assert_eq!(basic("x", "u", &a(&["serve"])), None);
    }
}
