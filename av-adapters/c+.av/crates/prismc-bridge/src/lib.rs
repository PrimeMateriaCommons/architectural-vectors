//! PrismΞX Rust bridge bindings to PrismC C-ABI

extern "C" {
    fn prismc_rs_init() -> u32;
    fn prismc_rs_shutdown();
    fn prismc_rs_hash(input: *const u8, input_len: usize, out_bytes32: *mut u8) -> u32;
    fn prismc_rs_verify(kappa32: *const u8, payload: *const u8, payload_len: usize) -> u32;
    fn prismc_rs_error_str(code: u32) -> *const std::os::raw::c_char;
}

#[derive(Debug, PartialEq, Eq)]
pub enum PrismCError {
    Success,
    InvalidArgument,
    NullPointer,
    OutOfBounds,
    OutOfMemory,
    ArenaExhausted,
    ProofDrift,
    ProofInvalid,
    ProofMissing,
    AbiMismatch,
    LeanAllocFailed,
    VerificationFailed,
    SubsystemPanic,
    Unknown(u32),
}

impl From<u32> for PrismCError {
    fn from(code: u32) -> Self {
        match code {
            0 => PrismCError::Success,
            1001 => PrismCError::InvalidArgument,
            1002 => PrismCError::NullPointer,
            1003 => PrismCError::OutOfBounds,
            1004 => PrismCError::OutOfMemory,
            1005 => PrismCError::ArenaExhausted,
            2001 => PrismCError::ProofDrift,
            2002 => PrismCError::ProofInvalid,
            2003 => PrismCError::ProofMissing,
            3001 => PrismCError::AbiMismatch,
            3002 => PrismCError::LeanAllocFailed,
            4001 => PrismCError::VerificationFailed,
            9999 => PrismCError::SubsystemPanic,
            other => PrismCError::Unknown(other),
        }
    }
}

pub struct PrismC;

impl PrismC {
    pub fn init() -> Result<(), PrismCError> {
        let code = unsafe { prismc_rs_init() };
        if code == 0 {
            Ok(())
        } else {
            Err(PrismCError::from(code))
        }
    }

    pub fn shutdown() {
        unsafe { prismc_rs_shutdown() };
    }

    pub fn hash(data: &[u8]) -> Result<[u8; 32], PrismCError> {
        let mut out = [0u8; 32];
        let code = unsafe { prismc_rs_hash(data.as_ptr(), data.len(), out.as_mut_ptr()) };
        if code == 0 {
            Ok(out)
        } else {
            Err(PrismCError::from(code))
        }
    }

    pub fn verify_carrier(kappa: &[u8; 32], payload: &[u8]) -> Result<(), PrismCError> {
        let code = unsafe { prismc_rs_verify(kappa.as_ptr(), payload.as_ptr(), payload.len()) };
        if code == 0 {
            Ok(())
        } else {
            Err(PrismCError::from(code))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_prismc_roundtrip() {
        assert!(PrismC::init().is_ok());

        let payload = b"PrismEX::VerifiedWorkload::v1";
        let hash = PrismC::hash(payload).expect("Hashing should succeed");
        assert_ne!(hash, [0u8; 32]);

        // Verification of matching payload succeeds
        assert!(PrismC::verify_carrier(&hash, payload).is_ok());

        // Verification of tampered payload fails closed
        let tampered = b"PrismEX::TamperedWorkload::v1";
        let res = PrismC::verify_carrier(&hash, tampered);
        assert_eq!(res, Err(PrismCError::ProofInvalid));

        PrismC::shutdown();
    }
}
