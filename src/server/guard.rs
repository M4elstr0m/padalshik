use std::io;

const TOKEN_BYTES: usize = 16;

pub struct Guard {
    hosts: [String; 2],
    token: String,
}

impl Guard {
    pub fn new(port: u16) -> io::Result<Self> {
        let mut bytes = [0u8; TOKEN_BYTES];
        getrandom::getrandom(&mut bytes).map_err(|error| io::Error::other(error.to_string()))?;
        Ok(Self {
            hosts: [format!("localhost:{port}"), format!("127.0.0.1:{port}")],
            token: bytes.iter().map(|byte| format!("{byte:02x}")).collect(),
        })
    }

    pub fn token(&self) -> &str {
        &self.token
    }

    /// Refuses a request whose `Host` is not this loopback listener: a web
    /// page on another origin that rebinds its name to 127.0.0.1 still sends
    /// its own name here.
    pub fn host_allowed(&self, host: Option<&str>) -> bool {
        host.is_some_and(|host| {
            self.hosts
                .iter()
                .any(|ours| ours.eq_ignore_ascii_case(host))
        })
    }

    pub fn token_ok(&self, given: Option<&str>) -> bool {
        let (ours, theirs) = (self.token.as_bytes(), given.unwrap_or_default().as_bytes());
        let differing = ours
            .iter()
            .zip(theirs)
            .fold(0u8, |acc, (a, b)| acc | (a ^ b));
        ours.len() == theirs.len() && differing == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_this_listeners_own_names_are_hosts() {
        let guard = Guard::new(8787).unwrap();
        assert!(guard.host_allowed(Some("127.0.0.1:8787")));
        assert!(guard.host_allowed(Some("LocalHost:8787")));
        assert!(!guard.host_allowed(Some("evil.example:8787")));
        assert!(!guard.host_allowed(Some("127.0.0.1:9999")));
        assert!(!guard.host_allowed(None));
    }

    #[test]
    fn the_token_must_match_exactly() {
        let guard = Guard::new(1).unwrap();
        assert_eq!(guard.token().len(), TOKEN_BYTES * 2);
        assert!(guard.token_ok(Some(guard.token())));
        assert!(!guard.token_ok(Some("")));
        assert!(!guard.token_ok(None));
        assert!(!guard.token_ok(Some(&format!("{}0", guard.token()))));
    }
}
