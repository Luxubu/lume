//! `lume lsp`: a language server over stdin and stdout.
//!
//! It speaks just enough of the Language Server Protocol to put Lume's own
//! errors and warnings in an editor as the file is typed: the editor sends
//! the whole text on every change, the server checks the program that text
//! belongs to — the package's `main.lume`, or the program whose imports reach
//! the file, or the file on its own — and publishes what `lume check` would
//! print, file by file. The checking is the compiler's, unchanged; unsaved
//! text reaches it through `diag::set_overlay`.

use std::collections::{HashMap, HashSet};
use crate::Shown;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::{diag, loader, manifest};

pub fn serve() {
    let stdin = std::io::stdin();
    let mut input = stdin.lock();
    let mut server = Server { open: HashMap::new(), published: HashMap::new(), index: HashMap::new(), clean: HashMap::new(), outlines: HashMap::new(), shutting_down: false };
    loop {
        let msg = match read_message(&mut input) {
            Ok(m) => m,
            // the editor has gone: nothing more will come
            Err(Read::End(why)) => {
                log(&format!("stopping: {}", why));
                return;
            }
            // one message that cannot be read is passed over, as the
            // protocol asks; the next may be fine
            Err(Read::Bad(why)) => {
                log(&format!("passed over a message: {}", why));
                continue;
            }
        };
        log(&format!("got {}", msg.get("method").and_then(|m| m.as_str()).unwrap_or("a reply")));
        if let Some(code) = server.handle(&msg) {
            log(&format!("exiting with {}", code));
            std::process::exit(code);
        }
    }
}

/// Why a message could not be read: the input ended, or this one was bad.
enum Read {
    End(String),
    Bad(String),
}

/// `LUME_LSP_LOG=<file>`: each message the server reads, and why it stops,
/// appended to that file — for finding out what an editor and the server
/// said to each other.
fn log(line: &str) {
    if let Ok(path) = std::env::var("LUME_LSP_LOG") {
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(f, "{}", line);
        }
    }
}

/// One message: `Content-Length: n`, a blank line, then `n` bytes of JSON.
fn read_message(input: &mut impl BufRead) -> Result<Value, Read> {
    let mut len: Option<usize> = None;
    loop {
        let mut line = String::new();
        match input.read_line(&mut line) {
            Ok(0) => return Err(Read::End("the input ended".into())),
            Ok(_) => {}
            Err(e) => return Err(Read::End(format!("reading a header: {}", e))),
        }
        let line = line.trim_end();
        if line.is_empty() {
            // blank lines before a header are no message yet
            if len.is_some() {
                break;
            }
            continue;
        }
        if let Some(v) = line.strip_prefix("Content-Length:") {
            len = v.trim().parse().ok();
        }
    }
    let n = len.unwrap_or(0);
    let mut buf = vec![0u8; n];
    if let Err(e) = input.read_exact(&mut buf) {
        return Err(Read::End(format!("reading a body of {} bytes: {}", n, e)));
    }
    serde_json::from_slice(&buf).map_err(|e| Read::Bad(format!("a body of {} bytes is not JSON ({}): {}", n, e, String::from_utf8_lossy(&buf).chars().take(200).collect::<String>())))
}

fn send(msg: &Value) {
    let body = msg.to_string();
    let mut out = std::io::stdout().lock();
    let _ = write!(out, "Content-Length: {}\r\n\r\n{}", body.len(), body);
    let _ = out.flush();
}

struct Server {
    /// uri -> the file it names, for every document the editor has open
    open: HashMap<String, PathBuf>,
    /// for each program checked (by its entry file), the uris last given
    /// diagnostics, so a fixed file is cleared and another program's are not
    published: HashMap<PathBuf, HashSet<String>>,
    /// for each program, what its last check that got far enough learned
    /// about names (a file that does not parse, as while typing `x.`,
    /// leaves the one before in place)
    index: HashMap<PathBuf, diag::Index>,
    /// for each program, whether its last check found no error: renaming
    /// wants every use known
    clean: HashMap<PathBuf, bool>,
    /// each Lume file's symbols, flat, as last read, by when it was changed:
    /// workspace symbols ask again at every key
    outlines: HashMap<PathBuf, (std::time::SystemTime, Vec<Value>)>,
    shutting_down: bool,
}

