use std::collections::HashMap;

use crate::http::constants::{CRLF, HTTP_HEADER_SERPARATOR, HTTP_SEPARATOR};

#[allow(dead_code)]
pub struct HttpRequestLine {
    pub method: String,
    pub path: String,
    pub version: String,
}

impl HttpRequestLine {
    pub fn from(buffer: String) -> Self {
        assert!(
            buffer.starts_with("GET")
                || buffer.starts_with("POST")
                || buffer.starts_with("PUT")
                || buffer.starts_with("PATCH")
                || buffer.starts_with("DELETE"),
            "Request should start with http method (GET, POST, PUT, PATCH, DELETE)"
        );

        let tokens: Vec<String> = buffer.split(' ').map(|v| v.to_string()).collect();
        assert_eq!(
            tokens.len(),
            3,
            "Request should contain: method, path and version"
        );

        let method = tokens[0].to_owned();
        let path = tokens[1].to_owned();
        assert!(
            path.chars()
                .all(|p| p.is_alphanumeric() || p == '/' || p == '-' || p == '_'),
            "Request path is invalid"
        );

        let version = tokens[2].to_owned();
        assert!(
            version.starts_with("HTTP/"),
            "Request version should start with HTTP/"
        );

        Self {
            method,
            path,
            version,
        }
    }
}

#[test]
fn from_string_for_valid_request_should_return_http_request_line() {
    let request_line = String::from("GET /correct/path HTTP/1.1");
    let request_line = HttpRequestLine::from(request_line);

    assert_eq!(request_line.method, String::from("GET"));
    assert_eq!(request_line.path, String::from("/correct/path"));
    assert_eq!(request_line.version, String::from("HTTP/1.1"));
}

#[test]
#[should_panic]
fn from_string_for_invalid_method_should_panic() {
    let _ = HttpRequestLine::from(String::from("INVALID_METHOD /correct/path HTTP/1.1"));
}

#[test]
#[should_panic]
fn from_string_for_invalid_path_should_panic() {
    let _ = HttpRequestLine::from(String::from("GET \\correct/path HTTP/1.1"));
}

#[test]
#[should_panic]
fn from_string_for_invalid_version_should_panic() {
    let _ = HttpRequestLine::from(String::from("GET /correct/path SHTTP/1.1"));
}

pub struct HttpRequest {
    pub request_line: HttpRequestLine,
    pub headers: HashMap<String, String>,
    pub body: Option<Vec<u8>>,
}

impl HttpRequest {
    pub fn from(buffer: String) -> Self {
        let (request_line, buf) = buffer.split_once(CRLF).unwrap();
        let request_line = HttpRequestLine::from(request_line.to_owned());

        let (headers, body) = buf.split_once(HTTP_SEPARATOR).unwrap_or((buf, ""));
        let mut headers_map: HashMap<String, String> = HashMap::new();
        for line in headers.split(CRLF) {
            let (name, value) = line
                .split_once(HTTP_HEADER_SERPARATOR)
                .expect("Should contain header in NAME: VALUE format");

            let (name, value) = (name.trim().to_string(), value.trim().to_string());
            headers_map.insert(name, value);
        }

        if body.is_empty() {
            Self {
                request_line,
                headers: headers_map,
                body: Option::None,
            }
        } else {
            Self {
                request_line,
                headers: headers_map,
                body: Option::Some(body.into()),
            }
        }
    }
}

#[test]
fn from_for_valid_request_should_return_correct_http_request() {
    let valid_request = String::from(
        "GET /valid/path HTTP/1.1\r\nSome-Header: Some-Header-Value\r\n\r\nAnd this is the body",
    );

    let request = HttpRequest::from(valid_request);

    assert_eq!(
        request.request_line.method,
        String::from("GET"),
        "Incorrect request method"
    );
    assert_eq!(
        request.request_line.path,
        String::from("/valid/path"),
        "Incorrect requst path"
    );
    assert_eq!(
        request.request_line.version,
        String::from("HTTP/1.1"),
        "Incorrect request http version"
    );

    assert!(
        request.headers.contains_key("Some-Header"),
        "Request should contain header"
    );
    assert_eq!(
        request.headers["Some-Header"], "Some-Header-Value",
        "Request header has incorrect value"
    );

    if let Some(body) = request.body {
        assert_eq!(body, b"And this is the body", "Request body is incorrect")
    } else {
        assert!(false, "Request should contain body");
    }
}
