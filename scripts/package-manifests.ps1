param(
    [Parameter(Mandatory)][string]$Version,
    [Parameter(Mandatory)][string]$Repository,
    [Parameter(Mandatory)][string]$Archives,
    [Parameter(Mandatory)][string]$Output
)
$ErrorActionPreference = 'Stop'
if ($Version -cnotmatch '^\d+\.\d+\.\d+(?:-[A-Za-z0-9.-]+)?$' -or $Repository -cnotmatch '^[A-Za-z0-9_-]+/[A-Za-z0-9_.-]+$') {
    throw 'Expected a semantic release version and a GitHub owner/repository.'
}
$base = "https://github.com/$Repository/releases/download/v$Version"
function Asset([string]$Target, [string]$Extension) {
    $folder = "ruvex-$Version-$Target"
    $name = "$folder.$Extension"
    $archive = Join-Path $Archives $name
    $digest = (Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash.ToLowerInvariant()
    $expected = (Get-Content -LiteralPath "$archive.sha256" -Raw).Trim()
    if ($expected -cne "$digest  $name") { throw "Checksum mismatch for $name" }
    [ordered]@{ url = "$base/$name"; hash = $digest; extract_dir = $folder }
}
$windows = [ordered]@{
    '64bit' = Asset 'x86_64-pc-windows-msvc' 'zip'
    arm64 = Asset 'aarch64-pc-windows-msvc' 'zip'
}
$formula = @('class Ruvex < Formula', '  desc "Generate projects from reusable templates"', "  homepage `"https://github.com/$Repository`"", "  version `"$Version`"", '  license "MIT"')
foreach ($platform in @('macos', 'linux')) {
    $suffix = if ($platform -eq 'macos') { 'apple-darwin' } else { 'unknown-linux-gnu' }
    $arm = Asset "aarch64-$suffix" 'tar.gz'
    $intel = Asset "x86_64-$suffix" 'tar.gz'
    $formula += @('', "  on_$platform do", '    if Hardware::CPU.arm?', "      url `"$($arm.url)`"", "      sha256 `"$($arm.hash)`"", '    else', "      url `"$($intel.url)`"", "      sha256 `"$($intel.hash)`"", '    end', '  end')
}
$formula += @('', '  def install', '    bin.install "ruvex"', '  end', '', '  test do', '    system bin/"ruvex", "--version"', '  end', 'end')
$scoop = [ordered]@{version=$Version; description='Project scaffolding CLI'; homepage="https://github.com/$Repository"; license='MIT'; architecture=$windows; bin='ruvex.exe'}
New-Item -ItemType Directory -Path $Output -Force | Out-Null
$formula | Set-Content -LiteralPath (Join-Path $Output 'ruvex.rb') -Encoding utf8NoBOM
$scoop | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $Output 'ruvex.json') -Encoding utf8NoBOM
