use std::{
    fs,
    io::{Read, Write},
    net::TcpStream,
    sync::OnceLock,
};

use crate::http::{
    http_request::HttpRequest,
    http_response::{HttpResponse, HttpResponseCode},
};

pub static CONFIG: OnceLock<String> = OnceLock::new();

pub fn handle_client(mut stream: &TcpStream) {
    // Read
    let request = read_request(stream);

    // Parse
    let request = HttpRequest::from(request);

    // Response
    let response = get_response(&request);
    let bytes_send = stream.write(&response).unwrap();
    assert_eq!(response.len(), bytes_send, "Not all bytes sended");
}

fn get_response(request: &HttpRequest) -> Vec<u8> {
    let path = request.request_line.path.to_owned();
    let method = request.request_line.method.to_owned();

    if method == String::from("GET") {
        if path == "/" {
            return HttpResponse::new(HttpResponseCode::Ok).build();
        } else if let Some(body) = path.strip_prefix("/echo/") {
            let content_length: usize = body.len();

            let mut response: HttpResponse = HttpResponse::new(HttpResponseCode::Ok);

            /* NOTE: Refactor to something like add_text_plain */
            response.add_header("Content-Type".to_string(), "text/plain".to_string());
            response.add_header("Content-Length".to_string(), content_length.to_string());
            response.body = Some(body.to_string());

            return response.build();
        } else if path.starts_with("/user-agent") {
            let user_agent = request.headers["User-Agent"].to_owned();

            let mut response = HttpResponse::new(HttpResponseCode::Ok);
            response.add_header("Content-Type".to_string(), "text/plain".to_string());
            response.add_header("Content-Length".to_string(), user_agent.len().to_string());

            response.body = Some(user_agent);

            return response.build();
        } else if let Some(file_name) = path.strip_prefix("/files/") {
            let directory = CONFIG.get().unwrap();
            let file_path = format!("{}{}", directory, file_name);
            if let Ok(file_content) = fs::read_to_string(file_path) {
                let mut response = HttpResponse::new(HttpResponseCode::Ok);
                response.add_header(
                    "Content-Type".to_string(),
                    "application/octet-stream".to_string(),
                );
                response.add_header("Content-Length".to_string(), file_content.len().to_string());

                response.body = Some(file_content);

                return response.build();
            } else {
                return HttpResponse::new(HttpResponseCode::NotFound).build();
            }
        }
    }
    // POST
    if method == String::from("POST") {
        if let Some(file_name) = path.strip_prefix("/files/") {
            if request.headers.contains_key("Content-Type")
                && request.headers["Content-Type"] == "application/octet-stream"
                && request.headers.contains_key("Content-Length")
                && let Ok(content_length) = request.headers["Content-Length"].parse::<usize>()
                && let Some(body) = request.body.to_owned()
            {
                let directory = CONFIG.get().unwrap();
                let file_path = format!("{}{}", directory, file_name);

                let _ = fs::write(file_path, &body[0..content_length]);

                return HttpResponse::new(HttpResponseCode::Created).build();
            }

            return HttpResponse::new(HttpResponseCode::NotFound).build();
        }
        return HttpResponse::new(HttpResponseCode::NotFound).build();
    }

    return HttpResponse::new(HttpResponseCode::NotFound).build();
}

fn read_request(mut stream: &TcpStream) -> String {
    // TODO: Improve reading for longer requests
    let mut request_buffer: Vec<u8> = vec![0; 1024];
    let request_length = stream.read(&mut request_buffer).unwrap_or_default();

    assert_ne!(request_length, 0, "Found empty request");

    String::from_utf8(request_buffer).unwrap()
}
