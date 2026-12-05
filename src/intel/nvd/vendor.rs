use super::{entry::Entry, names::Candidate};
use crate::intel::finding::Confidence;
use std::collections::BTreeSet;

pub fn choose<'a>(
    candidate: &Candidate,
    hint: &str,
    entries: &'a [Entry],
) -> Option<(BTreeSet<&'a str>, Confidence)> {
    let all: BTreeSet<&str> = entries.iter().map(|e| e.vendor.as_str()).collect();
    let hint = squash(hint);
    let corroborated: BTreeSet<&str> = all
        .iter()
        .copied()
        .filter(|vendor| match candidate.vendor {
            Some(known) => *vendor == known,
            None => {
                let short = squash(vendor.trim_end_matches("_project"));
                short.len() > 2 && hint.contains(&short)
            }
        })
        .collect();
    if !corroborated.is_empty() {
        return Some((corroborated, Confidence::Vendor));
    }
    if candidate.vendor.is_some() {
        return None;
    }
    let own: BTreeSet<&str> = all
        .iter()
        .copied()
        .filter(|vendor| vendor.trim_end_matches("_project") == candidate.product)
        .collect();
    let chosen = if own.is_empty() && all.len() == 1 {
        all
    } else {
        own
    };
    (!chosen.is_empty()).then_some((chosen, Confidence::NameOnly))
}

fn squash(text: &str) -> String {
    text.chars()
        .filter(char::is_ascii_alphanumeric)
        .collect::<String>()
        .to_lowercase()
}
