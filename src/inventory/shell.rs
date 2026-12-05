const SEPARATOR: char = '\u{1e}';

pub fn quote(argument: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || "-_./=".contains(c);
    if !argument.is_empty() && argument.chars().all(plain) {
        argument.to_owned()
    } else {
        format!("'{}'", argument.replace('\'', r"'\''"))
    }
}

pub fn split_files(text: &str) -> Vec<(String, String)> {
    text.split(SEPARATOR)
        .filter_map(|block| block.split_once('\n'))
        .map(|(path, content)| (path.to_owned(), content.to_owned()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_remote_arguments() {
        assert_eq!(quote("/etc/passwd"), "/etc/passwd");
        assert_eq!(quote("a b;$(x)"), "'a b;$(x)'");
        assert_eq!(quote("it's"), r"'it'\''s'");
    }

    #[test]
    fn splits_concatenated_files() {
        let files = split_files("\u{1e}/a\nx\ny\n\u{1e}/b\nz");
        assert_eq!(files[0], ("/a".to_owned(), "x\ny\n".to_owned()));
        assert_eq!(files[1].1, "z");
    }
}
