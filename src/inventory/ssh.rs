use super::shell::{quote, split_files};
use std::process::{Command, Output, Stdio};

const CONNECTION_FAILED: i32 = 255;

pub struct Ssh {
    target: String,
    pub family: String,
    pub arch: String,
}

impl Ssh {
    pub fn connect(target: &str) -> Result<Self, String> {
        if target.starts_with('-') {
            return Err(format!("'{target}' is not a host name"));
        }
        let mut ssh = Self {
            target: target.to_owned(),
            family: String::new(),
            arch: String::new(),
        };
        let probe = ssh.execute("uname -s -m")?;
        if probe.status.success() {
            let text = String::from_utf8_lossy(&probe.stdout).into_owned();
            let (system, arch) = text.trim().split_once(' ').unwrap_or_default();
            ssh.family = match system {
                "Linux" => "linux",
                "Darwin" => "macos",
                other => other,
            }
            .to_owned();
            ssh.arch = arch.to_owned();
        } else if ssh.execute("cmd /c ver")?.status.success() {
            ssh.family = "windows".to_owned();
        } else {
            return Err(format!("{target}: cannot identify the remote system"));
        }
        Ok(ssh)
    }

    pub fn run(&self, program: &str, args: &[&str]) -> Result<String, String> {
        let output = self.execute(&self.command_line(program, args))?;
        if !output.status.success() {
            return Err(format!("{program}: exited with {}", output.status));
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }

    pub fn output(&self, program: &str, args: &[&str]) -> String {
        self.text(&self.command_line(program, args))
    }

    pub fn process_maps(&self) -> String {
        self.text("grep -H -s / /proc/[0-9]*/maps")
    }

    fn text(&self, line: &str) -> String {
        self.execute(line).map_or_else(
            |_| String::new(),
            |output| String::from_utf8_lossy(&output.stdout).into_owned(),
        )
    }

    pub fn files(&self, directory: &str, name: &str) -> Vec<(String, String)> {
        let args = [
            directory,
            "-type",
            "f",
            "-name",
            name,
            "-exec",
            "printf",
            r"\036%s\n",
            "{}",
            ";",
            "-exec",
            "cat",
            "{}",
            ";",
        ];
        let Ok(output) = self.execute(&self.command_line("find", &args)) else {
            return Vec::new();
        };
        split_files(&String::from_utf8_lossy(&output.stdout))
    }

    fn command_line(&self, program: &str, args: &[&str]) -> String {
        if self.family == "windows" {
            return format!("{program} {}", args.join(" "));
        }
        let quoted: Vec<String> = args.iter().map(|arg| quote(arg)).collect();
        format!("env LC_ALL=C {program} {}", quoted.join(" "))
    }

    fn execute(&self, line: &str) -> Result<Output, String> {
        let mut command = Command::new("ssh");
        if let Some(directory) = std::env::var_os("XDG_RUNTIME_DIR").filter(|_| !cfg!(windows)) {
            let socket = format!("ControlPath={}/padalshik-%C", directory.to_string_lossy());
            command.args(["-o", "ControlMaster=auto", "-o", "ControlPersist=60", "-o"]);
            command.arg(socket);
        }
        let output = command
            .args(["--", &self.target, line])
            .stdin(Stdio::null())
            .stderr(Stdio::piped())
            .output()
            .map_err(|error| format!("ssh: {error}"))?;
        if output.status.code() == Some(CONNECTION_FAILED) {
            let reason = String::from_utf8_lossy(&output.stderr);
            return Err(format!("ssh {}: {}", self.target, reason.trim()));
        }
        Ok(output)
    }
}
