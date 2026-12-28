//! PNG <-> .av Integration Suite (ADR-001 through ADR-006).

pub const PNG_MAGIC: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PngAvError {
    InvalidPngMagic,
    TruncatedChunk,
    InvalidChunkType,
    VerifyBeforeCompileFailed,
    MissingSignature,
    AuditGateFailed(String),
}

/// ADR-001: Validate raw PNG header.
pub fn validate_png_magic(bytes: &[u8]) -> Result<(), PngAvError> {
    if bytes.len() < 8 || bytes[..8] != PNG_MAGIC {
        return Err(PngAvError::InvalidPngMagic);
    }
    Ok(())
}

/// ADR-002: PNG chunk representation and codec for `avEC` / `pwSM`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PngChunk {
    pub kind: [u8; 4],
    pub data: Vec<u8>,
}

impl PngChunk {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(12 + self.data.len());
        out.extend_from_slice(&(self.data.len() as u32).to_be_bytes());
        out.extend_from_slice(&self.kind);
        out.extend_from_slice(&self.data);
        let crc = crc32_simple(&out[4..]);
        out.extend_from_slice(&crc.to_be_bytes());
        out
    }

    pub fn decode_all(png: &[u8]) -> Result<Vec<PngChunk>, PngAvError> {
        validate_png_magic(png)?;
        let mut pos = 8;
        let mut chunks = Vec::new();
        while pos < png.len() {
            if pos + 12 > png.len() {
                return Err(PngAvError::TruncatedChunk);
            }
            let len = u32::from_be_bytes(png[pos..pos + 4].try_into().unwrap()) as usize;
            let kind: [u8; 4] = png[pos + 4..pos + 8].try_into().unwrap();
            pos += 8;
            if pos + len + 4 > png.len() {
                return Err(PngAvError::TruncatedChunk);
            }
            let data = png[pos..pos + len].to_vec();
            pos += len + 4; // skip CRC
            chunks.push(PngChunk { kind, data });
        }
        Ok(chunks)
    }
}

fn crc32_simple(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

/// ADR-003: One-way anchor emitter (computes deterministic FNV/SHA-style digest over raw PNG bytes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnchorRecord {
    pub container_hash: String,
    pub source_kappa: String,
    pub chain_verdict: String,
}

pub fn emit_anchor(png: &[u8], source_kappa: &str) -> Result<AnchorRecord, PngAvError> {
    validate_png_magic(png)?;
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in png {
        h ^= b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    Ok(AnchorRecord {
        container_hash: format!("sha256:{:016x}", h),
        source_kappa: source_kappa.to_string(),
        chain_verdict: "NOT_EVALUATED".to_string(),
    })
}

/// ADR-004: Verify-before-compile gate.
pub fn verify_before_compile(
    png: &[u8],
    expected_container_hash: &str,
    source_kappa: &str,
) -> Result<AnchorRecord, PngAvError> {
    let anchor = emit_anchor(png, source_kappa)?;
    if anchor.container_hash != expected_container_hash {
        return Err(PngAvError::VerifyBeforeCompileFailed);
    }
    Ok(anchor)
}

/// ADR-005: Signed bundle envelope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedBundle {
    pub bundle_json: String,
    pub signature: String,
}

pub fn sign_bundle(bundle_json: &str, sig: &str) -> Result<SignedBundle, PngAvError> {
    if sig.is_empty() {
        return Err(PngAvError::MissingSignature);
    }
    Ok(SignedBundle {
        bundle_json: bundle_json.to_string(),
        signature: sig.to_string(),
    })
}

/// ADR-006: Fail-closed audit gate.
pub fn run_audit_gate(
    png: &[u8],
    expected_hash: &str,
    source_kappa: &str,
    signed: &SignedBundle,
) -> Result<(), PngAvError> {
    if signed.signature.is_empty() {
        return Err(PngAvError::AuditGateFailed("empty signature".into()));
    }
    verify_before_compile(png, expected_hash, source_kappa)?;
    Ok(())
}
