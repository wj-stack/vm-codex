pub const IOCTL_VTCODEX_SET_TARGET: u32 = 0x800;
pub const IOCTL_VTCODEX_READ_MEMORY: u32 = 0x801;
pub const IOCTL_VTCODEX_WRITE_MEMORY: u32 = 0x802;
pub const IOCTL_VTCODEX_QUERY_STATUS: u32 = 0x803;

#[derive(Debug, Clone)]
pub struct OperationEnvelope {
    pub request_id: u64,
    pub opcode: u32,
    pub payload: Vec<u8>,
}

pub fn encode_envelope(request_id: u64, opcode: u32, payload: &[u8]) -> OperationEnvelope {
    OperationEnvelope {
        request_id,
        opcode,
        payload: payload.to_vec(),
    }
}
