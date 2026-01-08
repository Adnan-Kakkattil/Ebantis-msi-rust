use std::path::PathBuf;
use std::env;

pub struct Config {
    pub program_files_path: PathBuf,
    pub program_data_path: PathBuf,
    pub exe_directory: PathBuf,
    pub utils_path: PathBuf,
    pub update_folder_path: PathBuf,
    pub users_folder: PathBuf,
    pub db_path: PathBuf,
    pub startup_folder: PathBuf,
    pub tenant_info_path: PathBuf,
    pub json_file_path: PathBuf,
    pub download_zip_path: PathBuf,
    
    // API URLs
    pub auth_api_url: String,
    pub branch_api_url: String,
    pub register_agent_url: String,
    pub onboard_url: String,
    pub download_api_url: String,
    pub installation_api_url: String,
    
    // Auth credentials
    pub auth_username: String,
    pub auth_password: String,
}

impl Clone for Config {
    fn clone(&self) -> Self {
        Self {
            program_files_path: self.program_files_path.clone(),
            program_data_path: self.program_data_path.clone(),
            exe_directory: self.exe_directory.clone(),
            utils_path: self.utils_path.clone(),
            update_folder_path: self.update_folder_path.clone(),
            users_folder: self.users_folder.clone(),
            db_path: self.db_path.clone(),
            startup_folder: self.startup_folder.clone(),
            tenant_info_path: self.tenant_info_path.clone(),
            json_file_path: self.json_file_path.clone(),
            download_zip_path: self.download_zip_path.clone(),
            auth_api_url: self.auth_api_url.clone(),
            branch_api_url: self.branch_api_url.clone(),
            register_agent_url: self.register_agent_url.clone(),
            onboard_url: self.onboard_url.clone(),
            download_api_url: self.download_api_url.clone(),
            installation_api_url: self.installation_api_url.clone(),
            auth_username: self.auth_username.clone(),
            auth_password: self.auth_password.clone(),
        }
    }
}

impl Config {
    pub fn new() -> Self {
        let program_files = env::var("ProgramFiles")
            .unwrap_or_else(|_| "C:\\Program Files".to_string());
        let program_data = env::var("ProgramData")
            .unwrap_or_else(|_| "C:\\ProgramData".to_string());
        
        let program_files_path = PathBuf::from(&program_files).join("EbantisV4");
        let program_data_path = PathBuf::from(&program_data).join("EbantisV4");
        
        let exe_directory = program_files_path.join("data").join("EbantisV4");
        let utils_path = exe_directory.join("utils");
        let update_folder_path = exe_directory.join("update");
        let users_folder = program_data_path.join("user_collection");
        
        let username = env::var("USERNAME").unwrap_or_else(|_| "default".to_string());
        let user_data_dir = users_folder.join(&username);
        let db_path = user_data_dir.join("tracking_system.db");
        
        let startup_folder = PathBuf::from(r"C:\ProgramData\Microsoft\Windows\Start Menu\Programs\StartUp");
        let tenant_info_path = program_data_path.join("tenant_info");
        let json_file_path = tenant_info_path.join("tenant_details.json");
        let download_zip_path = program_files_path.join("data").join("downloaded_version");
        
        Self {
            program_files_path,
            program_data_path,
            exe_directory,
            utils_path,
            update_folder_path,
            users_folder,
            db_path,
            startup_folder,
            tenant_info_path,
            json_file_path,
            download_zip_path,
            
            auth_api_url: "https://qaebantisv4service.thekosmoz.com/api/v1/users/auth/login".to_string(),
            branch_api_url: "https://qaebantisv4service.thekosmoz.com/api/v1/branches/branch".to_string(),
            register_agent_url: "https://ebantisapiv4.thekosmoz.com/register-agent".to_string(),
            onboard_url: "https://ebantisapiv4.thekosmoz.com/user_onboard/".to_string(),
            download_api_url: "https://qaebantisapiv4.thekosmoz.com/DownloadLatestversion".to_string(),
            installation_api_url: "https://qaebantisv4service.thekosmoz.com/api/v1/app-installations".to_string(),
            
            auth_username: "internalmanager@mail.com".to_string(),
            auth_password: "#@Admin&eu1".to_string(),
        }
    }
    
    pub fn ensure_directories(&self) -> std::io::Result<()> {
        let dirs = vec![
            &self.program_files_path,
            &self.program_data_path,
            &self.exe_directory,
            &self.utils_path,
            &self.update_folder_path,
            &self.users_folder,
            &self.tenant_info_path,
            &self.download_zip_path,
        ];
        
        for dir in dirs {
            fs::create_dir_all(dir)?;
        }
        
        // Create user-specific directory
        if let Some(user_dir) = self.db_path.parent() {
            fs::create_dir_all(user_dir)?;
        }
        
        Ok(())
    }
}

use std::fs;

