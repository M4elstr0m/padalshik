use std::time::Duration;
use winrm_rs::{WinrmClient, WinrmConfig, WinrmCredentials};

const OPERATION_TIMEOUT: Duration = Duration::from_secs(120);

pub struct Winrm {
    runtime: tokio::runtime::Runtime,
    client: WinrmClient,
    host: String,
    pub arch: String,
}

impl Winrm {
    pub fn connect(target: &str, insecure: bool, plain: bool) -> Result<Self, String> {
        let bad = || format!("'{target}' is not USER@HOST[:PORT], or user@host\\domain");
        let (login, address) = target.split_once('@').ok_or_else(bad)?;
        let (domain, user) = login.split_once('\\').map_or(("", login), |(d, u)| (d, u));
        let (host, port) = address
            .split_once(':')
            .map_or((address, None), |(h, p)| (h, Some(p)));
        let port: Option<u16> = port.map(str::parse).transpose().map_err(|_| bad())?;
        let password = read_password(target)?;

        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|error| format!("winrm: {error}"))?;

        let mut config = if plain {
            WinrmConfig::http()
        } else {
            WinrmConfig::https()
        };
        config.port = port.or(config.port);
        config.accept_invalid_certs = insecure;
        config.operation_timeout_secs = OPERATION_TIMEOUT.as_secs();
        let credentials = WinrmCredentials::new(user, password, domain);
        let client = WinrmClient::builder(config)
            .credentials(credentials)
            .build()
            .map_err(|error| format!("winrm: {error}"))?;

        let probe = runtime.block_on(client.run_command(host, "cmd", &["/c", "echo", "ok"]));
        probe.map_err(|error| format!("winrm {target}: {error}"))?;
        let arch = runtime
            .block_on(client.run_command(host, "cmd", &["/c", "echo", "%PROCESSOR_ARCHITECTURE%"]))
            .map(|output| printable(&output.stdout).trim().to_owned())
            .unwrap_or_default();
        Ok(Self {
            runtime,
            client,
            host: host.to_owned(),
            arch,
        })
    }

    pub fn run(&self, program: &str, args: &[&str]) -> Result<String, String> {
        let output = self.call(program, args)?;
        if output.exit_code != 0 {
            return Err(format!("{program}: exited with {}", output.exit_code));
        }
        Ok(printable(&output.stdout))
    }

    /// Returns whatever the command printed to stdout, ignoring its exit code:
    /// some built-in commands (`net user`) exit non-zero on a success they
    /// still fully printed.
    pub fn output(&self, program: &str, args: &[&str]) -> String {
        self.call(program, args)
            .map_or_else(|_| String::new(), |output| printable(&output.stdout))
    }

    fn call(&self, program: &str, args: &[&str]) -> Result<winrm_rs::CommandOutput, String> {
        let call = self.client.run_command(&self.host, program, args);
        self.runtime
            .block_on(call)
            .map_err(|error| format!("{program}: {error}"))
    }
}

fn printable(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn read_password(target: &str) -> Result<String, String> {
    if let Ok(password) = std::env::var("CVE_FINDER_WINRM_PASSWORD") {
        return Ok(password);
    }
    rpassword::prompt_password(format!("WinRM password for {target}: "))
        .map_err(|error| format!("password: {error}"))
}

#[cfg(test)]
mod tests {

    #[test]
    fn parses_user_host_port_and_domain() {
        let split = |text: &'static str| {
            let (login, address) = text.split_once('@').unwrap();
            let (domain, user) = login.split_once('\\').map_or(("", login), |(d, u)| (d, u));
            let (host, port) = address.split_once(':').unwrap_or((address, ""));
            (user, domain, host, port)
        };
        assert_eq!(
            split("Docker@192.0.2.1:5985"),
            ("Docker", "", "192.0.2.1", "5985")
        );
        assert_eq!(split(r"CORP\admin@host"), ("admin", "CORP", "host", ""));
    }
}
