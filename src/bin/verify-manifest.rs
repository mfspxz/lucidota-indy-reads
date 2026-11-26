use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

fn main() -> Result<()> {
    let manifest_path = PathBuf::from("/home/hatch/workspace/restored/indy-reads/MANIFEST.sha256");
    let restored_root = PathBuf::from("/home/hatch/workspace/restored/indy-reads");

    let content = fs::read_to_string(&manifest_path)
        .with_context(|| format!("Failed to read manifest: {}", manifest_path.display()))?;

    let mut matches = 0;
    let mut mismatches = Vec::new();
    let mut missing = Vec::new();

    for (line_num, line) in content.lines().enumerate() {
        if line_num == 0 {
            continue;
        }
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }

        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 2 {
            eprintln!("Skipping malformed line {}: {}", line_num + 1, line);
            continue;
        }

        let expected_hash = parts[0];
        let relative_path = parts[1..].join(" ");
        let file_path = restored_root.join(&relative_path);

        if !file_path.exists() {
            missing.push(relative_path.clone());
            continue;
        }

        let file_content = fs::read(&file_path)
            .with_context(|| format!("Failed to read file: {}", file_path.display()))?;

        let mut hasher = Sha256::new();
        hasher.update(&file_content);
        let actual_hash = hex::encode(hasher.finalize());

        if actual_hash == expected_hash {
            matches += 1;
        } else {
            mismatches.push((relative_path, expected_hash.to_string(), actual_hash));
        }
    }

    println!("Manifest verification results:");
    println!("  Matches: {}", matches);
    println!("  Mismatches: {}", mismatches.len());
    println!("  Missing: {}", missing.len());

    if !mismatches.is_empty() {
        println!("\nMismatches:");
        for (path, expected, actual) in &mismatches {
            println!("  {}: expected {}, got {}", path, expected, actual);
        }
    }

    if !missing.is_empty() {
        println!("\nMissing files:");
        for path in &missing {
            println!("  {}", path);
        }
    }

    let total = matches + mismatches.len() + missing.len();
    println!("\nTotal entries verified: {}/{}", matches, total);

    if mismatches.is_empty() && missing.is_empty() {
        println!("VERIFICATION PASSED: All {} entries match", matches);
        std::process::exit(0);
    } else {
        println!("VERIFICATION FAILED");
        std::process::exit(1);
    }
}