const fs = require('node:fs');
const path = require('node:path');

for (const os of ['win32', 'darwin', 'linux']) {
  for (const arch of ['x64', 'arm64']) {
    const binary = path.join(__dirname, 'native', os + '-' + arch, os === 'win32' ? 'ruvex.exe' : 'ruvex');
    if (!fs.lstatSync(binary).isFile() || fs.statSync(binary).size === 0) {
      throw new Error('Missing release binary: ' + binary);
    }
    fs.chmodSync(binary, 0o755);
  }
}
for (const name of ['LICENSE-MIT', 'README.md']) {
  fs.accessSync(path.join(__dirname, name));
}
