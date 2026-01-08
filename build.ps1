# Build script for Ebantis MSI Installer
# This script builds the Rust project and creates an MSI installer

Write-Host "=== Building Ebantis MSI Installer ===" -ForegroundColor Cyan

# Check if Rust is installed
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Host "Error: Rust/Cargo is not installed. Please install Rust from https://rustup.rs/" -ForegroundColor Red
    exit 1
}

# Check if WiX Toolset is installed
if (-not (Get-Command candle -ErrorAction SilentlyContinue)) {
    Write-Host "Warning: WiX Toolset not found in PATH. MSI creation may fail." -ForegroundColor Yellow
    Write-Host "Please install WiX Toolset from https://wixtoolset.org/" -ForegroundColor Yellow
}

# Build Rust project
Write-Host "`nStep 1: Building Rust project..." -ForegroundColor Green
cargo build --release

if ($LASTEXITCODE -ne 0) {
    Write-Host "Error: Rust build failed!" -ForegroundColor Red
    exit 1
}

Write-Host "Rust build completed successfully." -ForegroundColor Green

# Get the executable path
$exePath = Join-Path $PSScriptRoot "target\release\ebantis_installer.exe"

if (-not (Test-Path $exePath)) {
    Write-Host "Error: Executable not found at $exePath" -ForegroundColor Red
    exit 1
}

Write-Host "`nStep 2: Creating MSI installer..." -ForegroundColor Green

# Create wix directory if it doesn't exist
$wixDir = Join-Path $PSScriptRoot "wix"
if (-not (Test-Path $wixDir)) {
    New-Item -ItemType Directory -Path $wixDir | Out-Null
}

# Compile WiX source
$wxsFile = Join-Path $wixDir "main.wxs"
$wixObjFile = Join-Path $wixDir "main.wixobj"

if (Test-Path $wxsFile) {
    Write-Host "Compiling WiX source file..." -ForegroundColor Yellow
    candle.exe -out $wixObjFile $wxsFile
    
    if ($LASTEXITCODE -eq 0) {
        # Link WiX object file to create MSI
        $msiFile = Join-Path $PSScriptRoot "EbantisTrack_$(New-Guid).msi"
        Write-Host "Linking MSI installer..." -ForegroundColor Yellow
        light.exe -out $msiFile $wixObjFile
        
        if ($LASTEXITCODE -eq 0) {
            Write-Host "`n=== MSI Installer created successfully! ===" -ForegroundColor Green
            Write-Host "MSI file: $msiFile" -ForegroundColor Cyan
            Write-Host "`nNote: Rename the MSI file to include branch_id:" -ForegroundColor Yellow
            Write-Host "  EbantisTrack_{branch_id}.msi" -ForegroundColor Yellow
        } else {
            Write-Host "Error: WiX linking failed!" -ForegroundColor Red
            exit 1
        }
    } else {
        Write-Host "Error: WiX compilation failed!" -ForegroundColor Red
        exit 1
    }
} else {
    Write-Host "Warning: WiX source file not found. Skipping MSI creation." -ForegroundColor Yellow
    Write-Host "You can manually create the MSI using WiX Toolset." -ForegroundColor Yellow
}

Write-Host "`n=== Build completed ===" -ForegroundColor Cyan

