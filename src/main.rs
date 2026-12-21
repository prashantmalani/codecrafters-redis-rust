#![allow(unused_imports)]
mod resp_parser;
mod resp_encoder;

use std::{eprintln, io::{Read, Write}, net::{TcpListener, TcpStream}};
use std::thread::JoinHandle;


fn handle_messages(stream: &mut TcpStream) {
    loop {
        let mut buffer = [0; 1024];
        let bytes_read = stream.read(&mut buffer);
        if bytes_read.unwrap() <= 0 {
            break;
            
        }
        match resp_parser::parse(std::str::from_utf8(&buffer).unwrap()) {
            Ok(input_arr) => {
                let ret_buf;
                match input_arr[0].as_str() {
                    "ECHO" =>  {
                        // Right now, we're assuming the return is just a string,
                        // so only use the first argument from the array.
                        ret_buf = resp_encoder::encode_string(input_arr[1].as_str());
                    },
                    _ => {
                        ret_buf = String::from("+PONG\r\n");
                    }
                }
                _ = stream.write(ret_buf.as_bytes());
            }
            Err(e) => eprintln!("Failed to parse input message: {}", e),
        }
    }
}

fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    println!("Logs from your program will appear here!");

    
    let listener = TcpListener::bind("127.0.0.1:6379").unwrap();

    let mut thread_handles = Vec::new();
    
    for stream in listener.incoming() {
        match stream {
            Ok(mut _stream) => {
                println!("accepted new connection");
                thread_handles.push(std::thread::spawn(move || {
                    handle_messages(&mut _stream);
                }));
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }

     let _: Vec<()>  = thread_handles
        .into_iter()
        .map(|h| h.join().expect("thread panicked"))
        .collect();
}
