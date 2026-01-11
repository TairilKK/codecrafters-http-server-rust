use std::io::Write;
#[allow(unused_imports)]
use std::net::TcpListener;

const ADDRES: &str = "127.0.0.1:4221";

fn main() {
    let listener = TcpListener::bind(ADDRES).unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(mut _stream) => {
                println!("accepted new connection");
                let _ = _stream.write("HTTP/1.1 200 OK\r\n\r\n".as_bytes()).unwrap();
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}
