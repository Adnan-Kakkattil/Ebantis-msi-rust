use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::HashMap;
use log::{info, error, warn};

use crate::config::Config;
use crate::encryption::Encryption;
use std::clone::Clone;

#[derive(Debug, Serialize, Deserialize)]
pub struct AuthResponse {
    #[serde(rename = "accessToken")]
    pub access_token: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BranchInfo {
    #[serde(rename = "tenantUniqueId")]
    pub tenant_unique_id: String,
    #[serde(rename = "companyUniqueId")]
    pub company_unique_id: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CredentialResponse {
    #[serde(rename = "obfuscatedEncryptedData")]
    pub obfuscated_encrypted_data: String,
}

pub struct ApiClient {
    config: Config,
    auth_token: Option<String>,
}

impl ApiClient {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            auth_token: None,
        }
    }
    
    /// Authenticate and get access token
    pub fn get_auth_token(&mut self) -> Result<String, String> {
        if let Some(ref token) = self.auth_token {
            return Ok(token.clone());
        }
        
        info!("Authenticating to get access token...");
        
        let client = reqwest::blocking::Client::builder()
            .danger_accept_invalid_certs(true)
            .build()
            .map_err(|e| format!("Failed to create HTTP client: {}", e))?;
        
        let payload = json!({
            "userName": self.config.auth_username,
            "password": self.config.auth_password
        });
        
        let response = client
            .post(&self.config.auth_api_url)
            .json(&payload)
            .send()
            .map_err(|e| format!("Auth request failed: {}", e))?;
        
        if !response.status().is_success() {
            return Err(format!("Auth failed with status: {}", response.status()));
        }
        
        let auth_data: AuthResponse = response.json()
            .map_err(|e| format!("Failed to parse auth response: {}", e))?;
        
        self.auth_token = Some(auth_data.access_token.clone());
        info!("Access token obtained successfully.");
        
        Ok(auth_data.access_token)
    }
    
    /// Get tenant info by branch_id
    pub fn get_tenant_info_by_branch_id(&mut self, branch_id: &str) -> Result<BranchInfo, String> {
        let token = self.get_auth_token()?;
        
        let url = format!("{}/{}", self.config.branch_api_url, branch_id);
        info!("Fetching tenant info from API for branch_id: {}", branch_id);
        
        let client = reqwest::blocking::Client::builder()
            .danger_accept_invalid_certs(true)
            .build()
            .map_err(|e| format!("Failed to create HTTP client: {}", e))?;
        
        let response = client
            .get(&url)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .map_err(|e| format!("API request failed: {}", e))?;
        
        if !response.status().is_success() {
            return Err(format!("API request failed with status: {}", response.status()));
        }
        
        let branch_info: BranchInfo = response.json()
            .map_err(|e| format!("Failed to parse branch info: {}", e))?;
        
        info!("Retrieved tenant info - tenant_id: {}, company_id: {}, branch_id: {}", 
              branch_info.tenant_unique_id, branch_info.company_unique_id, branch_id);
        
        Ok(branch_info)
    }
    
    /// Register agent
    pub fn register_agent(&mut self, branch_id: &str, hostname: &str, machine_id: &str) -> Result<HashMap<String, serde_json::Value>, String> {
        let token = self.get_auth_token()?;
        
        info!("Registering agent for branch_id: {}", branch_id);
        
        let client = reqwest::blocking::Client::builder()
            .danger_accept_invalid_certs(true)
            .build()
            .map_err(|e| format!("Failed to create HTTP client: {}", e))?;
        
        let payload = json!({
            "branchUniqueId": branch_id,
            "hostName": hostname,
            "machineId": machine_id
        });
        
        let response = client
            .post(&self.config.register_agent_url)
            .header("Authorization", format!("Bearer {}", token))
            .json(&payload)
            .send()
            .map_err(|e| format!("Register agent request failed: {}", e))?;
        
        if !response.status().is_success() {
            return Err(format!("Register agent failed with status: {}", response.status()));
        }
        
        let result: HashMap<String, serde_json::Value> = response.json()
            .map_err(|e| format!("Failed to parse register response: {}", e))?;
        
        info!("Agent registered successfully.");
        Ok(result)
    }
    
