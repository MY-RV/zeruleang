const vscode = require('vscode');
const fs = require('fs');
const os = require('os');
const path = require('path');
const { LanguageClient } = require('vscode-languageclient/node');

let client;

// Cursor y VS Code abiertos desde el Dock no siempre ven el PATH de la terminal: si no hay ruta
// configurada, se busca zer en los lugares de Go antes de confiar en el PATH.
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
  const watcher = vscode.workspace.createFileSystemWatcher('**/*.zr');
  context.subscriptions.push(watcher);
  client = new LanguageClient(
    'zerulean',
    'zerulean',
    { command, args: ['lsp'] },
    {
      documentSelector: [{ scheme: 'file', language: 'zerulean' }],
      synchronize: { fileEvents: watcher },
      outputChannelName: 'zr Language Server',
    },
  );
  context.subscriptions.push(client);
  try {
    await client.start();
  } catch (err) {
    vscode.window.showErrorMessage(`zerulean: no se pudo iniciar \`${command} lsp\`. Revisa el ajuste zerulean.server.path. (${err.message || err})`);
  }
}

function deactivate() {
  return client?.stop();
}

module.exports = { activate, deactivate };
