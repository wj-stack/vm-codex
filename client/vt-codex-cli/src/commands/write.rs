use anyhow::Result;
use vt_codex_client::{ClientConfig, ClientOperations, DriverConnection, TargetSelector};

pub fn parse_hex_bytes(input: &str) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    for chunk in input.split_whitespace() {
        let normalized = chunk.trim_start_matches("0x");
        let byte = u8::from_str_radix(normalized, 16)?;
        out.push(byte);
    }
    Ok(out)
}

pub fn run(pid: u32, address: u64, data_hex: String, restore: bool) -> Result<()> {
    let data = parse_hex_bytes(&data_hex)?;
    let conn = DriverConnection::connect(ClientConfig::default())?;
    let ops = ClientOperations::new(conn);
    match ops.write_memory(
        TargetSelector {
            pid: Some(pid),
            process_name: None,
        },
        address,
        &data,
        restore,
    ) {
        Ok(result) => crate::output::print_operation_result(&result),
        Err(error) => crate::output::print_client_error(&error),
    }
    Ok(())
}
