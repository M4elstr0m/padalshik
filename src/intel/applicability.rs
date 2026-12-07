use super::finding::Finding;
use crate::model::Inventory;

const SYSTEMS: [(&str, &str); 4] = [
    ("windows", "windows"),
    ("macos", "macos"),
    ("android", "android"),
    ("freebsd", "freebsd"),
];
const OTHER_SYSTEMS: [&str; 6] = ["linux", "unix", "windows", "macos", "mac os", "posix"];
const CONDITIONS: [&str; 8] = [
    "when ",
    "if the ",
    "only if",
    "is enabled",
    "non-default",
    "compiled with",
    "configured ",
    "32-bit",
];

pub fn annotate(inventory: &Inventory, findings: &mut [Finding]) {
    let musl = inventory.packages.iter().any(|p| p.source_name == "musl");
    let host = match inventory.os.id.as_str() {
        "windows" => "windows",
        "macos" => "macos",
        _ => "linux",
    };
    for finding in findings {
        let text = finding.summary.to_lowercase();
        finding.ruled_out = finding
            .ruled_out
            .take()
            .or_else(|| ruled_out(&text, host, musl));
        finding.condition = finding
            .summary
            .split(". ")
            .find(|sentence| {
                let lower = sentence.to_lowercase();
                CONDITIONS.iter().any(|marker| lower.contains(marker))
            })
            .map(str::to_owned);
    }
}

fn ruled_out(text: &str, host: &str, musl: bool) -> Option<String> {
    let needs_musl = ["when musl", "with musl", "using musl", "built against musl"];
    if !musl && !text.contains("glibc") && needs_musl.iter().any(|p| text.contains(p)) {
        return Some("needs musl libc, which this host does not have".to_owned());
    }
    SYSTEMS
        .iter()
        .filter(|(system, _)| *system != host)
        .find(|(system, name)| {
            let alone = !OTHER_SYSTEMS
                .iter()
                .any(|other| other != system && text.contains(other));
            alone && limits_the_whole_flaw(text, name)
        })
        .map(|(system, _)| format!("only affects {system}"))
}

fn limits_the_whole_flaw(text: &str, system: &str) -> bool {
    let clauses = [
        format!(", on {system}, "),
        format!("only affects {system}"),
        format!("only on {system}"),
        format!("({system} only)"),
    ];
    let subjects = [" before ", " through ", " prior to "];
    text.starts_with(&format!("on {system}, "))
        || clauses.iter().any(|clause| text.contains(clause))
        || subjects
            .iter()
            .any(|word| text.contains(&format!(" for {system}{word}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_out_only_what_the_text_excludes() {
        let musl = "sshd in openssh on linux, when musl libc is used without pam";
        assert!(ruled_out(musl, "linux", false).is_some());
        assert!(ruled_out(musl, "linux", true).is_none());
        assert!(ruled_out("git for windows before 2.0 allows", "linux", false).is_some());
        assert!(ruled_out("prior to 4.3, on windows, a user can", "linux", false).is_some());
        assert!(ruled_out("injection leads to rce on windows", "linux", false).is_none());
        assert!(ruled_out("a flaw on windows and linux", "linux", false).is_none());
        assert!(ruled_out("git for windows before 2.0", "windows", false).is_none());
    }
}
