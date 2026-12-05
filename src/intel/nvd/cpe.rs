use super::{entry::Entry, feed::CpeMatch, platform::Platform};

pub struct Cpe {
    pub part: String,
    pub vendor: String,
    pub product: String,
    pub version: String,
    pub target: String,
}

pub fn parse(text: &str) -> Option<Cpe> {
    let mut fields = vec![String::new()];
    let mut escaped = false;
    for c in text.chars() {
        match c {
            '\\' if !escaped => escaped = true,
            ':' if !escaped => fields.push(String::new()),
            _ => {
                escaped = false;
                fields.last_mut()?.push(c);
            }
        }
    }
    let field = |index: usize| fields.get(index).cloned();
    Some(Cpe {
        part: field(2)?,
        vendor: field(3)?,
        product: field(4)?,
        version: field(5)?,
        target: field(10).unwrap_or_default(),
    })
}

pub fn tracked(part: &str, vendor: &str, product: &str) -> bool {
    part != "h"
        && (part != "o"
            || product == "linux_kernel"
            || product == "macos"
            || (vendor == "microsoft" && product.starts_with("windows_")))
}

pub fn entry(cve: &str, found: &CpeMatch) -> Option<(String, Entry)> {
    let cpe = parse(&found.criteria)?;
    if !found.vulnerable || !tracked(&cpe.part, &cpe.vendor, &cpe.product) {
        return None;
    }
    let ranged = found.version_start_including.is_some()
        || found.version_start_excluding.is_some()
        || found.version_end_including.is_some()
        || found.version_end_excluding.is_some();
    if cpe.version == "-" && !ranged {
        return None;
    }
    let entry = Entry {
        cve: cve.to_owned(),
        vendor: cpe.vendor,
        platform: Platform::of_target(&cpe.target),
        after: found.version_start_excluding.is_some(),
        from: found
            .version_start_including
            .clone()
            .or_else(|| found.version_start_excluding.clone()),
        through: found.version_end_including.is_some(),
        to: found
            .version_end_excluding
            .clone()
            .or_else(|| found.version_end_including.clone()),
        exact: Some(cpe.version).filter(|v| !ranged && v != "*"),
    };
    Some((cpe.product, entry))
}
