use std::collections::HashMap;

#[derive(Debug)]
pub struct Args {
    pub flags: HashMap<String, Vec<String>>,
}

impl Args {
    pub fn get_bool(&self, key: &str) -> bool {
        self.flags.contains_key(key)
    }

    pub fn get_one(&self, key: &str) -> Option<&str> {
        self.flags.get(key)?.first().map(String::as_str)
    }

    pub fn get_all(&self, key: &str) -> Option<Vec<&str>> {
        self.flags
            .get(key)
            .map(|v| v.iter().map(String::as_str).collect())
    }
}
