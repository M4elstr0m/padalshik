/// Reads `readelf -x .go.buildinfo <files...>` output (one `File: <path>`
/// header per binary that had the section, followed by its hex dump) into
/// `(path, module, version)` triples, one per dependency the binary was
/// built with.
pub fn parse(output: &str) -> Vec<(String, String, String)> {
    sections(output)
        .into_iter()
        .flat_map(|(path, bytes)| {
            modules(&bytes)
                .into_iter()
                .map(move |(module, version)| (path.clone(), module, version))
        })
        .collect()
}

fn sections(output: &str) -> Vec<(String, Vec<u8>)> {
    let mut sections = Vec::new();
    let mut current: Option<(String, Vec<u8>)> = None;
    for line in output.lines() {
        if let Some(path) = line.strip_prefix("File: ") {
            if let Some(done) = current.take() {
                sections.push(done);
            }
            current = Some((path.to_owned(), Vec::new()));
            continue;
        }
        let Some((_, bytes)) = &mut current else {
            continue;
        };
        let hex: String = line.split_whitespace().skip(1).take(4).collect();
        if let Some(decoded) = decode_hex(&hex) {
            bytes.extend(decoded);
        }
    }
    if let Some(done) = current {
        sections.push(done);
    }
    sections
}

fn decode_hex(hex: &str) -> Option<Vec<u8>> {
    if !hex.len().is_multiple_of(2) {
        return None;
    }
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).ok())
        .collect()
}

// Decodes the buildinfo bytes themselves (magic, header, the dep lines of
// the embedded module list). Not yet implemented: see the next commit.
fn modules(_data: &[u8]) -> Vec<(String, String)> {
    Vec::new()
}
