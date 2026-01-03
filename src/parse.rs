use std::collections::HashMap;

use crate::{Args, ParseError};

const CONFLICTS: &[(&str, &str)] = &[("verbose", "quiet"), ("color", "no-color")];

pub fn parse_args(args: &[String]) -> Result<Args, ParseError> {
    let mut flags: HashMap<String, Vec<String>> = HashMap::new();

    let mut i = 0;

    while i < args.len() {
        let arg = &args[i];

        if !arg.starts_with("--") {
            return Err(ParseError::InvalidFormat(arg.clone()));
        }

        let body = &arg[2..];

        if let Some((key, value)) = body.split_once('=') {
            flags
                .entry(key.to_string())
                .or_default()
                .push(value.to_string());
        } else {
            // Check next argument
            if i + 1 < args.len() && !args[i + 1].starts_with("--") {
                flags
                    .entry(body.to_string())
                    .or_default()
                    .push(args[i + 1].clone());
                i += 1; // consume value
            } else {
                flags
                    .entry(body.to_string())
                    .or_default()
                    .push("true".to_string());
            }
        }

        i += 1;
    }

    // for arg in args {
    //     //check if its a valid flag
    //     if !arg.starts_with("--") {
    //         return Err(ParseError::InvalidFormat(format!(
    //             "{} is not a valid flag: --flag",
    //             arg.clone()
    //         )));
    //     };

    //     //extract arg into key and value
    //     let mut parts = arg[2..].splitn(2, "=");

    //     let key = parts.next().unwrap().to_string();

    //     if key.is_empty() {
    //         return Err(ParseError::InvalidFormat(arg.clone()));
    //     }

    //     if let Some(v) = parts.next() {
    //         flags.entry(key).or_default().push(v.to_string());
    //     } else {
    //         flags.entry(key).or_default().push(true.to_string());
    //     }
    // }

    //check conflicts in flags
    for (a, b) in CONFLICTS {
        if flags.contains_key(*a) && flags.contains_key(*b) {
            return Err(ParseError::ConflictingFlags {
                flag: a.to_string(),
                conflicts_with: b.to_string(),
            });
        }
    }
    Ok(Args { flags })
}
