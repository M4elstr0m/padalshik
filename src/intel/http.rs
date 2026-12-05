use serde_json::Value;
use std::{sync::Mutex, thread, time::Duration};
use ureq::Agent;

const ATTEMPTS: u32 = 3;
const WORKERS: usize = 16;
const BODY_LIMIT: u64 = 64 * 1024 * 1024;

pub struct Http(Agent);

impl Http {
    pub fn new() -> Self {
        let config = Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(60)))
            .user_agent(concat!("cve-finder/", env!("CARGO_PKG_VERSION")))
            .build();
        Self(config.into())
    }

    pub fn get(&self, url: &str) -> Result<Value, String> {
        retry(url, || read(self.0.get(url).call()?))
    }

    pub fn post(&self, url: &str, body: &Value) -> Result<Value, String> {
        retry(url, || read(self.0.post(url).send_json(body)?))
    }
}

fn read(mut response: ureq::http::Response<ureq::Body>) -> Result<Value, ureq::Error> {
    response
        .body_mut()
        .with_config()
        .limit(BODY_LIMIT)
        .read_json()
}

fn retry(url: &str, call: impl Fn() -> Result<Value, ureq::Error>) -> Result<Value, String> {
    let mut attempt = 1;
    loop {
        match call() {
            Ok(value) => return Ok(value),
            Err(error) if attempt == ATTEMPTS => return Err(format!("{url}: {error}")),
            Err(_) => thread::sleep(Duration::from_millis(500 * u64::from(attempt))),
        }
        attempt += 1;
    }
}

pub fn parallel_map<T: Send, R: Send>(items: Vec<T>, work: impl Fn(T) -> R + Sync) -> Vec<R> {
    let queue = Mutex::new(items.into_iter());
    let results = Mutex::new(Vec::new());
    thread::scope(|scope| {
        for _ in 0..WORKERS {
            scope.spawn(|| {
                loop {
                    let next = queue.lock().ok().and_then(|mut queue| queue.next());
                    let Some(item) = next else { break };
                    let result = work(item);
                    if let Ok(mut results) = results.lock() {
                        results.push(result);
                    }
                }
            });
        }
    });
    results.into_inner().unwrap_or_default()
}
