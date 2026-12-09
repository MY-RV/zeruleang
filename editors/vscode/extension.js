const vscode = require('vscode');
const { LanguageClient, TransportKind } = require('vscode-languageclient/node');

let client;

async function activate(context) {
  const command = vscode.workspace.getConfiguration('zerulean').get('server.path', 'zer');
  const watcher = vscode.workspace.createFileSystemWatcher('**/*.zr');
  context.subscriptions.push(watcher);
  client = new LanguageClient(
    'zerulean',
    'zerulean',
    { command, args: ['lsp'], transport: TransportKind.stdio },
    {
      documentSelector: [{ scheme: 'file', language: 'zerulean' }],
      synchronize: { fileEvents: watcher },
      outputChannelName: 'zr Language Server',
    },
  );
  context.subscriptions.push(client);
  await client.start();
}

function deactivate() {
  return client?.stop();
}

module.exports = { activate, deactivate };
