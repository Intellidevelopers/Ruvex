param([Parameter(Mandatory)][string]$Destination)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
foreach ($source in @('crates','templates')) {
    $relative = [IO.Path]::GetRelativePath((Join-Path $root $source), [IO.Path]::GetFullPath($Destination))
    if (![IO.Path]::IsPathRooted($relative) -and $relative -ne '..' -and !$relative.StartsWith("..$([IO.Path]::DirectorySeparatorChar)")) {
        throw 'Choose a destination outside the source directories.'
    }
}
if (Test-Path -LiteralPath $Destination) { throw 'Use a new destination for the release source.' }
# Refuse to stage credentials from source, test fixtures or embedded templates.
$inputs = @((Join-Path $root 'crates'), (Join-Path $root 'templates'))
foreach ($inputFile in Get-ChildItem -LiteralPath $inputs -Recurse -File -Force) {
    if (Select-String -LiteralPath $inputFile.FullName -Quiet -Pattern 'mongodb\+srv://[^\s/@:]+:[^\s/@]+@|-----BEGIN (?:RSA |EC |OPENSSH )?PRIVATE KEY-----|github_pat_[A-Za-z0-9_]{30,}') {
        throw "Possible embedded credential in $([IO.Path]::GetRelativePath($root, $inputFile.FullName)). Remove it before staging a release."
    }
}
$stage = (New-Item -ItemType Directory -Path $Destination).FullName
foreach ($name in @('Cargo.toml', 'Cargo.lock', 'LICENSE-MIT', 'README.md', 'rust-toolchain.toml')) {
    Copy-Item -LiteralPath (Join-Path $root $name) -Destination $stage
}
Copy-Item -LiteralPath (Join-Path $root 'crates') -Destination $stage -Recurse -Force
$templateRoot = Join-Path $root 'templates'
$assets = Join-Path $stage 'crates/ruvex-cli/packaged-templates'
foreach ($file in Get-ChildItem -LiteralPath $templateRoot -Recurse -File -Force) {
    $relative = [IO.Path]::GetRelativePath($templateRoot, $file.FullName)
    $target = Join-Path $assets "$relative.ruvex-asset"
    [IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($target)) | Out-Null
    [IO.File]::Copy($file.FullName, $target)
}
$docs = Join-Path $stage 'crates/ruvex-registry-server'
Copy-Item -LiteralPath (Join-Path $root 'docs/openapi.yaml') -Destination $docs
foreach ($crate in Get-ChildItem -LiteralPath (Join-Path $stage 'crates') -Directory) {
    Copy-Item -LiteralPath (Join-Path $root 'LICENSE-MIT') -Destination $crate.FullName
}
Write-Output "Prepared Cargo workspace at $stage"
