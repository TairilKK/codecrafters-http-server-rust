use std::collections::HashMap;

use crate::http::constants::{CRLF, HTTP_HEADER_SERPARATOR};

#[derive(Debug, PartialEq)]
pub enum HttpResponseCode {
    Ok,
    NotFound,
    Created,
}

pub struct HttpResponse {
    code: HttpResponseCode,
    headers: HashMap<String, String>,
    pub body: Option<String>,
}

impl HttpResponse {
    pub fn new(code: HttpResponseCode) -> Self {
        Self {
            code,
            headers: HashMap::new(),
            body: None,
        }
    }
}

#[test]
fn new_for_code_ok_should_create_http_response() {
    let response = HttpResponse::new(HttpResponseCode::Ok);
    assert_eq!(
        response.code,
        HttpResponseCode::Ok,
        "Response code should be equal to Ok"
    );
}

#[test]
fn new_for_code_not_found_should_create_http_response() {
    let response = HttpResponse::new(HttpResponseCode::NotFound);
    assert_eq!(
        response.code,
        HttpResponseCode::NotFound,
        "Response code should be equal to NotFound"
    );
}

impl HttpResponse {
    pub fn add_header(&mut self, name: String, value: String) {
        self.headers
            .insert(name.trim().to_string(), value.trim().to_string());
    }
}

#[test]
fn add_header_should_add_header() {
    let name = String::from("Some-Header-Name");
    let value = String::from("Some-Header-Value");

    let mut response = HttpResponse::new(HttpResponseCode::Ok);
    response.add_header(name.to_owned(), value.to_owned());

    assert!(
        response.headers.contains_key(&name),
        "Response should contain header"
    );

    assert!(
        response.headers[&name] == value,
        "Response contain header with incorrect value"
    );
}

#[test]
fn add_header_for_not_trimed_should_trim_and_add_header() {
    let name = String::from("                 Some-Header-Name");
    let value = String::from("Some-Header-Value                  ");

    let mut response = HttpResponse::new(HttpResponseCode::Ok);
    response.add_header(name.to_owned(), value.to_owned());

    let name = name.trim().to_string();
    let value = value.trim().to_string();

    assert!(
        response.headers.contains_key(&name),
        "Response should contain header"
    );

    assert!(
        response.headers[&name] == value,
        "Response contain header with incorrect value"
    );
}

impl HttpResponse {
    pub fn build(self) -> Vec<u8> {
        // Request Line
        let mut response: String = String::from("HTTP/1.1 ");
        response.push_str(match self.code {
            HttpResponseCode::Ok => "200 OK",
            HttpResponseCode::Created => "201 Created",
            HttpResponseCode::NotFound => "404 Not Found",
        });
        response.push_str(CRLF);

        // Headers
        for (key, val) in self.headers {
            response
                .push_str(format!("{}{} {}{}", key, HTTP_HEADER_SERPARATOR, val, CRLF).as_str());
        }
        response.push_str(CRLF);

        // Body
        if let Some(body) = self.body {
            response.push_str(body.as_str());
        }

        response.into_bytes()
    }
}

#[test]
fn build_for_ok_should_create_correct_response() {
    let response = HttpResponse::new(HttpResponseCode::Ok);

    assert_eq!(
        response.build(),
        b"HTTP/1.1 200 OK\r\n\r\n",
        "Incorrect response"
    );
}

#[test]
fn build_for_not_found_should_create_correct_response() {
    let response = HttpResponse::new(HttpResponseCode::NotFound);

    assert_eq!(
        response.build(),
        b"HTTP/1.1 404 Not Found\r\n\r\n",
        "Incorrect response"
    );
}

#[test]
fn build_for_created_should_create_correct_response() {
    let response = HttpResponse::new(HttpResponseCode::Created);

    assert_eq!(
        response.build(),
        b"HTTP/1.1 201 Created\r\n\r\n",
        "Incorrect response"
    );
}

#[test]
fn build_for_response_with_header_should_create_correct_response() {
    let name = String::from("Some-Header-Name");
    let value = String::from("Some-Header-Value");

    let mut response = HttpResponse::new(HttpResponseCode::NotFound);
    response.add_header(name.to_owned(), value.to_owned());

    assert_eq!(
        response.build(),
        b"HTTP/1.1 404 Not Found\r\nSome-Header-Name: Some-Header-Value\r\n\r\n",
        "Incorrect response"
    );
}

#[test]
fn build_for_response_with_headers_should_create_correct_response() {
    let headers: Vec<(String, String)> = vec![
        (
            String::from("Some-Header-Name"),
            String::from("Some-Header-Value"),
        ),
        (
            String::from("Some-Interesting-Header-Name"),
            String::from("Some-Interesting-Header-Value"),
        ),
    ];

    let mut response = HttpResponse::new(HttpResponseCode::NotFound);
    for (name, value) in headers {
        response.add_header(name.to_owned(), value.to_owned());
    }

    let response_builded = response.build();

    assert!(
        response_builded == b"HTTP/1.1 404 Not Found\r\nSome-Header-Name: Some-Header-Value\r\nSome-Interesting-Header-Name: Some-Interesting-Header-Value\r\n\r\n" ||
        response_builded == b"HTTP/1.1 404 Not Found\r\nSome-Interesting-Header-Name: Some-Interesting-Header-Value\r\nSome-Header-Name: Some-Header-Value\r\n\r\n",
        "Incorrect response"
    );
}

#[test]
fn build_for_response_with_body_should_create_correct_response() {
    let body = String::from("This is the body of a request");

    let mut response = HttpResponse::new(HttpResponseCode::NotFound);
    response.body = Some(body);

    assert_eq!(
        response.build(),
        b"HTTP/1.1 404 Not Found\r\n\r\nThis is the body of a request",
        "Incorrect response"
    );
}
