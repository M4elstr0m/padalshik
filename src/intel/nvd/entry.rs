use super::version::compare;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct Entry {
    pub cve: String,
    pub vendor: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub target: String,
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

    pub fn fixed(&self) -> Option<String> {
        self.to.clone().filter(|_| !self.through)
    }

    pub fn is_unbounded(&self) -> bool {
        self.exact.is_none() && self.from.is_none() && self.to.is_none()
    }

    pub fn runs_on(&self, os: &str) -> bool {
        match self.target.as_str() {
            "" | "*" | "-" => true,
            "windows" => os == "windows",
            "linux" | "linux_kernel" => os == "linux",
            "macos" | "mac_os" | "mac_os_x" => os == "macos",
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_range_bounds_and_target() {
        let entry = Entry {
            from: Some("2.0".to_owned()),
            to: Some("2.5".to_owned()),
            target: "windows".to_owned(),
            ..Entry::default()
        };
        assert!(entry.affects("2.0") && entry.affects("2.4.9"));
        assert!(!entry.affects("2.5") && !entry.affects("1.9"));
        assert!(entry.runs_on("windows") && !entry.runs_on("linux"));
    }
}
