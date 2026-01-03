pub mod args;
pub mod error;
pub mod parse;

pub use args::Args;
pub use error::ParseError;
pub use parse::parse_args;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_key_value() {
        let args = vec![String::from("--name=Alice"), String::from("--count=5")];

        let parsed = parse_args(&args).unwrap();

        assert_eq!(parsed.flags.get("name"), Some(&vec![String::from("Alice")]));
        assert_eq!(parsed.flags.get("count"), Some(&vec![String::from("5")]));
    }

    #[test]
    fn parses_repeated_flags() {
        let args = vec![String::from("--tag=rust"), String::from("--tag=systems")];

        let parsed = parse_args(&args).unwrap();

        assert_eq!(
            parsed.flags.get("tag"),
            Some(&vec![String::from("rust"), String::from("systems"),])
        );
    }

    #[test]
    fn parses_boolean_flag() {
        let args = vec![String::from("--verbose")];

        let parsed = parse_args(&args).unwrap();

        assert_eq!(
            parsed.flags.get("verbose"),
            Some(&vec![String::from("true")])
        );
    }

    #[test]
    fn detects_conflicting_flags() {
        let args = vec![String::from("--verbose"), String::from("--quiet")];

        let result = parse_args(&args);

        assert!(matches!(
            result,
            Err(ParseError::ConflictingFlags {
                flag: _,
                conflicts_with: _
            })
        ));
    }

    #[test]
    fn rejects_invalid_format() {
        let args = vec![String::from("name=Alice")];

        let result = parse_args(&args);

        assert!(matches!(result, Err(ParseError::InvalidFormat(_))));
    }
}
