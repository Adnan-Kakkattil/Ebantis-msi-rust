# WiX Installer Configuration

This directory contains the WiX (Windows Installer XML) configuration files for creating the MSI installer.

## Files

- `main.wxs` - Main WiX source file that defines the MSI installer

## Custom Actions

The WiX installer includes custom actions to:

1. **Extract Branch ID**: VBScript custom action that extracts the branch_id from the MSI filename
2. **Run Rust Installer**: Executes the Rust installer executable after files are installed

## Building the MSI

### Prerequisites

1. Install WiX Toolset from https://wixtoolset.org/
2. Ensure WiX binaries (`candle.exe`, `light.exe`) are in your PATH

### Build Steps

1. Build the Rust project first:
   ```powershell
   cargo build --release
   ```

2. Compile WiX source:
   ```powershell
   candle.exe -out main.wixobj main.wxs -ext WixUtilExtension
   ```

3. Link MSI (replace `{branch_id}` with actual branch ID):
   ```powershell
   light.exe -out ..\EbantisTrack_{branch_id}.msi main.wixobj -ext WixUIExtension
   ```

### Using the Build Script

The root `build.ps1` script automates this process:

```powershell
.\build.ps1
```

## MSI Filename Format

**Important**: The MSI filename must follow this format for branch_id extraction to work:

```
EbantisTrack_{branch_id}.msi
```

Example:
```
EbantisTrack_8b56528f-eedd-4d34-8250-a2b4a07763d4.msi
```

The VBScript custom action will extract the branch_id and set it as the `BRANCH_ID` property, which is then passed to the Rust installer.

## Customization

### Changing Installation Directory

Edit `main.wxs` and modify the `INSTALLFOLDER` directory:

```xml
<Directory Id="ProgramFilesFolder">
    <Directory Id="INSTALLFOLDER" Name="EbantisV4">
        ...
    </Directory>
</Directory>
```

### Adding Files

Add files to the `ProductComponents` component group:

```xml
<ComponentGroup Id="ProductComponents" Directory="INSTALLFOLDER">
    <Component Id="MyFile" Guid="*">
        <File Id="MyFile" Source="path\to\file" KeyPath="yes" />
    </Component>
</ComponentGroup>
```

### Modifying Custom Actions

The branch_id extraction uses VBScript. To modify the pattern, edit the `ExtractBranchId` custom action in `main.wxs`.

## Troubleshooting

### WiX Not Found

If `candle.exe` or `light.exe` are not found:

1. Install WiX Toolset
2. Add WiX bin directory to PATH:
   ```
   C:\Program Files (x86)\WiX Toolset v3.11\bin
   ```

### Custom Action Fails

- Check that the Rust executable is included in the MSI
- Verify that `BRANCH_ID` property is set correctly
- Check Windows Event Viewer for detailed error messages

### Branch ID Not Extracted

- Ensure MSI filename follows the exact format: `EbantisTrack_{branch_id}.msi`
- Check that the VBScript regex pattern matches your branch_id format
- Verify the custom action runs before the installer executable

