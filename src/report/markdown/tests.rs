use super::*;

fn plain(lines: &[Line]) -> Vec<String> {
    lines
        .iter()
        .map(|line| line.spans.iter().map(|s| s.content.as_ref()).collect())
        .collect()
}

#[test]
fn bold_code_and_links_lose_their_markers() {
    let text = "**Full Changelog**: [v1](https://x.io/a) and `code`";
    let shown = plain(&lines(text, 80));
    assert_eq!(shown, ["Full Changelog: v1 https://x.io/a and code"]);
}

#[test]
fn headings_bullets_and_rules_become_lines() {
    let text = "## What's Changed\n\n* feat: a\n- fix: b\n---\n";
    let shown = plain(&lines(text, 20));
    assert_eq!(shown[0], "What's Changed");
    assert_eq!(shown[2], "• feat: a");
    assert_eq!(shown[3], "• fix: b");
    assert_eq!(shown[4], "─".repeat(20));
}

#[test]
fn long_text_wraps_and_long_words_split() {
    let shown = plain(&lines("one two three four five six", 12));
    assert!(shown.iter().all(|line| line.chars().count() <= 12));
    let url = "https://example.com/aaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    assert!(
        plain(&lines(url, 20))
            .iter()
            .all(|line| line.chars().count() <= 20)
    );
}

#[test]
fn escapes_from_the_network_never_reach_the_terminal() {
    let shown = plain(&lines("a\x1b[31mred\x07", 40));
    assert_eq!(shown, ["a[31mred"]);
}

#[test]
fn an_unclosed_marker_stays_literal() {
    assert_eq!(plain(&lines("2 * 3 and **open", 40)), ["2 * 3 and **open"]);
}
