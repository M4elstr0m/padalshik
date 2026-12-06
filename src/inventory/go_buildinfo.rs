const MAGIC: &[u8] = b"\xff Go buildinf:";
const SENTINEL_LEN: usize = 16;

/// Reads `readelf -x .go.buildinfo <files...>` output (one `File: <path>`
/// header per binary that had the section, followed by its hex dump) into
/// `(path, module, version)` triples, one per dependency the binary was
/// built with. Binaries linked with Go older than 1.18 (pointer-based build
/// info, not inlined) are silently skipped: there is no file offset to read
/// a pointer against from a hex dump alone.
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

fn modules(data: &[u8]) -> Vec<(String, String)> {
    let Some(start) = data.windows(MAGIC.len()).position(|window| window == MAGIC) else {
        return Vec::new();
    };
    let header = &data[start..];
    let Some(&flags) = header.get(15) else {
        return Vec::new();
    };
    // Bytes 16..32 are reserved (pointers, in the pre-1.18 format this
    // skips); the inline strings used here always start at 32.
    if flags & 0x2 == 0 || header.len() <= 32 {
        return Vec::new();
    }
    let Some((_version, rest)) = decode_string(&header[32..]) else {
        return Vec::new();
    };
    let Some((modinfo, _)) = decode_string(rest) else {
        return Vec::new();
    };
    if modinfo.len() <= 2 * SENTINEL_LEN {
        return Vec::new();
    }
    let text = &modinfo[SENTINEL_LEN..modinfo.len() - SENTINEL_LEN];
    dep_lines(&String::from_utf8_lossy(text))
}

/// Decodes a `uvarint` length followed by that many bytes, as written by Go's
/// linker (`cmd/go/internal/modload` `encodeString`/`decodeString`).
fn decode_string(data: &[u8]) -> Option<(&[u8], &[u8])> {
    let (length, used) = uvarint(data)?;
    let length = usize::try_from(length).ok()?;
    let end = used.checked_add(length)?;
    (end <= data.len()).then(|| (&data[used..end], &data[end..]))
}

fn uvarint(data: &[u8]) -> Option<(u64, usize)> {
    let mut value = 0u64;
    for (index, &byte) in data.iter().enumerate().take(10) {
        value |= u64::from(byte & 0x7f) << (7 * index);
        if byte & 0x80 == 0 {
            return Some((value, index + 1));
        }
    }
    None
}

fn dep_lines(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|line| {
            let mut fields = line.split('\t');
            match (fields.next(), fields.next(), fields.next()) {
                (Some("dep"), Some(module), Some(version)) => {
                    Some((module.to_owned(), version.to_owned()))
                }
                _ => None,
            }
        })
        .collect()
}
