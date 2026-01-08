# Ebantis MSI Installer - Installation Guide

## Overview

This guide explains how to build and use the Rust-based MSI installer for Ebantis Agent.

## Quick Start

### 1. Build the Installer

```powershell
cd "Ebantis msi rust"
.\build.ps1
```

This will:
- Build the Rust project
- Create an MSI installer
- Output the MSI file

### 2. Rename MSI with Branch ID

After building, rename the MSI file to include the branch_id:

```
EbantisTrack_{branch_id}.msi
```

Example:
```
EbantisTrack_8b56528f-eedd-4d34-8250-a2b4a07763d4.msi
```

### 3. Distribute MSI

Upload the renamed MSI to your dashboard's download location. When users click "Download Agent", the dashboard should append the branch_id to the filename.

## Detailed Build Instructions

### Prerequisites Installation

1. **Install Rust**
   ```powershell
   # Download and run rustup-init.exe from https://rustup.rs/
   rustup-init.exe
   ```

2. **Install WiX Toolset**
   - Download from https://wixtoolset.org/releases/
   - Run the installer
   - Add to PATH (usually: `C:\Program Files (x86)\WiX Toolset v3.11\bin`)

3. **Verify Installation**
   ```powershell
   cargo --version
   candle.exe -?
   light.exe -?
   ```

### Manual Build Process

#### Step 1: Build Rust Project

```powershell
cargo build --release
```

Output: `target\release\ebantis_installer.exe`

#### Step 2: Create MSI with WiX

1. Navigate to wix directory:
   ```powershell
   cd wix
   ```

2. Compile WiX source:
   ```powershell
   candle.exe -out main.wixobj main.wxs
   ```

3. Link MSI (replace `{branch_id}` with actual UUID):
   ```powershell
   light.exe -out ..\EbantisTrack_{branch_id}.msi main.wixobj
   ```

#### Step 3: Test MSI

1. Right-click the MSI file
2. Select "Install" (requires admin)
3. Verify installation in:
   - `C:\Program Files\EbantisV4`
   - `C:\ProgramData\EbantisV4`

## Dashboard Integration

### Download Button Implementation

When implementing the "Download Agent" button in your dashboard:

```javascript
function downloadAgent(branchId) {
    const msiUrl = `/api/downloads/EbantisTrack_${branchId}.msi`;
    // Trigger download with the branch_id in filename
    window.location.href = msiUrl;
}
```

### Server-Side MSI Generation

Option 1: Pre-generate MSIs for each branch
- Generate MSI files with branch_id in filename
- Store in download directory
- Serve when requested

Option 2: Dynamic MSI Generation
- When download requested, generate MSI on-the-fly
- Include branch_id in filename
- Stream to client

## Installation Flow

When a user runs the MSI:

1. **MSI Installation** (Windows Installer)
   - Extracts files to Program Files
   - Runs custom actions

2. **Branch ID Extraction** (WiX Custom Action)
   - Extracts branch_id from MSI filename
   - Sets BRANCH_ID environment variable

3. **Rust Installer Execution**
   - Reads BRANCH_ID from environment
   - Fetches tenant info from API
   - Downloads and installs agent
   - Configures autostart

## Troubleshooting

### Build Issues

**Error: "cargo: command not found"**
- Install Rust using rustup-init.exe
- Restart terminal after installation

**Error: "candle: command not found"**
- Install WiX Toolset
- Add WiX bin directory to PATH
- Restart terminal

**Error: "Failed to compile"**
- Check Rust version: `rustc --version` (should be 1.70+)
- Update Rust: `rustup update`
- Clean build: `cargo clean && cargo build --release`

### Installation Issues

**Error: "Failed to extract branch_id"**
- Verify MSI filename format: `EbantisTrack_{branch_id}.msi`
- Check that branch_id is a valid UUID format
- Review WiX custom action logs

**Error: "Administrator privileges required"**
- MSI installers require admin by default
- Right-click → "Run as administrator"

**Error: "Internet connection required"**
- Most installation steps need internet
- Check firewall/network settings
- Verify API endpoints are accessible

### Runtime Issues

**Agent not starting**
- Check `C:\Program Files\EbantisV4\data\EbantisV4\` for executables
- Verify startup shortcuts in:
  `C:\ProgramData\Microsoft\Windows\Start Menu\Programs\StartUp`
- Check Windows Event Viewer for errors

**Database errors**
- Verify SQLite database at:
  `C:\ProgramData\EbantisV4\user_collection\{username}\tracking_system.db`
- Check file permissions

## Logs

Installation logs are written to:
```
C:\ProgramData\EbantisV4\Logs\Ebantis_setup_{YYYY-MM-DD}.log
```

Check these logs for detailed error information.

## Security Considerations

1. **Admin Privileges**: MSI requires admin (by design)
2. **Network Access**: Installer makes HTTPS requests to APIs
3. **File Permissions**: Creates files in Program Files and ProgramData
4. **Service Installation**: May install Wazuh Agent service

## Uninstallation

To uninstall:

1. Go to Windows Settings → Apps
2. Find "Ebantis Agent Installer"
3. Click "Uninstall"

Or use PowerShell:
```powershell
Get-WmiObject -Class Win32_Product | Where-Object { $_.Name -like "*Ebantis*" } | ForEach-Object { $_.Uninstall() }
```

## Support

For issues or questions:
1. Check logs in `C:\ProgramData\EbantisV4\Logs\`
2. Review this guide
3. Contact support with:
   - MSI filename
   - Branch ID
   - Error messages
   - Log files