impl Server {
    /// Handles one message; `Some(code)` when the server should exit.
    fn handle(&mut self, msg: &Value) -> Option<i32> {
        let method = msg.get("method").and_then(|m| m.as_str()).unwrap_or("");
        let id = msg.get("id").cloned();
        let params = msg.get("params").cloned().unwrap_or(Value::Null);
        match method {
            "initialize" => {
                send(&json!({ "jsonrpc": "2.0", "id": id, "result": {
                    "capabilities": {
                        "textDocumentSync": { "openClose": true, "change": 1, "save": { "includeText": false } },
                        "hoverProvider": true,
                        "completionProvider": { "triggerCharacters": ["."] },
                        "definitionProvider": true,
                        "referencesProvider": true,
                        "renameProvider": { "prepareProvider": true },
                        "documentFormattingProvider": true,
                        "documentSymbolProvider": true,
                        "signatureHelpProvider": { "triggerCharacters": ["(", ","] },
                        "codeActionProvider": { "codeActionKinds": ["quickfix"] },
                        "inlayHintProvider": true,
                        "typeDefinitionProvider": true,
                        "workspaceSymbolProvider": true
                    },
                    "serverInfo": { "name": "lume", "version": env!("CARGO_PKG_VERSION") }
                }}));
            }
            "shutdown" => {
                self.shutting_down = true;
                send(&json!({ "jsonrpc": "2.0", "id": id, "result": null }));
            }
            "exit" => return Some(if self.shutting_down { 0 } else { 1 }),
            "textDocument/didOpen" => {
                let uri = str_at(&params, &["textDocument", "uri"]);
                let text = str_at(&params, &["textDocument", "text"]);
                if let Some(path) = uri_to_path(&uri) {
                    diag::set_overlay(&path, text);
                    self.open.insert(uri.clone(), path.clone());
                    self.check(&path);
                }
            }
            "textDocument/didChange" => {
                let uri = str_at(&params, &["textDocument", "uri"]);
                // full sync: the last change holds the whole text
                let text = params.get("contentChanges").and_then(|c| c.as_array()).and_then(|a| a.last()).and_then(|c| c.get("text")).and_then(|t| t.as_str()).map(|s| s.to_string());
                if let (Some(path), Some(text)) = (uri_to_path(&uri), text) {
                    diag::set_overlay(&path, text);
                    self.check(&path);
                }
            }
            "textDocument/didSave" => {
                if let Some(path) = uri_to_path(&str_at(&params, &["textDocument", "uri"])) {
                    self.check(&path);
                }
            }
            "textDocument/didClose" => {
                let uri = str_at(&params, &["textDocument", "uri"]);
                if let Some(path) = self.open.remove(&uri) {
                    diag::clear_overlay(&path);
                }
                // a closed file's messages go with it
                let mut had = false;
                for set in self.published.values_mut() {
                    had |= set.remove(&uri);
                }
                if had {
                    publish(&uri, Vec::new());
                }
            }
            "textDocument/completion" => {
                let path = uri_to_path(&str_at(&params, &["textDocument", "uri"]));
                let line = params.pointer("/position/line").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                let character = params.pointer("/position/character").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                let items = match path {
                    Some(p) => self.complete(&p, line, character),
                    None => Vec::new(),
                };
                send(&json!({ "jsonrpc": "2.0", "id": id, "result": { "isIncomplete": false, "items": items } }));
            }
            "textDocument/hover" | "textDocument/definition" => {
                let path = uri_to_path(&str_at(&params, &["textDocument", "uri"]));
                let line = params.pointer("/position/line").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                let character = params.pointer("/position/character").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                let result = match path {
                    Some(p) => self.answer(method, &p, line, character),
                    None => Value::Null,
                };
                send(&json!({ "jsonrpc": "2.0", "id": id, "result": result }));
            }
            "textDocument/formatting" => {
                let result = uri_to_path(&str_at(&params, &["textDocument", "uri"])).map(|p| formatting(&p)).unwrap_or(Value::Null);
                send(&json!({ "jsonrpc": "2.0", "id": id, "result": result }));
            }
            "textDocument/documentSymbol" => {
                let result = uri_to_path(&str_at(&params, &["textDocument", "uri"])).map(|p| symbols(&p)).unwrap_or(Value::Null);
                send(&json!({ "jsonrpc": "2.0", "id": id, "result": result }));
            }
            "textDocument/references" | "textDocument/rename" | "textDocument/prepareRename" => {
                let path = uri_to_path(&str_at(&params, &["textDocument", "uri"]));
                let line = params.pointer("/position/line").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                let character = params.pointer("/position/character").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                let answer = match path {
                    None => Ok(Value::Null),
                    Some(p) => match method {
                        "textDocument/references" => {
                            let with_decl = params.pointer("/context/includeDeclaration").and_then(|v| v.as_bool()).unwrap_or(true);
                            Ok(self.references(&p, line, character, with_decl))
                        }
                        "textDocument/prepareRename" => self.prepare_rename(&p, line, character),
                        _ => self.rename(&p, line, character, &str_at(&params, &["newName"])),
                    },
                };
                match answer {
                    Ok(result) => send(&json!({ "jsonrpc": "2.0", "id": id, "result": result })),
                    // why it cannot be renamed, for the editor to show
                    Err(why) => send(&json!({ "jsonrpc": "2.0", "id": id, "error": { "code": -32803, "message": why } })),
                }
            }
            "textDocument/signatureHelp" => {
                let path = uri_to_path(&str_at(&params, &["textDocument", "uri"]));
                let line = params.pointer("/position/line").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                let character = params.pointer("/position/character").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                let result = path.map(|p| self.signature_help(&p, line, character)).unwrap_or(Value::Null);
                send(&json!({ "jsonrpc": "2.0", "id": id, "result": result }));
            }
            "textDocument/inlayHint" => {
                let path = uri_to_path(&str_at(&params, &["textDocument", "uri"]));
                let from = params.pointer("/range/start/line").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                let to = params.pointer("/range/end/line").and_then(|v| v.as_u64()).unwrap_or(u32::MAX as u64) as usize;
                let result = path.map(|p| self.inlay_hints(&p, from, to)).unwrap_or(Value::Null);
                send(&json!({ "jsonrpc": "2.0", "id": id, "result": result }));
            }
            "textDocument/typeDefinition" => {
                let path = uri_to_path(&str_at(&params, &["textDocument", "uri"]));
                let line = params.pointer("/position/line").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                let character = params.pointer("/position/character").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                let result = path.map(|p| self.type_definition(&p, line, character)).unwrap_or(Value::Null);
                send(&json!({ "jsonrpc": "2.0", "id": id, "result": result }));
            }
            "workspace/symbol" => {
                let result = self.workspace_symbols(&str_at(&params, &["query"]));
                send(&json!({ "jsonrpc": "2.0", "id": id, "result": result }));
            }
            "textDocument/codeAction" => {
                let uri = str_at(&params, &["textDocument", "uri"]);
                let result = uri_to_path(&uri).map(|p| code_actions(&uri, &p, &params)).unwrap_or(Value::Null);
                send(&json!({ "jsonrpc": "2.0", "id": id, "result": result }));
            }
            _ => {
                // a request we do not answer still gets an answer
                if id.is_some() && !method.is_empty() {
                    send(&json!({ "jsonrpc": "2.0", "id": id, "error": { "code": -32601, "message": format!("`{}` is not supported", method) } }));
                }
            }
        }
        None
    }

    /// Checks the program `path` belongs to and publishes its diagnostics.
    fn check(&mut self, path: &Path) {
        let entry = entry_for(path);
        log(&format!("checking {}", entry.shown()));
        let run = std::panic::catch_unwind(|| diag::indexed(|| diag::collecting(|| crate::compile_to_rust(&entry, true))));
        let mut ds: Vec<diag::Diagnostic> = Vec::new();
        match run {
            Ok(((r, warnings), ix)) => {
                if !ix.uses.is_empty() || !self.index.contains_key(&entry) {
                    self.index.insert(entry.clone(), ix);
                }
                ds.extend(warnings.iter().flat_map(|w| diag::parse(w)));
                self.clean.insert(entry.clone(), r.is_ok());
                if let Err(e) = r {
                    ds.extend(diag::parse(&e));
                }
            }
            Err(_) => ds.push(diag::Diagnostic {
                severity: "error".into(),
                file: Some(entry.shown().to_string()),
                line: 1,
                col: 1,
                message: "the Lume compiler stopped while checking this program; `lume check` on it will show where".into(),
                help: None,
            }),
        }
        // by file; a message with no place goes on the file being edited
        let cwd = std::env::current_dir().unwrap_or_default();
        let mut by_uri: HashMap<String, Vec<Value>> = HashMap::new();
        for d in &ds {
            let file = match &d.file {
                Some(f) => cwd.join(f),
                None => path.to_path_buf(),
            };
            let file = crate::canonical(&file).unwrap_or(file);
            let text = diag::read_source(&file).unwrap_or_default();
            by_uri.entry(self.uri_for(&file)).or_default().push(to_lsp(d, &text));
        }
        let now: HashSet<String> = by_uri.keys().cloned().collect();
        let before = self.published.remove(&entry).unwrap_or_default();
        for stale in before.difference(&now) {
            publish(stale, Vec::new());
        }
        // the edited file is always published, so a fix clears it at once
        let here = self.uri_for(&crate::canonical(path).unwrap_or(path.to_path_buf()));
        if !now.contains(&here) && !before.contains(&here) {
            publish(&here, Vec::new());
        }
        for (uri, list) in by_uri {
            publish(&uri, list);
        }
        log(&format!("checked {}", entry.shown()));
        self.published.insert(entry, now);
    }
}

fn publish(uri: &str, diagnostics: Vec<Value>) {
    log(&format!("publishing {} for {}", diagnostics.len(), uri));
    send(&json!({ "jsonrpc": "2.0", "method": "textDocument/publishDiagnostics", "params": { "uri": uri, "diagnostics": diagnostics } }));
}

/// A Lume diagnostic as the protocol has it: zero-based, in UTF-16 units,
/// covering the word the error points at.
fn to_lsp(d: &diag::Diagnostic, text: &str) -> Value {
    let line = d.line.saturating_sub(1);
    let src_line = text.lines().nth(line).unwrap_or("");
    let chars: Vec<char> = src_line.chars().collect();
    let start = d.col.saturating_sub(1).min(chars.len());
    let mut end = start;
    while end < chars.len() && (chars[end].is_alphanumeric() || chars[end] == '_' || chars[end] == '?' || chars[end] == '!') {
        end += 1;
    }
    if end == start {
        end = (start + 1).min(chars.len().max(start + 1));
    }
    let u16_at = |i: usize| chars[..i.min(chars.len())].iter().map(|c| c.len_utf16()).sum::<usize>() + i.saturating_sub(chars.len());
    let message = match &d.help {
        Some(h) => format!("{}\nhelp: {}", d.message, h),
        None => d.message.clone(),
    };
    json!({
        "range": {
            "start": { "line": line, "character": u16_at(start) },
            "end": { "line": line, "character": u16_at(end) }
        },
        "severity": if d.severity == "warning" { 2 } else { 1 },
        "source": "lume",
        "message": message
    })
}

