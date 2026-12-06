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

/// Same decoder as `parse`, applied directly to a whole binary's own bytes
/// instead of a `readelf` hex dump: Go's buildinfo blob is embedded
/// identically regardless of container format (ELF, PE, Mach-O all carry
/// the same magic, header and encoding, just at different file offsets),
/// so a magic-byte scan over the raw file finds it on any platform.
pub fn from_bytes(data: &[u8]) -> Vec<(String, String)> {
    modules(data)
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Real bytes captured from `readelf -x .go.buildinfo` on a binary built
    /// with `go build` against `golang.org/x/text v0.14.0` (Go 1.27, inline
    /// string format). Ground truth cross-checked against `go version -m`.
    /// The "File: testbin" header is only emitted by `readelf` in multi-file
    /// mode, added here (and always requested in practice) by hand.
    const REAL_DUMP: &str = "\
File: testbin

Hex dump of section '.go.buildinfo':
  0x0059e000 ff20476f 20627569 6c64696e 663a0802 . Go buildinf:..
  0x0059e010 00000000 00000000 00000000 00000000 ................
  0x0059e020 13676f31 2e32372e 342d583a 6e6f6477 .go1.27.4-X:nodw
  0x0059e030 61726635 e4023077 af0c9274 080241e1 arf5..0w...t..A.
  0x0059e040 c107e6d6 18e67061 74680974 6573740a ......path.test.
  0x0059e050 6d6f6409 74657374 09286465 76656c29 mod.test.(devel)
  0x0059e060 090a6465 7009676f 6c616e67 2e6f7267 ..dep.golang.org
  0x0059e070 2f782f74 65787409 76302e31 342e3009 /x/text.v0.14.0.
  0x0059e080 68313a53 63583577 31655461 33517154 h1:ScX5w1eTa3QqT
  0x0059e090 386f6936 2b7a6950 37645456 3153322b 8oi6+ziP7dTV1S2+
  0x0059e0a0 414c5530 62492b30 7a584b57 69513d0a ALU0bI+0zXKWiQ=.
  0x0059e0b0 6275696c 64092d62 75696c64 6d6f6465 build.-buildmode
  0x0059e0c0 3d657865 0a627569 6c64092d 636f6d70 =exe.build.-comp
  0x0059e0d0 696c6572 3d67630a 6275696c 64094347 iler=gc.build.CG
  0x0059e0e0 4f5f454e 41424c45 443d310a 6275696c O_ENABLED=1.buil
  0x0059e0f0 64094347 4f5f4346 4c414753 3d0a6275 d.CGO_CFLAGS=.bu
  0x0059e100 696c6409 43474f5f 43505046 4c414753 ild.CGO_CPPFLAGS
  0x0059e110 3d0a6275 696c6409 43474f5f 43585846 =.build.CGO_CXXF
  0x0059e120 4c414753 3d0a6275 696c6409 43474f5f LAGS=.build.CGO_
  0x0059e130 4c44464c 4147533d 0a627569 6c640947 LDFLAGS=.build.G
  0x0059e140 4f415243 483d616d 6436340a 6275696c OARCH=amd64.buil
  0x0059e150 6409474f 45585045 52494d45 4e543d6e d.GOEXPERIMENT=n
  0x0059e160 6f647761 7266350a 6275696c 6409474f odwarf5.build.GO
  0x0059e170 4f533d6c 696e7578 0a627569 6c640947 OS=linux.build.G
  0x0059e180 4f414d44 36343d76 310af932 43318618 OAMD64=v1..2C1..
  0x0059e190 20720082 42104116 d8f20000 00000000  r..B.A.........\n";

    #[test]
    fn reads_a_real_buildinfo_dump() {
        let found = parse(REAL_DUMP);
        assert_eq!(
            found,
            vec![(
                "testbin".to_owned(),
                "golang.org/x/text".to_owned(),
                "v0.14.0".to_owned(),
            )]
        );
    }

    #[test]
    fn a_binary_without_the_section_yields_nothing() {
        let output =
            "readelf: Warning: Section '.go.buildinfo' was not dumped because it does not exist\n";
        assert!(parse(output).is_empty());
    }
}
