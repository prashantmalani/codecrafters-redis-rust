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

    pub fn store_list_front(&mut self, key: &String, val: &String) -> usize {
        if let Some(entry_list) = self.list_map.get_mut(key) {
            entry_list.insert(0, val.clone());
        } else {
            self.list_map.insert(key.clone(), vec![val.clone()]);
        }
        return self.list_map.get(key).unwrap().len();
    }

    pub fn get_list(&mut self, key: &String, mut start: i32, stop: &mut i32) -> Option<Vec<String>> {
        let list = self.list_map.get(key)?;
        let len = list.len();

        let normalize = |idx: i32| {
            if idx >= 0 {
                return idx;
            }
            return (idx + len as i32).clamp(0, len as i32 - 1);
        };

        start = normalize(start);
        *stop = normalize(*stop);

        if start > *stop {
            return None;
        }

        if start as usize >= list.len() {
            return None;
        }

        if *stop as usize >= list.len() {
            *stop = list.len() as i32 - 1;
        }

        Some(list[start as usize..=*stop as usize].to_vec())
    }

    pub fn list_pop(&mut self, key: &String, num: usize) -> Option<Vec<String>> {
        let list = self.list_map.get_mut(key)?;
        if list.len() == 0 {
            return None;
        }
        let mut ret_arr = Vec::<String>::new();
        for _ in 0..num {
            ret_arr.push((*list.remove(0).to_string()).to_owned());
            if list.len() == 0 {
                break;
            }
        }
        return Some(ret_arr);

    }

    pub fn get_list_len(&mut self, key: &String) -> Option<usize> {
        let list = self.list_map.get(key)?;
        Some(list.len())
    }
}


#[cfg(test)]
mod tests {

    use std::assert_eq; 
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

    #[test]
    fn test_get_list() {
        let mut store = DataStore::new(FakeClock::new());
        assert_eq!(store.store_list(&String::from("foo"), &String::from("bar")), 1);
        assert_eq!(store.store_list(&String::from("foo"), &String::from("bar2")), 2);
        assert_eq!(store.store_list(&String::from("foo"), &String::from("bar3")), 3);
        assert_eq!(store.store_list(&String::from("foo"), &String::from("bar4")), 4);

        let mut ret = store.get_list(&String::from("foo"), 0, &mut 2);
        assert!(ret.is_some());
        assert_eq!(ret.unwrap(), vec![String::from("bar"), String::from("bar2"), String::from("bar3")]);

        ret = store.get_list(&String::from("foo2"), 0, &mut 2);
        assert!(ret.is_none());

        ret = store.get_list(&String::from("foo"), 4, &mut 4);
        assert!(ret.is_none());

        ret = store.get_list(&String::from("foo"), 0, &mut 4);
        assert!(ret.is_some());
        assert_eq!(ret.unwrap(), vec![String::from("bar"),
                                      String::from("bar2"),
                                      String::from("bar3"),
                                      String::from("bar4")]);
    }

    #[test]
    fn test_get_list_negative_indices() {
        let mut store = DataStore::new(FakeClock::new());
        assert_eq!(store.store_list(&String::from("list_key"), &String::from("a")), 1);
        assert_eq!(store.store_list(&String::from("list_key"), &String::from("b")), 2);
        assert_eq!(store.store_list(&String::from("list_key"), &String::from("c")), 3);
        assert_eq!(store.store_list(&String::from("list_key"), &String::from("d")), 4);
        assert_eq!(store.store_list(&String::from("list_key"), &String::from("e")), 5);

        let mut ret = store.get_list(&String::from("list_key"), -2, &mut -1);
        assert!(ret.is_some());
        assert_eq!(ret.unwrap(), vec![String::from("d"), String::from("e")]);

        ret = store.get_list(&String::from("list_key"), 0, &mut -3);
        assert!(ret.is_some());
        assert_eq!(ret.unwrap(), vec![String::from("a"), String::from("b"), String::from("c")]);

         ret = store.get_list(&String::from("list_key"), -10, &mut -2);
        assert!(ret.is_some());
        assert_eq!(ret.unwrap(), vec![String::from("a"), String::from("b"), String::from("c"), String::from("d")]);
    }

    #[test]
    fn test_get_list_len() {
        let mut store = DataStore::new(FakeClock::new());
        assert!(store.get_list_len(&String::from("list_key")).is_none());
        assert_eq!(store.store_list(&String::from("list_key"), &String::from("a")), 1);
        assert_eq!(store.store_list(&String::from("list_key"), &String::from("b")), 2);
        assert_eq!(store.store_list(&String::from("list_key"), &String::from("c")), 3);
        assert_eq!(store.store_list(&String::from("list_key"), &String::from("d")), 4);
        assert_eq!(store.store_list(&String::from("list_key"), &String::from("e")), 5);
        assert_eq!(store.get_list_len(&String::from("list_key")).is_some_and(|x| x == 5), true);
    }

    #[test]
    fn test_store_list_front() {
        let mut store = DataStore::new(FakeClock::new());
                assert_eq!(store.store_list_front(&String::from("list_key"), &String::from("a")), 1);
        assert_eq!(store.store_list_front(&String::from("list_key"), &String::from("b")), 2);
        assert_eq!(store.store_list_front(&String::from("list_key"), &String::from("c")), 3);
        let ret = store.get_list(&String::from("list_key"), 0, &mut 2);
        assert!(ret.is_some());
        assert_eq!(ret.unwrap(), vec![String::from("c"), String::from("b"), String::from("a")]);


        // Let's do a get to make sure the list is in the right order.
    }

    #[test]
    fn test_list_pop() {
        let mut store = DataStore::new(FakeClock::new());
        assert_eq!(store.store_list_front(&String::from("list_key"), &String::from("a")), 1);
        assert_eq!(store.store_list_front(&String::from("list_key"), &String::from("b")), 2);
        assert_eq!(store.store_list_front(&String::from("list_key"), &String::from("c")), 3);
        assert_eq!(store.get_list_len(&String::from("list_key")).is_some_and(|x| x == 3), true);

        assert!(store.list_pop(&String::from("list_key111"), 1).is_none());

        assert_eq!(store.list_pop(&String::from("list_key"), 1).is_some_and(|x| x ==  vec![String::from("c")]), true);
        assert_eq!(store.get_list_len(&String::from("list_key")).is_some_and(|x| x == 2), true);

        assert_eq!(store.list_pop(&String::from("list_key"), 2).is_some_and(|x| x ==  vec![String::from("b"), String::from("a")]), true);
        assert_eq!(store.get_list_len(&String::from("list_key")).is_some_and(|x| x == 0), true);
    }
}