impl Server {
    /// The uri to name a file by: the editor's own for a document it has
    /// open — `file:///d%3A/x.lume` from VS Code on Windows, say — so it
    /// knows the file again; one of the server's making for any other.
    fn uri_for(&self, file: &Path) -> String {
        // (in a fixed order: a file open under two uris always gets the same)
        let mut open: Vec<(&String, &PathBuf)> = self.open.iter().collect();
        open.sort();
        for (uri, p) in open {
            if crate::canonical(p).ok().as_deref() == Some(file) || p.as_path() == file {
                return uri.clone();
            }
        }
        path_to_uri(file)
    }

    /// Hover or definition at a position: the name under the cursor, looked
    /// up among the names the last check of its program resolved.
    fn answer(&mut self, method: &str, path: &Path, line: usize, character: usize) -> Value {
        let entry = entry_for(path);
        if !self.index.contains_key(&entry) {
            self.check(path);
        }
        let text = diag::read_source(path).unwrap_or_default();
        let (word, start) = match word_at(&text, line, character) {
            Some(w) => w,
            None => return Value::Null,
        };
        let me = crate::canonical(path).unwrap_or(path.to_path_buf());
        let cwd = std::env::current_dir().unwrap_or_default();
        let same_file = |f: &str| {
            let p = cwd.join(f);
            crate::canonical(&p).unwrap_or(p) == me
        };
        let uses = match self.index.get(&entry) {
            Some(ix) => &ix.uses,
            None => return Value::Null,
        };
        let here: Vec<&diag::Use> = uses.iter().filter(|u| u.line == line + 1 && u.name == word && same_file(&u.file)).collect();
        let hit = here.iter().find(|u| u.col == start + 1).or_else(|| here.first());
        let u = match hit {
            Some(u) => *u,
            None => return Value::Null,
        };
        let range = json!({ "start": { "line": line, "character": utf16_col(&text, line, start) }, "end": { "line": line, "character": utf16_col(&text, line, start + word.chars().count()) } });
        if method == "textDocument/hover" {
            return json!({ "contents": { "kind": "markdown", "value": format!("```lume\n{}\n```", u.hover) }, "range": range });
        }
        let (file, dline, dcol) = match &u.def {
            Some(d) => d.clone(),
            None => return Value::Null,
        };
        let target = cwd.join(&file);
        let target = crate::canonical(&target).unwrap_or(target);
        let dtext = diag::read_source(&target).unwrap_or_default();
        // a column of 0: the name's first appearance on that line
        let dstart = if dcol > 0 {
            dcol - 1
        } else {
            let l = dtext.lines().nth(dline.saturating_sub(1)).unwrap_or("");
            find_word(l, &word).unwrap_or(0)
        };
        let dl = dline.saturating_sub(1);
        json!({ "uri": self.uri_for(&target), "range": {
            "start": { "line": dl, "character": utf16_col(&dtext, dl, dstart) },
            "end": { "line": dl, "character": utf16_col(&dtext, dl, dstart + word.chars().count()) }
        }})
    }
}

impl Server {
    /// What may be written at a position: after `x.`, what `x` offers; after
    /// `module.`, that module's items; elsewhere, the names in scope, the
    /// file's items and the keywords.
    fn complete(&mut self, path: &Path, line: usize, character: usize) -> Vec<Value> {
        let entry = entry_for(path);
        if !self.index.contains_key(&entry) {
            self.check(path);
        }
        let ix = match self.index.get(&entry) {
            Some(ix) => ix,
            None => return Vec::new(),
        };
        let text = diag::read_source(path).unwrap_or_default();
        let l: Vec<char> = text.lines().nth(line).unwrap_or("").chars().collect();
        // the character index of the cursor, from UTF-16 units
        let mut at = l.len();
        let mut units = 0;
        for (i, c) in l.iter().enumerate() {
            if units >= character {
                at = i;
                break;
            }
            units += c.len_utf16();
        }
        let is_word = |c: char| c.is_alphanumeric() || c == '_' || c == '?' || c == '!';
        let mut start = at;
        while start > 0 && is_word(l[start - 1]) {
            start -= 1;
        }
        let me = crate::canonical(path).unwrap_or(path.to_path_buf());
        let cwd = std::env::current_dir().unwrap_or_default();
        let same_file = |f: &str| {
            let p = cwd.join(f);
            crate::canonical(&p).unwrap_or(p) == me
        };
        let item = |m: &diag::Member| json!({ "label": m.label, "kind": m.kind, "detail": m.detail });
        // `recv.` — what the name before the dot offers
        if start > 0 && l[start - 1] == '.' {
            let mut r = start - 1;
            while r > 0 && is_word(l[r - 1]) {
                r -= 1;
            }
            let recv: String = l[r..start - 1].iter().collect();
            if recv.is_empty() {
                return Vec::new();
            }
            if let Some(items) = ix.members.get(&format!("mod:{}", recv)) {
                return items.iter().map(item).collect();
            }
            // its type, from the last place before here the name was seen
            let ty = ix
                .uses
                .iter()
                .filter(|u| u.name == recv && u.ty.is_some() && same_file(&u.file) && u.line <= line + 1)
                .max_by_key(|u| (u.line, u.col))
                .or_else(|| ix.uses.iter().filter(|u| u.name == recv && u.ty.is_some() && same_file(&u.file)).last())
                .and_then(|u| u.ty.clone());
            return match ty.and_then(|t| ix.members.get(&t)) {
                Some(items) => items.iter().map(item).collect(),
                None => Vec::new(),
            };
        }
        // a name: locals seen in this file, the file's items, keywords
        let mut out: Vec<Value> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        for u in ix.uses.iter().filter(|u| same_file(&u.file) && u.def.as_ref().map(|d| same_file(&d.0)).unwrap_or(false)) {
            let local = u.hover.starts_with(&format!("{}:", u.name)) || u.hover.starts_with(&format!("var {}:", u.name));
            if local && seen.insert(u.name.clone()) {
                out.push(json!({ "label": u.name, "kind": 6, "detail": u.hover }));
            }
        }
        let file_names = ix.names.iter().find(|(f, _)| same_file(f)).map(|(_, n)| n.clone()).unwrap_or_default();
        for m in &file_names {
            if seen.insert(m.label.clone()) {
                out.push(item(m));
            }
        }
        for k in crate::lexer::KEYWORDS {
            if seen.insert(k.to_string()) {
                out.push(json!({ "label": k, "kind": 14 }));
            }
        }
        out
    }
}

/// The name under a cursor, and the character it starts at.
fn word_at(text: &str, line: usize, character: usize) -> Option<(String, usize)> {
    let l = text.lines().nth(line)?;
    let chars: Vec<char> = l.chars().collect();
    // the editor counts UTF-16 units; turn that into a character index
    let mut units = 0;
    let mut at = chars.len();
    for (i, c) in chars.iter().enumerate() {
        if units >= character {
            at = i;
            break;
        }
        units += c.len_utf16();
    }
    let is_word = |c: char| c.is_alphanumeric() || c == '_' || c == '?' || c == '!';
    let mut start = at.min(chars.len());
    if start == chars.len() || !is_word(chars[start]) {
        if start > 0 && is_word(chars[start - 1]) {
            start -= 1;
        } else {
            return None;
        }
    }
    while start > 0 && is_word(chars[start - 1]) {
        start -= 1;
    }
    let mut end = start;
    while end < chars.len() && is_word(chars[end]) {
        end += 1;
    }
    Some((chars[start..end].iter().collect(), start))
}

