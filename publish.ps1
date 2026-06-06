<#
.SYNOPSIS
    Builds all components of krypton-random and packages them into a zip archive.

.DESCRIPTION
    This script performs the following steps:
    1. Builds krypton-random-remote (Next.js static export)
    2. Copies the remote output to the desktop's remote-dist directory
    3. Builds krypton-random-desktop (Tauri release build)
    4. Collects the built executable, remote-dist, and runtime files
    5. Creates a compressed zip archive ready for distribution

.PARAMETER OutputDir
    Directory where the final zip archive will be placed.
    Default: .\publish

.PARAMETER SkipRemote
    Skip building the remote Next.js app (use if already built).

.PARAMETER SkipDesktop
    Skip building the desktop Tauri app (use if already built).

.EXAMPLE
    .\publish.ps1
    Builds everything and creates publish\krypton-random-v0.1.0.zip

.EXAMPLE
    .\publish.ps1 -OutputDir .\release
    Places the zip in .\release instead of .\publish
#>

param(
    [string]$OutputDir = ".\publish",
    [switch]$SkipRemote,
    [switch]$SkipDesktop
)

$ErrorActionPreference = "Stop"
$ScriptRoot = $PSScriptRoot

# Resolve project paths relative to this script.
$RemoteDir = Join-Path $ScriptRoot "krypton-random-remote"
$DesktopDir = Join-Path $ScriptRoot "krypton-random-desktop"
$DesktopTauriDir = Join-Path $DesktopDir "src-tauri"
$RemoteDistDir = Join-Path $DesktopTauriDir "remote-dist"

# Read version from desktop package.json.
$DesktopPkg = Get-Content (Join-Path $DesktopDir "package.json") | ConvertFrom-Json
$Version = $DesktopPkg.version
$ReleaseName = "krypton-random-v$Version"

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "  Krypton Random - Publish Script v$Version" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Ensure output directory exists.
$OutputDir = Join-Path $ScriptRoot $OutputDir
$StagingDir = Join-Path $OutputDir $ReleaseName
if (Test-Path $StagingDir) {
    Remove-Item -Recurse -Force $StagingDir
}
New-Item -ItemType Directory -Force -Path $StagingDir | Out-Null

# ──────────────────────────────────────
# Step 1: Build krypton-random-remote
# ──────────────────────────────────────
if (-not $SkipRemote) {
    Write-Host "[1/5] Building krypton-random-remote (Next.js)..." -ForegroundColor Yellow

    Push-Location $RemoteDir
    try {
        # Install dependencies if node_modules is missing.
        if (-not (Test-Path "node_modules")) {
            Write-Host "  Installing remote dependencies..." -ForegroundColor Gray
            yarn install --frozen-lockfile 2>&1 | Out-Null
            if ($LASTEXITCODE -ne 0) {
                throw "yarn install failed for remote"
            }
        }

        Write-Host "  Running next build..." -ForegroundColor Gray
        npx next build 2>&1
        if ($LASTEXITCODE -ne 0) {
            throw "Next.js build failed"
        }
        Write-Host "  Remote build complete." -ForegroundColor Green
    }
    finally {
        Pop-Location
    }
}
else {
    Write-Host "[1/5] Skipping krypton-random-remote build." -ForegroundColor Gray
}

# ──────────────────────────────────────
# Step 2: Copy remote output to desktop
# ──────────────────────────────────────
Write-Host "[2/5] Copying remote output to desktop remote-dist..." -ForegroundColor Yellow

$RemoteOutDir = Join-Path $RemoteDir "out"
if (-not (Test-Path $RemoteOutDir)) {
    throw "Remote build output not found at: $RemoteOutDir. Run without -SkipRemote first."
}

# Use robocopy to reliably preserve directory structure.
# PowerShell's Copy-Item can silently flatten directories starting with underscore
# (like _next/ and _not-found/), breaking CSS/JS asset paths.
if (Test-Path $RemoteDistDir) {
    Remove-Item -Recurse -Force $RemoteDistDir
}
$robocopyArgs = @(
    $RemoteOutDir,
    $RemoteDistDir,
    "/E",      # Copy subdirectories including empty ones
    "/NFL",    # No file list (quieter output)
    "/NDL",    # No directory list
    "/NJH",    # No job header
    "/NJS"     # No job summary
)
$robocopyResult = & robocopy $robocopyArgs
# robocopy uses non-standard exit codes: 0-7 are success.
if ($LASTEXITCODE -ge 8) {
    throw "robocopy failed with exit code $LASTEXITCODE"
}
Write-Host "  Copied to $RemoteDistDir" -ForegroundColor Green

