//! Contract parser and validator for `.av` files.
//!
//! Provides generic validation of AV contracts against their JSON schemas,
//! including enum validation and conditional rules evaluation.

use jsonschema::{JSONSchema, Validator};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

/// Errors that can occur during contract parsing/validation
#[derive(Error, Debug)]
pub enum ParserError {
    #[error("Failed to read contract file: {0}")]
    Io(#[from] std::io::Error),

    #[error("Invalid JSON in contract: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Schema not found for contract: {0}")]
    SchemaNotFound(String),

    #[error("Schema collision: two files declare schema_id '{0}'; resolve explicitly")]
    SchemaCollision(String),

    #[error("Invalid schema: {0}")]
    InvalidSchema(String),

    #[error("Validation failed: {0}")]
    Validation(String),

    #[error("Conditional rule evaluation failed: {0}")]
    ConditionalRule(String),

    #[error("Enum validation failed: {field} value '{value}' not in allowed values: {allowed:?}")]
    EnumValidation { field: String, value: String, allowed: Vec<String> },
}

/// Result type for parser operations
pub type ParserResult<T> = Result<T, ParserError>;

/// Represents a parsed AV contract
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AvContract {
    /// Schema identifier (e.g., "prism/av-contract/1", "av/app/v1")
    pub schema: String,

    /// Contract identifier
    pub contract_id: Option<String>,

    /// Optional name field (for av/app/v1 style)
    pub name: Option<String>,

    /// Optional version field
    pub version: Option<String>,

    /// All other fields as a map
    #[serde(flatten)]
    pub fields: HashMap<String, Value>,
}

/// Schema definition for contract validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AvSchema {
    pub schema: String,
    pub contract_id: Option<String>,
    pub class: Option<String>,
    pub description: Option<String>,
    pub required_fields: Option<Vec<String>>,
    pub optional_fields: Option<Vec<String>>,
    pub fields: Option<HashMap<String, FieldSchema>>,
    pub conditional_rules: Option<HashMap<String, ConditionalRule>>,
    pub d8_constraints: Option<D8Constraints>,
}

/// Field schema definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldSchema {
    #[serde(rename = "type")]
    pub field_type: Value, // Can be string or array
    #[serde(default)]
    pub required: bool,
    #[serde(rename = "values")]
    #[serde(default)]
    pub enum_values: Option<Vec<String>>,
    #[serde(default)]
    pub pattern: Option<String>,
    #[serde(rename = "minItems")]
    pub min_items: Option<usize>,
    #[serde(rename = "required_if")]
    pub required_if: Option<String>,
}

/// Conditional rule definition
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ConditionalRule {
    Simple(String),
    Complex {
        #[serde(rename = "non_null_if")]
        non_null_if: Option<String>,
        #[serde(rename = "nullable_if")]
        nullable_if: Option<String>,
    },
}

/// D8 constraints
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct D8Constraints {
    pub closed_states: Option<Vec<String>>,
    pub parameter_map: Option<HashMap<String, String>>,
    #[serde(rename = "gov_prefix_requires_universal")]
    pub gov_prefix_requires_universal: Option<bool>,
}

/// Validation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    pub valid: bool,
    pub errors: Vec<ValidationErrorDetail>,
    pub warnings: Vec<String>,
}

/// Detailed validation error
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationErrorDetail {
    pub field: String,
    pub message: String,
    pub error_type: String,
}

/// Contract parser and validator
pub struct ContractParser {
    schema_cache: HashMap<String, Validator>,
    schema_defs: HashMap<String, AvSchema>,
}

impl ContractParser {
    /// Create a new contract parser
    pub fn new() -> Self {
        Self {
            schema_cache: HashMap::new(),
            schema_defs: HashMap::new(),
        }
    }

    /// Get loaded schema IDs
    pub fn get_schema_ids(&self) -> Vec<String> {
        self.schema_defs.keys().cloned().collect()
    }