/// Where `word` first stands on its own in `line`, in characters.
fn find_word(line: &str, word: &str) -> Option<usize> {
    let chars: Vec<char> = line.chars().collect();
    let w: Vec<char> = word.chars().collect();
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    (0..chars.len()).find(|&i| chars[i..].starts_with(&w) && (i == 0 || !is_word(chars[i - 1])) && chars.get(i + w.len()).map(|c| !is_word(*c)).unwrap_or(true))
}

fn utf16_col(text: &str, line: usize, character: usize) -> usize {
    text.lines().nth(line).unwrap_or("").chars().take(character).map(|c| c.len_utf16()).sum()
}

/// Which file to check so that `path` is checked as part of its program:
/// in a package, its `main.lume` (or `lib.lume`); otherwise a `main.lume` in
/// this folder or one above whose imports reach `path`; otherwise `path`.
fn entry_for(path: &Path) -> PathBuf {
    let dir = path.parent().unwrap_or(Path::new("."));
    if let Some(toml) = manifest::find(dir) {
        let root = toml.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        let root = if root.as_os_str().is_empty() { PathBuf::from(".") } else { root };
        let root = crate::canonical(&root).unwrap_or(root);
        for f in ["main.lume", "lib.lume"] {
            if root.join(f).is_file() {
                return root.join(f);
            }
        }
    }
    let me = crate::canonical(path).unwrap_or(path.to_path_buf());
    let mut d = me.parent().map(|p| p.to_path_buf());
    while let Some(dir) = d {
        let main = dir.join("main.lume");
        if main.is_file() && main != me {
            if let Ok(l) = loader::load(&main) {
                if l.modules.iter().any(|m| crate::canonical(&m.path).ok().as_deref() == Some(me.as_path())) {
                    return main;
                }
            }
        }
        d = dir.parent().map(|p| p.to_path_buf());
    }
    path.to_path_buf()
}

fn str_at(v: &Value, keys: &[&str]) -> String {
    let mut cur = v;
    for k in keys {
        cur = match cur.get(k) {
            Some(x) => x,
            None => return String::new(),
        };
    }
    cur.as_str().unwrap_or("").to_string()
}

/// `file:///a/b%20c.lume` -> `/a/b c.lume`.
fn uri_to_path(uri: &str) -> Option<PathBuf> {
    let rest = uri.strip_prefix("file://")?;
    let bytes = rest.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(b) = u8::from_str_radix(&rest[i + 1..i + 3], 16) {
                out.push(b);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    let path = String::from_utf8_lossy(&out).to_string();
    // `file:///c%3A/x` is the Windows path `c:/x`, without the URI's `/`
    let b = path.as_bytes();
    if b.len() >= 3 && b[0] == b'/' && b[1].is_ascii_alphabetic() && b[2] == b':' {
        return Some(PathBuf::from(&path[1..]));
    }
    Some(PathBuf::from(path))
}

fn path_to_uri(p: &Path) -> String {
    let mut s = String::from("file://");
    let text = p.shown().to_string();
    // a Windows path, `C:/x`, is `file:///C:/x`: a URI's path begins with `/`
    if !text.starts_with('/') {
        s.push('/');
    }
    for (i, b) in text.bytes().enumerate() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~' => s.push(b as char),
            // the drive's colon, as `C:`, is kept as it is
            b':' if i == 1 => s.push(':'),
            _ => s.push_str(&format!("%{:02X}", b)),
        }
    }
    s
}

// ---- formatting, the outline, references, rename, signatures, quick fixes

/// A range from `(line, char)` to `(line, char)`, in characters of `text`,
/// as the protocol has it: in UTF-16 units.
fn range_of(text: &str, line: usize, start: usize, end_line: usize, end: usize) -> Value {
    json!({
        "start": { "line": line, "character": utf16_col(text, line, start) },
        "end": { "line": end_line, "character": utf16_col(text, end_line, end) }
    })
}

/// The file as `lume fmt` would write it: one edit for the whole of it, none
/// when it is formatted already, and `null` when it cannot be read as Lume.
fn formatting(path: &Path) -> Value {
    let text = match diag::read_source(path) {
        Ok(t) => t,
        Err(_) => return Value::Null,
    };
    match crate::fmt::format_source(&text) {
        Ok(f) if f == text => json!([]),
        Ok(f) => {
            let last = text.split('\n').count().saturating_sub(1);
            let end = text.split('\n').last().unwrap_or("").chars().count();
            json!([{ "range": range_of(&text, 0, 0, last, end), "newText": f }])
        }
        Err(_) => Value::Null,
    }
}

/// The line an item that starts on `line` (zero-based) ends on: the last
/// line indented more deeply than it, before the next that is not.
fn item_end(lines: &[&str], line: usize) -> usize {
    let indent = |l: &str| l.len() - l.trim_start().len();
    let own = lines.get(line).map(|l| indent(l)).unwrap_or(0);
    let mut end = line;
    for (i, l) in lines.iter().enumerate().skip(line + 1) {
        if l.trim().is_empty() || l.trim_start().starts_with('#') {
            continue;
        }
        if indent(l) <= own {
            break;
        }
        end = i;
    }
    end
}

/// A symbol of the outline: its name, what it is, and where.
fn symbol(text: &str, lines: &[&str], name: &str, detail: &str, kind: u8, line1: usize, children: Vec<Value>) -> Value {
    let line = line1.saturating_sub(1);
    let end = item_end(lines, line);
    let end_col = lines.get(end).map(|l| l.chars().count()).unwrap_or(0);
    let at = lines.get(line).and_then(|l| find_word(l, name)).unwrap_or(0);
    let indent = lines.get(line).map(|l| l.chars().take_while(|c| c.is_whitespace()).count()).unwrap_or(0);
    json!({
        "name": name,
        "detail": detail,
        "kind": kind,
        "range": range_of(text, line, indent, end, end_col),
        "selectionRange": range_of(text, line, at, line, at + name.chars().count()),
        "children": children
    })
}

/// What a definition's first line says, without its body: `def older(p:
/// Person, by: Int) -> Person`.
fn signature_line(lines: &[&str], line1: usize) -> String {
    let l = lines.get(line1.saturating_sub(1)).map(|l| l.trim()).unwrap_or("");
    let l = l.split(" = ").next().unwrap_or(l);
    l.trim_end_matches(':').trim().to_string()
}

