use crate::intel::finding::{Exposure, Finding};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    Remote,
    RemoteWithConditions,
    Adjacent,
    Local,
    Unknown,
}

impl Reach {
    pub fn of(vector: Option<&str>) -> Self {
        let Some(vector) = vector else {
            return Self::Unknown;
        };
        let has = |metric: &str| vector.split('/').any(|part| part == metric);
        if has("AV:N") {
            let open = (has("PR:N") && has("UI:N")) || has("Au:N");
            if open {
                Self::Remote
            } else {
                Self::RemoteWithConditions
            }
        } else if has("AV:A") {
            Self::Adjacent
        } else if has("AV:L") || has("AV:P") {
            Self::Local
        } else {
            Self::Unknown
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Remote => "remote",
            Self::RemoteWithConditions => "remote+",
            Self::Adjacent => "adjacent",
            Self::Local => "local",
            Self::Unknown => "?",
        }
    }
}

pub fn exposure_label(finding: &Finding) -> &'static str {
    match finding.exposure {
        Exposure::Network => "network",
        Exposure::Running => "running",
        Exposure::Idle => "idle",
        Exposure::Unknown => "?",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_attack_vectors() {
        let open = Some("CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:U/C:H/I:N/A:N");
        assert_eq!(Reach::of(open), Reach::Remote);
        let login = Some("CVSS:3.1/AV:N/AC:L/PR:L/UI:N");
        assert_eq!(Reach::of(login), Reach::RemoteWithConditions);
        assert_eq!(Reach::of(Some("AV:L/AC:L/Au:N")), Reach::Local);
        assert_eq!(Reach::of(None), Reach::Unknown);
    }
}
