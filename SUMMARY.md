# Ebantis MSI Installer - Project Summary

## What Was Created

A complete Rust-based MSI installer that replicates the Python installer workflow, with automatic branch_id extraction from the MSI filename.

## Key Features

✅ **Branch ID Auto-Extraction**: Extracts branch_id from MSI filename (`EbantisTrack_{branch_id}.msi`)  
✅ **Same Installation Flow**: Follows exact Python installer workflow  
✅ **MSI Package**: Proper Windows Installer package  
✅ **Rust Implementation**: Fast, compiled binary  
✅ **WiX Integration**: Uses WiX Toolset for MSI creation  

## Project Structure

```
Ebantis msi rust/
├── src/
│   ├── main.rs          # Entry point, extracts branch_id
│   ├── config.rs        # Configuration (paths, API URLs)
│   ├── encryption.rs    # AES decryption (matches Python)
│   ├── api.rs           # HTTP client for all API calls
│   ├── installation.rs  # Main installation logic
│   ├── utils.rs         # Utilities (hostname, machine_id, etc.)
│   └── lib.rs           # Library module
├── wix/
│   ├── main.wxs         # WiX installer configuration
│   └── README.md        # WiX documentation
├── Cargo.toml          # Rust dependencies
├── build.ps1          # Build script
├── README.md          # Main documentation
├── INSTALLATION_GUIDE.md  # Detailed installation guide
└── SUMMARY.md         # This file
```

## Installation Workflow

1. **MSI Execution**: User runs `EbantisTrack_{branch_id}.msi`
2. **Branch ID Extraction**: WiX custom action extracts branch_id from filename
3. **File Installation**: MSI installs Rust executable to Program Files
4. **Rust Installer Runs**: Executable reads BRANCH_ID from environment
5. **API Communication**: Fetches tenant info, registers agent
6. **Agent Download**: Downloads and extracts agent package
7. **Wazuh Installation**: Installs security monitoring agent
8. **Database Setup**: Creates SQLite database
9. **Autostart Configuration**: Adds Windows startup shortcuts
10. **Completion**: Saves installation status to API

## How Branch ID Works

### MSI Filename Format
```
EbantisTrack_{branch_id}.msi
```

Example:
```
EbantisTrack_8b56528f-eedd-4d34-8250-a2b4a07763d4.msi
```

### Extraction Process

1. **WiX Custom Action** (VBScript) extracts branch_id from MSI filename
2. Sets `BRANCH_ID` WiX property
3. Passes to Rust installer via environment variable
4. Rust installer reads `BRANCH_ID` from environment

### Dashboard Integration

When user clicks "Download Agent" in dashboard:

```javascript
// Dashboard generates download URL with branch_id
const branchId = "8b56528f-eedd-4d34-8250-a2b4a07763d4";
const downloadUrl = `/downloads/EbantisTrack_${branchId}.msi`;
```

## Building the MSI

### Quick Build
```powershell
.\build.ps1
```

### Manual Build
```powershell
# 1. Build Rust
cargo build --release

# 2. Compile WiX
cd wix
candle.exe -out main.wixobj main.wxs

# 3. Link MSI (with branch_id in filename)
light.exe -out ..\EbantisTrack_{branch_id}.msi main.wixobj
```

## Dependencies

### Rust Dependencies
- `reqwest` - HTTP client
- `serde` / `serde_json` - JSON serialization
- `winapi` - Windows API bindings
- `zip` - ZIP file extraction
- `aes` / `cbc` - AES encryption
- `rusqlite` - SQLite database
- And more (see `Cargo.toml`)

### External Tools
- **Rust** (via rustup)
- **WiX Toolset** (for MSI creation)
- **Windows SDK** (usually with Visual Studio)

## API Endpoints Used

- Authentication: `qaebantisv4service.thekosmoz.com/api/v1/users/auth/login`
- Branch Info: `qaebantisv4service.thekosmoz.com/api/v1/branches/branch/{branch_id}`
- Register Agent: `ebantisapiv4.thekosmoz.com/register-agent`
- Download Agent: `qaebantisapiv4.thekosmoz.com/DownloadLatestversion`
- Save Installation: `qaebantisv4service.thekosmoz.com/api/v1/app-installations`

## Differences from Python Version

### Advantages
- ✅ **Compiled Binary**: Faster execution, no Python runtime needed
- ✅ **Single Executable**: All dependencies bundled
- ✅ **MSI Package**: Standard Windows installer format
- ✅ **Better Performance**: Rust's performance benefits

### Same Functionality
- ✅ Same API calls
- ✅ Same encryption/decryption
- ✅ Same installation steps
- ✅ Same file structure
- ✅ Same configuration

## Testing

### Test Executable Directly
```powershell
$env:BRANCH_ID = "test-branch-id"
.\target\release\ebantis_installer.exe
```

### Test MSI
1. Build MSI with branch_id in filename
2. Right-click → Install (as admin)
3. Check installation directories
4. Verify logs

## Next Steps

1. **Build and Test**: Run `build.ps1` and test the MSI
2. **Integrate with Dashboard**: Update download button to use branch_id
3. **Deploy**: Upload MSI files to download server
4. **Monitor**: Check installation logs and API responses

## Support Files

- `README.md` - Main documentation
- `INSTALLATION_GUIDE.md` - Detailed build/install instructions
- `wix/README.md` - WiX-specific documentation
- `build.ps1` - Automated build script

## Notes

- MSI requires administrator privileges (by design)
- Branch ID must be valid UUID format
- Internet connection required for most steps
- Installation logs in `C:\ProgramData\EbantisV4\Logs\`

