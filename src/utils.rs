use std::process::Command;
use std::path::Path;
use log::{info, error, warn};
use winapi::shared::ntdef::HANDLE;

pub fn get_hostname() -> String {
    match hostname::get() {
        Ok(hostname) => hostname.to_string_lossy().to_string(),
        Err(_) => "unknown".to_string(),
    }
}

pub fn get_username() -> String {
    std::env::var("USERNAME").unwrap_or_else(|_| "unknown".to_string())
}

pub fn get_machine_id() -> String {
    // Try to get UUID from WMI
    let output = Command::new("wmic")
        .args(&["csproduct", "get", "uuid"])
        .output();
    
    if let Ok(output) = output {
        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            let line = line.trim();
            if !line.is_empty() && line.to_lowercase() != "uuid" {
                return line.to_string();
            }
        }
    }
    
    // Fallback: use MAC address hash
    use sha2::{Sha256, Digest};
    let mut hasher = Sha256::new();
    hasher.update(get_hostname().as_bytes());
    let hash = hasher.finalize();
    format!("{:x}", hash)[..32].to_string()
}

pub fn get_display_name() -> Option<String> {
    let output = Command::new("whoami")
        .args(&["/user"])
        .output()
        .ok()?;
    
    let stdout = String::from_utf8_lossy(&output.stdout);
    for line in stdout.lines() {
        let line = line.trim();
        if line.contains("\\") {
            if let Some(first_part) = line.split_whitespace().next() {
                if let Some(username) = first_part.split("\\").last() {
                    return Some(username.to_string());
                }
            }
        }
    }
    None
}

pub fn get_upn() -> Option<String> {
    let output = Command::new("whoami")
        .args(&["/upn"])
        .output()
        .ok()?;
    
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if stdout.contains("@") {
        Some(stdout)
    } else {
        None
    }
}

pub fn is_admin() -> bool {
    use winapi::um::securitybaseapi::{OpenProcessToken, GetTokenInformation};
    use winapi::um::winnt::{TOKEN_QUERY, TokenElevation};
    use winapi::um::processthreadsapi::GetCurrentProcess;
    use winapi::um::handleapi::CloseHandle;
    use std::ptr;
    
    unsafe {
        let mut token: HANDLE = ptr::null_mut();
        let process = GetCurrentProcess();
        
        if OpenProcessToken(process, TOKEN_QUERY, &mut token) != 0 {
            let mut elevation: u32 = 0;
            let mut size: u32 = 0;
            
            if GetTokenInformation(
                token,
                TokenElevation,
                &mut elevation as *mut _ as *mut _,
                std::mem::size_of::<u32>() as u32,
                &mut size,
            ) == 0 {
                CloseHandle(token);
                return false;
            }
            
            CloseHandle(token);
            elevation != 0
        } else {
            false
        }
    }
}

pub fn check_internet_connection() -> bool {
    use std::net::TcpStream;
    use std::time::Duration;
    
    match TcpStream::connect_timeout(
        &"1.1.1.1:53".parse().unwrap(),
        Duration::from_secs(5),
    ) {
        Ok(_) => {
            info!("Internet connection is available.");
            true
        }
        Err(_) => {
            warn!("Internet connection check failed.");
            false
        }
    }
}

pub fn terminate_process(process_name: &str) -> bool {
    use winapi::um::tlhelp32::{CreateToolhelp32Snapshot, Process32First, Process32Next, PROCESSENTRY32, TH32CS_SNAPPROCESS};
    use winapi::um::processthreadsapi::{OpenProcess, TerminateProcess};
    use winapi::um::winnt::PROCESS_TERMINATE;
    use winapi::um::handleapi::CloseHandle;
    use std::ptr;
    
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == winapi::um::handleapi::INVALID_HANDLE_VALUE {
            return false;
        }
        
        let mut entry: PROCESSENTRY32 = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32>() as u32;
        
        if Process32First(snapshot, &mut entry) != 0 {
            loop {
                let name = std::ffi::CStr::from_ptr(entry.szExeFile.as_ptr() as *const i8)
                    .to_string_lossy()
                    .to_string();
                
                if name.to_lowercase() == process_name.to_lowercase() {
                    let process = OpenProcess(PROCESS_TERMINATE, 0, entry.th32ProcessID);
                    if !process.is_null() {
                        TerminateProcess(process, 1);
                        CloseHandle(process);
                        info!("Terminated process: {}", process_name);
                    }
                }
                
                if Process32Next(snapshot, &mut entry) == 0 {
                    break;
                }
            }
        }
        
        CloseHandle(snapshot);
    }
    
    true
}

pub fn extract_zip(zip_path: &Path, extract_to: &Path) -> Result<(), String> {
    use std::fs::File;
    use zip::ZipArchive;
    
    let file = File::open(zip_path)
        .map_err(|e| format!("Failed to open ZIP file: {}", e))?;
    
    let mut archive = ZipArchive::new(file)
        .map_err(|e| format!("Failed to read ZIP archive: {}", e))?;
    
    std::fs::create_dir_all(extract_to)
        .map_err(|e| format!("Failed to create extract directory: {}", e))?;
    
    for i in 0..archive.len() {
        let mut file = archive.by_index(i)
            .map_err(|e| format!("Failed to read file {} from ZIP: {}", i, e))?;
        
        let outpath = extract_to.join(file.name());
        
        if file.is_dir() {
            std::fs::create_dir_all(&outpath)
                .map_err(|e| format!("Failed to create directory: {}", e))?;
        } else {
            if let Some(p) = outpath.parent() {
                std::fs::create_dir_all(p)
                    .map_err(|e| format!("Failed to create parent directory: {}", e))?;
            }
            
            let mut outfile = File::create(&outpath)
                .map_err(|e| format!("Failed to create file: {}", e))?;
            
            std::io::copy(&mut file, &mut outfile)
                .map_err(|e| format!("Failed to extract file: {}", e))?;
        }
    }
    
    info!("ZIP file extracted successfully.");
    Ok(())
}

