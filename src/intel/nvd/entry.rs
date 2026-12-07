use super::{platform::Platform, version::compare};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct Entry {
    pub cve: String,
    pub vendor: String,
    #[serde(skip)]
    pub platform: Platform,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub after: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub through: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exact: Option<String>,
}

impl Entry {
    pub fn affects(&self, version: &str) -> bool {
        if let Some(exact) = &self.exact {
            return compare(version, exact) == Ordering::Equal;
        }
        let above = self.from.as_ref().is_none_or(|from| {
            let order = compare(version, from);
            order == Ordering::Greater || (!self.after && order == Ordering::Equal)
        });
        let below = self.to.as_ref().is_none_or(|to| {
            let order = compare(version, to);
            order == Ordering::Less || (self.through && order == Ordering::Equal)
        });
        above && below
    }

    pub fn describe(&self) -> String {
        if let Some(exact) = &self.exact {
            return exact.clone();
        }
        let from = self.from.as_ref().map(|from| match self.after {
            true => format!("after {from}"),
            false => format!("from {from}"),
        });
        let to = self.to.as_ref().map(|to| match self.through {
            true => format!("through {to}"),
            false => format!("before {to}"),
        });
        [from, to]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn fixed(&self) -> Option<String> {
        self.to.clone().filter(|_| !self.through)
    }

    pub fn lacks_usable_bounds(&self, version: &str) -> bool {
        let unbounded = self.exact.is_none() && self.from.is_none() && self.to.is_none();
        let dated_end = self.to.as_deref().is_some_and(is_date);
        unbounded || (dated_end && !is_date(version))
    }
}

fn is_date(version: &str) -> bool {
    let major: String = version.chars().take_while(char::is_ascii_digit).collect();
    major.len() >= 4 && (major.starts_with("19") || major.starts_with("20"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_range_bounds() {
        let entry = Entry {
            from: Some("2.0".to_owned()),
            to: Some("2.5".to_owned()),
            ..Entry::default()
        };
        assert!(entry.affects("2.0") && entry.affects("2.4.9"));
        assert!(!entry.affects("2.5") && !entry.affects("1.9"));
        let dated = Entry {
            to: Some("2025-01-13".to_owned()),
            ..Entry::default()
        };
        assert!(dated.lacks_usable_bounds("9.1") && !dated.lacks_usable_bounds("2024.1"));
    }
}
