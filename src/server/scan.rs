use super::api;
use crate::{
    history, intel,
    inventory::{self, Host},
    progress::Progress,
    report::filter::Filter,
};
use std::path::Path;

/// One full scan, as the report JSON the page loads. Nothing is hidden here:
/// the page filters, so it can offer the uncertain, patched and ruled out
/// findings the terminal report leaves out by default.
pub fn once(
    target: Option<&str>,
    cache: Option<&Path>,
    progress: &Progress,
) -> Result<String, String> {
    let host = match target {
        Some(target) => Host::remote(target, false)?,
        None => Host::Local,
    };
    progress.stage("reading the inventory");
    let inventory = inventory::collect(&host);
    let cache = cache
        .map(Path::to_path_buf)
        .or_else(intel::default_directory);
    let mut report = intel::scan(&inventory, cache.as_deref(), progress)?;
    if let Some(directory) = &cache
        && let Err(error) = history::mark_new(&mut report, directory, target.unwrap_or("local"))
    {
        report.warnings.push(format!("history not saved: {error}"));
    }
    let everything = Filter {
        show_uncertain: true,
        show_patched: true,
        show_ruled_out: true,
        ..Filter::default()
    };
    everything.apply(&mut report.findings);
    api::report_json(&report).map_err(|error| error.to_string())
}

/// A target typed into a web page reaches `ssh` as an argument: no option
/// lookalikes, and WinRM asks for a password on the terminal, not here.
pub fn check_target(target: &str) -> Result<(), String> {
    if target.starts_with("winrm") {
        return Err("WinRM asks for a password on the terminal: use the CLI".to_owned());
    }
    let plain = |c: char| c.is_ascii_alphanumeric() || "@._:-[]/".contains(c);
    if target.len() > 255 || target.starts_with('-') || !target.chars().all(plain) {
        return Err("not a valid ssh target".to_owned());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_ssh_targets_and_refuses_option_lookalikes() {
        assert!(check_target("root@192.168.1.5").is_ok());
        assert!(check_target("ssh://me@host:2222").is_ok());
        assert!(check_target("-oProxyCommand=id").is_err());
        assert!(check_target("a b").is_err());
        assert!(check_target("host;id").is_err());
        assert!(check_target("winrm://me@win").is_err());
    }
}
