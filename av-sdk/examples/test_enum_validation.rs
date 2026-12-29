use av_sdk::av_parser::ContractParser;
use std::io::Write;
use tempfile::NamedTempFile;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut parser = ContractParser::new();
    
    // Load schema from apps/.av/contracts/
    parser.load_schemas_from_dir("/run/media/multiplic/AGI/archi-vectors/apps/.av/contracts/")?;
    
    println!("Loaded schemas: {:?}", parser.get_schema_ids());
    
    println!("Testing enum validation...\n");
    
    // Test 1: Valid verdict with valid enum values
    let valid_verdict = r#"{
        "schema": "prism/av-contract/1",
        "contract_id": "test-verdict-valid",
        "class": "spec-anchor",
        "preserved_verdict": "NOT_EVALUATED",
        "description": "Test verdict with valid enums",
        "claim_id": "test-claim",
        "claim_level": "universal",
        "claim_kappa": "sha256:abcdef1234567890abcdef1234567890abcdef1234567890abcdef1234567890",
        "theory_kappa": "sha256:fedcba0987654321fedcba0987654321fedcba0987654321fedcba0987654321",
        "cone_state": "closed",
        "method": "test",
        "chain_verdict": "PASSED"
    }"#;
    
    let mut file = NamedTempFile::new()?;
    file.write_all(valid_verdict.as_bytes())?;
    let result = parser.parse_and_validate(file.path())?;
    println!("=== Test 1: Valid verdict with valid cone_state (closed) ===");
    println!("Valid: {}", result.valid);
    for err in &result.errors {
        println!("  ERROR: {} - {} ({})", err.field, err.message, err.error_type);
    }
    
    // Test 2: Invalid verdict with invalid cone_state
    let invalid_verdict = r#"{
        "schema": "prism/av-contract/1",
        "contract_id": "test-verdict-invalid",
        "class": "spec-anchor",
        "preserved_verdict": "NOT_EVALUATED",
        "description": "Test verdict with invalid cone_state",
        "claim_id": "test-claim",
        "claim_level": "universal",
        "claim_kappa": "sha256:abcdef1234567890abcdef1234567890abcdef1234567890abcdef1234567890",
        "theory_kappa": "sha256:fedcba0987654321fedcba0987654321fedcba0987654321fedcba0987654321",
        "cone_state": "invalid_state",
        "method": "test",
        "chain_verdict": "PASSED"
    }"#;
    
    let mut file = NamedTempFile::new()?;
    file.write_all(invalid_verdict.as_bytes())?;
    let result = parser.parse_and_validate(file.path())?;
    println!("\n=== Test 2: Invalid verdict with invalid cone_state (invalid_state) ===");
    println!("Valid: {}", result.valid);
    for err in &result.errors {
        println!("  ERROR: {} - {} ({})", err.field, err.message, err.error_type);
    }
    
    // Test 3: Valid verdict with valid signature_status
    let valid_sig = r#"{
        "schema": "prism/av-contract/1",
        "contract_id": "test-verdict-sig",
        "class": "spec-anchor",
        "preserved_verdict": "NOT_EVALUATED",
        "description": "Test verdict with valid signature_status",
        "claim_id": "test-claim",
        "claim_level": "universal",
        "claim_kappa": "sha256:abcdef1234567890abcdef1234567890abcdef1234567890abcdef1234567890",
        "theory_kappa": "sha256:fedcba0987654321fedcba0987654321fedcba0987654321fedcba0987654321",
        "cone_state": "closed",
        "method": "test",
        "chain_verdict": "PASSED",
        "signature_status": "signed"
    }"#;
    
    let mut file = NamedTempFile::new()?;
    file.write_all(valid_sig.as_bytes())?;
    let result = parser.parse_and_validate(file.path())?;
    println!("\n=== Test 3: Valid verdict with valid signature_status (signed) ===");
    println!("Valid: {}", result.valid);
    for err in &result.errors {
        println!("  ERROR: {} - {} ({})", err.field, err.message, err.error_type);
    }
    
    // Test 4: Invalid verdict with invalid signature_status
    let invalid_sig = r#"{
        "schema": "prism/av-contract/1",
        "contract_id": "test-verdict-sig-invalid",
        "class": "spec-anchor",
        "preserved_verdict": "NOT_EVALUATED",
        "description": "Test verdict with invalid signature_status",
        "claim_id": "test-claim",
        "claim_level": "universal",
        "claim_kappa": "sha256:abcdef1234567890abcdef1234567890abcdef1234567890abcdef1234567890",
        "theory_kappa": "sha256:fedcba0987654321fedcba0987654321fedcba0987654321fedcba0987654321",
        "cone_state": "closed",
        "method": "test",
        "chain_verdict": "PASSED",
        "signature_status": "unsigned"
    }"#;
    
    let mut file = NamedTempFile::new()?;
    file.write_all(invalid_sig.as_bytes())?;
    let result = parser.parse_and_validate(file.path())?;
    println!("\n=== Test 4: Invalid verdict with invalid signature_status (unsigned) ===");
    println!("Valid: {}", result.valid);
    for err in &result.errors {
        println!("  ERROR: {} - {} ({})", err.field, err.message, err.error_type);
    }
    
    // Test 5: Valid verdict with valid claim_level
    let valid_claim = r#"{
        "schema": "prism/av-contract/1",
        "contract_id": "test-verdict-claim",
        "class": "spec-anchor",
        "preserved_verdict": "NOT_EVALUATED",
        "description": "Test verdict with valid claim_level",
        "claim_id": "test-claim",
        "claim_level": "instance",
        "claim_kappa": "sha256:abcdef1234567890abcdef1234567890abcdef1234567890abcdef1234567890",
        "theory_kappa": "sha256:fedcba0987654321fedcba0987654321fedcba0987654321fedcba0987654321",
        "cone_state": "closed",
        "method": "test",
        "chain_verdict": "PASSED"
    }"#;
    
    let mut file = NamedTempFile::new()?;
    file.write_all(valid_claim.as_bytes())?;
    let result = parser.parse_and_validate(file.path())?;
    println!("\n=== Test 5: Valid verdict with valid claim_level (instance) ===");
    println!("Valid: {}", result.valid);
    for err in &result.errors {
        println!("  ERROR: {} - {} ({})", err.field, err.message, err.error_type);
    }
    
    // Test 6: Invalid verdict with invalid claim_level
    let invalid_claim = r#"{
        "schema": "prism/av-contract/1",
        "contract_id": "test-verdict-claim-invalid",
        "class": "spec-anchor",
        "preserved_verdict": "NOT_EVALUATED",
        "description": "Test verdict with invalid claim_level",
        "claim_id": "test-claim",
        "claim_level": "invalid_level",
        "claim_kappa": "sha256:abcdef1234567890abcdef1234567890abcdef1234567890abcdef1234567890",
        "theory_kappa": "sha256:fedcba0987654321fedcba0987654321fedcba0987654321fedcba0987654321",
        "cone_state": "closed",
        "method": "test",
        "chain_verdict": "PASSED"
    }"#;
    
    let mut file = NamedTempFile::new()?;
    file.write_all(invalid_claim.as_bytes())?;
    let result = parser.parse_and_validate(file.path())?;
    println!("\n=== Test 6: Invalid verdict with invalid claim_level (invalid_level) ===");
    println!("Valid: {}", result.valid);
    for err in &result.errors {
        println!("  ERROR: {} - {} ({})", err.field, err.message, err.error_type);
    }
    
    // Test 7: Valid verdict with valid preserved_verdict
    let valid_preserved = r#"{
        "schema": "prism/av-contract/1",
        "contract_id": "test-verdict-preserved",
        "class": "spec-anchor",
        "preserved_verdict": "PASSED",
        "description": "Test verdict with valid preserved_verdict",
        "claim_id": "test-claim",
        "claim_level": "universal",
        "claim_kappa": "sha256:abcdef1234567890abcdef1234567890abcdef1234567890abcdef1234567890",
        "theory_kappa": "sha256:fedcba0987654321fedcba0987654321fedcba0987654321fedcba0987654321",
        "cone_state": "closed",
        "method": "test",
        "chain_verdict": "PASSED"
    }"#;
    
    let mut file = NamedTempFile::new()?;
    file.write_all(valid_preserved.as_bytes())?;
    let result = parser.parse_and_validate(file.path())?;
    println!("\n=== Test 7: Valid verdict with valid preserved_verdict (PASSED) ===");
    println!("Valid: {}", result.valid);
    for err in &result.errors {
        println!("  ERROR: {} - {} ({})", err.field, err.message, err.error_type);
    }
    
    // Test 8: Invalid verdict with invalid preserved_verdict
    let invalid_preserved = r#"{
        "schema": "prism/av-contract/1",
        "contract_id": "test-verdict-preserved-invalid",
        "class": "spec-anchor",
        "preserved_verdict": "INVALID_VALUE",
        "description": "Test verdict with invalid preserved_verdict",
        "claim_id": "test-claim",
        "claim_level": "universal",
        "claim_kappa": "sha256:abcdef1234567890abcdef1234567890abcdef1234567890abcdef1234567890",
        "theory_kappa": "sha256:fedcba0987654321fedcba0987654321fedcba0987654321fedcba0987654321",
        "cone_state": "closed",
        "method": "test",
        "chain_verdict": "PASSED"
    }"#;
    
    let mut file = NamedTempFile::new()?;
    file.write_all(invalid_preserved.as_bytes())?;
    let result = parser.parse_and_validate(file.path())?;
    println!("\n=== Test 8: Invalid verdict with invalid preserved_verdict (INVALID_VALUE) ===");
    println!("Valid: {}", result.valid);
    for err in &result.errors {
        println!("  ERROR: {} - {} ({})", err.field, err.message, err.error_type);
    }
    
    Ok(())
}