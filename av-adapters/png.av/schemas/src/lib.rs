//! PNG <-> .av Container and Bytecode Schemas (ADR-000).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignatureStatus {
    Unsigned,
    Signed,
    Invalid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConeState {
    Open,
    Closed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryChunkKind {
    AvEc,
    PwSm,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BinaryChunk {
    pub kind: BinaryChunkKind,
    pub payload_hash: String,
    pub payload_size: usize,
    pub chunk_index: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContainerSchema {
    pub container_hash: String,
    pub container_format: String,
    pub text_chunks: Vec<String>,
    pub binary_chunks: Vec<BinaryChunk>,
    pub source_kappa: String,
    pub chain_verdict: String,
    pub cone_state: ConeState,
    pub signature_status: SignatureStatus,
    pub signature: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BytecodeSchema {
    pub bytecode_hash: Option<String>,
    pub source_kappa: String,
    pub compiler_id: String,
    pub compiler_semantics_kappa: String,
    pub target: Option<String>,
    pub method: String,
    pub chain_verdict: String,
    pub cone_state: ConeState,
    pub signature_status: SignatureStatus,
    pub signature: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SchemaError {
    UnsupportedContainerFormat,
    InvalidHashPrefix,
    MissingSignatureForStatus,
    ClosedConeRequiresBytecodeAndTarget,
    ForbiddenAttestationField(String),
    SourceKappaMismatch,
}

const FORBIDDEN_FIELDS: &[&str] = &["holo_hash", "signed", "transmission"];

pub fn check_forbidden_fields(keys: &[&str]) -> Result<(), SchemaError> {
    for &k in keys {
        if FORBIDDEN_FIELDS.contains(&k) {
            return Err(SchemaError::ForbiddenAttestationField(k.to_string()));
        }
    }
    Ok(())
}

fn validate_sig(status: SignatureStatus, sig: &Option<String>) -> Result<(), SchemaError> {
    if matches!(status, SignatureStatus::Signed | SignatureStatus::Invalid) && sig.is_none() {
        return Err(SchemaError::MissingSignatureForStatus);
    }
    Ok(())
}

impl ContainerSchema {
    pub fn validate(&self) -> Result<(), SchemaError> {
        if self.container_format != "png" {
            return Err(SchemaError::UnsupportedContainerFormat);
        }
        if !self.container_hash.starts_with("sha256:") || !self.source_kappa.starts_with("sha256:") {
            return Err(SchemaError::InvalidHashPrefix);
        }
        validate_sig(self.signature_status, &self.signature)
    }
}

impl BytecodeSchema {
    pub fn validate(&self, container: &ContainerSchema) -> Result<(), SchemaError> {
        if self.source_kappa != container.source_kappa {
            return Err(SchemaError::SourceKappaMismatch);
        }
        if !self.compiler_semantics_kappa.starts_with("blake3:")
            && !self.compiler_semantics_kappa.starts_with("sha256:")
        {
            return Err(SchemaError::InvalidHashPrefix);
        }
        if self.cone_state == ConeState::Closed
            && (self.bytecode_hash.is_none() || self.target.is_none())
        {
            return Err(SchemaError::ClosedConeRequiresBytecodeAndTarget);
        }
        validate_sig(self.signature_status, &self.signature)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_container() -> ContainerSchema {
        ContainerSchema {
            container_hash: "sha256:abc".into(),
            container_format: "png".into(),
            text_chunks: vec!["tEXt".into()],
            binary_chunks: vec![BinaryChunk {
                kind: BinaryChunkKind::AvEc,
                payload_hash: "sha256:def".into(),
                payload_size: 64,
                chunk_index: 2,
            }],
            source_kappa: "sha256:111".into(),
            chain_verdict: "NOT_EVALUATED".into(),
            cone_state: ConeState::Open,
            signature_status: SignatureStatus::Unsigned,
            signature: None,
        }
    }

    #[test]
    fn validates_container_and_bytecode_and_rejects_violations() {
        let c = sample_container();
        assert_eq!(c.validate(), Ok(()));

        let b = BytecodeSchema {
            bytecode_hash: Some("sha256:999".into()),
            source_kappa: "sha256:111".into(),
            compiler_id: "rustc".into(),
            compiler_semantics_kappa: "blake3:222".into(),
            target: Some("wasm32-wasi".into()),
            method: "aot".into(),
            chain_verdict: "NOT_EVALUATED".into(),
            cone_state: ConeState::Closed,
            signature_status: SignatureStatus::Signed,
            signature: Some("sig:ok".into()),
        };
        assert_eq!(b.validate(&c), Ok(()));

        assert_eq!(
            check_forbidden_fields(&["container_hash", "holo_hash"]),
            Err(SchemaError::ForbiddenAttestationField("holo_hash".into()))
        );
    }
}
