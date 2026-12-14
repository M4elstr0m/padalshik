use serde_json::Value;
use std::{io::Read, sync::Mutex, thread, time::Duration};
use ureq::Agent;

const ATTEMPTS: u32 = 3;
const DOWNLOAD_ATTEMPTS: u32 = 5;
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(900);
const WORKERS: usize = 16;
const BODY_LIMIT: u64 = 64 * 1024 * 1024;

pub struct Http(Agent);

impl Http {
    pub fn new() -> Self {
        let config = Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(60)))
            .user_agent(concat!("padalshik/", env!("CARGO_PKG_VERSION")))
            .build();
        Self(config.into())
    }

    /// A single short attempt, for checks that must never stall a command.
    pub fn quick() -> Self {
        let config = Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(4)))
            .user_agent(concat!("padalshik/", env!("CARGO_PKG_VERSION")))
            .build();
        Self(config.into())
    }

    pub fn get(&self, url: &str) -> Result<Value, String> {
        retry(url, || read(self.0.get(url).call()?))
    }

    pub fn find(&self, url: &str) -> Option<Value> {
        read(self.0.get(url).call().ok()?).ok()
    }

    /// Fetches up to `max_bytes` of a page's body. `None` means the server said
    /// the page does not exist (404); other failures are returned as `Err`.
    pub fn head_text(&self, url: &str, max_bytes: u64) -> Result<Option<String>, String> {
        let range = format!("bytes=0-{}", max_bytes.saturating_sub(1));
        match self.0.get(url).header("Range", &range).call() {
            Ok(mut response) => {
                let mut body = Vec::new();
                let read = response
                    .body_mut()
                    .as_reader()
                    .take(max_bytes)
                    .read_to_end(&mut body);
                read.map_err(|error| format!("{url}: {error}"))?;
                Ok(Some(String::from_utf8_lossy(&body).into_owned()))
            }
            Err(ureq::Error::StatusCode(404)) => Ok(None),
            Err(error) => Err(format!("{url}: {error}")),
        }
    }

    pub fn download(&self, url: &str) -> Result<impl std::io::Read, String> {
        let mut attempt = 1;
        loop {
            let request = self.0.get(url).config();
            let request = request.timeout_global(Some(DOWNLOAD_TIMEOUT)).build();
            match request.call() {
                Ok(response) => return Ok(response.into_body().into_reader()),
                Err(error) if attempt == DOWNLOAD_ATTEMPTS => {
                    return Err(format!("{url}: {error}"));
                }
                Err(_) => thread::sleep(backoff(attempt)),
            }
            attempt += 1;
        }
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

pub fn backoff(attempt: u32) -> Duration {
    Duration::from_secs(3 * u64::from(attempt * attempt))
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
