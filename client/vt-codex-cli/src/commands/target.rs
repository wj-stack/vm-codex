use anyhow::Result;
use vt_codex_client::{by_name, by_pid};

pub fn run(pid: Option<u32>, name: Option<String>) -> Result<()> {
    match (pid, name) {
        (Some(v), _) => {
            let selector = by_pid(v)?;
            println!("target pid set: {}", selector.pid.unwrap_or_default());
        }
        (None, Some(v)) => {
            let selector = by_name(&v)?;
            println!("target process set: {}", selector.process_name.unwrap_or_default());
        }
        _ => println!("no target provided, keep current target"),
    }
    Ok(())
}
