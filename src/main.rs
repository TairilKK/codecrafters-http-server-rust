use std::{env::args, net::TcpListener, thread};

mod http;

use crate::http::{
    constants::HTTP_SERVER_ADDRES,
    lib::{CONFIG, handle_client},
};

fn main() {
    let args: Vec<String> = args().collect();

    for i in 0..args.len() {
        if args[i] == "--directory" {
            if let Some(value) = args.get(i + 1) {
                CONFIG.set(value.clone()).unwrap();
            }
        }
    }

    let listener = TcpListener::bind(HTTP_SERVER_ADDRES).expect("couldn't bind tcp listener");
    println!(
        "listening at {}",
        listener
            .local_addr()
            .expect("can't get local socket address")
            .to_string()
    );

    for stream in listener.incoming() {
        match stream {
            Ok(s) => {
                thread::spawn(move || {
                    handle_client(&s);
                });
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}
