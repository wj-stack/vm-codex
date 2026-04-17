pub mod connection;
pub mod error;
pub mod models;
pub mod operations;
pub mod protocol;
pub mod status;
pub mod target;

pub use connection::DriverConnection;
pub use error::{ClientError, ClientErrorCode};
pub use models::{
    ClientConfig, DriverStatusSnapshot, MemoryOperationRequest, MemoryOperationResult, OperationType,
    TargetSelector,
};
pub use operations::ClientOperations;
pub use status::StatusService;
pub use target::{by_name, by_pid, TargetContextManager};
