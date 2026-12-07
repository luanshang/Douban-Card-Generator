$ErrorActionPreference = "Stop"

$RootDir = Split-Path -Parent $PSScriptRoot
Set-Location $RootDir

Write-Host "[1/3] Running unit tests..." -ForegroundColor Cyan
cargo test
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "[2/3] Building release binary..." -ForegroundColor Cyan
cargo build --release
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$IsccCandidates = @(
    "C:\Program Files\Inno Setup 7\ISCC.exe",
    "C:\Program Files (x86)\Inno Setup 7\ISCC.exe",
    "C:\Program Files (x86)\Inno Setup 6\ISCC.exe",
    "C:\Program Files\Inno Setup 6\ISCC.exe"
)
$IsccPath = $IsccCandidates | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $IsccPath) {
    $cmd = Get-Command iscc -ErrorAction SilentlyContinue
    if ($cmd) { $IsccPath = $cmd.Source }
}
if (-not $IsccPath) {
    throw "ISCC.exe not found. Please install Inno Setup 6 or 7."
}

# Ensure .iss has UTF-8 BOM so Inno Setup parses Chinese strings reliably
$IssPath = Join-Path $RootDir "installer\douban-glass.iss"
$IssText = [System.IO.File]::ReadAllText($IssPath, [System.Text.UTF8Encoding]::new($false))
[System.IO.File]::WriteAllText($IssPath, $IssText, [System.Text.UTF8Encoding]::new($true))

Write-Host "[3/3] Packaging Windows installer via $IsccPath..." -ForegroundColor Cyan
& $IsccPath $IssPath
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$SetupExe = Join-Path $RootDir "dist\DoubanGlass-Setup-0.1.0.exe"
if (Test-Path $SetupExe) {
    $SizeMB = [math]::Round((Get-Item $SetupExe).Length / 1MB, 2)
    Write-Host "Installer created successfully: $SetupExe ($SizeMB MB)" -ForegroundColor Green
} else {
    throw "Expected installer not found at $SetupExe"
}