/// The outline of a file: its functions, types, their fields, variants and
/// methods, its constants and tests. `null` when it does not parse.
fn symbols(path: &Path) -> Value {
    use crate::ast::Item;
    let text = match diag::read_source(path) {
        Ok(t) => t,
        Err(_) => return Value::Null,
    };
    let items = match crate::lexer::lex(&text).and_then(crate::parser::parse_program) {
        Ok(items) => items,
        Err(_) => return Value::Null,
    };
    let lines: Vec<&str> = text.split('\n').collect();
    let methods = |fs: &[crate::ast::FnDef]| -> Vec<Value> {
        fs.iter().map(|f| symbol(&text, &lines, &f.name, &signature_line(&lines, f.line), 6, f.line, Vec::new())).collect()
    };
    let mut out = Vec::new();
    for item in &items {
        match item {
            Item::Fn(f) => out.push(symbol(&text, &lines, &f.name, &signature_line(&lines, f.line), 12, f.line, Vec::new())),
            Item::Const(c) => out.push(symbol(&text, &lines, &c.name, "", 14, c.line, Vec::new())),
            Item::Struct(st) => {
                let mut kids: Vec<Value> = st.fields.iter().map(|p| symbol(&text, &lines, &p.name, &crate::fmt::type_str(&p.ty), 8, p.line, Vec::new())).collect();
                kids.extend(methods(&st.methods));
                out.push(symbol(&text, &lines, &st.name, "struct", 23, st.line, kids));
            }
            Item::Enum(en) => {
                let mut kids: Vec<Value> = en.variants.iter().map(|v| symbol(&text, &lines, &v.name, "", 22, v.line, Vec::new())).collect();
                kids.extend(methods(&en.methods));
                out.push(symbol(&text, &lines, &en.name, "enum", 10, en.line, kids));
            }
            Item::Interface(i) => {
                let mut kids = methods(&i.required);
                kids.extend(methods(&i.defaults));
                out.push(symbol(&text, &lines, &i.name, "interface", 11, i.line, kids));
            }
            Item::Extend(x) => {
                let name = format!("extend {} with {}", crate::fmt::type_str(&x.target), crate::fmt::type_str(&x.iface));
                let line = x.line.saturating_sub(1);
                let end = item_end(&lines, line);
                let end_col = lines.get(end).map(|l| l.chars().count()).unwrap_or(0);
                let first = lines.get(line).map(|l| l.chars().count()).unwrap_or(0);
                out.push(json!({ "name": name, "kind": 5, "range": range_of(&text, line, 0, end, end_col), "selectionRange": range_of(&text, line, 0, line, first), "children": methods(&x.methods) }));
            }
            Item::Test(t) => {
                let line = t.line.saturating_sub(1);
                let end = item_end(&lines, line);
                let end_col = lines.get(end).map(|l| l.chars().count()).unwrap_or(0);
                let first = lines.get(line).map(|l| l.chars().count()).unwrap_or(0);
                out.push(json!({ "name": format!("test \"{}\"", t.name), "kind": 12, "range": range_of(&text, line, 0, end, end_col), "selectionRange": range_of(&text, line, 0, line, first), "children": [] }));
            }
            Item::Import(_) => {}
        }
    }
    Value::Array(out)
}

/// A place a name stands: its file, and its line and column, both from 1.
type Place = (PathBuf, usize, usize);

impl Server {
    /// The name at a position, and the place it is defined: from a use the
    /// last check resolved there, or — the cursor on a definition itself —
    /// from the uses that name it.
    fn target_at(&mut self, path: &Path, line: usize, character: usize) -> Option<(String, Option<Place>, PathBuf)> {
        let entry = entry_for(path);
        if !self.index.contains_key(&entry) {
            self.check(path);
        }
        let text = diag::read_source(path).ok()?;
        let (word, start) = word_at(&text, line, character)?;
        let me = crate::canonical(path).unwrap_or(path.to_path_buf());
        let ix = self.index.get(&entry)?;
        let mut texts: HashMap<PathBuf, String> = HashMap::new();
        let here = (me.clone(), line + 1, start + 1);
        let at_use = ix.uses.iter().find(|u| u.name == word && u.line == line + 1 && u.col == start + 1 && place_of_file(&u.file) == me);
        let def = match at_use {
            Some(u) => match &u.def {
                Some(d) => Some(def_place(d, &u.name, &mut texts)),
                // built in: a use with nowhere to go
                None => None,
            },
            None => {
                // the definition itself, if some use names it
                if ix.uses.iter().any(|u| u.name == word && u.def.as_ref().map(|d| def_place(d, &u.name, &mut texts) == here).unwrap_or(false)) {
                    Some(here.clone())
                } else {
                    return None;
                }
            }
        };
        Some((word, def, entry))
    }

    /// Every place the name defined at `def` stands: its definition, and
    /// each use the last check resolved to it.
    fn places_of(&self, entry: &Path, word: &str, def: &Place) -> Vec<Place> {
        let mut texts: HashMap<PathBuf, String> = HashMap::new();
        let mut out = vec![def.clone()];
        if let Some(ix) = self.index.get(entry) {
            for u in &ix.uses {
                if u.name != word {
                    continue;
                }
                if let Some(d) = &u.def {
                    if &def_place(d, &u.name, &mut texts) == def {
                        let p = (place_of_file(&u.file), u.line, u.col);
                        if !out.contains(&p) {
                            out.push(p);
                        }
                    }
                }
            }
        }
        out.sort();
        out
    }

    fn location(&self, p: &Place, word: &str) -> Value {
        let text = diag::read_source(&p.0).unwrap_or_default();
        let l = p.1.saturating_sub(1);
        let c = p.2.saturating_sub(1);
        json!({ "uri": self.uri_for(&p.0), "range": range_of(&text, l, c, l, c + word.chars().count()) })
    }

    fn references(&mut self, path: &Path, line: usize, character: usize, with_decl: bool) -> Value {
        let (word, def, entry) = match self.target_at(path, line, character) {
            Some((w, Some(d), e)) => (w, d, e),
            _ => return Value::Null,
        };
        let places = self.places_of(&entry, &word, &def);
        Value::Array(places.iter().filter(|p| with_decl || **p != def).map(|p| self.location(p, &word)).collect())
    }

    /// Whether the name at a position may be renamed: its range, or why not.
    fn rename_target(&mut self, path: &Path, line: usize, character: usize) -> Result<(String, Place, PathBuf), String> {
        let (word, def, entry) = match self.target_at(path, line, character) {
            Some(t) => t,
            None => return Err("there is no name here that this program defines".into()),
        };
        let def = match def {
            Some(d) => d,
            None => return Err(format!("`{}` is built into Lume, and cannot be renamed", word)),
        };
        if !self.clean.get(&entry).copied().unwrap_or(false) {
            return Err(format!("this program has errors, so not every use of `{}` is known: fix them first", word));
        }
        // only what the project holds: a package's own file is not changed
        let root = crate::canonical(&std::env::current_dir().unwrap_or_default()).unwrap_or_default();
        if !def.0.starts_with(&root) || def.0.components().any(|c| c.as_os_str() == ".lume") {
            return Err(format!("`{}` is defined in {}, outside this project, and cannot be renamed here", word, def.0.shown()));
        }
        Ok((word, def, entry))
    }

    fn prepare_rename(&mut self, path: &Path, line: usize, character: usize) -> Result<Value, String> {
        let (word, _, _) = self.rename_target(path, line, character)?;
        let text = diag::read_source(path).unwrap_or_default();
        let (_, start) = word_at(&text, line, character).ok_or("there is no name here")?;
        Ok(json!({ "range": range_of(&text, line, start, line, start + word.chars().count()), "placeholder": word }))
    }

    fn rename(&mut self, path: &Path, line: usize, character: usize, new_name: &str) -> Result<Value, String> {
        let (word, def, entry) = self.rename_target(path, line, character)?;
        check_new_name(&word, new_name)?;
        let mut changes: serde_json::Map<String, Value> = serde_json::Map::new();
        for p in self.places_of(&entry, &word, &def) {
            let loc = self.location(&p, &word);
            let uri = loc["uri"].as_str().unwrap_or("").to_string();
            let edit = json!({ "range": loc["range"], "newText": new_name });
            match changes.get_mut(&uri) {
                Some(Value::Array(list)) => list.push(edit),
                _ => {
                    changes.insert(uri, json!([edit]));
                }
            }
        }
        Ok(json!({ "changes": changes }))
    }
}

/// A file named in the index, as one path.
fn place_of_file(f: &str) -> PathBuf {
    let p = std::env::current_dir().unwrap_or_default().join(f);
    crate::canonical(&p).unwrap_or(p)
}

/// A definition's place, its column found on its line when the index gives
/// 0 for it.
fn def_place(d: &(String, usize, usize), name: &str, texts: &mut HashMap<PathBuf, String>) -> Place {
    let file = place_of_file(&d.0);
    let col = if d.2 > 0 {
        d.2
    } else {
        let text = texts.entry(file.clone()).or_insert_with(|| diag::read_source(&file).unwrap_or_default());
        text.lines().nth(d.1.saturating_sub(1)).and_then(|l| find_word(l, name)).map(|c| c + 1).unwrap_or(1)
    };
    (file, d.1, col)
}

