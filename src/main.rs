#![allow(unused_imports)]
mod resp_parser;

use std::{io::{Read, Write}, net::TcpListener, net::TcpStream};
use std::thread::JoinHandle;


fn handle_messages(stream: &mut TcpStream) {
    loop {
        let mut buffer = [0; 1024];
        let bytes_read = stream.read(&mut buffer);
        if bytes_read.unwrap() <= 0 {
            break;
            
        }
        let _ = stream.write("+PONG\r\n".as_bytes());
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
