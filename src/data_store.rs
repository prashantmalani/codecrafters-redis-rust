use std::{collections::HashMap, sync::Arc, time::{Duration, Instant}};

use std::sync::Mutex;

pub trait Clock: Send  + Sync {
    fn now(&self) -> Instant;
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Instant {
        Instant::now()
    }
}

#[derive(Clone)]
pub struct FakeClock {
    current: Arc<Mutex<Instant>>,
}

impl FakeClock {
    pub fn new() -> Self {
        Self {
            current: Arc::new(Mutex::new(Instant::now()))
        }
    }

    pub fn advance(&mut self, duration: Duration) {
        let mut now = self.current.lock().unwrap();
        *now += duration;
    }
}

impl Clock for FakeClock {
    fn now(&self) -> Instant {
        *self.current.lock().unwrap()
    }
}

pub struct DataStore<C: Clock> {
    map: HashMap<String, (String, Option<Instant>)>,
    list_map: HashMap<String, Vec<String>>,
    c: C,
}

impl<C: Clock> DataStore<C> {
    pub fn new(clock: C) -> Self {
        Self {
            map: HashMap::new(),
            list_map: HashMap::new(),
            c: clock,
        }
    }

    pub fn get(&mut self, key: &str) -> Option<&String> {
        let Some((value, expiry)) = self.map.get(key) else {
            return None;
        };
        
        if let Some(expiry_time) = expiry {
            let cur = self.c.now();
            if cur >= *expiry_time {
                return None;
            }
        }

        Some(value)
    }

    pub fn store(&mut self, key: String, val: String, expiry_rel_ms: Option<u64>) {
        let expiry_val = match expiry_rel_ms {
            Some(val) => {
                Some(self.c.now() + Duration::from_millis(val))
            },
            None => None,
        };
        self.map.insert(key, (val, expiry_val));
    }

    pub fn store_list(&mut self, key: &String, val: &String) -> usize {
        if let Some(entry_list) = self.list_map.get_mut(key) {
            entry_list.push(val.clone());
        } else {
            self.list_map.insert(key.clone(), vec![val.clone()]);
        }
        return self.list_map.get(key).unwrap().len();
    }
}


#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_store_without_expiry() {
        let fake_clock = FakeClock::new();
        let mut store = DataStore::new(fake_clock);
        store.store(String::from("foo"),
                    String::from("bar"), None);
        assert_eq!(*store.get("foo").unwrap(), String::from("bar"));
    }

    #[test]
    fn test_store_with_expiry() {
        let mut fake_clock = FakeClock::new();
        let mut store = DataStore::new(fake_clock.clone());
        store.store(String::from("foo"),
                    String::from("bar"), Some(20));
        fake_clock.advance(Duration::from_millis(10));            
        assert_eq!(*store.get("foo").unwrap(), String::from("bar"));
        fake_clock.advance(Duration::from_millis(20));
        assert!(store.get("foo").is_none());
    }

    #[test]
    fn test_store_list() {
        let fake_clock = FakeClock::new();
        let mut store = DataStore::new(fake_clock.clone());
        assert_eq!(store.store_list(&String::from("foo"), &String::from("bar")), 1);
    }
}