const fs = require('node:fs');
const path = require('node:path');
const os = require('node:os');
const crypto = require('node:crypto');
const { execFileSync } = require('node:child_process');

// Input is the merged output of this repository's six binary release jobs.
const root = path.resolve(__dirname, '..');
const pkg = path.join(root, 'npm');
const { version } = require(path.join(pkg, 'package.json'));
const archives = path.resolve(process.argv[2] || 'archives');
const staging = fs.mkdtempSync(path.join(os.tmpdir(), 'ruvex-npm-'));
const targets = {
  'win32-x64': 'x86_64-pc-windows-msvc',
  'win32-arm64': 'aarch64-pc-windows-msvc',
  'darwin-x64': 'x86_64-apple-darwin',
  'darwin-arm64': 'aarch64-apple-darwin',
  'linux-x64': 'x86_64-unknown-linux-gnu',
  'linux-arm64': 'aarch64-unknown-linux-gnu',
};

try {
  for (const [platform, target] of Object.entries(targets)) {
    const windows = platform.startsWith('win32');
    const folder = 'ruvex-' + version + '-' + target;
    const filename = folder + (windows ? '.zip' : '.tar.gz');
    const archive = path.join(archives, filename);
    const expected = fs.readFileSync(archive + '.sha256', 'utf8').trim();
    const actual = crypto.createHash('sha256').update(fs.readFileSync(archive)).digest('hex');
    if (expected !== actual + '  ' + filename) throw new Error('Invalid checksum: ' + filename);
    const binary = windows ? 'ruvex.exe' : 'ruvex';
    const dest = path.join(staging, platform);
    fs.mkdirSync(dest);
    // Emit only the named member. Archive paths never become local output paths.
    const output = fs.openSync(path.join(dest, binary), 'wx', 0o755);
    try {
      if (windows && process.platform !== 'win32') {
        execFileSync('unzip', ['-p', archive, folder + '/' + binary], { stdio: ['ignore', output, 'inherit'] });
      } else {
        execFileSync('tar', ['-xOf', archive, folder + '/' + binary], { stdio: ['ignore', output, 'inherit'] });
      }
    } finally { fs.closeSync(output); }
    if (!fs.statSync(path.join(dest, binary)).size) throw new Error('Empty binary: ' + filename);
  }
  fs.cpSync(staging, path.join(pkg, 'native'), { recursive: true });
  fs.copyFileSync(path.join(root, 'LICENSE-MIT'), path.join(pkg, 'LICENSE-MIT'));
} finally {
  fs.rmSync(staging, { recursive: true, force: true });
}
