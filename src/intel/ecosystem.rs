use crate::model::{Os, PackageKind};

#[derive(Debug, PartialEq)]
pub enum Source {
    Osv {
        ecosystem: String,
        kind: PackageKind,
    },
    ArchTracker,
}

pub fn source_for(os: &Os) -> Option<Source> {
    let major = os.version.split('.').next().filter(|v| !v.is_empty());
    let osv = |ecosystem: String, kind| Some(Source::Osv { ecosystem, kind });
    match os.id.as_str() {
        "debian" | "raspbian" => osv(format!("Debian:{}", major?), PackageKind::Dpkg),
        "ubuntu" => osv(ubuntu(&os.version)?, PackageKind::Dpkg),
        "alpine" => {
            let mut parts = os.version.split('.');
            let release = format!("Alpine:v{}.{}", parts.next()?, parts.next()?);
            osv(release, PackageKind::Apk)
        }
        "rocky" => osv(format!("Rocky Linux:{}", major?), PackageKind::Rpm),
        "almalinux" => osv(format!("AlmaLinux:{}", major?), PackageKind::Rpm),
        "arch" | "cachyos" | "endeavouros" | "manjaro" => Some(Source::ArchTracker),
        _ => None,
    }
}

fn ubuntu(version: &str) -> Option<String> {
    let (year, month) = version.split_once('.')?;
    let long_term = month == "04" && year.parse::<u32>().ok()? % 2 == 0;
    let suffix = if long_term { ":LTS" } else { "" };
    Some(format!("Ubuntu:{version}{suffix}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ecosystem(id: &str, version: &str) -> Option<String> {
        let os = Os {
            id: id.to_owned(),
            version: version.to_owned(),
            ..Os::default()
        };
        match source_for(&os)? {
            Source::Osv { ecosystem, .. } => Some(ecosystem),
            Source::ArchTracker => Some("arch".to_owned()),
        }
    }

    #[test]
    fn maps_distributions_to_osv_ecosystems() {
        assert_eq!(ecosystem("raspbian", "12").as_deref(), Some("Debian:12"));
        assert_eq!(
            ecosystem("ubuntu", "22.04").as_deref(),
            Some("Ubuntu:22.04:LTS")
        );
        assert_eq!(
            ecosystem("ubuntu", "25.04").as_deref(),
            Some("Ubuntu:25.04")
        );
        assert_eq!(
            ecosystem("alpine", "3.19.1").as_deref(),
            Some("Alpine:v3.19")
        );
        assert_eq!(ecosystem("rocky", "9.4").as_deref(), Some("Rocky Linux:9"));
    }

    #[test]
    fn reports_unsupported_systems_as_uncovered() {
        assert_eq!(ecosystem("windows", "10.0"), None);
        assert_eq!(ecosystem("debian", ""), None);
    }
}
