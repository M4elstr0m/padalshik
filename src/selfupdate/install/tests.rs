use super::*;
use std::io::Write;

#[test]
fn finds_the_checksum_for_one_asset() {
    let sums = "aa  padalshik_1_linux_x86_64.tar.gz\nbb  checksums\n";
    assert_eq!(
        expected_checksum(sums, "padalshik_1_linux_x86_64.tar.gz"),
        Some("aa")
    );
    assert_eq!(expected_checksum(sums, "missing"), None);
}

#[test]
fn hashes_like_sha256sum() {
    assert_eq!(
        sha256(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn extracts_the_binary_from_both_archive_kinds() {
    let mut tar = tar::Builder::new(Vec::new());
    let mut header = tar::Header::new_gnu();
    header.set_size(3);
    header.set_cksum();
    tar.append_data(
        &mut header,
        "padalshik_1_linux_x86_64/padalshik",
        &b"bin"[..],
    )
    .unwrap();
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    gz.write_all(&tar.into_inner().unwrap()).unwrap();
    let archive = gz.finish().unwrap();
    assert_eq!(extract(&archive, "a.tar.gz", "padalshik").unwrap(), b"bin");
    assert!(extract(&archive, "a.tar.gz", "other").is_err());

    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    zip.start_file(
        "dir/padalshik.exe",
        zip::write::SimpleFileOptions::default(),
    )
    .unwrap();
    zip.write_all(b"exe").unwrap();
    let archive = zip.finish().unwrap().into_inner();
    assert_eq!(extract(&archive, "a.zip", "padalshik.exe").unwrap(), b"exe");
}
