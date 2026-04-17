use vt_codex_client::{ClientConfig, ClientOperations, DriverConnection, TargetSelector};

#[test]
fn invalid_target_returns_error() {
    let conn = DriverConnection::connect(ClientConfig::default()).expect("connect should succeed");
    let ops = ClientOperations::new(conn);

    let invalid = TargetSelector {
        pid: None,
        process_name: None,
    };

    let result = ops.read_memory(invalid, 0x1000, 16);
    assert!(result.is_err());
}

#[test]
fn invalid_size_returns_error() {
    let conn = DriverConnection::connect(ClientConfig::default()).expect("connect should succeed");
    let ops = ClientOperations::new(conn);

    let target = TargetSelector {
        pid: Some(42),
        process_name: None,
    };

    let result = ops.read_memory(target, 0x1000, 0);
    assert!(result.is_err());
}
