use super::{arch, ecosystem, ecosystem::Source, finding::Report, http::Http, osv};
use crate::model::{Os, Package, PackageKind};

pub struct Rest<'a> {
    pub packages: Vec<&'a Package>,
    pub tracked: bool,
}

pub fn scan<'a>(
    http: &Http,
    os: &Os,
    packages: &[&'a Package],
    report: &mut Report,
) -> Result<Rest<'a>, String> {
    let source = ecosystem::source_for(os);
    let split = |kind: PackageKind| -> (Vec<&'a Package>, Vec<&'a Package>) {
        packages.iter().copied().partition(|p| p.kind == kind)
    };
    match source {
        Some(Source::Osv { ecosystem, kind }) => {
            let (own, packages) = split(kind);
            let renamed: Vec<Package> = own
                .iter()
                .map(|p| match os.id.as_str() {
                    "almalinux" => Package::new(p.kind, &p.name, &p.version),
                    _ => (*p).clone(),
                })
                .collect();
            let renamed: Vec<&Package> = renamed.iter().collect();
            let found = osv::scan(http, &ecosystem, &renamed, &mut report.warnings)?;
            report.findings.extend(found);
            Ok(Rest {
                packages,
                tracked: false,
            })
        }
        Some(Source::ArchTracker) => {
            let own = split(PackageKind::Pacman).0;
            report.findings.extend(arch::scan(http, &own)?);
            if os.id != "arch" {
                let note = "Arch derivative: matched against Arch versions, expect inaccuracies";
                report.warnings.push(note.to_owned());
            }
            Ok(Rest {
                packages: packages.to_vec(),
                tracked: true,
            })
        }
        None => {
            let note = "No distribution advisories for this system: upstream versions only, \
                        backported fixes show up as false positives";
            if os.id != "windows" && os.id != "macos" {
                report.warnings.push(note.to_owned());
            }
            Ok(Rest {
                packages: packages.to_vec(),
                tracked: false,
            })
        }
    }
}
