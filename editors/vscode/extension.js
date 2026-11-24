// Starts `lume lsp` for .lume files: Lume's own errors and warnings appear
// in the editor as you type, with hover, go to definition, completion,
// references, rename, formatting, the outline, signature help, quick fixes,
// inlay hints, type definitions and workspace symbols, all from the server. Highlighting comes from
// syntaxes/lume.tmLanguage.json. The commands run the file, or its tests,
// in a terminal.
const vscode = require("vscode");
const path = require("path");
const fs = require("fs");
const { LanguageClient } = require("vscode-languageclient/node");

let client;

function lumeCommand() {
  return vscode.workspace.getConfiguration("lume").get("path") || "lume";
}

// a path as one word for the shell
function quoted(p) {
  return process.platform === "win32" ? `"${p}"` : `'${p.replace(/'/g, `'\\''`)}'`;
}

// the folder of the package a file belongs to: the nearest above it with a
// lume.toml, or none
function packageOf(file) {
  let dir = path.dirname(file);
  for (;;) {
    if (fs.existsSync(path.join(dir, "lume.toml"))) return dir;
    const up = path.dirname(dir);
    if (up === dir) return undefined;
    dir = up;
  }
}

// `lume <what> ...` for the Lume file in the editor, in a terminal of its
// own, the file saved first
async function inTerminal(what) {
  const editor = vscode.window.activeTextEditor;
  if (!editor || editor.document.languageId !== "lume") {
    vscode.window.showInformationMessage("Lume: open a .lume file first.");
    return;
  }
  await editor.document.save();
  const file = editor.document.uri.fsPath;
  const pkg = packageOf(file);
  // a package's tests are all its files'; a file on its own, its own
  const args = what === "test" && pkg ? "test" : `${what} ${quoted(file)}`;
  const cwd = what === "test" && pkg ? pkg : path.dirname(file);
  let term = vscode.window.terminals.find((t) => t.name === "Lume");
  if (!term) term = vscode.window.createTerminal({ name: "Lume", cwd });
  term.show(true);
  term.sendText(`cd ${quoted(cwd)} && ${quoted(lumeCommand())} ${args}`);
}

function activate(context) {
  const command = lumeCommand();
  const folder = vscode.workspace.workspaceFolders?.[0]?.uri.fsPath;
  const server = { command, args: ["lsp"], options: folder ? { cwd: folder } : {} };
  client = new LanguageClient("lume", "Lume", server, {
    documentSelector: [{ scheme: "file", language: "lume" }],
  });
  client.start().catch((e) => {
    vscode.window.showWarningMessage(
      `Lume: could not start \`${command} lsp\` (${e.message}). Set "lume.path" to the lume command.`
    );
  });
  context.subscriptions.push(
    { dispose: () => client && client.stop() },
    vscode.commands.registerCommand("lume.run", () => inTerminal("run")),
    vscode.commands.registerCommand("lume.test", () => inTerminal("test"))
  );
}

function deactivate() {
  return client ? client.stop() : undefined;
}

module.exports = { activate, deactivate };
