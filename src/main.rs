#![allow(unused_imports)]
mod data_store;
mod resp_encoder;
mod resp_parser;

use std::thread::JoinHandle;
use std::{
    eprintln,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
};

use std::sync::{Arc, Mutex};

struct RedisServer<C: data_store::Clock> {
    shared_store: Arc<Mutex<data_store::DataStore<C>>>,
}

impl<C: data_store::Clock> RedisServer<C> {
    pub fn new(shared_store: Arc<Mutex<data_store::DataStore<C>>>) -> Self {
        Self {
            shared_store: shared_store,
        }
    }

    fn handle_set(&mut self, input_arr: Vec<String>) -> String {
        let key = input_arr[1].to_string();
        let val = input_arr[2].to_string();
        let mut expiry: Option<u64> = None;
        if input_arr.len() > 3 {
            match input_arr[3].as_str() {
                "EX" => expiry = Some(input_arr[4].parse::<u64>().unwrap() * 1000),
                "PX" => expiry = Some(input_arr[4].parse::<u64>().unwrap()),
                _ => {
                    eprintln!(
                        "Malformed expiry format, ignoring expiry: {}",
                        input_arr[3..].join(" ")
                    )
                }
            }
        }
        self.shared_store.lock().unwrap().store(key, val, expiry);
        return String::from("+OK\r\n");
    }

    fn handle_get(&mut self, key: &String) -> String {
        if let Some(val) = self
            .shared_store
            .lock()
            .unwrap()
            .get(key.as_str())
        {
            return resp_encoder::encode_string(val);
        } else {
            return String::from("$-1\r\n");
        }
    }

    fn handle_rpush(&mut self, input: &[String]) -> String {
        let key = &input[0];
        let mut count = 0;
        for val in &input[1..] {
            count = self.shared_store.lock().unwrap().store_list(key, val);
        }
        return resp_encoder::encode_integer(count as i64);
    }

    fn handle_lpush(&mut self, input: &[String]) -> String {
        let key = &input[0];
        let mut count = 0;
        for val in &input[1..] {
            count = self.shared_store.lock().unwrap().store_list_front(key, val);
        }
        return resp_encoder::encode_integer(count as i64);
    }

    fn handle_lrange(&self, input: &[String]) -> String {
        if input.len() != 3 {
            return resp_encoder::encode_array(&None);
        }

        let start_index = input[1].parse::<i32>().unwrap();
        let mut end_index = input[2].parse::<i32>().unwrap();

        let elements = self.shared_store.lock().unwrap()
            .get_list(&input[0], start_index, &mut end_index);

        return resp_encoder::encode_array(&elements);
    }

    fn handle_llen(&self, key: &String) -> String {
        if let Some(val) = self.shared_store.lock().unwrap().get_list_len(key) {
            return resp_encoder::encode_integer(val as i64);
        }

        return resp_encoder::encode_integer(0);
    }

    fn handle_lpop(&self, input: &[String]) -> String {
        let key = &input[0];
        let num = if input.len() > 1 {
            input[1].parse::<usize>().unwrap()
        } else {
            1
        };
        if let Some(val) = self.shared_store.lock().unwrap().list_pop(&key, num) {
            if val.len() > 1 {
                return resp_encoder::encode_array(&Some(val));

            } else {
                return resp_encoder::encode_string(val[0].as_str());
            }
        }
        return String::from("$-1\r\n");
    }

    pub fn handle_messages(&mut self, stream: &mut TcpStream) {
        loop {
            let mut buffer = [0; 1024];
            let bytes_read = stream.read(&mut buffer);
            if bytes_read.unwrap() <= 0 {
                break;
            }
            match resp_parser::parse(std::str::from_utf8(&buffer).unwrap()) {
                Ok(input_arr) => {
                    let ret_buf = match input_arr[0].as_str() {
                        "ECHO" =>
                            // Right now, we're assuming the return is just a string,
                            // so only use the first argument from the array.
                            resp_encoder::encode_string(input_arr[1].as_str()),
                        "SET" => self.handle_set(input_arr),
                        "GET" => self.handle_get(&input_arr[1].to_string()),
                        "RPUSH" => self.handle_rpush(&input_arr[1..]),
                        "LPUSH" => self.handle_lpush(&input_arr[1..]),
                        "LRANGE" => self.handle_lrange(&input_arr[1..]),
                        "LLEN" => self.handle_llen(&input_arr[1]),
                        "LPOP" => self.handle_lpop(&input_arr[1..]),
                        // Fall through option, currently returns the response for PING.
                        _ => String::from("+PONG\r\n"),
                    };
                    _ = stream.write(ret_buf.as_bytes());
                }
                Err(e) => eprintln!("Failed to parse input message: {}", e),
            }
        }
    }
}

fn main() {
    let listener = TcpListener::bind("127.0.0.1:6379").unwrap();

    let mut thread_handles = Vec::new();
    let clock = data_store::SystemClock;
    let shared_store = Arc::new(Mutex::new(data_store::DataStore::new(clock)));

    for stream in listener.incoming() {
        match stream {
            Ok(mut _stream) => {
                println!("accepted new connection");
                let store_clone = Arc::clone(&shared_store);
                let mut redis_server = RedisServer::new(store_clone);
                thread_handles.push(std::thread::spawn(move || {
                    redis_server.handle_messages(&mut _stream);
                }));
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }

    let _: Vec<()> = thread_handles
        .into_iter()
        .map(|h| h.join().expect("thread panicked"))
        .collect();
}