    /// Load a schema from the filesystem
    pub fn load_schema<P: AsRef<Path>>(&mut self, schema_path: P) -> ParserResult<()> {
        let path = schema_path.as_ref();
        let content = fs::read_to_string(path)?;
        let schema_def: AvSchema = serde_json::from_str(&content)?;

        // Convert AvSchema to JSON Schema format for jsonschema crate
        let json_schema_value = self.av_schema_to_json_schema(&schema_def)?;
        
        // Compile JSON Schema for validation
        let validator = Validator::new(&json_schema_value)
            .map_err(|e| ParserError::InvalidSchema(e.to_string()))?;

        let schema_id = schema_def.schema.clone();
        // Fail-closed: two schema files must not declare the same schema_id.
        // document.av and verdict-schema.av both declare prism/av-contract/1;
        // this is a collision that must be resolved explicitly, not by load order.
        if self.schema_cache.contains_key(&schema_id) {
            return Err(ParserError::SchemaCollision(schema_id));
        }
        self.schema_cache.insert(schema_id.clone(), validator);
        self.schema_defs.insert(schema_id, schema_def);

        Ok(())
    }

    /// Convert AvSchema to JSON Schema Value
    fn av_schema_to_json_schema(&self, schema_def: &AvSchema) -> ParserResult<Value> {
        let mut props = serde_json::Map::new();
        let mut required = Vec::new();

        // Add required fields
        if let Some(req_fields) = &schema_def.required_fields {
            for field in req_fields {
                props.insert(field.clone(), Value::Object(serde_json::Map::new()));
                required.push(field.clone());
            }
        }

        // Add optional fields
        if let Some(opt_fields) = &schema_def.optional_fields {
            for field in opt_fields {
                props.insert(field.clone(), Value::Object(serde_json::Map::new()));
            }
        }

        // Add detailed field schemas
        if let Some(fields) = &schema_def.fields {
            for (field_name, field_schema) in fields {
                let mut field_obj = serde_json::Map::new();
                
                // Handle type - convert "enum" to "string" for JSON Schema
                let field_type = match &field_schema.field_type {
                    Value::String(s) if s == "enum" => Value::String("string".to_string()),
                    other => other.clone(),
                };
                field_obj.insert("type".to_string(), field_type);
                
                // Handle enum
                if let Some(enum_values) = &field_schema.enum_values {
                    field_obj.insert("enum".to_string(), Value::Array(
                        enum_values.iter().map(|v| Value::String(v.clone())).collect()
                    ));
                }
                
                // Handle pattern
                if let Some(pattern) = &field_schema.pattern {
                    field_obj.insert("pattern".to_string(), Value::String(pattern.clone()));
                }
                
                // Handle minItems
                if let Some(min_items) = field_schema.min_items {
                    field_obj.insert("minItems".to_string(), Value::Number(min_items.into()));
                }
                
                // Handle required - only add if not already in required
                if field_schema.required && !required.contains(&field_name) {
                    required.push(field_name.clone());
                }
                
                props.insert(field_name.clone(), Value::Object(field_obj));
            }
        }

        // Add contract_id and schema if present
        if schema_def.contract_id.is_some() {
            props.insert("contract_id".to_string(), Value::Object(serde_json::Map::new()));
        }
        props.insert("schema".to_string(), Value::Object(serde_json::Map::new()));

        let mut schema_obj = serde_json::Map::new();
        schema_obj.insert("type".to_string(), Value::String("object".to_string()));
        schema_obj.insert("properties".to_string(), Value::Object(props));
        if !required.is_empty() {
            schema_obj.insert("required".to_string(), Value::Array(
                required.iter().map(|r| Value::String(r.clone())).collect()
            ));
        }
        schema_obj.insert("additionalProperties".to_string(), Value::Bool(true));

        Ok(Value::Object(schema_obj))
    }

