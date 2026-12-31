$ErrorActionPreference = "Stop"

$RootDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$InstallerDir = Join-Path $RootDir "installer"
$StageDir = Join-Path $RootDir "target\release_bundle"
$DistDir = Join-Path $RootDir "dist"
$Version = "2.0.0"

Write-Host "=== [1/4] Testy i kompilacja Kadr (Release) ===" -ForegroundColor Cyan
Push-Location $RootDir
try {
    cargo test --locked --release
    if ($LASTEXITCODE -ne 0) { throw "cargo test (Kadr) zakonczony bledem ($LASTEXITCODE)" }

    cargo build --locked --release
    if ($LASTEXITCODE -ne 0) { throw "cargo build (Kadr) zakonczony bledem ($LASTEXITCODE)" }
} finally {
    Pop-Location
}

Write-Host "=== [2/4] Testy i kompilacja instalatora/deinstalatora/portable ===" -ForegroundColor Cyan
Push-Location $InstallerDir
try {
    cargo test --release
    if ($LASTEXITCODE -ne 0) { throw "cargo test (kadr-installer) zakonczony bledem ($LASTEXITCODE)" }

    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw "cargo build (kadr-installer) zakonczony bledem ($LASTEXITCODE)" }
} finally {
    Pop-Location
}

Write-Host "=== [3/4] Przygotowanie katalogu wydania ===" -ForegroundColor Cyan
if (Test-Path $StageDir) { Remove-Item $StageDir -Recurse -Force }
New-Item -ItemType Directory -Path $StageDir -Force | Out-Null
Copy-Item (Join-Path $RootDir "target\release\kadr.exe") (Join-Path $StageDir "kadr.exe") -Force
foreach ($doc in @("README-2.0.md", "README.md", "START.txt", "THIRD-PARTY-NOTICES.txt")) {
    $src = Join-Path $RootDir $doc
    if (Test-Path $src) {
        Copy-Item $src (Join-Path $StageDir $doc) -Force
    }
}

Write-Host "=== [4/4] Pakowanie Kadr-Setup-$Version.exe i Kadr-Portable-$Version.exe ===" -ForegroundColor Cyan
if (-not (Test-Path $DistDir)) { New-Item -ItemType Directory -Path $DistDir | Out-Null }

$PackagerExe = Join-Path $InstallerDir "target\release\kadr-packager.exe"
$SetupStubExe = Join-Path $InstallerDir "target\release\kadr-setup.exe"
$PortableStubExe = Join-Path $InstallerDir "target\release\kadr-portable.exe"
$InstallerOut = Join-Path $DistDir "Kadr-Setup-$Version.exe"
$PortableOut = Join-Path $DistDir "Kadr-Portable-$Version.exe"

& $PackagerExe --source $StageDir --stub $SetupStubExe --output $InstallerOut --version $Version
if ($LASTEXITCODE -ne 0) { throw "Pakowanie instalatora nie powiodlo sie ($LASTEXITCODE)" }

& $PackagerExe --source $StageDir --stub $PortableStubExe --output $PortableOut --version $Version
if ($LASTEXITCODE -ne 0) { throw "Pakowanie wersji przenosnej nie powiodlo sie ($LASTEXITCODE)" }

Write-Host ""
Write-Host "GOTOWE!" -ForegroundColor Green
Write-Host "  Aplikacja GUI    : $(Join-Path $RootDir 'target\release\kadr.exe')"
Write-Host "  Instalator (1x)  : $InstallerOut"
Write-Host "  Wersja przenosna : $PortableOut"
