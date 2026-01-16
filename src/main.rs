use std::net::TcpListener;

mod http;

use crate::http::{constants::HTTP_SERVER_ADDRES, lib::handle_client};

fn main() {
    let listener = TcpListener::bind(HTTP_SERVER_ADDRES).expect("couldnt bind tcp listener");
    println!(
        "listening at {}",
        listener
            .local_addr()
            .expect("cant get local socket address")
            .to_string()
    );

    for stream in listener.incoming() {
        match stream {
            Ok(s) => {
                handle_client(&s);
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}
