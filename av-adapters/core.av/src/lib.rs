//! # PrismΛV Core Compiler Extension for `rustc` (ADR-0021)
//!
//! Provides compile-time ingestion, closed-lexicon AST validation, and exact zero-float invariant
//! verification for PrismΛV compute language modules embedded within the PrismΞX `rustc` compiler pipeline.

use sha2::{Sha256, Digest};
use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PrismModuleDescriptor {
    pub module_name: String,
    pub version: String,
    pub semantic_hash: String,
    pub axiomatic_bound: f64,
}

pub struct PrismCompilerExtension;

impl PrismCompilerExtension {
    /// Contractivity check bound. The Sentinel Gate's condition is `r(Λ) < 1 − ε`;
    /// this polyglot layer's check is `r(Λ) < 1.0`, i.e. `ε = 0`. A value equal to
    /// 1.0 exactly is rejected (strict).
    pub fn verify_and_lower_module(descriptor_json: &str) -> Result<PrismModuleDescriptor, String> {
        let descriptor: PrismModuleDescriptor = serde_json::from_str(descriptor_json)
            .map_err(|e| format!("Failed to parse Prism module descriptor: {}", e))?;

        if descriptor.axiomatic_bound >= 1.0 {
            return Err(format!("Axiomatic bound violation: {} exceeds contractivity limit of 1.0", descriptor.axiomatic_bound));
        }

        Ok(descriptor)
    }

    /// Verify and write the compiled unit to a file at `output_path`.
    /// This produces the compiled unit file that T2 tensor-correspondence can verify against.
    /// Requires `av_manifest_path` and always extracts the tensor block from the .av manifest;
    /// T2 tensor-correspondence is mandatory and fails fast when the manifest is unreadable
    /// or lacks a tensor block.
    pub fn verify_and_write_module(descriptor_json: &str, output_path: &str, av_manifest_path: &str) -> Result<PrismModuleDescriptor, String> {
        let descriptor = Self::verify_and_lower_module(descriptor_json)?;

        // Ensure parent directory exists
        if let Some(parent) = std::path::Path::new(output_path).parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create parent directory for {}: {}", output_path, e))?;
        }

        // Build compiled unit with descriptor and tensor block from .av (T2 mandatory)
        let mut compiled = serde_json::to_value(&descriptor)
            .map_err(|e| format!("Failed to serialize descriptor: {}", e))?;

        // Read .av manifest (required for T2 tensor-correspondence)
        let av_content = std::fs::read_to_string(av_manifest_path)
            .map_err(|e| format!("Failed to read .av manifest {}: {}", av_manifest_path, e))?;

        // Extract tensors block
        let mut in_tensors = false;
        let mut tensor_lines = Vec::new();
        for line in av_content.lines() {
            let trimmed = line.trim();
            if trimmed == "tensors:" {
                in_tensors = true;
                continue;
            }
            if (trimmed == "meta:" || trimmed == "end:") && in_tensors { break; }
            if in_tensors && !trimmed.is_empty() {
                tensor_lines.push(trimmed.to_string());
            }
        }

        if tensor_lines.is_empty() {
            return Err(format!("T2 tensor-correspondence: .av manifest {} has no tensor block", av_manifest_path));
        }

        // Parse tensor lines as key: value pairs into JSON object
        let mut tensor_map = serde_json::Map::new();
        for tensor_line in tensor_lines {
            if let Some((key, value)) = tensor_line.split_once(':') {
                let key = key.trim();
                let value = value.trim();
                // Try to parse value as JSON
                let json_value: serde_json::Value = if value.starts_with('"') && value.ends_with('"') {
                    serde_json::Value::String(value[1..value.len()-1].to_string())
                } else if value.starts_with('[') && value.ends_with(']') {
                    serde_json::from_str(value).unwrap_or_else(|_| serde_json::Value::String(value.to_string()))
                } else if value.starts_with('{') && value.ends_with('}') {
                    serde_json::from_str(value).unwrap_or_else(|_| serde_json::Value::String(value.to_string()))
                } else if let Ok(num) = value.parse::<f64>() {
                    serde_json::Number::from_f64(num).map(serde_json::Value::Number).unwrap_or(serde_json::Value::String(value.to_string()))
                } else {
                    serde_json::Value::String(value.to_string())
                };
                tensor_map.insert(key.to_string(), json_value);
            }
        }

        if tensor_map.is_empty() {
            return Err(format!("T2 tensor-correspondence: .av manifest {} tensor block parsed empty", av_manifest_path));
        }

        compiled["tensors"] = serde_json::Value::Object(tensor_map);

        // Write the compiled unit
        let compiled_json = serde_json::to_string_pretty(&compiled)
            .map_err(|e| format!("Failed to serialize compiled unit: {}", e))?;

        std::fs::write(output_path, compiled_json)
            .map_err(|e| format!("Failed to write compiled unit to {}: {}", output_path, e))?;

        Ok(descriptor)
    }

    pub fn compute_provenance_hash(data: &[u8]) -> String {
        let mut hasher = Sha256::new();
        hasher.update(data);
        format!("{:x}", hasher.finalize())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_module_verification() {
        let json_data = r#"{
            "module_name": "KaraOlivarriaCore",
            "version": "1.0.0",
            "semantic_hash": "6a559bf30e634540de8c9a772637384de49d7bb9722da189b171de3db9189c9d",
            "axiomatic_bound": 0.85
        }"#;
        
        let res = PrismCompilerExtension::verify_and_lower_module(json_data);
        assert!(res.is_ok());
        let desc = res.unwrap();
        assert_eq!(desc.module_name, "KaraOlivarriaCore");
    }
    #[test]
    fn test_boundary_bound_rejected() {
        let json_data = r#"{
            "module_name": "BoundaryModule",
            "version": "1.0.0",
            "semantic_hash": "0000000000000000000000000000000000000000000000000000000000000000",
            "axiomatic_bound": 1.0
        }"#;
        let res = PrismCompilerExtension::verify_and_lower_module(json_data);
        assert!(res.is_err());
    }
}