    /// Get credentials from API
    pub fn get_credentials(&mut self, tenant_name: &str) -> Result<HashMap<String, String>, String> {
        info!("Fetching credentials from API for tenant: {}", tenant_name);
        
        let client = reqwest::blocking::Client::builder()
            .danger_accept_invalid_certs(true)
            .build()
            .map_err(|e| format!("Failed to create HTTP client: {}", e))?;
        
        let url = format!("https://ebantistrackapi.metlone.com/api/v1/Connection/GetAllConnections?tenant={}", tenant_name);
        
        let response = client
            .get(&url)
            .header("IsInternalCall", "true")
            .header("ClientId", "EbantisTrack")
            .send()
            .map_err(|e| format!("Credentials request failed: {}", e))?;
        
        if !response.status().is_success() {
            return Err(format!("Credentials request failed with status: {}", response.status()));
        }
        
        let cred_response: CredentialResponse = response.json()
            .map_err(|e| format!("Failed to parse credentials response: {}", e))?;
        
        // Decrypt the credentials
        let decrypted = Encryption::decrypt_response(&cred_response.obfuscated_encrypted_data)?;
        let cred_data: HashMap<String, String> = serde_json::from_str(&decrypted)
            .map_err(|e| format!("Failed to parse decrypted credentials: {}", e))?;
        
        info!("Credentials successfully decrypted.");
        Ok(cred_data)
    }
    
    /// Download agent package
    pub fn download_agent_package(&self, download_path: &std::path::Path) -> Result<(), String> {
        info!("Downloading agent package from: {}", self.config.download_api_url);
        
        let client = reqwest::blocking::Client::builder()
            .danger_accept_invalid_certs(true)
            .timeout(std::time::Duration::from_secs(600))
            .build()
            .map_err(|e| format!("Failed to create HTTP client: {}", e))?;
        
        let mut response = client
            .post(&self.config.download_api_url)
            .header("Content-Type", "application/json")
            .header("IsInternalCall", "true")
            .header("ClientId", "EbantisTrack")
            .send()
            .map_err(|e| format!("Download request failed: {}", e))?;
        
        if !response.status().is_success() {
            return Err(format!("Download failed with status: {}", response.status()));
        }
        
        // Ensure parent directory exists
        if let Some(parent) = download_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create download directory: {}", e))?;
        }
        
        let mut file = std::fs::File::create(download_path)
            .map_err(|e| format!("Failed to create download file: {}", e))?;
        
        std::io::copy(&mut response, &mut file)
            .map_err(|e| format!("Failed to write download file: {}", e))?;
        
        info!("Agent package downloaded successfully.");
        Ok(())
    }
    
    /// Save installation data
    pub fn save_installation_data(&mut self, branch_id: &str, tenant_id: &str, hostname: &str, 
                                  is_downloaded: bool, is_installed: bool, status: &str,
                                  version_id: Option<String>, user_name: &str, email: &str) -> Result<(), String> {
        let token = self.get_auth_token()?;
        
        let payload = json!({
            "branchUniqueId": branch_id,
            "tenantUniqueId": tenant_id,
            "hostName": hostname,
            "installedOn": chrono::Utc::now().to_rfc3339(),
            "isDownloaded": is_downloaded,
            "isInstalled": is_installed,
            "versionId": version_id,
            "status": status,
            "userName": user_name,
            "userExternalId": 0,
            "email": email
        });
        
        let client = reqwest::blocking::Client::builder()
            .danger_accept_invalid_certs(true)
            .build()
            .map_err(|e| format!("Failed to create HTTP client: {}", e))?;
        
        let response = client
            .post(&self.config.installation_api_url)
            .header("Authorization", format!("Bearer {}", token))
            .json(&payload)
            .send()
            .map_err(|e| format!("Installation data request failed: {}", e))?;
        
        if !response.status().is_success() {
            return Err(format!("Save installation data failed with status: {}", response.status()));
        }
        
        info!("Installation data saved successfully.");
        Ok(())
    }
}

