param([Parameter(Mandatory)][string]$Cli, [Parameter(Mandatory)][string]$RegistryBase, [Parameter(Mandatory)][hashtable]$Headers, [string]$ArtifactUrl, [string]$Hash)
$ErrorActionPreference = 'Stop'
$work = (Get-Location).Path
$oldHome = $env:RUVEX_HOME
$oldCA = $env:RUVEX_EXTRA_CA_CERT
$env:RUVEX_HOME = Join-Path $work 'config'
try {
    $payload = @{slug='fixture';name='Fixture';description='TLS fixture';language='text';version='1.0.0';source_url=$ArtifactUrl;checksum=$hash}
    $null = Invoke-RestMethod -Uri "$RegistryBase/api/v1/templates" -Method Post -Headers $Headers -ContentType application/json -Body ($payload | ConvertTo-Json)
    & $Cli registry add local $RegistryBase --quiet
    if ($LASTEXITCODE -ne 0) { throw 'CLI registry setup failed' }
    $env:RUVEX_EXTRA_CA_CERT = $null
    & $Cli create fixture demo --registry local --version 1.0.0 --no-interactive --quiet 2>untrusted.log
    if ($LASTEXITCODE -eq 0 -or (Test-Path demo)) { throw 'CLI accepted an untrusted artifact certificate' }
    $env:RUVEX_EXTRA_CA_CERT = $oldCA
    & $Cli create fixture demo --registry local --version 1.0.0 --sha256 $hash --no-interactive --quiet
    if ($LASTEXITCODE -ne 0 -or (Get-Content demo/README.md -Raw).Trim() -ne 'Hello demo') { throw 'Verified registry-to-project generation failed' }
    'HTTPS registry artifact verified, extracted and rendered.'
} finally {
    $env:RUVEX_HOME = $oldHome
    $env:RUVEX_EXTRA_CA_CERT = $oldCA
}
