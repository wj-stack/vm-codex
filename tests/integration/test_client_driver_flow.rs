use vt_codex_client::{ClientConfig, ClientOperations, DriverConnection, TargetSelector};

#[test]
fn read_write_status_happy_path() {
    let conn = DriverConnection::connect(ClientConfig::default()).expect("connect should succeed");
    let ops = ClientOperations::new(conn);

    let target = TargetSelector {
        pid: Some(1234),
        process_name: None,
    };

    let read = ops
        .read_memory(target.clone(), 0x1000, 16)
        .expect("read should succeed");
    assert!(read.success);
    assert_eq!(read.bytes_transferred, 16);

    let write = ops
        .write_memory(target, 0x1000, &[0x90, 0x90], true)
        .expect("write should succeed");
    assert!(write.success);
    assert_eq!(write.bytes_transferred, 2);
}