/// A new name must be a name, not a keyword, and keep what its first letter
/// says: a type, a variant or a constant begins with a capital, the rest do
/// not; and a `?` or `!` at the end stays.
fn check_new_name(old: &str, new: &str) -> Result<(), String> {
    let mut cs = new.chars();
    let first = cs.next().ok_or("a name cannot be empty")?;
    let body: String = new.trim_end_matches(|c| c == '?' || c == '!').to_string();
    if !(first.is_alphabetic() || first == '_') || !body.chars().all(|c| c.is_alphanumeric() || c == '_') || new.trim_end_matches(|c| c == '?' || c == '!').len() + 1 < new.len() {
        return Err(format!("`{}` is not a name", new));
    }
    if crate::lexer::is_keyword(new) {
        return Err(format!("`{}` is a keyword", new));
    }
    let upper = |s: &str| s.chars().next().map(|c| c.is_uppercase()).unwrap_or(false);
    if upper(old) != upper(new) {
        return Err(format!("`{}` begins with {} letter, so its new name does too", old, if upper(old) { "a capital" } else { "a small" }));
    }
    let tail = |s: &str| s.chars().last().filter(|c| *c == '?' || *c == '!');
    if tail(old) != tail(new) {
        return Err(match tail(old) {
            Some(c) => format!("`{}` ends with `{}`, so its new name does too", old, c),
            None => format!("`{}` ends with no `?` or `!`, so its new name does not either", old),
        });
    }
    Ok(())
}

impl Server {
    /// The function a call is being written to, and which of its arguments
    /// the cursor is in: `older(ann, |` gives `def older(p: Person, by: Int)
    /// -> Person`, the second.
    fn signature_help(&mut self, path: &Path, line: usize, character: usize) -> Value {
        let entry = entry_for(path);
        if !self.index.contains_key(&entry) {
            self.check(path);
        }
        let text = diag::read_source(path).unwrap_or_default();
        let l: Vec<char> = text.lines().nth(line).unwrap_or("").chars().collect();
        // the cursor, from UTF-16 units to characters
        let mut at = l.len();
        let mut units = 0;
        for (i, c) in l.iter().enumerate() {
            if units >= character {
                at = i;
                break;
            }
            units += c.len_utf16();
        }
        // back to the `(` this argument list opened with, counting commas
        let mut depth = 0i32;
        let mut commas = 0;
        let mut open = None;
        let mut i = at;
        let mut quoted = false;
        while i > 0 {
            i -= 1;
            match l[i] {
                '"' => quoted = !quoted,
                _ if quoted => {}
                ')' | ']' | '}' => depth += 1,
                '(' | '[' | '{' if depth > 0 => depth -= 1,
                '(' => {
                    open = Some(i);
                    break;
                }
                '[' | '{' => return Value::Null,
                ',' if depth == 0 => commas += 1,
                _ => {}
            }
        }
        let open = match open {
            Some(o) => o,
            None => return Value::Null,
        };
        let is_word = |c: char| c.is_alphanumeric() || c == '_' || c == '?' || c == '!';
        let mut s = open;
        while s > 0 && is_word(l[s - 1]) {
            s -= 1;
        }
        let name: String = l[s..open].iter().collect();
        if name.is_empty() {
            return Value::Null;
        }
        let me = crate::canonical(path).unwrap_or(path.to_path_buf());
        let ix = match self.index.get(&entry) {
            Some(ix) => ix,
            None => return Value::Null,
        };
        // what the name was shown as where it was last resolved: here first
        let shown = ix
            .uses
            .iter()
            .filter(|u| u.name == name && u.hover.contains('(') && !u.hover.starts_with("struct "))
            .min_by_key(|u| (place_of_file(&u.file) != me, (u.line as i64 - line as i64 - 1).abs()))
            .map(|u| u.hover.clone());
        // a struct is built with its fields: `Person(name: Str, age: Int)`
        let built = ix.uses.iter().find(|u| u.name == name && u.hover.starts_with(&format!("struct {}\n", name))).map(|u| {
            let fields: Vec<&str> = u.hover.lines().skip(1).map(|l| l.trim()).collect();
            format!("{}({})", name, fields.join(", "))
        });
        let label = match shown.or(built) {
            Some(h) => h,
            None => return Value::Null,
        };
        let params = params_of(&label);
        if params.is_empty() && !label.contains("()") {
            return Value::Null;
        }
        json!({
            "signatures": [{ "label": label, "parameters": params.iter().map(|p| json!({ "label": p })).collect::<Vec<_>>() }],
            "activeSignature": 0,
            "activeParameter": commas.min(params.len().saturating_sub(1))
        })
    }
}

