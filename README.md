# Ebantis MSI Installer (Rust)

This is a Rust-based MSI installer for the Ebantis Agent that follows the same workflow as the Python installer.

## Features

- **Branch ID Extraction**: Automatically extracts `branch_id` from MSI filename (format: `EbantisTrack_{branch_id}.msi`)
- **Same Installation Flow**: Follows the exact same workflow as the Python installer
- **MSI Package**: Creates a proper Windows MSI installer package
- **Rust Implementation**: Fast, secure, and compiled binary

## Prerequisites

1. **Rust** (latest stable version)
   - Install from https://rustup.rs/
   - Verify: `cargo --version`

2. **WiX Toolset** (for MSI creation)
   - Download from https://wixtoolset.org/
   - Add to PATH or install in default location

3. **Windows SDK** (usually comes with Visual Studio)

## Building

### 1. Build Rust Project

```powershell
cargo build --release
```

The executable will be at: `target\release\ebantis_installer.exe`

### 2. Create MSI Installer

#### Option A: Using Build Script

```powershell
.\build.ps1
```

#### Option B: Manual WiX Build

1. Compile WiX source:
```powershell
candle.exe -out wix\main.wixobj wix\main.wxs
```

2. Link MSI:
```powershell
light.exe -out EbantisTrack_{branch_id}.msi wix\main.wixobj
```

**Important**: Replace `{branch_id}` with the actual branch ID when creating the MSI filename.

## Installation Flow

The installer follows this workflow:

1. **Extract Branch ID** from MSI filename
2. **Check Admin Privileges** (MSI requires admin by default)
3. **Check Internet Connection**
4. **Create Directories** (Program Files, ProgramData, etc.)
5. **Fetch Tenant Info** from API using branch_id
6. **Register Agent** with central server
7. **Download Agent Package** from API
8. **Extract Agent Files** to installation directory
9. **Install Wazuh Agent** (security monitoring)
10. **Setup SQLite Database** for tracking
11. **Configure Autostart** (Windows startup shortcuts)
12. **Save Installation Data** to API

## MSI Filename Format

The MSI installer expects the filename to follow this pattern:

```
EbantisTrack_{branch_id}.msi
```

Example:
```
EbantisTrack_8b56528f-eedd-4d34-8250-a2b4a07763d4.msi
```

The installer will automatically extract the `branch_id` from the filename and use it for the installation process.

## Configuration

Configuration is defined in `src/config.rs`. Key settings:

- **Installation Paths**: Program Files and ProgramData locations
- **API URLs**: All API endpoints for authentication, registration, downloads
- **Auth Credentials**: Internal authentication credentials

## Project Structure

```
Ebantis msi rust/
├── src/
│   ├── main.rs          # Entry point, extracts branch_id
│   ├── config.rs        # Configuration constants
│   ├── encryption.rs    # AES decryption (matches Python)
│   ├── api.rs           # API client for all HTTP requests
│   ├── installation.rs  # Main installation logic
│   └── utils.rs         # Utility functions (hostname, machine_id, etc.)
├── wix/
│   └── main.wxs         # WiX installer configuration
├── Cargo.toml          # Rust dependencies
├── build.ps1           # Build script
└── README.md           # This file
```

## API Endpoints

The installer communicates with these APIs:

- **Authentication**: `https://qaebantisv4service.thekosmoz.com/api/v1/users/auth/login`
- **Branch Info**: `https://qaebantisv4service.thekosmoz.com/api/v1/branches/branch/{branch_id}`
- **Register Agent**: `https://ebantisapiv4.thekosmoz.com/register-agent`
- **Download Agent**: `https://qaebantisapiv4.thekosmoz.com/DownloadLatestversion`
- **Save Installation**: `https://qaebantisv4service.thekosmoz.com/api/v1/app-installations`

## Encryption

The installer uses the same encryption/decryption algorithm as the Python version:

- **AES-256-CBC** encryption
- **Obfuscation**: Base64 → XOR → Character Shift
- Keys: `SECRET_KEY` and `XOR_KEY` (defined in `encryption.rs`)

## Troubleshooting

### Build Errors

1. **Missing Dependencies**: Run `cargo build` to download dependencies
2. **WiX Not Found**: Install WiX Toolset and add to PATH
3. **Windows SDK Missing**: Install Visual Studio Build Tools

### Installation Errors

1. **Admin Required**: MSI installers require administrator privileges
2. **Internet Required**: Most installation steps require internet connection
3. **Branch ID Not Found**: Ensure MSI filename follows correct format

### Logs

Installation logs are written to:
- `C:\ProgramData\EbantisV4\Logs\Ebantis_setup_{date}.log`

## Development

### Adding New Features

1. Modify the appropriate module in `src/`
2. Update `Cargo.toml` if new dependencies are needed
3. Rebuild: `cargo build --release`
4. Test the executable before creating MSI

### Testing

Test the installer executable directly:

```powershell
.\target\release\ebantis_installer.exe
```

The executable will try to extract branch_id from its own filename or command-line arguments.

## Notes

- The MSI installer uses custom actions to run the Rust installer
- Branch ID extraction happens during MSI installation via VBScript custom action
- The Rust installer is embedded in the MSI and executed during installation
- All file operations require administrator privileges

## License

[Your License Here]

