use std::fmt;

#[derive(Debug)]
pub enum ParseError {
    InvalidFormat(String),
    ConflictingFlags {
        flag: String,
        conflicts_with: String,
    },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::InvalidFormat(arg) => {
                write!(f, "Invalid argument format: '{}'", arg)
            }
            ParseError::ConflictingFlags {
                flag,
                conflicts_with,
            } => f.write_fmt(core::format_args!(
                "Flag '--{}' conflicts with '--{}'",
                flag,
                conflicts_with
            )),
        }
    }
}

impl std::error::Error for ParseError {}
