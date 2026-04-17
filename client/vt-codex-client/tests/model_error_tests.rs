use vt_codex_client::{ClientError, TargetSelector};

#[test]
fn target_selector_requires_pid_or_name() {
    let invalid = TargetSelector {
        pid: None,
        process_name: None,
    };
    assert!(!invalid.validate());

    let valid = TargetSelector {
        pid: Some(1000),
        process_name: None,
    };
    assert!(valid.validate());
}

#[test]
fn client_error_suggestion_is_actionable() {
    let err = ClientError::DriverNotLoaded("missing".to_string());
    let suggestion = err.suggestion();
    assert!(suggestion.contains("驱动"));
}
