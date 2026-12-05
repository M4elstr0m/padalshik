const BEFORE: [&str; 5] = [
    "prior to ",
    "before ",
    "earlier than ",
    "versions below ",
    "lower than ",
];
const THROUGH: [&str; 3] = [" and earlier", " and prior", " and below"];

pub struct Limit {
    pub version: String,
    pub through: bool,
}

pub fn upper_limit(text: &str) -> Option<Limit> {
    let lower = text.trim().to_lowercase();
    let limit = |word: &str, through| {
        let version = number(word)?;
        Some(Limit { version, through })
    };
    if let Some((version, _)) = lower.split_once('(')
        && lower.contains("prior to and including")
    {
        return limit(version, true);
    }
    for phrase in BEFORE {
        if let Some((_, rest)) = lower.split_once(phrase) {
            return limit(rest.split_whitespace().next()?, false);
        }
    }
    THROUGH.iter().find_map(|phrase| {
        let (start, _) = lower.split_once(phrase)?;
        limit(start.split_whitespace().last()?, true)
    })
}

fn number(word: &str) -> Option<String> {
    let word = word
        .trim()
        .trim_start_matches('v')
        .trim_end_matches([',', '.', ';']);
    word.starts_with(|c: char| c.is_ascii_digit())
        .then(|| word.to_owned())
}

pub fn branch(platform: &str) -> Option<String> {
    let (_, rest) = platform.split_once("(R")?;
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    (!digits.is_empty()).then_some(digits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_vendor_sentences() {
        let before = upper_limit("All driver versions prior to 610.57.04").unwrap();
        assert_eq!(
            (before.version.as_str(), before.through),
            ("610.57.04", false)
        );
        let through = upper_limit("595.71.05(All versions prior to and including vGPU 20.1)");
        assert!(through.is_some_and(|limit| limit.through && limit.version == "595.71.05"));
        assert!(upper_limit("3.2 and earlier").is_some_and(|limit| limit.through));
        assert!(upper_limit("see advisory").is_none());
        assert_eq!(branch("Linux(R595)").as_deref(), Some("595"));
    }
}
