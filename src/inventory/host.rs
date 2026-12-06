use super::{local, ssh, winrm};

pub enum Host {
    Local,
    Ssh(ssh::Ssh),
    Winrm(Box<winrm::Winrm>),
}

impl Host {
    /// Connects over `scheme://user@host[:port]`, or `user@host` for plain ssh.
    /// `winrm://` defaults to HTTPS; `winrm+http://` uses plain HTTP, and
    /// `--insecure` accepts the listener's certificate unverified.
    pub fn remote(target: &str, insecure: bool) -> Result<Self, String> {
        match target.split_once("://") {
            Some(("winrm", address)) => {
                winrm::Winrm::connect(address, insecure, false).map(|w| Self::Winrm(Box::new(w)))
            }
            Some(("winrm+http", address)) => {
                winrm::Winrm::connect(address, insecure, true).map(|w| Self::Winrm(Box::new(w)))
            }
            Some(("ssh", address)) => ssh::Ssh::connect(address).map(Self::Ssh),
            Some((scheme, _)) => Err(format!(
                "unknown protocol '{scheme}://', try ssh:// or winrm://"
            )),
            None => ssh::Ssh::connect(target).map(Self::Ssh),
        }
    }

    pub fn family(&self) -> &str {
        match self {
            Self::Local => std::env::consts::OS,
            Self::Ssh(ssh) => &ssh.family,
            Self::Winrm(_) => "windows",
        }
    }

    pub fn is_remote_windows(&self) -> bool {
        matches!(self, Self::Ssh(_) | Self::Winrm(_)) && self.family() == "windows"
    }

    pub fn arch(&self) -> &str {
        match self {
            Self::Local => std::env::consts::ARCH,
            Self::Ssh(ssh) => &ssh.arch,
            Self::Winrm(winrm) => &winrm.arch,
        }
    }

    pub fn run(&self, program: &str, args: &[&str]) -> Result<String, String> {
        match self {
            Self::Local => local::run(program, args),
            Self::Ssh(ssh) => ssh.run(program, args),
            Self::Winrm(winrm) => winrm.run(program, args),
        }
    }

    pub fn output(&self, program: &str, args: &[&str]) -> String {
        match self {
            Self::Local => local::output(program, args),
            Self::Ssh(ssh) => ssh.output(program, args),
            Self::Winrm(winrm) => winrm.output(program, args),
        }
    }

    pub fn process_maps(&self) -> String {
        match self {
            Self::Local => local::process_maps(),
            Self::Ssh(ssh) => ssh.process_maps(),
            Self::Winrm(_) => String::new(),
        }
    }

    /// Raw bytes of a local file, for formats that cannot be read as text
    /// (an executable's own binary content). Local only: there is no
    /// binary-safe transport over `run`/`output`'s text channel for a
    /// remote host, so `Ssh`/`Winrm` return `None` rather than risk
    /// corrupting what they read.
    pub fn read_file(&self, path: &str) -> Option<Vec<u8>> {
        match self {
            Self::Local => std::fs::read(path).ok(),
            Self::Ssh(_) | Self::Winrm(_) => None,
        }
    }

    pub fn read(&self, path: &str) -> Result<String, String> {
        match self {
            Self::Local => local::read(path),
            Self::Ssh(ssh) => ssh.run("cat", &[path]),
            Self::Winrm(winrm) => winrm.run("cmd", &["/c", "type", path]),
        }
    }

    pub fn exists(&self, path: &str) -> bool {
        match self {
            Self::Local => std::path::Path::new(path).exists(),
            Self::Ssh(ssh) => ssh.run("test", &["-e", path]).is_ok(),
            Self::Winrm(winrm) => {
                let probe = format!("if exist \"{path}\" (echo 1) else (echo 0)");
                winrm
                    .run("cmd", &["/c", &probe])
                    .is_ok_and(|out| out.trim() == "1")
            }
        }
    }

    pub fn list(&self, directory: &str) -> Result<Vec<String>, String> {
        match self {
            Self::Local => local::list(directory),
            Self::Ssh(ssh) => match ssh.run("ls", &["-1A", directory]) {
                Ok(text) => Ok(text.lines().map(str::to_owned).collect()),
                Err(_) if !self.exists(directory) => Ok(Vec::new()),
                Err(error) => Err(error),
            },
            Self::Winrm(winrm) => match winrm.run("cmd", &["/c", "dir", "/b", directory]) {
                Ok(text) => Ok(text.lines().map(str::to_owned).collect()),
                Err(_) if !self.exists(directory) => Ok(Vec::new()),
                Err(error) => Err(error),
            },
        }
    }

    pub fn files(&self, directory: &str, name: &str) -> Vec<(String, String)> {
        match self {
            Self::Local => local::files(directory, name),
            Self::Ssh(ssh) => ssh.files(directory, name),
            // Not used: language package search is skipped on remote Windows hosts.
            Self::Winrm(_) => Vec::new(),
        }
    }
}
