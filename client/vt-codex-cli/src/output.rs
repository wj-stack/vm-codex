use vt_codex_client::MemoryOperationResult;
use vt_codex_client::ClientError;

pub fn print_operation_result(result: &MemoryOperationResult) {
    if result.success {
        println!(
            "ok request_id={} bytes={} latency={}ms",
            result.request_id, result.bytes_transferred, result.latency_ms
        );
    } else if let Some(err) = &result.error {
        eprintln!("error: {}", err);
    } else {
        eprintln!("error: unknown");
    }
}

pub fn print_status_line(key: &str, value: impl std::fmt::Display) {
    println!("{}: {}", key, value);
}

pub fn print_client_error(error: &ClientError) {
    eprintln!("error: {}", error);
    eprintln!("suggestion: {}", error.suggestion());
}
