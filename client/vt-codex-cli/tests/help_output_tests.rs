use vt_codex_cli::commands::write::parse_hex_bytes;

#[test]
fn parse_hex_bytes_accepts_plain_hex() {
    let bytes = parse_hex_bytes("90 90 ff").expect("parse should succeed");
    assert_eq!(bytes, vec![0x90, 0x90, 0xff]);
}

#[test]
fn parse_hex_bytes_accepts_0x_prefix() {
    let bytes = parse_hex_bytes("0x90 0x41").expect("parse should succeed");
    assert_eq!(bytes, vec![0x90, 0x41]);
}