/// The parameters of a signature as it is shown: `def f(a: Int, b: [Str])`
/// gives `a: Int` and `b: [Str]`.
fn params_of(label: &str) -> Vec<String> {
    let start = match label.find('(') {
        Some(s) => s + 1,
        None => return Vec::new(),
    };
    let mut depth = 0;
    let mut out = Vec::new();
    let mut cur = String::new();
    for c in label[start..].chars() {
        match c {
            '(' | '[' | '{' => {
                depth += 1;
                cur.push(c);
            }
            ')' if depth == 0 => break,
            ')' | ']' | '}' => {
                depth -= 1;
                cur.push(c);
            }
            ',' if depth == 0 => {
                out.push(cur.trim().to_string());
                cur.clear();
            }
            _ => cur.push(c),
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

/// The text between the first two backquotes after `after` in `s`.
fn quoted_after(s: &str, after: &str) -> Option<String> {
    let rest = &s[s.find(after)? + after.len()..];
    let a = rest.find('`')?;
    let b = rest[a + 1..].find('`')?;
    Some(rest[a + 1..a + 1 + b].to_string())
}

/// The fixes a message's help names exactly, each one click: a name not
/// used, named `_x`; a misspelling, as the name it meant; a binding that is
/// changed, declared `var`; a call whose result arrives later, awaited.
fn code_actions(uri: &str, path: &Path, params: &Value) -> Value {
    let text = diag::read_source(path).unwrap_or_default();
    let lines: Vec<&str> = text.split('\n').collect();
    let mut out = Vec::new();
    let empty = Vec::new();
    let diags = params.pointer("/context/diagnostics").and_then(|d| d.as_array()).unwrap_or(&empty);
    for d in diags {
        if d.get("source").and_then(|s| s.as_str()) != Some("lume") {
            continue;
        }
        let message = d.get("message").and_then(|m| m.as_str()).unwrap_or("");
        let help = message.split("\nhelp: ").nth(1).unwrap_or("");
        let range = d.get("range").cloned().unwrap_or(Value::Null);
        let line = range.pointer("/start/line").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
        // the range's start, from UTF-16 units to characters
        let units = range.pointer("/start/character").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
        let lchars: Vec<char> = lines.get(line).unwrap_or(&"").chars().collect();
        let mut start = lchars.len();
        let mut u = 0;
        for (i, c) in lchars.iter().enumerate() {
            if u >= units {
                start = i;
                break;
            }
            u += c.len_utf16();
        }
        let edit = |r: Value, new: String| json!({ "changes": { uri: [{ "range": r, "newText": new }] } });
        let mut fix = |title: String, e: Value| {
            out.push(json!({ "title": title, "kind": "quickfix", "diagnostics": [d], "edit": e, "isPreferred": true }));
        };
        if let Some(new) = quoted_after(help, "name it ").filter(|n| n.starts_with('_')) {
            // the name itself, where it stands from the message's place on:
            // `for i in` is reported at `for`
            let old = new.trim_start_matches('_');
            let rest: String = lchars[start.min(lchars.len())..].iter().collect();
            if let Some(k) = find_word(&rest, old) {
                let at = start + k;
                fix(format!("Name it `{}`", new), edit(range_of(&text, line, at, line, at + old.chars().count()), new.clone()));
            }
        } else if let Some(meant) = quoted_after(help, "did you mean ") {
            fix(format!("Change to `{}`", meant), edit(range.clone(), meant));
        } else if let Some(decl) = quoted_after(help, "declare it with ") {
            // `var x = ...` on line N: `var ` before the name where it is bound
            let name = decl.trim_start_matches("var ").split(' ').next().unwrap_or("").to_string();
            let on = help.split(" on line ").nth(1).and_then(|n| n.trim_end_matches('.').trim().parse::<usize>().ok());
            if let Some(n) = on {
                let bl = n.saturating_sub(1);
                let l = lines.get(bl).unwrap_or(&"");
                let t = l.trim_start();
                if t.starts_with(&format!("{} ", name)) || t.starts_with(&format!("{}:", name)) || t.starts_with(&format!("{}=", name)) {
                    let at = l.chars().count() - t.chars().count();
                    fix(format!("Declare `{}` with `var`", name), edit(range_of(&text, bl, at, bl, at), "var ".to_string()));
                }
            }
        } else if help.starts_with("write `await` in front of the call") {
            // the start of the call: back over its name and receiver
            let mut s = start;
            while s > 0 && (lchars[s - 1].is_alphanumeric() || matches!(lchars[s - 1], '_' | '.' | '?' | '!')) {
                s -= 1;
            }
            fix("Write `await` in front of the call".to_string(), edit(range_of(&text, line, s, line, s), "await ".to_string()));
        }
    }
    Value::Array(out)
}

// ---- inlay hints, type definitions, workspace symbols

/// Where the names a line binds stand, by syntax: a block's `|a, b|`, a
/// `for`'s variables, and the name or names before a binding's `=`. Each
/// is its name and the character just after it; a binding also gives what
/// stands after its `=`. A name written with its type (`|n: Int|`,
/// `n: Int = 0`) is not among them: it says its type already.
fn bound_names(line: &str) -> Vec<(String, usize, Option<String>)> {
    let chars: Vec<char> = line.chars().collect();
    let is_word = |c: char| c.is_alphanumeric() || c == '_' || c == '?' || c == '!';
    let mut out: Vec<(String, usize, Option<String>)> = Vec::new();
    // the names in chars[from..to], each not followed by `:`
    let names_in = |from: usize, to: usize, out: &mut Vec<(String, usize, Option<String>)>| {
        let mut j = from;
        while j < to {
            if !is_word(chars[j]) || chars[j].is_ascii_digit() {
                j += 1;
                continue;
            }
            let start = j;
            while j < to && is_word(chars[j]) {
                j += 1;
            }
            let w: String = chars[start..j].iter().collect();
            let next = chars[j..to].iter().find(|c| !c.is_whitespace());
            if next != Some(&':') && w != "var" && w != "_" {
                out.push((w, j, None));
            }
        }
    };
    let indent = chars.iter().take_while(|c| c.is_whitespace()).count();
    let rest: String = chars[indent..].iter().collect();
    // `for x in xs`, `for (k, v) in m`, `for var x in xs`
    if let Some(after) = rest.strip_prefix("for ") {
        if let Some(at) = after.find(" in ") {
            let from = indent + 4;
            names_in(from, from + after[..at].chars().count(), &mut out);
        }
    } else {
        // `x = v`, `var x = v`, `(a, b) = pair`
        let skip = if rest.starts_with("var ") { 4 } else { 0 };
        let head: Vec<char> = rest.chars().skip(skip).collect();
        let mut k = 0;
        let mut group = false;
        if head.first() == Some(&'(') {
            group = true;
            k = head.iter().position(|c| *c == ')').map(|p| p + 1).unwrap_or(head.len());
        } else {
            while k < head.len() && is_word(head[k]) {
                k += 1;
            }
        }
        let first_ok = head.first().map(|c| *c == '(' || c.is_alphabetic() || *c == '_').unwrap_or(false);
        let mut e = k;
        while e < head.len() && head[e] == ' ' {
            e += 1;
        }
        if first_ok && k > 0 && head.get(e) == Some(&'=') && head.get(e + 1) != Some(&'=') {
            let value: String = head[e + 1..].iter().collect::<String>().trim().to_string();
            let from = indent + skip;
            let mut found = Vec::new();
            if group {
                names_in(from + 1, from + k - 1, &mut found);
            } else {
                let w: String = head[..k].iter().collect();
                if !crate::lexer::KEYWORDS.contains(&w.as_str()) {
                    found.push((w, from + k, None));
                }
            }
            for (w, end, _) in found {
                out.push((w, end, Some(value.clone())));
            }
        }
    }
    // a block's parameters: `{ |a, b|`, `do |x|`, outside text in quotes
    let mut in_str = false;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' && in_str {
            i += 2;
            continue;
        }
        if c == '"' {
            in_str = !in_str;
        } else if !in_str && c == '#' {
            break;
        } else if !in_str && c == '|' {
            let before: String = chars[..i].iter().collect();
            let b = before.trim_end();
            let opens = b.ends_with('{') || b == "do" || b.ends_with(" do");
            if let (true, Some(close)) = (opens, (i + 1..chars.len()).find(|&j| chars[j] == '|')) {
                names_in(i + 1, close, &mut out);
                i = close + 1;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// Is the type plain from what a binding is given? A literal, or a call
/// of the type by its own name, `Person(..)`.
fn type_is_plain(value: &str, ty: &str) -> bool {
    let first = value.chars().next().unwrap_or(' ');
    if first.is_ascii_digit() || first == '"' || value == "true" || value == "false" {
        return true;
    }
    if first == '-' && value.chars().nth(1).map(|c| c.is_ascii_digit()).unwrap_or(false) {
        return true;
    }
    let head: String = value.chars().take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '.').collect();
    let head = head.rsplit('.').next().unwrap_or("").to_string();
    let base = ty.split('[').next().unwrap_or(ty);
    !head.is_empty() && head == base && value[value.find(&head).unwrap_or(0) + head.len()..].starts_with('(')
}

impl Server {
    /// Inlay hints for lines `from` to `to` (zero-based): the type the
    /// compiler gave each name a line binds without writing one, and a
    /// parameter's name before an argument that is a bare literal.
    fn inlay_hints(&mut self, path: &Path, from: usize, to: usize) -> Value {
        let entry = entry_for(path);
        if !self.index.contains_key(&entry) {
            self.check(path);
        }
        let ix = match self.index.get(&entry) {
            Some(ix) => ix,
            None => return json!([]),
        };
        let text = diag::read_source(path).unwrap_or_default();
        let me = crate::canonical(path).unwrap_or(path.to_path_buf());
        let mut mine: HashMap<String, bool> = HashMap::new();
        let mut here = |f: &str| -> bool {
            if let Some(b) = mine.get(f) {
                return *b;
            }
            let b = place_of_file(f) == me;
            mine.insert(f.to_string(), b);
            b
        };
        // what each name bound on a line was given; one given two types
        // there (two blocks, each with its `x`) is left without a hint
        let mut types: HashMap<(usize, &str), Option<&str>> = HashMap::new();
        for d in &ix.decls {
            if d.line < from + 1 || d.line > to.saturating_add(1) || !here(&d.file) {
                continue;
            }
            types
                .entry((d.line, d.name.as_str()))
                .and_modify(|t| {
                    if *t != Some(d.ty.as_str()) {
                        *t = None
                    }
                })
                .or_insert(Some(d.ty.as_str()));
        }
        let mut out: Vec<(usize, usize, Value)> = Vec::new();
        for (l, line) in text.lines().enumerate().skip(from) {
            if l > to {
                break;
            }
            for (name, end, value) in bound_names(line) {
                let ty = match types.get(&(l + 1, name.as_str())) {
                    Some(Some(t)) => *t,
                    _ => continue,
                };
                if value.as_deref().map(|v| type_is_plain(v, ty)).unwrap_or(false) {
                    continue;
                }
                let at = utf16_col(&text, l, end);
                out.push((l, at, json!({ "position": { "line": l, "character": at }, "label": format!(": {}", ty), "kind": 1 })));
            }
        }
        let lines: Vec<&str> = text.lines().collect();
        for h in &ix.hints {
            if h.line < from + 1 || h.line > to.saturating_add(1) || !here(&h.file) {
                continue;
            }
            let l = h.line - 1;
            // a literal still stands there: a file that no longer checks
            // keeps the last index, whose places may have moved
            let rest: String = lines.get(l).map(|s| s.chars().skip(h.col.saturating_sub(1)).collect()).unwrap_or_default();
            let word: String = rest.chars().take_while(|c| c.is_alphanumeric()).collect();
            let number = rest.trim_start_matches('-').starts_with(|c: char| c.is_ascii_digit());
            if !number && word != "true" && word != "false" {
                continue;
            }
            let at = utf16_col(&text, l, h.col - 1);
            if out.iter().any(|(ol, oc, v)| *ol == l && *oc == at && v["kind"] == 2) {
                continue;
            }
            out.push((l, at, json!({ "position": { "line": l, "character": at }, "label": h.label, "kind": 2, "paddingRight": true })));
        }
        out.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)));
        Value::Array(out.into_iter().map(|(_, _, v)| v).collect())
    }

    /// Where the type of the value at a position is defined: the program's
    /// types it is made of, `Person` for a `[Person]`. `null` for a value of
    /// a type built into Lume.
    fn type_definition(&mut self, path: &Path, line: usize, character: usize) -> Value {
        let entry = entry_for(path);
        if !self.index.contains_key(&entry) {
            self.check(path);
        }
        let text = diag::read_source(path).unwrap_or_default();
        let (word, start) = match word_at(&text, line, character) {
            Some(w) => w,
            None => return Value::Null,
        };
        let me = crate::canonical(path).unwrap_or(path.to_path_buf());
        let ix = match self.index.get(&entry) {
            Some(ix) => ix,
            None => return Value::Null,
        };
        let here: Vec<&diag::Use> = ix.uses.iter().filter(|u| u.line == line + 1 && u.name == word && place_of_file(&u.file) == me).collect();
        let u = match here.iter().find(|u| u.col == start + 1).or_else(|| here.first()) {
            Some(u) => *u,
            None => return Value::Null,
        };
        let mut texts: HashMap<PathBuf, String> = HashMap::new();
        let places: Vec<(Place, String)> = u.ty_sites.iter().map(|(f, l, c, n)| (def_place(&(f.clone(), *l, *c), n, &mut texts), n.clone())).collect();
        match places.len() {
            0 => Value::Null,
            1 => self.location(&places[0].0, &places[0].1),
            _ => Value::Array(places.iter().map(|(p, n)| self.location(p, n)).collect()),
        }
    }

    /// Every function, type, member, constant and test of the project whose
    /// name holds `query`'s letters in order, best matches first: from the
    /// modules of each program checked so far and each Lume file under the
    /// project's folder, a package's own files left out.
    fn workspace_symbols(&mut self, query: &str) -> Value {
        let root = crate::canonical(&std::env::current_dir().unwrap_or_default()).unwrap_or_default();
        let ours = |p: &Path| p.starts_with(&root) && !p.components().any(|c| c.as_os_str() == ".lume");
        let mut files: std::collections::BTreeSet<PathBuf> = std::collections::BTreeSet::new();
        for ix in self.index.values() {
            for f in ix.names.keys() {
                let p = place_of_file(f);
                if ours(&p) {
                    files.insert(p);
                }
            }
        }
        lume_files(&root, &mut files, 0);
        let open: HashSet<PathBuf> = self.open.values().map(|p| crate::canonical(p).unwrap_or(p.clone())).collect();
        let q: Vec<char> = query.to_lowercase().chars().filter(|c| !c.is_whitespace()).collect();
        let mut found: Vec<(u8, usize, Value)> = Vec::new();
        for f in files {
            let stamp = std::fs::metadata(&f).and_then(|m| m.modified()).ok();
            // an open file's text may be newer than the disk's
            let cached = match (&stamp, open.contains(&f)) {
                (Some(t), false) => self.outlines.get(&f).filter(|(when, _)| when == t).map(|(_, v)| v.clone()),
                _ => None,
            };
            let list = match cached {
                Some(v) => v,
                None => {
                    let mut flat = Vec::new();
                    if let Value::Array(syms) = symbols(&f) {
                        let uri = self.uri_for(&f);
                        flatten_symbols(&syms, None, &uri, &mut flat);
                    }
                    if let (Some(t), false) = (stamp, open.contains(&f)) {
                        self.outlines.insert(f.clone(), (t, flat.clone()));
                    }
                    flat
                }
            };
            for s in list {
                let name = s["name"].as_str().unwrap_or("").to_lowercase();
                if let Some(score) = match_score(&q, &name) {
                    found.push((score, name.chars().count(), s));
                }
            }
        }
        found.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)));
        found.truncate(200);
        Value::Array(found.into_iter().map(|(_, _, v)| v).collect())
    }
}

