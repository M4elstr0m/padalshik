use super::{
    App, assets,
    jobs::Refused,
    reply::{JSON, Reply, error, respond, text},
};
use serde::Deserialize;
use std::{io::Read, sync::atomic::Ordering};
use tiny_http::{Method, Request};

const MAX_BODY: u64 = 4096;

#[derive(Default, Deserialize)]
struct StartBody {
    target: Option<String>,
}

pub fn route(request: &mut Request, app: &App) -> Reply {
    if !app.guard.host_allowed(header(request, "Host").as_deref()) {
        return text(421, "unexpected Host header");
    }
    let path = request.url().split('?').next().unwrap_or("/").to_owned();
    if let Some(asset) = assets::find(&path) {
        return match request.method() {
            Method::Get => respond(200, asset.content_type, asset.body.to_vec()),
            _ => text(405, "method not allowed"),
        };
    }
    if !path.starts_with("/api/") {
        return text(404, "not found");
    }
    if !app
        .guard
        .token_ok(header(request, "X-Padalshik-Token").as_deref())
    {
        return error(401, "missing or wrong token");
    }
    match (request.method(), path.as_str()) {
        (Method::Get, "/api/status") => {
            respond(200, JSON, app.jobs.status().to_string().into_bytes())
        }
        (Method::Get, "/api/report") => match app.jobs.report() {
            Some(report) => respond(200, JSON, report.as_bytes().to_vec()),
            None => error(404, "no scan has finished yet"),
        },
        (Method::Post, "/api/scan") => start_scan(request, app),
        (Method::Post, "/api/shutdown") => {
            app.stopping.store(true, Ordering::SeqCst);
            respond(200, JSON, br#"{"ok":true}"#.to_vec())
        }
        _ => error(404, "not found"),
    }
}

fn start_scan(request: &mut Request, app: &App) -> Reply {
    let mut body = Vec::new();
    if request
        .as_reader()
        .take(MAX_BODY)
        .read_to_end(&mut body)
        .is_err()
    {
        return error(400, "unreadable request body");
    }
    let parsed = if body.is_empty() {
        Ok(StartBody::default())
    } else {
        serde_json::from_slice::<StartBody>(&body)
    };
    let Ok(StartBody { target }) = parsed else {
        return error(400, "expected {\"target\": \"user@host\"} or nothing");
    };
    match app.jobs.start(target) {
        Ok(()) => respond(202, JSON, br#"{"ok":true}"#.to_vec()),
        Err(Refused::Busy) => error(409, "a scan is already running"),
        Err(Refused::BadTarget(reason)) => error(400, &reason),
    }
}

fn header(request: &Request, name: &'static str) -> Option<String> {
    let found = request
        .headers()
        .iter()
        .find(|header| header.field.equiv(name));
    found.map(|header| header.value.to_string())
}