# ──────────────────────────────────────
# Step 3: Build krypton-random-desktop
# ──────────────────────────────────────
if (-not $SkipDesktop) {
    Write-Host "[3/5] Building krypton-random-desktop (Tauri release)..." -ForegroundColor Yellow

    Push-Location $DesktopDir
    try {
        # Install frontend dependencies if needed.
        if (-not (Test-Path "node_modules")) {
            Write-Host "  Installing desktop dependencies..." -ForegroundColor Gray
            yarn install --frozen-lockfile 2>&1 | Out-Null
            if ($LASTEXITCODE -ne 0) {
                throw "yarn install failed for desktop"
            }
        }

        # Use tauri build with --no-bundle to compile the release binary
        # without creating MSI/NSIS installers. This runs beforeBuildCommand
        # (yarn build) automatically, then compiles Rust in release mode.
        Write-Host "  Running tauri build --no-bundle..." -ForegroundColor Gray
        npx tauri build --no-bundle 2>&1
        if ($LASTEXITCODE -ne 0) {
            throw "Tauri release build failed"
        }

        Write-Host "  Desktop build complete." -ForegroundColor Green
    }
    finally {
        Pop-Location
    }
}
else {
    Write-Host "[3/5] Skipping krypton-random-desktop build." -ForegroundColor Gray
}

# ──────────────────────────────────────
# Step 4: Collect artifacts
# ──────────────────────────────────────
Write-Host "[4/5] Collecting artifacts into staging directory..." -ForegroundColor Yellow

# Locate the release executable.
$ExePath = Join-Path $DesktopTauriDir "target\release\krypton-random-desktop.exe"
if (-not (Test-Path $ExePath)) {
    throw "Release executable not found at: $ExePath"
}

# Copy executable.
Copy-Item $ExePath $StagingDir
Write-Host "  Copied krypton-random-desktop.exe" -ForegroundColor Gray

# Copy remote-dist for the embedded HTTPS server.
$StagingRemoteDist = Join-Path $StagingDir "remote-dist"
Copy-Item -Recurse $RemoteDistDir $StagingRemoteDist
Write-Host "  Copied remote-dist (remote control web app)" -ForegroundColor Gray

# Copy a README with usage instructions.
$ReadmeContent = @"
Krypton Random v$Version
=========================

课堂随机抽取工具 - 便携版

使用方法:
1. 双击运行 krypton-random-desktop.exe
2. 程序启动后，在"远程控制"页面查看二维码和地址
3. 同一局域网内的手机扫码或输入地址即可远程控制抽取
4. 首次在手机浏览器打开时需要接受自签名证书（点击"高级" -> "继续访问"）

注意事项:
- 手机和电脑必须连接同一 Wi-Fi/网络
- 程序首次运行会自动创建数据库并生成示例学生数据
- 证书和数据库保存在系统应用数据目录中
- 权重为 0 的学生不会被抽取；权重越高被抽中概率越大

快捷键:
- 空格键：在抽取页面快速抽取
- 右键：打开功能菜单

技术信息:
- HTTPS 服务端口: 8443
- 自签名证书，局域网内访问需手动信任
"@
$ReadmeContent | Out-File -FilePath (Join-Path $StagingDir "README.txt") -Encoding UTF8
Write-Host "  Created README.txt" -ForegroundColor Gray

# ──────────────────────────────────────
# Step 5: Create zip archive
# ──────────────────────────────────────
Write-Host "[5/5] Creating zip archive..." -ForegroundColor Yellow

$ZipPath = Join-Path $OutputDir "$ReleaseName.zip"
if (Test-Path $ZipPath) {
    Remove-Item -Force $ZipPath
}

# Use Compress-Archive (built-in PowerShell cmdlet).
Compress-Archive -Path $StagingDir -DestinationPath $ZipPath -CompressionLevel Optimal
Write-Host "  Created $ZipPath" -ForegroundColor Green

# Clean up staging directory.
Remove-Item -Recurse -Force $StagingDir

# ──────────────────────────────────────
# Summary
# ──────────────────────────────────────
Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "  Publish Complete!" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "  Archive: $ZipPath" -ForegroundColor White
$ZipSize = [math]::Round((Get-Item $ZipPath).Length / 1MB, 2)
Write-Host "  Size:    $ZipSize MB" -ForegroundColor White
Write-Host ""
Write-Host "  Contents:" -ForegroundColor Gray
Write-Host "    - krypton-random-desktop.exe  (桌面程序)" -ForegroundColor Gray
Write-Host "    - remote-dist/                (远程控制网页)" -ForegroundColor Gray
Write-Host "    - README.txt                  (使用说明)" -ForegroundColor Gray
Write-Host ""
