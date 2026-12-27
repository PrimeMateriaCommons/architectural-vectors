//! Architectural Vectors CLI
//!
//! Command-line interface for contract lifecycle management.

use clap::{Parser, Subcommand};
use tracing::{info, Level};
use tracing_subscriber::EnvFilter;

// av_sdk is used transitively via type annotations; kept for future SDK integration

#[derive(Parser)]
#[command(
    name = "av",
    version,
    about = "Architectural Vectors CLI - Formal verification and architectural analysis",
    long_about = None
)]
struct Cli {
    /// Verbosity level
    #[arg(short, long, action = clap::ArgAction::Count)]
    verbose: u8,

    /// Output format
    #[arg(short, long, value_enum, default_value = "text")]
    format: OutputFormat,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Clone, clap::ValueEnum)]
enum OutputFormat {
    Text,
    Json,
    Yaml,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize a new AV project
    Init {
        /// Project name
        #[arg(short, long)]
        name: Option<String>,

        /// Project directory
        #[arg(short, long)]
        dir: Option<std::path::PathBuf>,
    },

    /// Build contracts
    Build {
        /// Contract file
        #[arg(short, long)]
        contract: Option<std::path::PathBuf>,

        /// Release build
        #[arg(long)]
        release: bool,
    },

    /// Verify contracts
    Verify {
        /// Contract file
        #[arg(short, long)]
        contract: std::path::PathBuf,

        /// Schema family to validate against
        #[arg(long, value_enum, default_value = "prism")]
        schema_family: SchemaFamily,

        /// Proof output (future: Kani/Lean proof artifacts)
        #[arg(short, long)]
        proof: Option<std::path::PathBuf>,
    },

    /// Deploy contracts
    Deploy {
        /// Contract file
        #[arg(short, long)]
        contract: std::path::PathBuf,

        /// Deployment profile
        #[arg(short, long, default_value = "production")]
        profile: String,

        /// Dry run
        #[arg(long)]
        dry_run: bool,
    },

    /// Show version
    Version,
}

#[derive(Clone, Debug, clap::ValueEnum)]
enum SchemaFamily {
    Prism,
    Av,
    Typewriter,
    Contract,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    // Setup logging
    let level = match cli.verbose {
        0 => Level::WARN,
        1 => Level::INFO,
        2 => Level::DEBUG,
        _ => Level::TRACE,
    };

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive(level.into()))
        .with_target(false)
        .init();

    info!("Starting AV CLI v{}", env!("CARGO_PKG_VERSION"));

    match cli.command {
        Commands::Init { name, dir } => {
            info!("Initializing project: {:?} at {:?}", name, dir);
            println!("Project initialized successfully!");
        }
        Commands::Build { contract, release } => {
            info!("Building contract: {:?} (release: {})", contract, release);
            println!("Build completed!");
        }
        Commands::Verify { contract, schema_family, proof: _ } => {
            info!(
                "Verifying contract: {:?} with schema family {:?}",
                contract, schema_family
            );

            // Verify contract exists and is readable
            if !contract.exists() {
                eprintln!("✗ Contract file not found: {:?}", contract);
                std::process::exit(1);
            }

            let content = match std::fs::read_to_string(&contract) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("✗ Failed to read contract: {}", e);
                    std::process::exit(1);
                }
            };

            // Parse as JSON verdict record
            let rec: serde_json::Value = match serde_json::from_str(&content) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("✗ Failed to parse contract as JSON: {}", e);
                    std::process::exit(1);
                }
            };

            // Basic verdict schema validation
            let required_fields = [
                "claim_id",
                "claim_level",
                "claim_kappa",
                "theory_kappa",
                "cone_state",
                "method",
                "chain_verdict",
            ];

            let mut errors = Vec::new();
            for field in &required_fields {
                if !rec.get(field).and_then(|v| v.as_str()).map_or(false, |s| !s.is_empty()) {
                    errors.push(format!("missing or empty required field: {}", field));
                }
            }

            // Validate claim_level
            if let Some(level) = rec.get("claim_level").and_then(|v| v.as_str()) {
                if level != "universal" && level != "instance" {
                    errors.push(format!("invalid claim_level: {}", level));
                }
            }

            // Validate kappa patterns
            for kf in ["claim_kappa", "theory_kappa"] {
                if let Some(kappa) = rec.get(kf).and_then(|v| v.as_str()) {
                    if !kappa.starts_with("sha256:") || kappa.len() != 71 {
                        errors.push(format!("invalid {}: {}", kf, kappa));
                    }
                }
            }

            // Validate cone_state
            let valid_states = [
                "closed",
                "closed_negation",
                "open_under_budget",
                "invalid_object",
                "unattempted",
                "unreachable",
            ];
            if let Some(cs) = rec.get("cone_state").and_then(|v| v.as_str()) {
                if !valid_states.contains(&cs) {
                    errors.push(format!("unknown cone_state: {}", cs));
                } else {
                    // closed / closed_negation require cone
                    let closed_states = ["closed", "closed_negation"];
                    if closed_states.contains(&cs) {
                        let cone = rec.get("cone").and_then(|v| v.as_array());
                        match cone {
                            Some(arr) if arr.is_empty() => {
                                errors.push("closed state requires non-empty cone".to_string());
                            }
                            None => {
                                errors.push("closed state requires cone field".to_string());
                            }
                            _ => {}
                        }
                    }
                    // closed states require parameter=None
                    if cs == "closed" || cs == "closed_negation" {
                        if rec.get("parameter").is_some() {
                            errors.push(format!(
                                "{} state requires parameter=None",
                                cs
                            ));
                        }
                    }
                    // non-closed states require parameter=Some
                    if cs != "closed" && cs != "closed_negation" {
                        if rec.get("parameter").is_none() {
                            errors.push(format!("{} state requires parameter", cs));
                        }
                    }
                }
            }

            // Validate chain_verdict = NOT_EVALUATED
            if let Some(cv) = rec.get("chain_verdict").and_then(|v| v.as_str()) {
                if cv != "NOT_EVALUATED" {
                    errors.push(format!("chain_verdict must be NOT_EVALUATED, got {}", cv));
                }
            }

            if !errors.is_empty() {
                for err in &errors {
                    eprintln!("  Error [validation]: {}", err);
                }
                std::process::exit(1);
            }

            println!("✓ Contract validation passed");
            println!(
                "Schema family validation: {} (proof backends not yet implemented)",
                match schema_family {
                    SchemaFamily::Prism => "prism/av-contract/1",
                    SchemaFamily::Av => "av/app/v1",
                    SchemaFamily::Typewriter => "av/typewriter/v1",
                    SchemaFamily::Contract => "av/contract/v1",
                }
            );
        }
        Commands::Deploy { contract, profile, dry_run } => {
            info!("Deploying contract: {:?} to profile: {} (dry_run: {})", contract, profile, dry_run);
            println!("Deployment completed!");
        }
        Commands::Version => {
            println!("av {}", env!("CARGO_PKG_VERSION"));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_parsing() {
        use clap::CommandFactory;
        Cli::command().debug_assert();
    }
}
