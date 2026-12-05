use super::{
    classify_tables::{PHRASES, WEAKNESSES},
    finding::Finding,
};

pub fn annotate(findings: &mut [Finding]) {
    for finding in findings {
        finding.kind = kind(
            &finding.summary,
            &finding.weaknesses,
            finding.vector.as_deref(),
        );
    }
}

fn kind(summary: &str, weaknesses: &str, vector: Option<&str>) -> &'static str {
    let text = summary.to_lowercase();
    let ids: Vec<u32> = weaknesses
        .split(',')
        .filter_map(|id| id.trim_start_matches("CWE-").parse().ok())
        .collect();
    let by_text = PHRASES
        .iter()
        .find(|(_, phrases)| phrases.iter().any(|phrase| text.contains(phrase)));
    let by_weakness = || {
        WEAKNESSES
            .iter()
            .find(|(_, known)| ids.iter().any(|id| known.contains(id)))
            .map(|(kind, _)| *kind)
    };
    let found = by_text.map(|(kind, _)| *kind).or_else(by_weakness);
    let found = match (found, vector) {
        (Some("code exec"), Some(v)) if v.contains("AV:N") => Some("remote exec"),
        _ => found,
    };
    found.unwrap_or("unknown")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_the_kind_of_flaw() {
        let remote = Some("CVSS:3.1/AV:N/AC:L/PR:N/UI:N");
        assert_eq!(
            kind("Allows remote code execution.", "", remote),
            "remote exec"
        );
        assert_eq!(
            kind("A flaw lets users escalate privileges.", "", None),
            "priv esc"
        );
        assert_eq!(
            kind("Something odd happens.", "CWE-416", None),
            "memory bug"
        );
        assert_eq!(kind("Something odd happens.", "", None), "unknown");
    }
}
