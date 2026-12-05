use crate::model::{Package, PackageKind};

const SUFFIXES: [&str; 5] = ["-bin", "-git", "-appimage", "-stable", "-debug"];
const ALIASES: [(&str, &str, &str); 24] = [
    ("firefox", "firefox", "mozilla"),
    ("thunderbird", "thunderbird", "mozilla"),
    ("linux", "linux_kernel", "linux"),
    ("linux-lts", "linux_kernel", "linux"),
    ("linux-zen", "linux_kernel", "linux"),
    ("linux-hardened", "linux_kernel", "linux"),
    ("linux-cachyos", "linux_kernel", "linux"),
    ("nodejs", "node.js", "nodejs"),
    ("vscodium", "visual_studio_code", "microsoft"),
    ("nvidia-utils", "gpu_display_driver", "nvidia"),
    ("nvidia_graphics_driver", "gpu_display_driver", "nvidia"),
    ("openssh", "openssh", "openbsd"),
    ("glibc", "glibc", "gnu"),
    ("xz-utils", "xz", "tukaani"),
    ("libzstd", "zstandard", "facebook"),
    ("code", "visual_studio_code", "microsoft"),
    ("google-chrome", "chrome", "google"),
    ("brave", "brave", "brave"),
    ("vlc", "vlc_media_player", "videolan"),
    ("vmware-workstation", "workstation", "vmware"),
    ("metasploit", "metasploit", "rapid7"),
    ("packettracer", "packet_tracer", "cisco"),
    ("mozilla_firefox", "firefox", "mozilla"),
    ("microsoft_edge", "edge_chromium", "microsoft"),
];

pub struct Candidate {
    pub product: String,
    pub vendor: Option<String>,
}

pub fn candidates(package: &Package) -> Vec<Candidate> {
    let mut found = by_name(package, &package.source_name);
    if package.source_name != package.name {
        found.extend(by_name(package, &package.name));
    }
    found
}

fn by_name(package: &Package, name: &str) -> Vec<Candidate> {
    let lower = name.to_lowercase();
    let lower = lower.strip_prefix("lib32-").unwrap_or(&lower).to_owned();
    let base = match package.kind {
        PackageKind::WindowsApp | PackageKind::MacApp => display_name(&lower),
        PackageKind::Flatpak => lower.rsplit('.').next().unwrap_or(&lower).to_owned(),
        _ => SUFFIXES.iter().fold(lower.clone(), |name, suffix| {
            name.strip_suffix(suffix).unwrap_or(&name).to_owned()
        }),
    };
    let alias = ALIASES.iter().find(|(name, ..)| *name == base);
    let alias = alias
        .copied()
        .or_else(|| is_cachyos_kernel(&base).then_some(("", "linux_kernel", "linux")));
    if let Some((_, product, vendor)) = alias {
        return vec![Candidate {
            product: product.to_owned(),
            vendor: Some(vendor.to_owned()),
        }];
    }
    let mut names = vec![base.clone(), base.replace('-', "_")];
    let first_word = base.split('_').next().unwrap_or_default();
    let publisher = package.vendor.as_deref().unwrap_or_default().to_lowercase();
    if publisher.contains(first_word)
        && let Some((_, rest)) = base.split_once('_')
    {
        names.push(rest.to_owned());
    }
    let unnumbered = base.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
    names.push(unnumbered.trim_end_matches('-').to_owned());
    names.dedup();
    names.retain(|name| name.len() > 1);
    names
        .into_iter()
        .map(|product| Candidate {
            product,
            vendor: None,
        })
        .collect()
}

fn is_cachyos_kernel(name: &str) -> bool {
    let companions = ["-headers", "-nvidia", "-nvidia-open", "-zfs", "-dbg"];
    name.starts_with("linux-cachyos") && !companions.iter().any(|end| name.ends_with(end))
}

fn display_name(name: &str) -> String {
    let words: Vec<&str> = name
        .split('(')
        .next()
        .unwrap_or(name)
        .split_whitespace()
        .filter(|word| {
            let digits = word
                .trim_start_matches('v')
                .starts_with(|c: char| c.is_ascii_digit());
            !(digits && word.contains('.')) && !["x64", "x86", "64-bit", "-"].contains(word)
        })
        .collect();
    words.join("_")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first(kind: PackageKind, name: &str) -> String {
        candidates(&Package::new(kind, name, "1")).remove(0).product
    }

    #[test]
    fn derives_nvd_product_names() {
        assert_eq!(first(PackageKind::Aur, "losslesscut-bin"), "losslesscut");
        assert_eq!(first(PackageKind::WindowsApp, "7-Zip 19.00 (x64)"), "7-zip");
        assert_eq!(first(PackageKind::Flatpak, "com.jeffser.Alpaca"), "alpaca");
        assert_eq!(first(PackageKind::Pacman, "linux-zen"), "linux_kernel");
        assert_eq!(
            first(PackageKind::Pacman, "linux-cachyos-bore"),
            "linux_kernel"
        );
        assert_ne!(
            first(PackageKind::Pacman, "linux-cachyos-headers"),
            "linux_kernel"
        );
    }
}
