use std::net::TcpListener;
use std::{
    io::{Read, Write},
    net::TcpStream,
};

const HTTP_SERVER_ADDRES: &str = "127.0.0.1:4221";
const HTTP_SEPARATOR: &str = "\r\n";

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

fn handle_client(mut stream: &TcpStream) {
    // Read
    println!("accepted new connection");
    let request = read_request(stream);

    // Parse
    let (request_line, _) = request.split_once(HTTP_SEPARATOR).unwrap();
    println!("request line: {}", request_line);

    let url_path = get_url_path(request_line);
    println!("url path: {}", url_path);

    // Response
    let response = get_response(url_path);
    let bytes_send = stream.write(response).unwrap();
    assert_eq!(response.len(), bytes_send, "Not all bytes sended");
}

fn get_response(path: &str) -> &[u8] {
    match path {
        "/" => "HTTP/1.1 200 OK\r\n\r\n",
        _ => "HTTP/1.1 404 Not Found\r\n\r\n",
    }
    .as_bytes()
}

fn get_url_path(request_line: &str) -> &str {
    let request_line_tokens: Vec<&str> = request_line.split(' ').collect();
    assert_eq!(
        request_line_tokens.len(),
        3,
        "request line should contain: method, target and version",
    );

    request_line_tokens[1]
}

fn read_request(mut stream: &TcpStream) -> String {
    println!("reading request...");
    let mut request_buffer: Vec<u8> = vec![0; 1024];
    let request_length = stream.read(&mut request_buffer).unwrap_or_default();

    println!("request length: {}", request_length);
    assert_ne!(request_length, 0, "Found empty request");

    println!("request read");
    String::from_utf8(request_buffer).unwrap()
}