    /// Load schema from a directory (loads only known schema definition files)
    pub fn load_schemas_from_dir<P: AsRef<Path>>(&mut self, dir: P) -> ParserResult<()> {
        let dir = dir.as_ref();
        
        // Known schema definition files (explicitly created as schema definitions)
        let schema_filenames = [
            "av-app-v1.av",
            "prism-av-contract-1.av",
            "verdict-schema.av",
            "prism-av-1.av",
            "av-typewriter-v1.av",
            "av-contract-v1.av",
            "kappa.av",
            "verdict.av",
            "document.av",
        ];
        
        for filename in &schema_filenames {
            let path = dir.join(filename);
            if path.exists() {
                let _ = self.load_schema(&path);
            }
        }
        
        Ok(())
    }

    /// Parse a contract file
    pub fn parse_contract<P: AsRef<Path>>(&self, contract_path: P) -> ParserResult<AvContract> {
        let content = fs::read_to_string(contract_path)?;
        let contract: AvContract = serde_json::from_str(&content)?;
        Ok(contract)
    }

    /// Validate a contract against its schema
    pub fn validate(&self, contract: &AvContract) -> ParserResult<ValidationResult> {
        let schema_id = &contract.schema;

        let validator = self.schema_cache.get(schema_id)
            .ok_or_else(|| ParserError::SchemaNotFound(schema_id.clone()))?;

        let schema_def = self.schema_defs.get(schema_id)
            .ok_or_else(|| ParserError::SchemaNotFound(schema_id.clone()))?;

        // Convert contract to JSON value for validation
        let contract_value = serde_json::to_value(contract)?;

        // JSON Schema validation
        let mut errors = Vec::new();
        let mut warnings = Vec::new();

        if let Err(error_iter) = validator.validate(&contract_value) {
            for error in error_iter {
                errors.push(ValidationErrorDetail {
                    field: error.instance_path.to_string(),
                    message: format!("{:?}", error.kind),
                    error_type: "schema".to_string(),
                });
            }
        }

        // Custom enum validation from schema definition
        if let Some(fields) = &schema_def.fields {
            for (field_name, field_schema) in fields {
                if let Some(allowed_values) = &field_schema.enum_values {
                    // Check top-level fields too
                    let value = contract.fields.get(field_name).cloned()
                        .or_else(|| {
                            match field_name.as_str() {
                                "schema" => Some(Value::String(contract.schema.clone())),
                                "contract_id" => contract.contract_id.clone().map(Value::String),
                                "name" => contract.name.clone().map(Value::String),
                                "version" => contract.version.clone().map(Value::String),
                                _ => None,
                            }
                        });
                    
                    if let Some(value) = value {
                        let value_str = match &value {
                            Value::String(s) => s.clone(),
                            Value::Null => "null".to_string(),
                            _ => value.to_string(),
                        };
                        if !allowed_values.contains(&value_str) && value_str != "null" {
                            errors.push(ValidationErrorDetail {
                                field: field_name.clone(),
                                message: format!("Value '{}' not in allowed enum values: {:?}", value_str, allowed_values),
                                error_type: "enum".to_string(),
                            });
                        }
                    }
                }
            }
        }

        // Conditional rules evaluation
        if let Some(rules) = &schema_def.conditional_rules {
            for (field_name, rule) in rules {
                self.evaluate_conditional_rule(contract, field_name, rule, &mut errors, &mut warnings)?;
            }
        }

        // Required fields validation - from required_fields array
        if let Some(required) = &schema_def.required_fields {
            for field in required {
                let has_field = match field.as_str() {
                    "schema" => !contract.schema.is_empty(),
                    "contract_id" => contract.contract_id.is_some(),
                    "name" => contract.name.is_some(),
                    "version" => contract.version.is_some(),
                    _ => contract.fields.contains_key(field),
                };
                
                if !has_field && contract.contract_id.as_ref() != Some(field) {
                    errors.push(ValidationErrorDetail {
                        field: field.clone(),
                        message: "Required field is missing".to_string(),
                        error_type: "required".to_string(),
                    });
                }
            }
        }

        // Required fields validation - from field_schema.required flags
        if let Some(fields) = &schema_def.fields {
            for (field_name, field_schema) in fields {
                if field_schema.required {
                    // Check top-level fields first
                    let has_field = match field_name.as_str() {
                        "schema" => !contract.schema.is_empty(),
                        "contract_id" => contract.contract_id.is_some(),
                        "name" => contract.name.is_some(),
                        "version" => contract.version.is_some(),
                        _ => contract.fields.contains_key(field_name),
                    };
                    
                    if !has_field {
                        errors.push(ValidationErrorDetail {
                            field: field_name.clone(),
                            message: "Required field is missing".to_string(),
                            error_type: "required".to_string(),
                        });
                    }
                }
            }
        }

        // D8-specific rules: parameter/cone mutual exclusion, gov-* prefix, sha256 patterns
        if let Some(d8) = &schema_def.d8_constraints {
            let cone_state = match contract.fields.get("cone_state") {
                Some(Value::String(s)) => s.clone(),
                _ => String::new(),
            };

            // Parameter/cone mutual exclusion
            let closed_states: Vec<&str> = d8.closed_states.as_deref().unwrap_or(&[]).iter().map(|s| s.as_str()).collect();
            let is_closed = closed_states.iter().any(|&s| cone_state == s);

            if is_closed {
                // Closed states require non-empty cone, no parameter
                let has_cone = match contract.fields.get("cone") {
                    Some(Value::Array(arr)) => !arr.is_empty(),
                    _ => false,
                };
                if !has_cone {
                    errors.push(ValidationErrorDetail {
                        field: "cone".to_string(),
                        message: "Closed cone_state requires non-empty cone".to_string(),
                        error_type: "conditional".to_string(),
                    });
                }
                if contract.fields.contains_key("parameter") {
                    errors.push(ValidationErrorDetail {
                        field: "parameter".to_string(),
                        message: "Closed cone_state must not have parameter".to_string(),
                        error_type: "conditional".to_string(),
                    });
                }
                // closed_negation requires witness and negation_proof
                if cone_state == "closed_negation" {
                    if !contract.fields.contains_key("witness") {
                        errors.push(ValidationErrorDetail {
                            field: "witness".to_string(),
                            message: "closed_negation requires witness".to_string(),
                            error_type: "conditional".to_string(),
                        });
                    }
                    if !contract.fields.contains_key("negation_proof") {
                        errors.push(ValidationErrorDetail {
                            field: "negation_proof".to_string(),
                            message: "closed_negation requires negation_proof".to_string(),
                            error_type: "conditional".to_string(),
                        });
                    }
                }
            } else {
                // Non-closed states require parameter, no cone
                if let Some(param_map) = &d8.parameter_map {
                    if let Some(expected_param) = param_map.get(&cone_state) {
                        let has_parameter = contract.fields.contains_key("parameter");
                        let param_value = contract.fields.get("parameter")
                            .and_then(|v| v.as_str());
                        if !has_parameter || param_value != Some(expected_param) {
                            errors.push(ValidationErrorDetail {
                                field: "parameter".to_string(),
                                message: format!("cone_state '{}' requires parameter='{}'", cone_state, expected_param),
                                error_type: "conditional".to_string(),
                            });
                        }
                    }
                    if contract.fields.contains_key("cone") {
                        errors.push(ValidationErrorDetail {
                            field: "cone".to_string(),
                            message: "Non-closed cone_state must not have cone".to_string(),
                            error_type: "conditional".to_string(),
                        });
                    }
                }
            }

            // Gov-* prefix requires universal claim_level
            if d8.gov_prefix_requires_universal.unwrap_or(false) {
                if let Some(claim_id) = contract.fields.get("claim_id") {
                    let claim_id_str = match claim_id {
                        Value::String(s) => s.clone(),
                        _ => String::new(),
                    };
                    if claim_id_str.starts_with("gov-") {
                        let claim_level = match contract.fields.get("claim_level").and_then(|v| v.as_str()) {
                            Some(s) => s.to_string(),
                            None => String::new(),
                        };
                        if claim_level != "universal" {
                            errors.push(ValidationErrorDetail {
                                field: "claim_level".to_string(),
                                message: "gov-* claim must have claim_level='universal'".to_string(),
                                error_type: "conditional".to_string(),
                            });
                        }
                    }
                }
            }

            // sha256 pattern for claim_kappa and theory_kappa
            for kf in ["claim_kappa", "theory_kappa"] {
                if let Some(val) = contract.fields.get(kf) {
                    let s = match val {
                        Value::String(s) => s.clone(),
                        _ => String::new(),
                    };
                    if !s.starts_with("sha256:") || s.len() != 71 {
                        errors.push(ValidationErrorDetail {
                            field: kf.to_string(),
                            message: format!("{kf} must be sha256:<64-hex>").to_string(),
                            error_type: "conditional".to_string(),
                        });
                    }
                }
            }
        }

        Ok(ValidationResult {
            valid: errors.is_empty(),
            errors,
            warnings,
        })
    }

