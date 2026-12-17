$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"

$Root = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $Root

Write-Host "[1/4] Building meme-desk (release)..."
cargo build --release
if ($LASTEXITCODE -ne 0) {
    throw "cargo build --release failed with exit code $LASTEXITCODE"
}

$ReleaseExe = Join-Path $Root "target\release\meme-desk.exe"
$CoreExe = Join-Path $Root "dist\bin\meme.exe"
if (-not (Test-Path $ReleaseExe)) {
    throw "Missing built binary: $ReleaseExe"
}
if (-not (Test-Path $CoreExe)) {
    throw "Missing core engine binary: $CoreExe"
}

$StageDir = Join-Path $Root "dist\stage_build"
if (Test-Path $StageDir) {
    Remove-Item -Recurse -Force $StageDir
}
New-Item -ItemType Directory -Force -Path (Join-Path $StageDir "bin") | Out-Null

Write-Host "[2/4] Staging portable package files..."
Copy-Item $ReleaseExe (Join-Path $StageDir "meme-desk.exe")
Copy-Item $CoreExe (Join-Path $StageDir "bin\meme.exe")
Copy-Item (Join-Path $Root "README.md") (Join-Path $StageDir "README.md")

$LicenseDir = Join-Path $Root "licenses"
foreach ($LicName in @("LICENSE-MIT", "LICENSE-APACHE", "LICENSE-UPSTREAM")) {
    $LicSrc = Join-Path $LicenseDir "$LicName.txt"
    if (-not (Test-Path $LicSrc)) {
        throw "Missing license file: $LicSrc"
    }
    $TargetName = $LicName -replace "^LICENSE-", "LICENSE-meme-"
    Copy-Item $LicSrc (Join-Path $StageDir "$TargetName.txt")
}

$ZipPath = Join-Path $Root "dist\MemeDesk-win64-portable.zip"
if (Test-Path $ZipPath) {
    Remove-Item -Force $ZipPath
}

Write-Host "[3/4] Creating $ZipPath..."
Add-Type -AssemblyName System.IO.Compression.FileSystem
[System.IO.Compression.ZipFile]::CreateFromDirectory($StageDir, $ZipPath, [System.IO.Compression.CompressionLevel]::Optimal, $false)
Remove-Item -Recurse -Force $StageDir

Write-Host "[4/4] Done!"
Get-Item $ReleaseExe, $ZipPath | Format-Table Name, Length, LastWriteTime
