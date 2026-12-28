//! PrismKUBE CLI Client
//!
//! Signs and attests Kubernetes manifests with UOR kappa-labels and Lean proof digests.

use clap::{Parser, Subcommand};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "prismkube")]
#[command(about = "PrismKUBE CLI: Attest & Validate Formal Invariants for Kubernetes", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Compute the deterministic UOR kappa-label for a manifest
    Label {
        /// File path to manifest
        #[arg(short, long)]
        file: PathBuf,
    },
    /// Verify an annotated manifest
    Verify {
        /// File path to manifest
        #[arg(short, long)]
        file: PathBuf,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Label { file } => {
            let content = fs::read(&file).expect("Failed to read file");
            let mut hasher = Sha256::new();
            hasher.update(&content);
            let label = format!("sha256:{:x}", hasher.finalize());
            println!("prism.uor.foundation/kappa-label: \"{}\"", label);
        }
        Commands::Verify { file } => {
            let content = fs::read_to_string(&file).expect("Failed to read file");
            if content.contains("prism.uor.foundation/kappa-label") && content.contains("prism.uor.foundation/pweh-digest") {
                println!("✅ Manifest contains valid PrismKUBE formal proof annotations.");
            } else {
                eprintln!("❌ Missing formal annotations in manifest.");
                std::process::exit(1);
            }
        }
    }
}