    /// Evaluate a conditional rule
    fn evaluate_conditional_rule(
        &self,
        contract: &AvContract,
        field_name: &str,
        rule: &ConditionalRule,
        errors: &mut Vec<ValidationErrorDetail>,
        warnings: &mut Vec<String>,
    ) -> ParserResult<()> {
        match rule {
            ConditionalRule::Simple(expr) => {
                warnings.push(format!("Conditional rule '{}': {} (not evaluated)", field_name, expr));
            }
            ConditionalRule::Complex { non_null_if, nullable_if } => {
                let field_value = contract.fields.get(field_name);

                // Check non_null_if condition
                if let Some(condition) = non_null_if {
                    if self.evaluate_condition(contract, condition)? {
                        if field_value.is_none() || matches!(field_value, Some(Value::Null)) {
                            errors.push(ValidationErrorDetail {
                                field: field_name.to_string(),
                                message: format!("Field '{}' must not be null when '{}'", field_name, condition),
                                error_type: "conditional".to_string(),
                            });
                        }
                    }
                }

                // Check nullable_if condition
                if let Some(condition) = nullable_if {
                    if self.evaluate_condition(contract, condition)? {
                        // Field can be null, no error
                    } else if field_value.is_none() || matches!(field_value, Some(Value::Null)) {
                        warnings.push(format!("Field '{}' is null but condition '{}' not met", field_name, condition));
                    }
                }
            }
        }
        Ok(())
    }

