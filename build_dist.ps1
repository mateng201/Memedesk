$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"

$Root = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $Root
$DistDir = Join-Path $Root "dist"
$StageDir = Join-Path $DistDir "stage_build"
$ZipPath = Join-Path $DistDir "MemeDesk-win64-portable.zip"
$ExtractDir = Join-Path $DistDir "MemeDesk-win64-portable"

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

$ResolvedDist = (Resolve-Path -LiteralPath $DistDir).Path
$ExtractSynced = $false
try {
    if (Test-Path -LiteralPath $ExtractDir) {
        $ResolvedExtract = (Resolve-Path -LiteralPath $ExtractDir).Path
        $ExpectedExtract = [System.IO.Path]::GetFullPath((Join-Path $ResolvedDist "MemeDesk-win64-portable"))
        if (-not [string]::Equals($ResolvedExtract, $ExpectedExtract, [StringComparison]::OrdinalIgnoreCase)) {
            throw "Refusing to replace extraction path outside the expected dist folder: $ResolvedExtract"
        }
        Remove-Item -LiteralPath $ExtractDir -Recurse -Force -ErrorAction Stop
    }
    Expand-Archive -LiteralPath $ZipPath -DestinationPath $ExtractDir -Force
    $ExtractSynced = $true
} catch {
    if ($_.Exception.Message -like "Refusing to replace*") {
        throw
    }
    Write-Warning "Zip was created successfully, but could not replace '$ExtractDir' (likely locked by a running meme-desk.exe or meme.exe MCP process): $($_.Exception.Message)"
}

if ($ExtractSynced) {
    Write-Host "[4/4] Done!"
} else {
    Write-Host "[4/4] Zip ready; close running MemeDesk/MCP processes and re-extract '$ExtractDir' to sync it."
}
Get-Item $ReleaseExe, $ZipPath, $ExtractDir | Format-Table Name, Length, LastWriteTime
