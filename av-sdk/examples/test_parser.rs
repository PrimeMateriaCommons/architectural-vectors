use av_sdk::av_parser::ContractParser;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut parser = ContractParser::new();
    
    // Load schema from apps/.av/contracts/
    parser.load_schemas_from_dir("/run/media/multiplic/AGI/archi-vectors/apps/.av/contracts/")?;
    
    println!("Loaded schemas: {:?}", parser.get_schema_ids());
    
    // Test document.av
    let result = parser.parse_and_validate("/run/media/multiplic/AGI/archi-vectors/apps/.av/contracts/document.av")?;
    println!("\n=== document.av ===");
    println!("Valid: {}", result.valid);
    for err in &result.errors {
        println!("  ERROR: {} - {} ({})", err.field, err.message, err.error_type);
    }
    for warn in &result.warnings {
        println!("  WARN: {}", warn);
    }
    
    // Test verdict.av
    let result = parser.parse_and_validate("/run/media/multiplic/AGI/archi-vectors/apps/.av/contracts/verdict.av")?;
    println!("\n=== verdict.av ===");
    println!("Valid: {}", result.valid);
    for err in &result.errors {
        println!("  ERROR: {} - {} ({})", err.field, err.message, err.error_type);
    }
    for warn in &result.warnings {
        println!("  WARN: {}", warn);
    }
    
    // Test phase-mirror.av
    println!("\n=== Testing phase-mirror.av ===");
    match parser.parse_and_validate("/run/media/multiplic/AGI/archi-vectors/assets/phase-mirror/phase-mirror.av") {
        Ok(result) => {
            println!("Valid: {}", result.valid);
            for err in &result.errors {
                println!("  ERROR: {} - {} ({})", err.field, err.message, err.error_type);
            }
            for warn in &result.warnings {
                println!("  WARN: {}", warn);
            }
        }
        Err(e) => {
            println!("ERROR parsing: {:?}", e);
        }
    }
    
    // Test spectral-operator.av
    println!("\n=== Testing spectral-operator.av ===");
    match parser.parse_and_validate("/run/media/multiplic/AGI/archi-vectors/assets/spectral-operator/spectral-operator.av") {
        Ok(result) => {
            println!("Valid: {}", result.valid);
            for err in &result.errors {
                println!("  ERROR: {} - {} ({})", err.field, err.message, err.error_type);
            }
            for warn in &result.warnings {
                println!("  WARN: {}", warn);
            }
        }
        Err(e) => {
            println!("ERROR parsing: {:?}", e);
        }
    }
    
    // Test some apps/.av contracts
    let test_contracts = vec![
        "/run/media/multiplic/AGI/archi-vectors/apps/.av/contracts/attestation.av",
        "/run/media/multiplic/AGI/archi-vectors/apps/.av/contracts/governance.av",
        "/run/media/multiplic/AGI/archi-vectors/apps/.av/contracts/branch-protection.av",
    ];
    
    for contract_path in test_contracts {
        println!("\n=== Testing {} ===", contract_path);
        match parser.parse_and_validate(contract_path) {
            Ok(result) => {
                println!("Valid: {}", result.valid);
                for err in &result.errors {
                    println!("  ERROR: {} - {} ({})", err.field, err.message, err.error_type);
                }
                for warn in &result.warnings {
                    println!("  WARN: {}", warn);
                }
            }
            Err(e) => {
                println!("ERROR parsing: {:?}", e);
            }
        }
    }
    
    Ok(())
}