    /// Evaluate a simple condition expression
    fn evaluate_condition(&self, contract: &AvContract, condition: &str) -> ParserResult<bool> {
        // Simple condition: "field in ['value1', 'value2']"
        if let Some(start) = condition.find(" in [") {
            let field_name = condition[..start].trim();
            let values_str = &condition[start + 5..condition.len() - 1];

            let field_value = contract.fields.get(field_name)
                .or_else(|| {
                    // Check special fields
                    match field_name {
                        "signature_status" => contract.fields.get("signature_status"),
                        _ => None,
                    }
                });

            let field_str = match field_value {
                Some(Value::String(s)) => s.as_str(),
                Some(Value::Null) => "null",
                _ => return Ok(false),
            };

            let values: Vec<String> = values_str
                .split(',')
                .map(|s| s.trim().trim_matches('\"').trim_matches('\'').to_string())
                .collect();

            Ok(values.contains(&field_str.to_string()))
        } else if let Some(eq_pos) = condition.find(" == ") {
            let field_name = condition[..eq_pos].trim();
            let expected = condition[eq_pos + 4..].trim().trim_matches('\"').trim_matches('\'');

            let field_value = contract.fields.get(field_name);
            let field_str = match field_value {
                Some(Value::String(s)) => s.as_str(),
                Some(Value::Null) => "null",
                _ => return Ok(false),
            };

            Ok(field_str == expected)
        } else {
            Ok(false)
        }
    }

