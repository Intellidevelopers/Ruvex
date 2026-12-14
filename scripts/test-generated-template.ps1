param(
    [Parameter(Mandatory)][string]$Binary,
    [Parameter(Mandatory)][string]$Template,
    [switch]$Offline
)
$ErrorActionPreference = 'Stop'
$binaryPath = (Resolve-Path -LiteralPath $Binary).Path
$sandbox = Join-Path ([IO.Path]::GetTempPath()) "ruvex-template-$([guid]::NewGuid().ToString('N'))"
New-Item -ItemType Directory -Path $sandbox | Out-Null
$env:RUVEX_HOME = Join-Path $sandbox 'config'
$project = Join-Path $sandbox 'project'
function Invoke-Checked([string]$Program, [string[]]$Arguments) {
    & $Program @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Program failed for $Template (exit $LASTEXITCODE)" }
}
$setup = if ($Offline) { '--offline' } else { '--install' }
Invoke-Checked $binaryPath @('create', $Template, 'sample-project', $setup, '--no-interactive', '--output', $project)
Push-Location $project
try {
    if ($Template -in @('rust-library', 'go-service', 'tauri-app')) {
        Invoke-Checked python @((Join-Path $PSScriptRoot 'test-component.py'), $binaryPath, $Template)
    }
    if ($Template -in @('rust-cli', 'go-cli', 'python-cli')) {
        Invoke-Checked python @((Join-Path $PSScriptRoot 'test-cli-subcommand.py'), $binaryPath, $Template)
    }
    if (Test-Path Cargo.toml) {
        $flags = if ($Offline) { @('--offline') } else { @() }
        if ($Template -in @('axum-api', 'actix-api')) {
            Invoke-Checked cargo (@('test', '--all-targets') + $flags)
            Invoke-Checked $binaryPath @('generate', '--feature', 'daily-report', '--dry-run')
            Invoke-Checked $binaryPath @('generate', '--feature', 'daily-report')
        }
        Invoke-Checked cargo (@('build', '--all-targets') + $flags)
        Invoke-Checked cargo (@('test', '--all-targets') + $flags)
        if ($Template -in @('axum-api', 'actix-api')) {
            Invoke-Checked python @((Join-Path $PSScriptRoot 'test-rust-feature.py'))
        }
    } elseif (Test-Path go.mod) {
        $env:GOTOOLCHAIN = 'local'
        if ($Offline) { $env:GOPROXY = 'off' }
        if ($Offline) { Invoke-Checked go @('mod', 'tidy') }
        if ($Template -in @('gin-api', 'echo-api', 'fiber-api')) {
            Invoke-Checked $binaryPath @('generate', '--feature', 'daily-report', '--dry-run')
            Invoke-Checked $binaryPath @('generate', '--feature', 'daily-report')
            Invoke-Checked python @((Join-Path $PSScriptRoot 'test-go-feature.py'))
        }
        Invoke-Checked go @('build', './...')
        Invoke-Checked go @('test', './...')
    } elseif (Test-Path package.json) {
        $npm = if ($IsWindows) { 'npm.cmd' } else { 'npm' }
        $package = Get-Content package.json -Raw | ConvertFrom-Json
        if ($Offline -and ($package.dependencies -or $package.devDependencies)) {
            $flags = if ($Offline) { @('--offline') } else { @() }
            Invoke-Checked $npm (@('install', '--no-audit', '--no-fund') + $flags)
        }
        if ($Template -in @('react-app', 'nextjs-app')) {
            Invoke-Checked $binaryPath @('generate', '--feature', 'daily-report')
        }
        if ($package.scripts.build) { Invoke-Checked $npm @('run', 'build') }
        if ($package.scripts.test) { Invoke-Checked $npm @('test') }
        if (Test-Path src-tauri/Cargo.toml) {
            Invoke-Checked $npm @('run', 'tauri', '--', 'build', '--no-bundle')
            Invoke-Checked cargo @('test', '--manifest-path', 'src-tauri/Cargo.toml')
        }
    } else {
        if ($Offline) { Invoke-Checked python @('-m', 'venv', '.venv') }
        $python = if ($IsWindows) { './.venv/Scripts/python.exe' } else { './.venv/bin/python' }
        if ($Offline -and (Test-Path requirements.txt)) {
            $flags = if ($Offline) { @('--no-index') } else { @() }
            Invoke-Checked $python (@('-m', 'pip', 'install', '-r', 'requirements.txt') + $flags)
        }
        if ($Template -in @('django-app', 'fastapi-api', 'flask-api')) {
            Invoke-Checked $binaryPath @('generate', '--feature', 'daily-report', '--dry-run')
            Invoke-Checked $binaryPath @('generate', '--feature', 'daily-report')
            Invoke-Checked $python @((Join-Path $PSScriptRoot 'test-python-feature.py'), $Template)
        }
        if (Test-Path manage.py) { Invoke-Checked $python @('manage.py', 'test') }
        elseif (Test-Path tests) { Invoke-Checked $python @('-m', 'unittest', 'discover', '-s', 'tests') }
        else { Invoke-Checked $python @('-c', 'from app import app; assert app is not None') }
    }
} finally { Pop-Location }
Write-Output "Verified generated template $Template"
