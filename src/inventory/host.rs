use super::{local, ssh};

pub enum Host {
    Local,
    Ssh(ssh::Ssh),
}

impl Host {
    pub fn remote(target: &str) -> Result<Self, String> {
        ssh::Ssh::connect(target).map(Self::Ssh)
    }

    pub fn family(&self) -> &str {
        match self {
            Self::Local => std::env::consts::OS,
            Self::Ssh(ssh) => &ssh.family,
        }
    }

    pub fn arch(&self) -> &str {
        match self {
            Self::Local => std::env::consts::ARCH,
            Self::Ssh(ssh) => &ssh.arch,
        }
    }

    pub fn run(&self, program: &str, args: &[&str]) -> Result<String, String> {
        match self {
            Self::Local => local::run(program, args),
            Self::Ssh(ssh) => ssh.run(program, args),
        }
    }

    pub fn output(&self, program: &str, args: &[&str]) -> String {
        match self {
            Self::Local => local::output(program, args),
            Self::Ssh(ssh) => ssh.output(program, args),
        }
    }

    pub fn process_maps(&self) -> String {
        match self {
            Self::Local => local::process_maps(),
            Self::Ssh(ssh) => ssh.process_maps(),
        }
    }

    pub fn read(&self, path: &str) -> Result<String, String> {
        match self {
            Self::Local => local::read(path),
            Self::Ssh(ssh) => ssh.run("cat", &[path]),
        }
    }

    pub fn exists(&self, path: &str) -> bool {
        match self {
            Self::Local => std::path::Path::new(path).exists(),
            Self::Ssh(ssh) => ssh.run("test", &["-e", path]).is_ok(),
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
        }
    }

    pub fn files(&self, directory: &str, name: &str) -> Vec<(String, String)> {
        match self {
            Self::Local => local::files(directory, name),
            Self::Ssh(ssh) => ssh.files(directory, name),
        }
    }
}
