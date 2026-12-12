const assert = require('node:assert/strict');
const { spawn } = require('node:child_process');
const { createHash, generateKeyPairSync, sign } = require('node:crypto');
const fs = require('node:fs/promises');
const http = require('node:http');
const path = require('node:path');

const digest = bytes => createHash('sha256').update(bytes).digest('hex');

async function main() {
    const [binary, target] = process.argv.slice(2);
    assert.ok(binary && target, 'Usage: node scripts/test-signed-update.cjs BINARY TARGET');
    const scratch = path.resolve('.scratch');
    await fs.mkdir(scratch, { recursive: true });
    const directory = await fs.mkdtemp(path.join(scratch, 'signed-update-'));
    const executable = path.join(directory, path.basename(binary));
    await fs.copyFile(binary, executable);
    const original = await fs.readFile(executable);
    const replacement = Buffer.concat([original, Buffer.from('ruvex signed update test fixture')]);
    const { privateKey, publicKey } = generateKeyPairSync('ed25519');
    const rawKey = Buffer.from(publicKey.export({ format: 'jwk' }).x, 'base64url').toString('hex');
    let signatureIsValid = false;
    let bytesAreValid = true;
    let envelope;
    const server = http.createServer((request, response) => {
        if (request.url === '/latest.signed.json') {
            response.end(JSON.stringify(signatureIsValid ? envelope : { ...envelope, signature_hex: '00'.repeat(64) }));
        } else if (request.url === '/artifact') {
            response.end(bytesAreValid ? replacement : original);
        } else {
            response.writeHead(404).end();
        }
    });
    await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
    try {
        const base = `http://127.0.0.1:${server.address().port}`;
        const payload = Buffer.from(JSON.stringify({ purpose: 'ruvex-release-v1', identity: 'ruvex', version: '99.0.0', target, url: `${base}/artifact`, sha256: digest(replacement) }));
        envelope = { payload_hex: payload.toString('hex'), signature_hex: sign(null, payload, privateKey).toString('hex') };
        await fs.writeFile(path.join(directory, 'config.toml'), `update_url = "${base}"\n`);
        const run = (args = ['update', '--install', '--json']) => new Promise((resolve, reject) => {
            const child = spawn(executable, args, {
                env: { ...process.env, RUVEX_HOME: directory, RUVEX_RELEASE_PUBLIC_KEY: rawKey },
                timeout: 30000,
            });
            let stdout = '';
            let stderr = '';
            child.stdout.on('data', chunk => { stdout += chunk; });
            child.stderr.on('data', chunk => { stderr += chunk; });
            child.once('error', reject);
            child.once('close', code => resolve({ code, stdout, stderr }));
        });
        assert.match((await run()).stderr, /signature verification failed/);
        assert.equal(digest(await fs.readFile(executable)), digest(original));
        signatureIsValid = true;
        bytesAreValid = false;
        assert.match((await run()).stderr, /checksum mismatch/);
        assert.equal(digest(await fs.readFile(executable)), digest(original));
        bytesAreValid = true;
        const result = await run();
        assert.equal(result.code, 0, result.stderr);
        const output = JSON.parse(result.stdout);
        assert.equal(output.installed, true);
        assert.equal(digest(await fs.readFile(executable)), digest(replacement));
        assert.equal(digest(await fs.readFile(output.backup)), digest(original));
        const restart = await run(['--version']);
        assert.equal(restart.code, 0, restart.stderr);
        assert.match(restart.stdout, /^ruvex /i);
        console.log('Signed update installed; backup, tamper rejection and checksum rejection verified.');
    } finally {
        server.close();
    }
}

main().catch(error => { console.error(error); process.exitCode = 1; });
