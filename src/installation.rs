use std::path::PathBuf;
use std::fs;
use std::io::Write;
use serde_json::json;
use log::{info, error, warn};

use crate::config::Config;
use crate::api::ApiClient;
use crate::utils;
use std::clone::Clone;

pub struct Installer {
    config: Config,
    branch_id: String,
}

impl Installer {
    pub fn new(config: Config, branch_id: String) -> Self {
        Self { config, branch_id }
    }
    
    pub fn run(&self) -> Result<(), String> {
        info!("=== Starting Installation Process ===");
        
        // Check admin privileges
        if !utils::is_admin() {
            return Err("Administrator privileges required. Please run as administrator.".to_string());
        }
        
        // Check internet connection
        if !utils::check_internet_connection() {
            warn!("No internet connection detected. Some features may not work.");
        }
        
        // Ensure directories exist
        self.config.ensure_directories()
            .map_err(|e| format!("Failed to create directories: {}", e))?;
        
        // Initialize API client
        let mut api_client = ApiClient::new(self.config.clone());
        
        // Step 1: Get tenant info by branch_id
        info!("Step 1: Fetching tenant information...");
        let branch_info = api_client.get_tenant_info_by_branch_id(&self.branch_id)?;
        
        // Save tenant info to JSON
        self.save_tenant_info(&branch_info)?;
        
        // Step 2: Get machine and user info
        let hostname = utils::get_hostname();
        let machine_id = utils::get_machine_id();
        let username = utils::get_username();
        let display_name = utils::get_display_name().unwrap_or_else(|| username.clone());
        let email = utils::get_upn().unwrap_or_else(|| "".to_string());
        
        info!("Machine ID: {}, Hostname: {}, User: {}", machine_id, hostname, username);
        
        // Step 3: Register agent
        info!("Step 2: Registering agent...");
        let _register_result = api_client.register_agent(&self.branch_id, &hostname, &machine_id)?;
        
        // Step 4: Get credentials (we'll need tenant name for this)
        // For now, we'll skip this as it requires tenant name lookup
        // This can be added later if needed
        
        // Step 5: Download agent package
        info!("Step 3: Downloading agent package...");
        let download_path = self.config.download_zip_path.join("Ebantisv4.zip");
        api_client.download_agent_package(&download_path)?;
        
        // Step 6: Extract agent package
        info!("Step 4: Extracting agent package...");
        let extract_path = self.config.program_files_path.join("data");
        utils::extract_zip(&download_path, &extract_path)?;
        
        // Cleanup downloaded ZIP
        if download_path.exists() {
            fs::remove_file(&download_path)
                .map_err(|e| format!("Failed to remove download file: {}", e))?;
        }
        
        // Step 7: Install Wazuh Agent (optional)
        info!("Step 5: Installing Wazuh Agent...");
        if let Err(e) = self.install_wazuh_agent() {
            warn!("Wazuh Agent installation failed: {}. Continuing...", e);
        }
        
        // Step 8: Setup SQLite database
        info!("Step 6: Setting up database...");
        self.setup_database()?;
        
        // Step 9: Configure autostart
        info!("Step 7: Configuring autostart...");
        self.configure_autostart()?;
        
        // Step 10: Save installation data
        info!("Step 8: Saving installation data...");
        api_client.save_installation_data(
            &self.branch_id,
            &branch_info.tenant_unique_id,
            &hostname,
            true,  // is_downloaded
            true,  // is_installed
            "installed",
            None,  // version_id
            &display_name,
            &email,
        )?;
        
        info!("=== Installation completed successfully ===");
        Ok(())
    }
    
    fn save_tenant_info(&self, branch_info: &crate::api::BranchInfo) -> Result<(), String> {
        let tenant_data = json!({
            "tenant_id": branch_info.tenant_unique_id,
            "company_id": branch_info.company_unique_id,
            "branch_id": self.branch_id
        });
        
        let json_str = serde_json::to_string_pretty(&tenant_data)
            .map_err(|e| format!("Failed to serialize tenant info: {}", e))?;
        
        fs::write(&self.config.json_file_path, json_str)
            .map_err(|e| format!("Failed to save tenant info: {}", e))?;
        
        info!("Tenant info saved to: {:?}", self.config.json_file_path);
        Ok(())
    }
    
