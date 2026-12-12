param([string]$BinaryDirectory = 'target/debug', [string]$CliBinary, [switch]$VerifyArtifact)
$BinaryDirectory = (Resolve-Path $BinaryDirectory).Path
if ($CliBinary) { $CliBinary = (Resolve-Path $CliBinary).Path }
$oldOrigins = $env:RUVEX_ARTIFACT_ORIGINS
$ErrorActionPreference = 'Stop'
$work = (New-Item -ItemType Directory -Path (Join-Path ([IO.Path]::GetTempPath()) "ruvex-artifact-$([guid]::NewGuid().ToString('N'))")).FullName
$oldHome = $env:RUVEX_HOME
$oldCA = $env:RUVEX_EXTRA_CA_CERT
$env:RUVEX_HOME = Join-Path $work 'config'
$server = $null
Push-Location -LiteralPath $work
try {
    $openssl = (Get-Command openssl -ErrorAction SilentlyContinue).Source
    if (!$openssl -and $IsWindows) { $openssl = Join-Path $env:ProgramFiles 'Git/usr/bin/openssl.exe' }
    & $openssl req -x509 -newkey rsa:2048 -nodes -days 1 -subj '/CN=Ruvex fixture CA' -addext 'basicConstraints=critical,CA:TRUE' -keyout ca.key -out ca.pem 2>ca.log
    if ($LASTEXITCODE -ne 0) { throw 'Test CA creation failed' }
    & $openssl req -newkey rsa:2048 -nodes -subj '/CN=localhost' -keyout server.key -out server.csr 2>csr.log
    if ($LASTEXITCODE -ne 0) { throw 'Test certificate request failed' }
    "subjectAltName=IP:127.0.0.1`nextendedKeyUsage=serverAuth" | Set-Content extensions
    & $openssl x509 -req -in server.csr -CA ca.pem -CAkey ca.key -CAcreateserial -days 1 -extfile extensions -out server.pem 2>cert.log
    if ($LASTEXITCODE -ne 0) { throw 'Test certificate issuance failed' }
    $source = New-Item -ItemType Directory source
    "manifest_version = 1`n[template]`nid='fixture'`nname='Fixture'`ndescription='HTTP integration'`nversion='1.0.0'`nlanguage='text'" | Set-Content source/ruvex.toml
    'Hello {{ project_name }}' | Set-Content source/README.md
    [IO.Compression.ZipFile]::CreateFromDirectory($source.FullName, (Join-Path $work sample.zip))
    $hash = (Get-FileHash sample.zip).Hash.ToLowerInvariant()
    $python = if ($env:RUVEX_TEST_PYTHON) { $env:RUVEX_TEST_PYTHON } elseif ($IsWindows) { (Get-Command python).Source } else { (Get-Command python3).Source }
    $start = @{ FilePath=$python; WorkingDirectory=$work; ArgumentList=('"' + (Join-Path $PSScriptRoot 'test-artifact-server.py') + '"'); PassThru=$true }
    if ($IsWindows) { $start.WindowStyle = 'Hidden' }
    $server = Start-Process @start
    for ($i=0; $i -lt 100 -and !(Test-Path port); $i++) { if($server.HasExited){ throw 'TLS fixture exited' }; Start-Sleep -Milliseconds 100 }
    $port = [int](Get-Content port -Raw)
    $env:RUVEX_ARTIFACT_ORIGINS = "https://127.0.0.1:$port"
    $env:RUVEX_EXTRA_CA_CERT = Join-Path $work ca.pem
    if ($VerifyArtifact -and $CliBinary) {
        $oldGitConfig = $env:GIT_CONFIG_GLOBAL
        $oldGitCA = $env:GIT_SSL_CAINFO
        try {
            if ($IsWindows) {
                $env:GIT_CONFIG_GLOBAL = Join-Path $work fixture.gitconfig
                git config --file $env:GIT_CONFIG_GLOBAL http.sslBackend openssl
                if ($LASTEXITCODE) { throw 'Fixture Git TLS configuration failed' }
            }
            $env:GIT_SSL_CAINFO = $env:RUVEX_EXTRA_CA_CERT
            git -C source init -q
            if ($LASTEXITCODE) { throw 'Fixture git init failed' }
            git -C source add README.md ruvex.toml
            if ($LASTEXITCODE) { throw 'Fixture git add failed' }
            git -C source -c user.name=Fixture -c user.email=fixture@example.invalid -c commit.gpgsign=false commit -qm fixture
            if ($LASTEXITCODE) { throw 'Fixture git commit failed' }
            $revision = git -C source rev-parse HEAD
            git clone -q --bare source fixture.git
            if ($LASTEXITCODE) { throw 'Fixture bare repository failed' }
            git --git-dir=fixture.git update-server-info
            if ($LASTEXITCODE) { throw 'Fixture HTTP metadata failed' }
            & $CliBinary template add "$env:RUVEX_ARTIFACT_ORIGINS/fixture.git" --reference $revision --pinned --quiet
            if ($LASTEXITCODE) { throw 'HTTPS template registration failed' }
            & $CliBinary create fixture git-demo --offline --no-interactive --quiet
            if ($LASTEXITCODE -or (Get-Content git-demo/README.md -Raw).Trim() -ne 'Hello git-demo') { throw 'Offline generation from pinned Git snapshot failed' }
            & $CliBinary template remove fixture --quiet
            if ($LASTEXITCODE) { throw 'Fixture removal failed' }
            'Pinned HTTPS Git template generated offline.'
        } finally { $env:GIT_SSL_CAINFO = $oldGitCA; $env:GIT_CONFIG_GLOBAL = $oldGitConfig }
    }
    & (Join-Path $PSScriptRoot 'test-registry-http.ps1') -BinaryDirectory $BinaryDirectory -CliBinary $CliBinary -VerifyArtifact:$VerifyArtifact -ArtifactUrl "$env:RUVEX_ARTIFACT_ORIGINS/sample.zip" -Hash $hash
} finally {
    if ($server -and !$server.HasExited) { Stop-Process -Id $server.Id }
    $env:RUVEX_ARTIFACT_ORIGINS = $oldOrigins
    Pop-Location
    $env:RUVEX_HOME = $oldHome
    $env:RUVEX_EXTRA_CA_CERT = $oldCA
    foreach ($key in @('ca.key','server.key')) { $file=Join-Path $work $key; if(Test-Path -LiteralPath $file){ Remove-Item -LiteralPath $file } }
}
