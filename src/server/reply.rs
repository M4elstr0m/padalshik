use serde_json::json;
use std::io::Cursor;
use tiny_http::{Header, Response};

pub type Reply = Response<Cursor<Vec<u8>>>;

pub const JSON: &str = "application/json";
const CSP: &str = "default-src 'none'; script-src 'self'; style-src 'self'; \
    img-src 'self' data:; connect-src 'self'; base-uri 'none'; form-action 'none'; \
    frame-ancestors 'none'";

pub fn respond(status: u16, content_type: &str, body: Vec<u8>) -> Reply {
    let header = |name: &str, value: &str| {
        Header::from_bytes(name, value).expect("header names and values here are plain ASCII")
    };
    Response::from_data(body)
        .with_status_code(status)
        .with_header(header("Content-Type", content_type))
        .with_header(header("Content-Security-Policy", CSP))
        .with_header(header("X-Content-Type-Options", "nosniff"))
        .with_header(header("Referrer-Policy", "no-referrer"))
        .with_header(header("Cache-Control", "no-store"))
}

pub fn text(status: u16, message: &str) -> Reply {
    respond(
        status,
        "text/plain; charset=utf-8",
        message.as_bytes().to_vec(),
    )
}

pub fn error(status: u16, message: &str) -> Reply {
    respond(
        status,
        JSON,
        json!({ "error": message }).to_string().into_bytes(),
    )
}
