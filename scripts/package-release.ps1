param(
    [Parameter(Mandatory = $true)][string]$Target,
    [Parameter(Mandatory = $true)][string]$Version
)
$ErrorActionPreference = 'Stop'
if ($Target -notmatch '^[a-z0-9_-]+$' -or $Version -notmatch '^\d+\.\d+\.\d+([.-][0-9A-Za-z.-]+)?$') {
    throw 'Invalid target or version'
}
$binaryName = if ($Target -like '*windows*') { 'ruvex.exe' } else { 'ruvex' }
$binary = Join-Path "target/$Target/release" $binaryName
if (-not (Test-Path -LiteralPath $binary -PathType Leaf)) { throw "Binary not found: $binary" }
$dist = Join-Path (Get-Location) 'dist'
New-Item -ItemType Directory -Force -Path $dist | Out-Null
$name = "ruvex-$Version-$Target"
$stage = Join-Path $dist $name
if (Test-Path -LiteralPath $stage) { throw "Packaging directory already exists: $stage" }
New-Item -ItemType Directory -Path $stage | Out-Null
Copy-Item -LiteralPath $binary -Destination (Join-Path $stage $binaryName)
Copy-Item -LiteralPath 'README.md' -Destination (Join-Path $stage 'README.md')
Copy-Item -LiteralPath 'LICENSE-MIT' -Destination (Join-Path $stage 'LICENSE-MIT')
$extension = if ($Target -like '*windows*') { 'zip' } else { 'tar.gz' }
$archive = Join-Path $dist "$name.$extension"
if (Test-Path -LiteralPath $archive) { throw "Archive already exists: $archive" }
if ($extension -eq 'zip') {
    Compress-Archive -LiteralPath $stage -DestinationPath $archive
} else {
    & tar -czf $archive -C $dist $name
    if ($LASTEXITCODE -ne 0) { throw 'tar failed' }
}
$hash = (Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash.ToLowerInvariant()
[System.IO.File]::WriteAllText("$archive.sha256", "$hash  $name.$extension`n", [System.Text.UTF8Encoding]::new($false))
Write-Output "Created $archive and SHA-256 checksum"
