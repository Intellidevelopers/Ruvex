#!/usr/bin/env node
const path = require('node:path');
const { spawnSync } = require('node:child_process');

const target = process.platform + '-' + process.arch;
const executable = process.platform === 'win32' ? 'ruvex.exe' : 'ruvex';
const binary = path.join(__dirname, '..', 'native', target, executable);
const result = spawnSync(binary, process.argv.slice(2), { stdio: 'inherit' });
if (result.error) {
  console.error('Could not start the Ruvex binary for ' + target + ': ' + result.error.message);
  process.exitCode = 1;
} else if (result.signal) {
  process.kill(process.pid, result.signal);
} else {
  process.exitCode = result.status;
}