    /// Parse and validate in one call
    pub fn parse_and_validate<P: AsRef<Path>>(&self, contract_path: P) -> ParserResult<ValidationResult> {
        let content = fs::read_to_string(contract_path)?;
        let json: Value = serde_json::from_str(&content)?;
        // Handle bundle wrapper: { "bundle": { ...contract fields... }, "signature": "...", ... }
        let contract_json = if json.get("bundle").is_some() {
            json["bundle"].clone()
        } else {
            json
        };
        let contract: AvContract = serde_json::from_value(contract_json)?;
        self.validate(&contract)
    }
}

impl Default for ContractParser {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;
    use std::io::Write;

    #[test]
    fn test_parse_simple_contract() {
        let contract_json = r#"{
            "schema": "av/app/v1",
            "name": "test",
            "version": "1.0.0"
        }"#;

        let mut parser = ContractParser::new();
        let contract: AvContract = serde_json::from_str(contract_json).unwrap();
        assert_eq!(contract.schema, "av/app/v1");
        assert_eq!(contract.name, Some("test".to_string()));
    }

    #[test]
    fn test_conditional_rule_parsing() {
        let rule_json = r#"{
            "non_null_if": "signature_status in ['signed', 'invalid']",
            "nullable_if": "signature_status in ['pending-release', 'unsigned']"
        }"#;

        let rule: ConditionalRule = serde_json::from_str(rule_json).unwrap();
        match rule {
            ConditionalRule::Complex { non_null_if, nullable_if } => {
                assert_eq!(non_null_if, Some("signature_status in ['signed', 'invalid']".to_string()));
                assert_eq!(nullable_if, Some("signature_status in ['pending-release', 'unsigned']".to_string()));
            }
            _ => panic!("Expected Complex rule"),
        }
    }

    #[test]
    fn test_field_schema_with_enum() {
        let field_json = r#"{
            "type": "enum",
            "values": ["pending-release", "signed", "invalid"],
            "required": false
        }"#;

        let field: FieldSchema = serde_json::from_str(field_json).unwrap();
        assert_eq!(field.enum_values, Some(vec!["pending-release".to_string(), "signed".to_string(), "invalid".to_string()]));
    }

    #[test]
    fn test_missing_required_field_fails() {
        let contract_json = r#"{
            "schema": "prism/av-contract/1",
            "contract_id": "test-invalid",
            "class": "spec-anchor",
            "preserved_verdict": "NOT_EVALUATED",
            "description": "Test missing required field",
            "fields": {}
        }"#;

        let mut parser = ContractParser::new();
        let contracts_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../01_apps/.av/contracts");
        parser.load_schemas_from_dir(&contracts_dir).unwrap();
        let contract: AvContract = serde_json::from_str(contract_json).unwrap();
        let result = parser.validate(&contract).unwrap();
        assert!(!result.valid);
        assert!(result.errors.iter().any(|e| e.error_type == "required" && e.field == "claim_id"));
    }

    #[test]
    fn test_enum_violation_fails() {
        let claim_kappa = format!("sha256:{}", "1".repeat(64));
        let theory_kappa = format!("sha256:{}", "a".repeat(64));
        let source_hash = format!("sha256:{}", "b".repeat(64));
        let contract_json = format!(r#"{{
            "schema": "prism/av-contract/1",
            "contract_id": "test-enum",
            "class": "spec-anchor",
            "preserved_verdict": "NOT_EVALUATED",
            "description": "Test enum violation",
            "source_path": "test.md",
            "source_hash": "{}",
            "claim_id": "test-001",
            "claim_level": "universal",
            "claim_kappa": "{}",
            "theory_kappa": "{}",
            "cone_state": "bogus",
            "method": "lean4-kernel",
            "chain_verdict": "NOT_EVALUATED"
        }}"#, source_hash, claim_kappa, theory_kappa);

        let mut parser = ContractParser::new();
        let contracts_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../01_apps/.av/contracts");
        parser.load_schemas_from_dir(&contracts_dir).unwrap();
        let contract: AvContract = serde_json::from_str(&contract_json).unwrap();
        let result = parser.validate(&contract).unwrap();
        assert!(!result.valid);
        eprintln!("DEBUG enum test errors: {:?}", result.errors);
        assert!(result.errors.iter().any(|e| e.error_type == "enum" && e.field == "cone_state"));
    }

    #[test]
    fn test_conditional_violation_fails() {
        let claim_kappa = format!("sha256:{}", "1".repeat(64));
        let theory_kappa = format!("sha256:{}", "a".repeat(64));
        let source_hash = format!("sha256:{}", "b".repeat(64));
        let contract_json = format!(r#"{{
            "schema": "prism/av-contract/1",
            "contract_id": "test-conditional",
            "class": "spec-anchor",
            "preserved_verdict": "NOT_EVALUATED",
            "description": "Test conditional violation",
            "source_path": "test.md",
            "source_hash": "{}",
            "claim_id": "test-001",
            "claim_level": "universal",
            "claim_kappa": "{}",
            "theory_kappa": "{}",
            "cone_state": "closed",
            "method": "lean4-kernel",
            "chain_verdict": "NOT_EVALUATED",
            "signature_status": "signed",
            "signature": null
        }}"#, source_hash, claim_kappa, theory_kappa);

        let mut parser = ContractParser::new();
        let contracts_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../01_apps/.av/contracts");
        parser.load_schemas_from_dir(&contracts_dir).unwrap();
        let contract: AvContract = serde_json::from_str(&contract_json).unwrap();
        let result = parser.validate(&contract).unwrap();
        assert!(!result.valid);
        eprintln!("DEBUG conditional test errors: {:?}", result.errors);
        assert!(result.errors.iter().any(|e| e.error_type == "conditional" && e.field == "signature"));
    }

    #[test]
    fn test_unknown_schema_fails() {
        let contract_json = r#"{
            "schema": "unknown/schema/999",
            "contract_id": "test-unknown",
            "class": "spec-anchor",
            "preserved_verdict": "NOT_EVALUATED",
            "description": "Test unknown schema"
        }"#;

        let mut parser = ContractParser::new();
        let contracts_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../01_apps/.av/contracts");
        parser.load_schemas_from_dir(&contracts_dir).unwrap();
        let contract: AvContract = serde_json::from_str(contract_json).unwrap();
        let result = parser.validate(&contract);
        assert!(result.is_err());
        match result.unwrap_err() {
            ParserError::SchemaNotFound(s) => assert_eq!(s, "unknown/schema/999"),
            _ => panic!("Expected SchemaNotFound error"),
        }
    }

    #[test]
    fn test_malformed_json_fails() {
        let malformed_json = r#"{
            "schema": "prism/av-contract/1",
            "contract_id": "test-malformed",
            "class": "spec-anchor",
            "preserved_verdict": "NOT_EVALUATED",
            "description": "Test malformed JSON",
            "fields": {
                "claim_id": "test-001",
                "claim_level": "universal",
                "claim_kappa": "sha256:" + "1".repeat(64),
                "theory_kappa": "sha256:" + "a".repeat(64),
                "cone_state": "closed",
                "method": "lean4-kernel",
                "chain_verdict": "NOT_EVALUATED"
            }
        }"#.replace("+ \"1\".repeat(64)", "\"1\".repeat(64)").replace("+ \"a\".repeat(64)", "\"a\".repeat(64)");

        let parser = ContractParser::new();
        let result = serde_json::from_str::<AvContract>(&malformed_json);
        assert!(result.is_err());
    }
}