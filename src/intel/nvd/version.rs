use std::cmp::Ordering;

const PRE_RELEASE: [&str; 6] = ["alpha", "beta", "rc", "pre", "preview", "dev"];
const BUILD_SUFFIXES: [&str; 5] = ["zen", "arch", "cachyos", "dfsg", "ds"];

pub fn upstream(version: &str, has_package_release: bool) -> String {
    let mut text = version;
    if let Some((epoch, rest)) = text.split_once(':')
        && epoch.bytes().all(|byte| byte.is_ascii_digit())
    {
        text = rest;
    }
    if has_package_release {
        text = text.rsplit_once('-').map_or(text, |(version, _)| version);
    }
    text = text.split('+').next().unwrap_or(text);
    let kept: Vec<&str> = text.split('.').take_while(|part| !is_build(part)).collect();
    kept.join(".")
}

fn is_build(part: &str) -> bool {
    let counter = |rest: &str| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit());
    let hash = |rest: &str| rest.len() >= 6 && rest.bytes().all(|b| b.is_ascii_hexdigit());
    part.strip_prefix('r').is_some_and(counter)
        || part.strip_prefix('g').is_some_and(hash)
        || BUILD_SUFFIXES.iter().any(|suffix| part.starts_with(suffix))
}

pub fn compare(left: &str, right: &str) -> Ordering {
    let (left, right) = (tokens(left), tokens(right));
    for index in 0..left.len().max(right.len()) {
        let order = match (left.get(index), right.get(index)) {
            (Some(a), Some(b)) => order_tokens(a, b),
            (Some(extra), None) => against_end(extra),
            (None, Some(extra)) => against_end(extra).reverse(),
            (None, None) => Ordering::Equal,
        };
        if order != Ordering::Equal {
            return order;
        }
    }
    Ordering::Equal
}

fn tokens(version: &str) -> Vec<String> {
    let lower = version.trim().trim_start_matches(['v', 'V']).to_lowercase();
    let mut tokens: Vec<String> = Vec::new();
    let mut previous = None;
    for c in lower.chars() {
        let kind = c.is_ascii_alphanumeric().then(|| c.is_ascii_digit());
        match (kind, tokens.last_mut()) {
            (Some(_), Some(token)) if kind == previous => token.push(c),
            (Some(digit), _) => {
                if !digit {
                    drop_zeros(&mut tokens);
                }
                tokens.push(c.to_string());
            }
            (None, _) => {}
        }
        previous = kind;
    }
    drop_zeros(&mut tokens);
    tokens
}

fn drop_zeros(tokens: &mut Vec<String>) {
    while tokens.last().is_some_and(|t| t.bytes().all(|b| b == b'0')) {
        tokens.pop();
    }
}

fn is_number(token: &str) -> bool {
    token.starts_with(|c: char| c.is_ascii_digit())
}

fn order_tokens(a: &str, b: &str) -> Ordering {
    match (is_number(a), is_number(b)) {
        (true, true) => {
            let (a, b) = (a.trim_start_matches('0'), b.trim_start_matches('0'));
            a.len().cmp(&b.len()).then_with(|| a.cmp(b))
        }
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        (false, false) => a.cmp(b),
    }
}

fn against_end(extra: &str) -> Ordering {
    if PRE_RELEASE.contains(&extra) {
        Ordering::Less
    } else {
        Ordering::Greater
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_upstream_versions() {
        assert_eq!(upstream("1:1.2.96.518-2", true), "1.2.96.518");
        assert_eq!(upstream("1.10.11.r101.gca7e907c8-1", true), "1.10.11");
        assert_eq!(upstream("7.3.6.zen1-2", true), "7.3.6");
        assert_eq!(upstream("15.3.0+r0.g4db0e8-2", true), "15.3.0");
        assert_eq!(upstream("1.0-rc1", false), "1.0-rc1");
    }

    #[test]
    fn orders_upstream_versions() {
        let ascending = [("1.0rc1", "1.0"), ("1.1.1", "1.1.1a"), ("1.9", "1.10")];
        for (older, newer) in ascending {
            assert_eq!(compare(older, newer), Ordering::Less, "{older} < {newer}");
        }
        assert_eq!(compare("1.10", "v1.10.0"), Ordering::Equal);
    }
}