    fn install_wazuh_agent(&self) -> Result<(), String> {
        use std::process::Command;
        use std::path::Path;
        
        let wazuh_url = "https://packages.wazuh.com/4.x/windows/wazuh-agent-4.14.0-1.msi";
        let temp_dir = std::env::temp_dir();
        let msi_path = temp_dir.join("wazuh-agent.msi");
        
        info!("Downloading Wazuh Agent MSI...");
        
        // Download using PowerShell
        let download_cmd = format!(
            "Invoke-WebRequest -Uri \"{}\" -OutFile \"{}\"",
            wazuh_url,
            msi_path.to_string_lossy()
        );
        
        let output = Command::new("powershell")
            .args(&["-ExecutionPolicy", "Bypass", "-Command", &download_cmd])
            .output()
            .map_err(|e| format!("Failed to download Wazuh MSI: {}", e))?;
        
        if !output.status.success() {
            return Err("Wazuh MSI download failed".to_string());
        }
        
        if !msi_path.exists() {
            return Err("Wazuh MSI file not found after download".to_string());
        }
        
        info!("Installing Wazuh Agent MSI...");
        
        let hostname = utils::get_hostname();
        let install_cmd = Command::new("msiexec.exe")
            .args(&[
                "/i",
                msi_path.to_string_lossy().as_ref(),
                "/qn",
                &format!("WAZUH_MANAGER=135.235.18.31"),
                &format!("WAZUH_AGENT_GROUP=default,Windows"),
                &format!("WAZUH_AGENT_NAME={}", hostname),
            ])
            .output()
            .map_err(|e| format!("Failed to install Wazuh MSI: {}", e))?;
        
        // Cleanup
        if msi_path.exists() {
            let _ = fs::remove_file(&msi_path);
        }
        
        if !install_cmd.status.success() && install_cmd.status.code() != Some(3010) {
            return Err(format!("Wazuh installation failed with code: {:?}", install_cmd.status.code()));
        }
        
        // Start Wazuh service
        info!("Starting Wazuh service...");
        let _ = Command::new("NET")
            .args(&["START", "WazuhSvc"])
            .output();
        
        info!("Wazuh Agent installed successfully.");
        Ok(())
    }
    
    fn setup_database(&self) -> Result<(), String> {
        use rusqlite::{Connection, Result as SqlResult};
        
        let conn = Connection::open(&self.config.db_path)
            .map_err(|e| format!("Failed to open database: {}", e))?;
        
        conn.execute(
            "CREATE TABLE IF NOT EXISTS api_data (
                id TEXT PRIMARY KEY,
                data TEXT
            )",
            [],
        )
        .map_err(|e| format!("Failed to create table: {}", e))?;
        
        info!("Database setup completed.");
        Ok(())
    }
    
    fn configure_autostart(&self) -> Result<(), String> {
        use winapi::um::combaseapi::{CoInitialize, CoUninitialize, CoCreateInstance};
        use winapi::um::shlobj::{CLSID_ShellLink, IID_IShellLinkW};
        use winapi::um::objbase::{CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED};
        use winapi::Interface;
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use std::ptr;
        
        // Terminate existing processes
        utils::terminate_process("EbantisV4.exe");
        utils::terminate_process("AutoUpdationService.exe");
        
        std::thread::sleep(std::time::Duration::from_secs(2));
        
        let ebantis_exe = self.config.exe_directory.join("EbantisV4.exe");
        let autoupdate_exe = self.config.exe_directory.join("AutoUpdationService.exe");
        
        if !ebantis_exe.exists() || !autoupdate_exe.exists() {
            warn!("Ebantis executables not found. Skipping autostart configuration.");
            return Ok(());
        }
        
        // Create shortcuts using PowerShell (simpler approach)
        self.create_startup_shortcut_powershell(&ebantis_exe, "EbantisV4.lnk")?;
        self.create_startup_shortcut_powershell(&autoupdate_exe, "AutoUpdationService.lnk")?;
        
        // Start the executables
        std::process::Command::new(&ebantis_exe)
            .spawn()
            .map_err(|e| format!("Failed to start EbantisV4.exe: {}", e))?;
        
        std::process::Command::new(&autoupdate_exe)
            .spawn()
            .map_err(|e| format!("Failed to start AutoUpdationService.exe: {}", e))?;
        
        info!("Autostart configured successfully.");
        Ok(())
    }
    
    fn create_startup_shortcut_powershell(&self, target: &PathBuf, shortcut_name: &str) -> Result<(), String> {
        use std::process::Command;
        
        let shortcut_path = self.config.startup_folder.join(shortcut_name);
        let target_str = target.to_string_lossy();
        let shortcut_str = shortcut_path.to_string_lossy();
        let working_dir = target.parent()
            .and_then(|p| p.to_str())
            .unwrap_or("");
        
        let ps_script = format!(
            r#"
            $WshShell = New-Object -ComObject WScript.Shell
            $Shortcut = $WshShell.CreateShortcut('{}')
            $Shortcut.TargetPath = '{}'
            $Shortcut.WorkingDirectory = '{}'
            $Shortcut.Save()
            "#,
            shortcut_str, target_str, working_dir
        );
        
        let output = Command::new("powershell")
            .args(&["-ExecutionPolicy", "Bypass", "-Command", &ps_script])
            .output()
            .map_err(|e| format!("Failed to create shortcut: {}", e))?;
        
        if !output.status.success() {
            let error = String::from_utf8_lossy(&output.stderr);
            return Err(format!("Shortcut creation failed: {}", error));
        }
        
        Ok(())
    }
}

