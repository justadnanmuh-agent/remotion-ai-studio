# Package lightweight sayakanremotion beta zip — Created by justadnan
$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $MyInvocation.MyCommand.Path
$stage = Join-Path $root ".beta-stage"
$zipPath = Join-Path $root "sayakanremotion-beta.zip"

if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
if (Test-Path $zipPath) { Remove-Item $zipPath -Force }
New-Item -ItemType Directory -Path $stage | Out-Null

# Top-level files
foreach ($f in @("run.exe", "run.sh", "USER_MANUAL.md", "README.md", "favicon.jpg")) {
    $src = Join-Path $root $f
    if (Test-Path $src) { Copy-Item $src (Join-Path $stage $f) -Force }
}

# Docs
$docsSrc = Join-Path $root "docs"
if (Test-Path $docsSrc) {
    Copy-Item $docsSrc (Join-Path $stage "docs") -Recurse -Force
}

# Studio template (exclude node_modules & .deps-stamp)
$studioDst = Join-Path $stage "studio"
New-Item -ItemType Directory -Path $studioDst | Out-Null
Get-ChildItem (Join-Path $root "studio") | Where-Object {
    $_.Name -ne "node_modules" -and $_.Name -ne ".deps-stamp"
} | ForEach-Object {
    Copy-Item $_.FullName (Join-Path $studioDst $_.Name) -Recurse -Force
}

# Skills (robocopy handles long paths and excludes .git, node_modules, tests, __fixtures__)
$skillsSrc = Join-Path $root "skills"
if (Test-Path $skillsSrc) {
    $skillsDst = Join-Path $stage "skills"
    & robocopy $skillsSrc $skillsDst /E /XD .git node_modules tests __fixtures__ /NFL /NDL /NJH /NJS /NC /NS /NP | Out-Null
    if ($LASTEXITCODE -gt 7) {
        throw "robocopy failed with exit code $LASTEXITCODE"
    }
}

# Empty projects/ folder ready for outputs
New-Item -ItemType Directory -Path (Join-Path $stage "projects") | Out-Null

# Zip using .NET ZipFile (fast, no Write-Progress console issues)
Add-Type -AssemblyName System.IO.Compression.FileSystem
[System.IO.Compression.ZipFile]::CreateFromDirectory(
    $stage,
    $zipPath,
    [System.IO.Compression.CompressionLevel]::Optimal,
    $false
)

Remove-Item $stage -Recurse -Force

$sizeMb = [math]::Round((Get-Item $zipPath).Length / 1MB, 2)
Write-Host "[OK] Created $zipPath ($sizeMb MB)"
