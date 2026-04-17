use anyhow::Result;
use vt_codex_client::{ClientConfig, ClientOperations, DriverConnection, TargetSelector};

pub fn run(pid: u32, address: u64, size: u32) -> Result<()> {
    let conn = DriverConnection::connect(ClientConfig::default())?;
    let ops = ClientOperations::new(conn);
    match ops.read_memory(
        TargetSelector {
            pid: Some(pid),
            process_name: None,
        },
        address,
        size,
    ) {
        Ok(result) => crate::output::print_operation_result(&result),
        Err(error) => crate::output::print_client_error(&error),
    }
    Ok(())
}
