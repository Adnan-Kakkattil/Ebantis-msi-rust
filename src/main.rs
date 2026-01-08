use std::env;
use std::path::{Path, PathBuf};
use std::fs;
use std::io::Write;
use log::{info, error, warn};
use regex::Regex;

mod config;
mod encryption;
mod api;
mod installation;
mod utils;

use config::Config;
use installation::Installer;

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    
    info!("=== Ebantis MSI Installer Started ===");
    
    // Extract branch_id from environment variable (set by MSI) or MSI filename
    let branch_id = std::env::var("BRANCH_ID")
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(|| extract_branch_id_from_msi_filename());
    
    if branch_id.is_none() {
        error!("Failed to extract branch_id from MSI filename. Expected format: EbantisTrack_{{branch_id}}.msi");
        error!("Alternatively, set BRANCH_ID environment variable.");
        std::process::exit(1);
    }
    
    let branch_id = branch_id.unwrap();
    info!("Extracted branch_id: {}", branch_id);
    
    // Initialize configuration
    let config = Config::new();
    
    // Create installer instance
    let installer = Installer::new(config, branch_id);
    
    // Run installation
    match installer.run() {
        Ok(_) => {
            info!("=== Installation completed successfully ===");
            std::process::exit(0);
        }
        Err(e) => {
            error!("Installation failed: {}", e);
            std::process::exit(1);
        }
    }
}

/// Extract branch_id from MSI filename
/// Expected format: EbantisTrack_{branch_id}.msi
fn extract_branch_id_from_msi_filename() -> Option<String> {
    // Get the MSI filename from command line arguments or environment
    // In MSI context, we can get it from INSTALLDIR or from the MSI file itself
    let args: Vec<String> = env::args().collect();
    
    // Try to get from command line arguments first
    for arg in &args {
        if arg.ends_with(".msi") {
            if let Some(branch_id) = extract_from_filename(arg) {
                return Some(branch_id);
            }
        }
    }
    
    // Try to get from environment variable (set by MSI custom action)
    if let Ok(branch_id) = env::var("BRANCH_ID") {
        if !branch_id.is_empty() {
            return Some(branch_id);
        }
    }
    
    // Try to get from MSI_FILENAME environment variable
    if let Ok(msi_path) = env::var("MSI_FILENAME") {
        if let Some(branch_id) = extract_from_filename(&msi_path) {
            return Some(branch_id);
        }
    }
    
    // Try to get from current executable path
    if let Ok(exe_path) = env::current_exe() {
        let exe_str = exe_path.to_string_lossy();
        if let Some(branch_id) = extract_from_filename(&exe_str) {
            return Some(branch_id);
        }
    }
    
    None
}

fn extract_from_filename(filename: &str) -> Option<String> {
    // Pattern: EbantisTrack_{branch_id}.msi or EbantisTrack_{branch_id}.exe
    let re = Regex::new(r"EbantisTrack_([a-fA-F0-9\-]+)\.(msi|exe)").ok()?;
    
    if let Some(caps) = re.captures(filename) {
        if let Some(branch_id) = caps.get(1) {
            return Some(branch_id.as_str().to_string());
        }
    }
    
    None
}
