param([string]$BinaryDirectory = 'target/debug', [string]$CliBinary, [switch]$VerifyArtifact, [string]$ArtifactUrl, [string]$Hash)

$ErrorActionPreference = 'Stop'
if ($env:RUVEX_TEST_MONGODB_URI -notmatch '^mongodb://(?:127\.0\.0\.1|localhost):[0-9]+/?$') {
    throw 'Set RUVEX_TEST_MONGODB_URI to a disposable loopback MongoDB instance.'
}
$env:MONGODB_URI = $env:RUVEX_TEST_MONGODB_URI
$env:MONGODB_DATABASE = "ruvex_http_$([guid]::NewGuid().ToString('N'))"
$listener = [System.Net.Sockets.TcpListener]::new([System.Net.IPAddress]::Loopback, 0)
$listener.Start()
$port = $listener.LocalEndpoint.Port
$listener.Stop()
$env:RUVEX_REGISTRY_BIND = "127.0.0.1:$port"
$env:RUVEX_TRUSTED_PROXIES = ''
$env:RUVEX_MODERATOR = 'integration-test'
$base = "http://127.0.0.1:$port/api/v1"
$suffix = if ($IsWindows) { '.exe' } else { '' }
$start = @{ FilePath = (Resolve-Path "$BinaryDirectory/ruvex-registry-server$suffix").Path; PassThru = $true }
if ($IsWindows) { $start.WindowStyle = 'Hidden' }
$server = Start-Process @start
function Request($Method, $Path, $Body = $null, $Headers = @{}) {
    $parameters = @{ Method = $Method; Uri = "$base/$Path"; Headers = $Headers; TimeoutSec = 5 }
    if ($null -ne $Body) {
        $parameters.Body = ConvertTo-Json -InputObject $Body -Compress
        $parameters.ContentType = 'application/json'
    }
    Invoke-RestMethod @parameters
}
try {
    $ready = $false
    for ($attempt = 0; $attempt -lt 15; $attempt++) {
        try { if ((Request Get health).status -eq 'ok') { $ready = $true; break } } catch { Start-Sleep -Milliseconds 300 }
    }
    if (-not $ready) { throw 'Registry never became healthy.' }
    $credentials = @{ username = 'fixture-user'; password = 'fixture-password-123' }
    $null = Request Post 'auth/register' $credentials
    $session = Request Post 'auth/login' $credentials
    $headers = @{ Authorization = "Bearer $($session.token)" }
    $publication = @{ slug = 'sample'; name = 'Sample'; description = 'MongoDB fixture'; language = 'Rust'; version = '1.0.0'; source_url = $ArtifactUrl; checksum = $Hash }
    $invalid = $publication.Clone()
    $invalid.checksum = '0' * 64
    try { Request Post templates $invalid $headers; throw 'Registry accepted an incorrect digest' }
    catch { if ([int]$_.Exception.Response.StatusCode -ne 422) { throw } }
    $null = Request Post templates $publication $headers
    if ((Request Get 'search?q=MongoDB').slug -ne 'sample') { throw 'Published template missing from search.' }
    if ($CliBinary) {
        $cli = (Resolve-Path -LiteralPath $CliBinary).Path
        $previousHome = $env:RUVEX_HOME
        $env:RUVEX_HOME = Join-Path ([IO.Path]::GetTempPath()) "ruvex-config-$([guid]::NewGuid().ToString('N'))"
        try {
            & $cli registry add local "http://127.0.0.1:$port" --quiet
            if ($LASTEXITCODE -ne 0) { throw 'CLI registration of the local registry failed.' }
            $health = & $cli doctor --json | ConvertFrom-Json
            if ($LASTEXITCODE -ne 0 -or $health.registry_health.local -ne 'healthy') { throw 'CLI registry health probe failed.' }
            $first = & $cli registry browse local --limit 1 --json | ConvertFrom-Json -NoEnumerate
            if ($LASTEXITCODE -ne 0 -or $first.Count -ne 1 -or $first[0].slug -ne 'sample') { throw 'CLI catalog first page failed.' }
            $next = & $cli registry browse local --limit 1 --offset 1 --json | ConvertFrom-Json -NoEnumerate
            if ($LASTEXITCODE -ne 0 -or $next.Count -ne 0) { throw 'CLI catalog offset failed.' }
            $filtered = & $cli registry browse local --tag 'missing & tag' --json | ConvertFrom-Json -NoEnumerate
            if ($LASTEXITCODE -ne 0 -or $filtered.Count -ne 0) { throw 'CLI catalog filter failed.' }
        } finally {
            $env:RUVEX_HOME = $previousHome
        }
    }
    if ((Request Get 'templates/sample/versions').version -ne '1.0.0') { throw 'Published version missing from history.' }
    $release = @{ version = '1.1.0'; source_url = $ArtifactUrl; checksum = $Hash }
    $null = Request Post 'templates/sample/versions' $release $headers
    if ((Request Get 'templates/sample/versions?limit=1').version -ne '1.1.0') { throw 'Latest version page failed.' }
    if ((Request Get 'templates/sample/versions?offset=1&limit=1').version -ne '1.0.0') { throw 'Older version page failed.' }
    if ((Request Get 'templates/sample/versions?version=1.0.0').version -ne '1.0.0') { throw 'Pinned version lookup failed.' }
    $null = Request Post 'templates/sample/report' @{ reason = 'Fixture report for moderation' } $headers
    $admin = Resolve-Path "$BinaryDirectory/ruvex-registry-admin$suffix"
    $reports = & $admin reports | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0 -or $reports.template -ne 'sample') { throw 'Report missing from moderation queue.' }
    & $admin resolve $reports.id --note 'Fixture resolved'
    if ($LASTEXITCODE -ne 0) { throw 'Report resolution failed.' }
    & $admin hide sample --note 'Fixture hidden'
    if ($LASTEXITCODE -ne 0 -or (Request Get 'search?q=MongoDB').slug) { throw 'Hidden template remained public.' }
    if ($VerifyArtifact) {
        if (!$CliBinary) { throw 'VerifyArtifact requires CliBinary' }
        & (Join-Path $PSScriptRoot 'test-registry-artifact.ps1') -Cli (Resolve-Path $CliBinary).Path -RegistryBase "http://127.0.0.1:$port" -Headers $headers -ArtifactUrl $ArtifactUrl -Hash $Hash
    }
    $null = Request Post 'auth/logout' @{} $headers
    Write-Output 'Registry HTTP and moderation smoke test passed.'
} finally {
    if (-not $server.HasExited) { Stop-Process -Id $server.Id }
}
