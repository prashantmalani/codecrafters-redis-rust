use std::collections::HashMap;

pub struct DataStore {
    map: HashMap<String, String>
}

impl DataStore {
    pub fn new() -> Self {
        Self {
            map: HashMap::new(),
        }
    }

    pub fn get(&mut self, key: &str) -> Option<&String> {
        self.map.get(key)
    }

    pub fn store(&mut self, key: String, val: String) {
        self.map.insert(key, val);
    }
}