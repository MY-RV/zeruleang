const vscode = require('vscode');
const fs = require('fs');
const os = require('os');
const path = require('path');
const { LanguageClient } = require('vscode-languageclient/node');

let client;

// Cursor and VS Code do not always see the terminal PATH when opened from the Dock: with no
// configured path, look for zer where Go installs it before relying on PATH.
function findZer() {
  const configured = vscode.workspace.getConfiguration('zerulean').get('server.path', '');
  if (configured && configured !== 'zer') return configured;
  const gopath = process.env.GOPATH || path.join(os.homedir(), 'go');
  for (const p of [path.join(gopath, 'bin', 'zer'), path.join(os.homedir(), 'go', 'bin', 'zer')]) {
    if (fs.existsSync(p)) return p;
  }
  return 'zer';
}

async function activate(context) {
  const command = findZer();
  const watcher = vscode.workspace.createFileSystemWatcher('**/{*.zr,zerulean.comp}');
  context.subscriptions.push(watcher);
  client = new LanguageClient(
    'zerulean',
    'Zerulean',
    { command, args: ['lsp'] },
    {
      documentSelector: [{ scheme: 'file', language: 'zerulean' }],
      synchronize: { fileEvents: watcher },
      outputChannelName: 'Zerulean Language Server',
    },
  );
  context.subscriptions.push(client);
  try {
    await client.start();
  } catch (err) {
    vscode.window.showErrorMessage(`Zerulean: could not start \`${command} lsp\`. Check the zerulean.server.path setting. (${err.message || err})`);
  }
}

function deactivate() {
  return client?.stop();
}

module.exports = { activate, deactivate };
