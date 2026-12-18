$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"

$Root = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $Root
$DistDir = Join-Path $Root "dist"
$StageDir = Join-Path $DistDir "stage_build"
$ZipPath = Join-Path $DistDir "MemeDesk-win64-portable.zip"

if (-not (Test-Path -LiteralPath $DistDir -PathType Container)) {
    throw "Distribution directory does not exist: $DistDir"
}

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

if (Test-Path $StageDir) {
    $ResolvedStage = (Resolve-Path -LiteralPath $StageDir).Path
    $ResolvedDist = (Resolve-Path -LiteralPath $DistDir).Path
    $ResolvedStageParent = [System.IO.Path]::GetDirectoryName($ResolvedStage)
    if (-not [string]::Equals($ResolvedStageParent, $ResolvedDist, [StringComparison]::OrdinalIgnoreCase)) {
        throw "Refusing to clean staging path outside dist: $ResolvedStage"
    }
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

Write-Host "[3/4] Creating $ZipPath..."
Add-Type -AssemblyName System.IO.Compression.FileSystem
$TempZip = Join-Path $DistDir "MemeDesk-win64-portable.tmp.zip"
if (Test-Path -LiteralPath $TempZip) {
    Remove-Item -LiteralPath $TempZip -Force
}
try {
    [System.IO.Compression.ZipFile]::CreateFromDirectory($StageDir, $TempZip, [System.IO.Compression.CompressionLevel]::Optimal, $false)
    Move-Item -LiteralPath $TempZip -Destination $ZipPath -Force
}
finally {
    if (Test-Path -LiteralPath $TempZip) {
        Remove-Item -LiteralPath $TempZip -Force
    }
    if (Test-Path -LiteralPath $StageDir) {
        Remove-Item -LiteralPath $StageDir -Recurse -Force
    }
}

Write-Host "[4/4] Done!"
Get-Item $ReleaseExe, $ZipPath | Format-Table Name, Length, LastWriteTime