/// The Lume files under `dir`, not in a hidden folder or a build's: a
/// project's own, a few folders deep, a few thousand at most.
fn lume_files(dir: &Path, out: &mut std::collections::BTreeSet<PathBuf>, depth: usize) {
    if depth > 8 || out.len() >= 5000 {
        return;
    }
    let mut entries: Vec<PathBuf> = match std::fs::read_dir(dir) {
        Ok(rd) => rd.filter_map(|e| e.ok().map(|e| e.path())).collect(),
        Err(_) => return,
    };
    entries.sort();
    for p in entries {
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if name.starts_with('.') || name == "target" || name == "node_modules" {
            continue;
        }
        if p.is_dir() {
            lume_files(&p, out, depth + 1);
        } else if name.ends_with(".lume") && out.len() < 5000 {
            out.insert(crate::canonical(&p).unwrap_or(p));
        }
    }
}

/// An outline, flat, as workspace symbols give it: each symbol with where
/// it stands and the type it belongs to.
fn flatten_symbols(syms: &[Value], container: Option<&str>, uri: &str, out: &mut Vec<Value>) {
    for s in syms {
        let name = s["name"].as_str().unwrap_or("");
        let mut v = json!({ "name": name, "kind": s["kind"], "location": { "uri": uri, "range": s["selectionRange"] } });
        if let Some(c) = container {
            v["containerName"] = json!(c);
        }
        out.push(v);
        if let Some(kids) = s["children"].as_array() {
            flatten_symbols(kids, Some(name), uri, out);
        }
    }
}

/// How well `name` answers `q`, both in lower case: 0 the same, 1 begun
/// by it, 2 holding it, 3 holding its letters in order; `None` not at all.
fn match_score(q: &[char], name: &str) -> Option<u8> {
    let qs: String = q.iter().collect();
    if qs.is_empty() {
        return Some(3);
    }
    if name == qs {
        return Some(0);
    }
    if name.starts_with(&qs) {
        return Some(1);
    }
    if name.contains(&qs) {
        return Some(2);
    }
    let mut it = q.iter().peekable();
    for c in name.chars() {
        if it.peek() == Some(&&c) {
            it.next();
        }
    }
    if it.peek().is_none() {
        Some(3)
    } else {
        None
    }
}
