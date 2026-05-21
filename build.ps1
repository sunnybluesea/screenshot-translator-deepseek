# Screenshot Translator - One-click Build Script
# Requirements: Node.js 22+, Rust (stable-x86_64-pc-windows-gnu)

$ErrorActionPreference = "Stop"
$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $ScriptDir

Write-Host "`n=== Screenshot Translator Build Script ===" -ForegroundColor Cyan

# Step 1: Install dependencies
Write-Host "`n[1/4] Installing frontend dependencies..." -ForegroundColor Yellow
npm ci 2>&1 | Out-Null
if ($LASTEXITCODE -ne 0) {
    Write-Host "npm ci failed, trying npm install..." -ForegroundColor Red
    npm install
}
Write-Host "  Done." -ForegroundColor Green

# Step 2: Build frontend
Write-Host "`n[2/4] Building frontend (TypeScript + Vite)..." -ForegroundColor Yellow
npm run build
Write-Host "  Done." -ForegroundColor Green

# Step 3: Build Rust backend
Write-Host "`n[3/4] Building Rust backend (release)..." -ForegroundColor Yellow
Set-Location src-tauri
cargo build --release
Set-Location ..
Write-Host "  Done." -ForegroundColor Green

# Step 4: Copy output (exe + dll + frontend dist)
$buildDir = "d:\软件编程\截图翻译\build"
$distDir = "d:\软件编程\截图翻译\dist"
Write-Host "`n[4/4] Copying to output directory: $buildDir" -ForegroundColor Yellow

# Create directories
New-Item -ItemType Directory -Force -Path $buildDir | Out-Null
New-Item -ItemType Directory -Force -Path $distDir | Out-Null

# Copy binary and DLL
Copy-Item -Force "src-tauri\target\release\screenshot-translator.exe" $buildDir
Copy-Item -Force "src-tauri\target\release\WebView2Loader.dll" $buildDir

# Copy frontend dist (required by Tauri at ../dist relative to exe)
Remove-Item -Recurse -Force "$distDir\*" 2>$null
Copy-Item -Recurse -Force "dist\*" $distDir

$exe = Get-Item "$buildDir\screenshot-translator.exe"
$sizeMB = [math]::Round($exe.Length / 1MB, 1)
Write-Host "`n=== Build Complete ===" -ForegroundColor Green
Write-Host "Output: $buildDir\screenshot-translator.exe ($sizeMB MB)" -ForegroundColor White
Write-Host "Frontend: $distDir\" -ForegroundColor White
