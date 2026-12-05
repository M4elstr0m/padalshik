use super::Host;
use crate::model::{Package, PackageKind};

const DPKG_FORMAT: &str = "${db:Status-Abbrev}\t${Package}\t${Version}\t${source:Package}\t${source:Version}\t${Homepage}\n";
const RPM_FORMAT: &str = "%{NAME}\t%{EPOCHNUM}:%{VERSION}-%{RELEASE}\t%{SOURCERPM}\t%{URL}\n";

pub fn collect(host: &Host, packages: &mut Vec<Package>, warnings: &mut Vec<String>) {
    let mut add = |found: Result<Vec<Package>, String>| match found {
        Ok(mut list) => packages.append(&mut list),
        Err(error) => warnings.push(error),
    };
    if host.exists("/var/lib/dpkg/status") {
        add(host
            .run("dpkg-query", &["-W", "-f", DPKG_FORMAT])
            .map(|text| parse_dpkg(&text)));
    }
    if host.exists("/lib/apk/db/installed") {
        add(host
            .read("/lib/apk/db/installed")
            .map(|text| parse_apk(&text)));
    }
    if host.exists("/var/lib/pacman/local") {
        add(host.run("pacman", &["-Q"]).map(|text| parse_pacman(&text)));
    }
    if host.exists("/var/lib/rpm") || host.exists("/usr/lib/sysimage/rpm") {
        add(host
            .run("rpm", &["-qa", "--qf", RPM_FORMAT])
            .map(|text| parse_rpm(&text)));
    }
}

fn parse_dpkg(text: &str) -> Vec<Package> {
    text.lines()
        .filter_map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            let [status, name, version, source, source_version, homepage] = fields[..] else {
                return None;
            };
            status.starts_with("ii").then(|| Package {
                source_name: source.to_owned(),
                source_version: source_version.to_owned(),
                vendor: Some(homepage.to_owned()).filter(|url| !url.is_empty()),
                ..Package::new(PackageKind::Dpkg, name, version)
            })
        })
        .collect()
}

fn parse_apk(text: &str) -> Vec<Package> {
    text.split("\n\n")
        .filter_map(|block| {
            let field = |key: &str| block.lines().find_map(|line| line.strip_prefix(key));
            let mut package = Package::new(PackageKind::Apk, field("P:")?, field("V:")?);
            if let Some(origin) = field("o:") {
                package.source_name = origin.to_owned();
            }
            package.vendor = field("U:").map(str::to_owned);
            Some(package)
        })
        .collect()
}

fn parse_pacman(text: &str) -> Vec<Package> {
    text.lines()
        .filter_map(|line| line.split_once(' '))
        .map(|(name, version)| Package::new(PackageKind::Pacman, name, version))
        .collect()
}

fn parse_rpm(text: &str) -> Vec<Package> {
    text.lines()
        .filter_map(|line| {
            let mut fields = line.split('\t');
            let (name, version) = (fields.next()?, fields.next()?);
            let mut package = Package::new(PackageKind::Rpm, name, version);
            if let Some(source) = fields.next().and_then(|file| file.rsplitn(3, '-').nth(2)) {
                package.source_name = source.to_owned();
            }
            package.vendor = fields.next().map(str::to_owned);
            (name != "gpg-pubkey").then_some(package)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dpkg_keeps_installed_packages_with_their_source() {
        let text = "ii \tlibssl3\t3.0.11-1\topenssl\t3.0.11-1\t\nrc \told\t1\told\t1\t\n";
        let packages = parse_dpkg(text);
        assert_eq!(packages.len(), 1);
        assert_eq!(packages[0].source_name, "openssl");
    }

    #[test]
    fn apk_uses_origin_as_source() {
        let packages = parse_apk("P:libssl3\nV:3.1.0-r0\no:openssl\n\nP:musl\nV:1.2.4-r1\n");
        assert_eq!(packages[0].source_name, "openssl");
        assert_eq!(packages[1].source_name, "musl");
    }

    #[test]
    fn rpm_skips_signing_keys_and_reads_source_names() {
        let text =
            "gpg-pubkey\t0:1-1\t(none)\nopenssl-libs\t1:3.0.1-1.el9\topenssl-3.0.1-1.el9.src.rpm\n";
        let packages = parse_rpm(text);
        assert_eq!(packages.len(), 1);
        assert_eq!(packages[0].source_name, "openssl");
    }
}
