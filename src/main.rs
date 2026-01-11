#[allow(unused_imports)]
use std::net::TcpListener;

const ADDRES: &str = "127.0.0.1:4221";

fn main() {
    let listener = TcpListener::bind(ADDRES).unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(_stream) => {
                println!("accepted new connection");
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}
