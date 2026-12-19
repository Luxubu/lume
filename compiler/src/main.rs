//! `lume` command-line tool.
//!
//!   lume build <file.lume> [-o <binary>]   compile to a native binary
//!   lume run   <file.lume> [-- args...]    compile and run
//!   lume emit  <file.lume>                 print the generated Rust
//!   lume check <file.lume>                 parse and check, emit nothing
//!   lume test  <file.lume>                 build and run the `test` blocks
//!   lume fmt   <file.lume> [--check|--stdout]  rewrite in the canonical layout
//!   lume crate <file.lume> <crate>         what a crate offers, in Lume types
//!   lume clean <file.lume>                 remove the program's build directory
//!   lume new   <name> [--lib]              make a package
//!   lume update [<package>]                move git dependencies on
//!
//! In a package (a folder with `lume.toml`) the file may be left out.
//!
//! Builds go to `.lume/` next to the source file. Crates and async programs
//! are built through cargo into one shared cache for the whole machine
//! (`~/.cache/lume/target`, or `$LUME_CACHE_DIR/target`).

mod ast;
mod bridge;
mod codegen;
mod deprecated;
mod derive;
mod diag;
mod lsp;
mod error;
mod fetch;
mod fmt;
mod lexer;
mod loader;
mod manifest;
mod parser;
mod unused;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{self, Command, Stdio};
use std::time::Instant;

/// `fs::canonicalize`, but on Windows without the `\\?\` it puts in front
/// (`\\?\C:\...`), which git and people cannot read, and Windows does not
/// need for paths of usual length.
pub fn canonical<P: AsRef<Path>>(p: P) -> std::io::Result<PathBuf> {
    let c = fs::canonicalize(p)?;
    if cfg!(windows) {
        let s = c.to_string_lossy().to_string();
        if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
            return Ok(PathBuf::from(format!(r"\\{}", rest)));
        }
        if let Some(rest) = s.strip_prefix(r"\\?\") {
            return Ok(PathBuf::from(rest));
        }
    }
    Ok(c)
}

/// A path as messages show it: with `/` on every system, as the docs write
/// paths, though Windows joins them with `\`. Windows reads either.
pub trait Shown {
    fn shown(&self) -> String;
}

impl<P: AsRef<Path> + ?Sized> Shown for P {
    fn shown(&self) -> String {
        let s = self.as_ref().display().to_string();
        if cfg!(windows) { s.replace('\\', "/") } else { s }
    }
}

fn help_text() -> String {
    format!(
        "lume {}\n\nusage:\n  \
         lume run   <file.lume> [-- <args>...]   compile and run it\n  \
         lume build <file.lume> [-o <binary>] [--checked]   compile it, fully optimised\n  \
         lume test  <file.lume>                  run the file's `test` blocks\n  \
         lume check <file.lume>                  parse and type-check only\n  \
         lume fmt   <file.lume> [--check | --stdout]   rewrite in the canonical layout\n  \
         lume emit  <file.lume>                  print the generated Rust\n  \
         lume crate <file.lume> <crate>          what a Rust crate offers, in Lume types\n  \
         lume clean <file.lume> [--cache]        remove build output\n  \
         lume new   <name> [--lib]               make a package: a folder with lume.toml\n  \
         lume update [<package>]                 move git dependencies on, rewrite lume.lock\n  \
         lume check <file.lume> --json           errors and warnings as JSON\n  \
         lume lsp                                a language server for editors, over stdio\n\n\
         In a package, leave out the file: the command uses the package the\n\
         current folder is in (main.lume, or lib.lume for test and check).\n\n\
         docs: docs/README.md   a tour: docs/tour.md",
        env!("CARGO_PKG_VERSION")
    )
}

fn usage() -> ! {
    eprintln!("{}", help_text());
    process::exit(2);
}

struct Compiled {
    rust: String,
    deps: Vec<(String, String)>,
    has_rust_blocks: bool,
    /// each Lume file in the program, as its marks in `rust` name it, and its text
    sources: Vec<(String, String)>,
}

/// Where Lume's bugs are reported.
const ISSUES: &str = "https://github.com/Luxubu/lume/issues";

/// What a failure of rustc, or of cargo, says to the reader.
///
/// A program Lume accepted whose Rust does not compile is Lume's bug, never
/// the program's: the message says so, points at the Lume line the first
/// error is in, and writes a report to send beside the program, in `.lume/`.
/// rustc's own words are in the report, and shown here too with
/// `LUME_RUSTC_ERRORS=1`. An error inside a `rust:` block is Rust the
/// program wrote by hand, and rustc's message is shown whole.
struct RustcFailure<'a> {
    /// the program `lume` was given
    program: &'a Path,
    /// the file rustc was given: what its error locations name
    generated: &'a Path,
    rust: &'a str,
    sources: &'a [(String, String)],
    has_rust_blocks: bool,
    /// `rustc`, or `cargo`
    tool: &'a str,
    err: &'a str,
    /// the name the program's build goes by in `.lume/`
    stem: &'a str,
}

impl RustcFailure<'_> {
    fn message(&self) -> String {
        let first = first_rustc_error(self.err, self.generated);
        let place = first.as_ref().and_then(|(_, l)| *l).and_then(|l| lume_place(self.rust, self.sources, l));
        if self.has_rust_blocks {
            match &place {
                Some((f, n, text)) if text.contains("rust:") || text.contains("rust(") => {
                    return format!(
                        "error: the Rust in the `rust:` block at {}:{} did not compile\n  help: that is Rust written by hand, outside what Lume checks; the lines {} names are in {}\n\n{} said:\n{}",
                        f, n, self.tool, self.generated.shown(), self.tool, self.err
                    );
                }
                None => {
                    return format!(
                        "error: the generated Rust did not compile. This program has `rust:` blocks; if the message below points inside one, the problem is in that Rust code. Otherwise it is a bug in Lume.\n  generated file: {}\n\n{} said:\n{}",
                        self.generated.shown(), self.tool, self.err
                    );
                }
                _ => {}
            }
        }
        let mut out = String::from("error: Lume accepted this program, but the generated Rust did not compile\n");
        if let Some((f, n, text)) = &place {
            let num = n.to_string();
            let pad = " ".repeat(num.len());
            let start = text.len() - text.trim_start().len();
            out.push_str(&format!("  --> {}:{}:{}\n{} |\n{} | {}\n{} | {}{}\n", f, n, start + 1, pad, num, text, pad, " ".repeat(start), "^".repeat(text.trim().chars().count().max(1))));
        }
        out.push_str("  This is a bug in Lume, not in your program: what Lume accepts, it should build.\n");
        if let Some((headline, _)) = &first {
            out.push_str(&format!("  {} said: {}\n", self.tool, headline));
        }
        if place.is_some() {
            out.push_str("  help: until it is fixed, writing this line another way, in two steps or with a name for a part of it, often gets past it\n");
        }
        match self.write_report(&first, &place) {
            Ok(report) => out.push_str(&format!(
                "  help: please report it at {}, with {}: it holds what {} said, and the lines of your program around this one, so read it before you send it\n",
                ISSUES, report.shown(), self.tool
            )),
            Err(_) => out.push_str(&format!("  help: please report it at {}, with what `LUME_RUSTC_ERRORS=1 lume ...` shows\n", ISSUES)),
        }
        if env::var("LUME_RUSTC_ERRORS").map(|v| v.trim() != "0").unwrap_or(false) {
            out.push_str(&format!("\n{} said:\n{}", self.tool, self.err));
        }
        out
    }

    /// `.lume/<stem>-rustc-failure.md`: what a bug report wants.
    fn write_report(&self, first: &Option<(String, Option<usize>)>, place: &Option<(String, usize, String)>) -> std::io::Result<PathBuf> {
        let dir = self.program.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| PathBuf::from(".")).join(".lume");
        fs::create_dir_all(&dir)?;
        let path = dir.join(format!("{}-rustc-failure.md", self.stem));
        let rustc = Command::new("rustc").arg("--version").output().ok().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
        let mut r = String::new();
        r.push_str("# A program Lume accepted, whose Rust did not compile\n\n");
        r.push_str(&format!(
            "This is a bug in Lume. Please send this file to {}.\nIt holds lines of your program: read it first, and cut what you would rather not share.\nThe smallest program that still shows the error helps most.\n\n",
            ISSUES
        ));
        r.push_str(&format!("- lume: {}\n- rustc: {}\n- on: {} {}\n- program: {}\n", env!("CARGO_PKG_VERSION"), rustc, env::consts::OS, env::consts::ARCH, self.program.shown()));
        if let Some((f, n, _)) = place {
            r.push_str(&format!("- at: {}:{}\n", f, n));
        }
        if let Some((f, n, _)) = place {
            if let Some((_, src)) = self.sources.iter().find(|(name, _)| name == f) {
                r.push_str("\n## The Lume around it\n\n```ruby\n");
                let lines: Vec<&str> = src.lines().collect();
                for i in n.saturating_sub(6)..(n + 5).min(lines.len()) {
                    r.push_str(&format!("{}{:>4} | {}\n", if i + 1 == *n { ">" } else { " " }, i + 1, lines[i]));
                }
                r.push_str("```\n");
            }
        }
        if let Some((_, Some(line))) = first {
            let lines: Vec<&str> = self.rust.lines().collect();
            r.push_str("\n## The Rust it made there\n\n```rust\n");
            for i in line.saturating_sub(7)..(line + 6).min(lines.len()) {
                let text = without_marks(lines[i]);
                r.push_str(&format!("{}{:>6} | {}\n", if i + 1 == *line { ">" } else { " " }, i + 1, text.trim_end()));
            }
            r.push_str("```\n");
        }
        r.push_str(&format!("\n## What {} said\n\n```text\n{}\n```\n", self.tool, self.err.trim_end()));
        fs::write(&path, r)?;
        Ok(path)
    }
}

/// For the suite only: with `LUME_RUSTC_FAILURE_TEST=1`, the program's
/// first statement in its own file gets a line of Rust that cannot compile,
/// so that what a gap in Lume looks like to its reader can be checked
/// without keeping a gap in Lume to show it.
fn broken_for_test(rust: &str) -> String {
    let Some(f) = rust.find("/*@F") else { return rust.to_string() };
    let Some(l) = rust[f..].find("/*@L").map(|l| f + l) else { return rust.to_string() };
    let Some(end) = rust[l..].find("*/").map(|e| l + e + 2) else { return rust.to_string() };
    format!("{}let _lume_test_broken: i64 = \"not a number\"; {}", &rust[..end], &rust[end..])
}

/// rustc's first error, as a line — `cannot move out of `x` (E0507)` — and
/// the line of the generated file it is at, when it is there and not in a
/// crate's own code.
fn first_rustc_error(err: &str, generated: &Path) -> Option<(String, Option<usize>)> {
    let lines: Vec<&str> = err.lines().collect();
    let at = lines.iter().position(|l| l.starts_with("error") && !l.starts_with("error: could not compile") && !l.starts_with("error: aborting"))?;
    let head = lines[at];
    let headline = if let Some(rest) = head.strip_prefix("error[") {
        match rest.split_once("]: ") {
            Some((code, msg)) => format!("{} ({})", msg, code),
            None => head.to_string(),
        }
    } else {
        head.strip_prefix("error: ").unwrap_or(head).to_string()
    };
    let name = generated.file_name();
    let mut line = None;
    for l in &lines[at + 1..] {
        if l.starts_with("error") || l.starts_with("warning") {
            break;
        }
        if let Some(loc) = l.trim_start().strip_prefix("--> ") {
            let mut parts = loc.rsplitn(3, ':');
            let (_col, n, file) = (parts.next(), parts.next(), parts.next());
            if let (Some(n), Some(file)) = (n.and_then(|n| n.parse::<usize>().ok()), file) {
                if Path::new(file).file_name() == name {
                    line = Some(n);
                }
            }
            break;
        }
    }
    Some((headline, line))
}

/// The Lume file and line a line of the generated Rust came from, with that
/// line's text: the last `/*@F file*/` and `/*@L n*/` marks at or before it,
/// as the run-time table reads them.
fn lume_place(rust: &str, sources: &[(String, String)], rust_line: usize) -> Option<(String, usize, String)> {
    let mut file: Option<&str> = None;
    let mut line = 0usize;
    for text in rust.lines().take(rust_line) {
        let mut rest = text;
        while let Some(at) = rest.find("/*@") {
            let after = &rest[at + 3..];
            let Some(end) = after.find("*/") else { break };
            let mark = &after[..end];
            rest = &after[end + 2..];
            if let Some(f) = mark.strip_prefix('F') {
                file = Some(f);
                line = 0;
            } else if let Some(n) = mark.strip_prefix('L').and_then(|n| n.parse::<usize>().ok()) {
                if file.is_some() {
                    line = n;
                }
            }
        }
    }
    let f = file?;
    if line == 0 {
        return None;
    }
    let (_, src) = sources.iter().find(|(n, _)| n == f)?;
    Some((f.to_string(), line, src.lines().nth(line - 1).unwrap_or("").trim_end().to_string()))
}

/// Loads the entry file and its imports, compiles each module in dependency
/// order, and concatenates the Rust: imported modules as `mod` blocks, then
/// the entry file's items.
fn compile_to_rust(path: &Path, test_mode: bool) -> Result<Compiled, String> {
    let loaded = loader::load(path)?;
    let modules = loaded.modules;
    let crate_imports = crate_requirements(&modules, &loaded.packages)?;
    let mut any_async = false;
    for m in &modules {
        any_async |= m.src.contains("async ") || m.src.contains("spawn:") || m.src.contains("await ");
    }
    let package_of: std::collections::HashMap<String, String> = modules.iter().filter_map(|m| m.package.clone().map(|p| (m.id.clone(), p))).collect();
    let mut crate_infos: std::collections::HashMap<(String, String), bridge::CrateInfo> = std::collections::HashMap::new();
    if !crate_imports.is_empty() {
        // one entry a crate, however many files and packages import it:
        // Cargo refuses a key twice
        let mut pre_deps: Vec<(String, String)> = Vec::new();
        for (k, v, _) in &crate_imports {
            if !pre_deps.iter().any(|(pk, _)| pk == k) {
                pre_deps.push((k.clone(), v.clone()));
            }
        }
        if any_async {
            pre_deps.push(tokio_dep());
        }
        let proj = write_cargo_project(path, &pre_deps)?;
        for (k, _, alias) in &crate_imports {
            let key = (k.clone(), alias.clone());
            if !crate_infos.contains_key(&key) {
                let info = bridge::load_crate(&proj, k, alias, &shared_target_dir())?;
                crate_infos.insert(key, info);
            }
        }
    }
    // `pub import seq` in a module means its own importers get `seq` too,
    // under the name it used. Keyed by module id.
    // name, module id, and the single item when it is `pub import a.b.Name`
    type ReExport = (String, String, Option<String>);
    let mut reexports: std::collections::HashMap<String, Vec<ReExport>> = std::collections::HashMap::new();
    for m in &modules {
        let mut out: Vec<ReExport> = Vec::new();
        for imp in m.items.iter().filter_map(|it| match it {
            ast::Item::Import(imp) if imp.public && !imp.is_rust => Some(imp),
            _ => None,
        }) {
            let name = imp.alias.clone().unwrap_or_else(|| imp.path.last().cloned().unwrap_or_default());
            for res in &m.imports {
                match res {
                    loader::Resolved::Module { alias, id, .. } if *alias == name => out.push((name.clone(), id.clone(), None)),
                    loader::Resolved::Single { local, id, item, .. } if *local == name => out.push((name.clone(), id.clone(), Some(item.clone()))),
                    _ => {}
                }
            }
        }
        if !out.is_empty() {
            reexports.insert(m.id.clone(), out);
        }
    }
    let mut exports: std::collections::HashMap<String, codegen::Exports> = std::collections::HashMap::new();
    let mut rust = String::new();
    let mut deps: Vec<(String, String)> = Vec::new();
    let mut has_rust_blocks = false;
    let mut sources: Vec<(String, String)> = Vec::new();
    let n = modules.len();
    for (i, m) in modules.iter().enumerate() {
        let is_entry = i + 1 == n;
        let file = m.path.shown().to_string();
        let mut dep_list: Vec<codegen::Dep> = m
            .imports
            .iter()
            .map(|r| match r {
                loader::Resolved::Module { alias, id, line, col } => codegen::Dep::Module { alias: alias.clone(), id: id.clone(), exports: &exports[id], line: *line, col: *col },
                loader::Resolved::Single { local, id, item, line, col } => codegen::Dep::Single { local: local.clone(), id: id.clone(), item: item.clone(), exports: &exports[id], line: *line, col: *col },
            })
            .collect();
        // a module this one imports may pass others on with `pub import`
        {
            let mut seen: Vec<String> = dep_list
                .iter()
                .filter_map(|d| match d {
                    codegen::Dep::Module { alias, .. } => Some(alias.clone()),
                    _ => None,
                })
                .collect();
            // each entry keeps the import in this file that led to it, so
            // an error points at a line someone can act on
            let mut queue: Vec<(String, usize, usize)> = m
                .imports
                .iter()
                .map(|r| match r {
                    loader::Resolved::Module { id, line, col, .. } | loader::Resolved::Single { id, line, col, .. } => (id.clone(), *line, *col),
                })
                .collect();
            let mut extra: Vec<ReExport> = Vec::new();
            // where each re-exported name came from, so two modules passing
            // on different things under one name is caught rather than
            // silently resolved to whichever arrived last
            let mut origin: std::collections::HashMap<String, (String, String)> = std::collections::HashMap::new();
            while let Some((id, at_line, at_col)) = queue.pop() {
                for (name, rid, item) in reexports.get(&id).map(|v| v.as_slice()).unwrap_or(&[]) {
                    if let Some((other_id, via)) = origin.get(name) {
                        if other_id != rid {
                            let e = error::LumeError::new(at_line, at_col, format!("`{}` is passed on by two modules and means something different in each", name))
                                .with_help(format!("`{}` passes on `{}` and `{}` passes on `{}`; import the one you want directly, or have them agree on a name", via, other_id, id, rid));
                            return Err(e.render(&file, &m.src));
                        }
                        continue;
                    }
                    if seen.contains(name) {
                        continue;
                    }
                    seen.push(name.clone());
                    origin.insert(name.clone(), (rid.clone(), id.clone()));
                    extra.push((name.clone(), rid.clone(), item.clone()));
                    queue.push((rid.clone(), at_line, at_col));
                }
            }
            for (name, rid, item) in extra {
                if let Some(ex) = exports.get(&rid) {
                    match item {
                        Some(it) => dep_list.push(codegen::Dep::Single { local: name, id: rid, item: it, exports: ex, line: 0, col: 0 }),
                        None => dep_list.push(codegen::Dep::Module { alias: name, id: rid, exports: ex, line: 0, col: 0 }),
                    }
                }
            }
        }
        for item in &m.items {
            if let ast::Item::Import(imp) = item {
                if imp.is_rust {
                    let alias = imp.alias.clone().unwrap_or_else(|| imp.krate().to_string());
                    if let Some(info) = crate_infos.get(&(imp.krate().to_string(), alias.clone())) {
                        dep_list.push(codegen::Dep::Rust { alias, info });
                    }
                }
            }
        }
        if is_entry {
            for info in crate_infos.values() {
                dep_list.push(codegen::Dep::RustTypes { info });
            }
        }
        let rust_mod = if is_entry { None } else { Some(m.rust_mod()) };
        let (out, ex) = codegen::generate_module(&m.items, rust_mod.as_deref(), &m.id, &package_of, &dep_list, test_mode, &m.src, &file).map_err(|e| e.render(&file, &m.src))?;
        for w in out.warnings {
            diag::warn(w.render(&file, &m.src).replacen("error:", "warning:", 1));
        }
        if is_entry {
            // the entry carries the prelude, so it goes first; modules follow
            rust = format!("{}\n{}", out.rust, rust);
        } else {
            rust.push_str(&out.rust);
            rust.push('\n');
        }
        for mut d in out.deps {
            // in a package the version is `lume.toml`'s, not the file's
            if let Some((_, v, _)) = crate_imports.iter().find(|(k, v, _)| *k == d.0 && !v.is_empty()) {
                d.1 = v.clone();
            }
            if !deps.iter().any(|(k, _)| *k == d.0) {
                deps.push(d);
            }
        }
        has_rust_blocks |= out.has_rust_blocks;
        exports.insert(m.id.clone(), ex);
        sources.push((file.clone(), m.src.clone()));
    }
    // the banner goes on before the table is made, so its lines are the file's
    rust = format!("// Generated by lume from {} — edits here are overwritten.\n{}", path.shown(), rust);
    rust.push_str(&line_table(&rust, &sources));
    if test_mode {
        // a package's tests, not its dependencies', as `cargo test` does
        let own: Vec<&loader::Module> = modules.iter().filter(|m| !m.from_dependency).collect();
        rust.push_str(&test_runner(&own));
    }
    Ok(Compiled { rust, deps, has_rust_blocks, sources })
}

/// The table a failure at run time is looked up in: from the marks codegen
/// leaves (`/*@F file*/` where a file's code starts, `/*@L n*/` where a
/// statement does), which Rust line belongs to which Lume line, with that
/// line's text. Rust's panic location is a line of the generated file;
/// the prelude's panic hook turns it back into the line the reader wrote.
fn line_table(rust: &str, sources: &[(String, String)]) -> String {
    let mut files: Vec<&str> = Vec::new();
    let mut rows = String::new();
    let mut cur: (usize, usize) = (usize::MAX, 0);
    for (i, text) in rust.lines().enumerate() {
        let mut rest = text;
        while let Some(at) = rest.find("/*@") {
            let after = &rest[at + 3..];
            let Some(end) = after.find("*/") else { break };
            let mark = &after[..end];
            rest = &after[end + 2..];
            let next = if let Some(f) = mark.strip_prefix('F') {
                let idx = files.iter().position(|x| *x == f).unwrap_or_else(|| {
                    files.push(sources.iter().find(|(n, _)| n == f).map(|(n, _)| n.as_str()).unwrap_or(""));
                    files.len() - 1
                });
                (idx, 0)
            } else if let (Some(n), true) = (mark.strip_prefix('L').and_then(|n| n.parse::<usize>().ok()), cur.0 != usize::MAX) {
                (cur.0, n)
            } else {
                continue;
            };
            if next != cur {
                cur = next;
                let src = sources.iter().find(|(n, _)| n.as_str() == files[cur.0]).map(|(_, s)| s.as_str()).unwrap_or("");
                let line_text = if cur.1 > 0 { src.lines().nth(cur.1 - 1).unwrap_or("").trim_end() } else { "" };
                rows.push_str(&format!("({}, {}, {}, {:?}),", i + 1, cur.0, cur.1, line_text));
            }
        }
    }
    let names: Vec<String> = files.iter().map(|f| format!("{:?}", f)).collect();
    format!(
        "\n#[allow(dead_code)]\npub static LUME_LINES: &[(u32, u32, u32, &str)] = &[{}];\n#[allow(dead_code)]\npub static LUME_FILES: &[&str] = &[{}];\n",
        rows,
        names.join(", ")
    )
}

/// `lume emit` shows the Rust without the line marks, line for line.
fn without_marks(rust: &str) -> String {
    let mut out = String::with_capacity(rust.len());
    for line in rust.split_inclusive('\n') {
        let mut kept = String::new();
        let mut rest = line;
        while let Some(at) = rest.find("/*@") {
            match rest[at..].find("*/") {
                Some(end) => {
                    kept.push_str(&rest[..at]);
                    rest = &rest[at + end + 2..];
                }
                None => break,
            }
        }
        kept.push_str(rest);
        // a line that was only a mark stays, empty, so that the table at
        // the end still names the right lines
        out.push_str(if kept.trim().is_empty() && line.ends_with('\n') { "\n" } else { &kept });
    }
    out
}

/// Every `import rust.x` in the program, as (crate, requirement, alias).
/// Without a `lume.toml` the file names the version. In a package the
/// version lives in `[rust]` of `lume.toml`, as in `Cargo.toml`, and two
/// packages asking for one crate must agree on a version Cargo can give both.
fn crate_requirements(modules: &[loader::Module], packages: &[manifest::Manifest]) -> Result<Vec<(String, String, String)>, String> {
    let mut out: Vec<(String, String, String)> = Vec::new();
    // crate -> (requirement, package, lume.toml line) of the first package asking
    let mut chosen: std::collections::HashMap<String, (String, usize, usize)> = std::collections::HashMap::new();
    for m in modules {
        let pkg = m.package.as_ref().and_then(|p| packages.iter().position(|x| x.name == *p));
        for item in &m.items {
            let imp = match item {
                ast::Item::Import(imp) if imp.is_rust => imp,
                _ => continue,
            };
            let krate = imp.krate().to_string();
            let alias = imp.alias.clone().unwrap_or_else(|| krate.clone());
            let k = match pkg {
                None => {
                    out.push((krate, imp.version.clone().unwrap_or_else(|| "*".into()), alias));
                    continue;
                }
                Some(k) => k,
            };
            let man = &packages[k];
            let file = m.path.shown().to_string();
            if let Some(v) = &imp.version {
                let e = error::LumeError::new(imp.line, imp.col, format!("in a package, the version of `{}` goes in `lume.toml`", krate))
                    .with_help(format!("write `import rust.{}` here, and `{} = \"{}\"` under `[rust]` in `{}`", krate, krate, v, man.path.shown()));
                return Err(e.render(&file, &m.src));
            }
            // `native-tls`, as crates.io names it, is `native_tls` to Rust,
            // and so to `import rust.`: Cargo is told the name it publishes
            let (req, line) = match man.rust.iter().find(|(c, _, _)| *c == krate || c.replace('-', "_") == krate) {
                Some((c, r, l)) if *c != krate && !r.trim_start().starts_with('{') => (format!("{{ package = \"{}\", version = \"{}\" }}", c, r), *l),
                Some((_, r, l)) => (r.clone(), *l),
                None => {
                    let e = error::LumeError::new(imp.line, imp.col, format!("crate `{}` is not in `[rust]` of `{}`", krate, man.path.shown()))
                        .with_help(format!("add `{} = \"<version>\"` under `[rust]` there", krate));
                    return Err(e.render(&file, &m.src));
                }
            };
            match chosen.get(&krate).cloned() {
                None => {
                    chosen.insert(krate.clone(), (req.clone(), k, line));
                }
                Some((prev, pk, pline)) if prev != req => match merge_requirements(&prev, &req) {
                    Some(r) => {
                        let (pk2, l2) = if r == req { (k, line) } else { (pk, pline) };
                        chosen.insert(krate.clone(), (r, pk2, l2));
                    }
                    None => {
                        let e = error::LumeError::new(line, 1, format!("`{}` asks for crate `{}` at \"{}\", and `{}` at \"{}\"", man.name, krate, req, packages[pk].name, prev))
                            .with_help("a program is one Rust crate, so it has one version of each crate: make the two requirements ones Cargo can meet together, such as \"1\" and \"1.5\"");
                        return Err(e.render(&man.path.shown().to_string(), &man.src));
                    }
                },
                _ => {}
            }
            out.push((krate, String::new(), alias));
        }
    }
    for (k, v, _) in out.iter_mut() {
        if let Some((r, _, _)) = chosen.get(k) {
            *v = r.clone();
        }
    }
    Ok(out)
}

/// Two semver requirements Cargo would meet with one version (`"1"` and
/// `"1.5"`: both allow 1.5.x), as the tighter of them; `None` when they
/// cannot share one, or are not plain versions.
fn merge_requirements(a: &str, b: &str) -> Option<String> {
    fn parse(r: &str) -> Option<Vec<u64>> {
        let v = r.trim().trim_start_matches('^');
        if v.is_empty() || v.starts_with('{') {
            return None;
        }
        v.split('.').map(|p| p.parse::<u64>().ok()).collect()
    }
    // semver-compatible: the same numbers up to and including the first
    // that is not zero
    fn compat(v: &[u64]) -> Vec<u64> {
        let mut out = Vec::new();
        for &n in v {
            out.push(n);
            if n != 0 {
                break;
            }
        }
        out
    }
    let (x, y) = (parse(a)?, parse(b)?);
    let (cx, cy) = (compat(&x), compat(&y));
    let n = cx.len().min(cy.len());
    if cx[..n] != cy[..n] || (cx.last() != Some(&0) && cy.last() != Some(&0) && cx.len() != cy.len()) {
        return None;
    }
    let pad = |v: &[u64]| (0..3).map(|i| v.get(i).copied().unwrap_or(0)).collect::<Vec<_>>();
    Some(if pad(&x) >= pad(&y) { a.to_string() } else { b.to_string() })
}

/// `fn main` for `lume test`: runs every `test` block of every module,
/// catching failures so the rest still run, and reports a summary.
fn test_runner(modules: &[&loader::Module]) -> String {
    let n = modules.len();
    let mut entries = Vec::new();
    for (i, m) in modules.iter().enumerate() {
        let is_entry = i + 1 == n;
        let mut k = 0usize;
        for item in &m.items {
            if let ast::Item::Test(t) = item {
                let path = if is_entry { format!("lume_test_{}", k) } else { format!("{}::lume_test_{}", m.rust_mod(), k) };
                let label = if is_entry { t.name.clone() } else { format!("{}: {}", m.id, t.name) };
                // the file as `lume run` names it in a stop, and rustc in an error
                let file = m.path.shown().to_string();
                entries.push(format!("(\"{}\", \"{}\", {} as fn())", label.replace('\\', "\\\\").replace('"', "\\\""), file, path));
                k += 1;
            }
        }
    }
    format!(
        r#"
fn main() {{
    let all: Vec<(&str, &str, fn())> = vec![{entries}];
    // `lume test file.lume pie`: only the tests whose name has `pie` in it,
    // as `cargo test pie` does
    let filter = std::env::args().nth(1);
    let tests: Vec<&(&str, &str, fn())> = all.iter().filter(|t| filter.as_deref().map(|f| t.0.contains(f)).unwrap_or(true)).collect();
    let left_out = all.len() - tests.len();
    static LAST: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
    std::panic::set_hook(Box::new(|info| {{
        let msg = if let Some(a) = info.payload().downcast_ref::<LumeAssert>() {{
            a.0.clone()
        }} else {{
            let s = if let Some(s) = info.payload().downcast_ref::<String>() {{
                format!("stopped: {{}}", lume_panic_text(s))
            }} else if let Some(s) = info.payload().downcast_ref::<&str>() {{
                format!("stopped: {{}}", lume_panic_text(s))
            }} else {{
                String::from("stopped")
            }};
            // the line it stopped on, when it is a line of the program
            match info.location().filter(|loc| loc.file() == file!()).and_then(|loc| lume_line_of(loc.line())) {{
                Some((_, line, _)) => format!(":{{}}: {{}}", line, s),
                None => format!(": {{}}", s),
            }}
        }};
        *LAST.lock().unwrap() = Some(msg);
    }}));
    let mut failed = 0usize;
    for (name, file, f) in tests.iter().copied() {{
        print!("test {{}} ... ", name);
        use std::io::Write;
        let _ = std::io::stdout().flush();
        match std::panic::catch_unwind(f) {{
            Ok(()) => println!("ok"),
            Err(_) => {{
                failed += 1;
                println!("FAILED");
                let msg = LAST.lock().unwrap().take().unwrap_or_default();
                for (i, l) in msg.lines().enumerate() {{
                    if i == 0 {{
                        println!("    {{}}{{}}", file, l);
                    }} else {{
                        println!("    {{}}", l);
                    }}
                }}
            }}
        }}
    }}
    let _ = std::panic::take_hook();
    let total = tests.len();
    let note = match &filter {{
        Some(f) if left_out > 0 => format!(" ({{}} not matching `{{}}`)", left_out, f),
        _ => String::new(),
    }};
    if total == 0 {{
        match &filter {{
            Some(f) if left_out > 0 => println!("none of the {{}} test{{}} has `{{}}` in its name", left_out, if left_out == 1 {{ "" }} else {{ "s" }}, f),
            _ => println!("no tests"),
        }}
    }} else {{
        println!();
        println!("{{}} test{{}}: {{}} passed, {{}} failed{{}}", total, if total == 1 {{ "" }} else {{ "s" }}, total - failed, failed, note);
    }}
    if failed > 0 {{
        std::process::exit(1);
    }}
}}
"#,
        entries = entries.join(", ")
    )
}

fn tokio_dep() -> (String, String) {
    ("tokio".to_string(), "{ version = \"1\", features = [\"rt-multi-thread\", \"macros\", \"time\", \"sync\"] }".to_string())
}

/// The cargo project for a program: `.lume/cargo-<stem>/` next to it.
/// The name of a program's binary in the shared cargo cache: its file's
/// name and a hash of where its project is. Two programs called `main.lume`
/// in two folders, built at the same time, each get their own binary.
fn cargo_bin_name(path: &Path) -> String {
    use std::hash::{Hash, Hasher};
    let (stem, proj) = cargo_project_dir(path);
    let pkg = stem.replace(|c: char| !c.is_alphanumeric() && c != '_', "_");
    let mut h = std::collections::hash_map::DefaultHasher::new();
    crate::canonical(&proj).unwrap_or(proj).hash(&mut h);
    format!("{}_{:08x}", pkg, h.finish() as u32)
}

/// The name of a program's cargo project: its file's name, with `_` for
/// what cargo does not take in one, and `_` before a name that starts with
/// a digit, which cargo refuses (`1st.lume` is `_1st`). A binary's name
/// may start with one, so `cargo_bin_name` keeps it.
fn cargo_package_name(stem: &str) -> String {
    let pkg = stem.replace(|c: char| !c.is_alphanumeric() && c != '_', "_");
    if pkg.starts_with(|c: char| c.is_numeric()) {
        format!("_{}", pkg)
    } else {
        pkg
    }
}

fn cargo_project_dir(path: &Path) -> (String, PathBuf) {
    let stem = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or("out".into());
    let dir = path.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| PathBuf::from("."));
    (stem.clone(), dir.join(".lume").join(format!("cargo-{}", stem)))
}

/// Writes the project's Cargo.toml (only when it changed, so cached crate
/// signatures stay valid) and makes sure a main.rs exists.
fn write_cargo_project(path: &Path, deps: &[(String, String)]) -> Result<PathBuf, String> {
    let (stem, proj) = cargo_project_dir(path);
    let src_dir = proj.join("src");
    fs::create_dir_all(&src_dir).map_err(|e| format!("error: cannot create `{}`: {}", src_dir.shown(), e))?;
    let mut toml = format!("[package]\nname = \"{}\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n[dependencies]\n", cargo_package_name(&stem));
    for (k, v) in deps {
        // a version, or a whole inline table such as `{ version = "1", features = [...] }`
        if v.trim_start().starts_with('{') {
            toml.push_str(&format!("{} = {}\n", k, v));
        } else {
            toml.push_str(&format!("{} = \"{}\"\n", k, v));
        }
    }
    // `release` is what `lume run` uses: the program at opt-level 1 with an
    // incremental cache, every crate at opt-level 3. `ship` is `lume build`.
    toml.push_str(&format!("\n[[bin]]\nname = \"{}\"\npath = \"src/main.rs\"\n", cargo_bin_name(path)));
    toml.push_str("\n[profile.release]\nopt-level = 1\ndebug = false\nincremental = true\noverflow-checks = true\n\n[profile.release.package.\"*\"]\nopt-level = 3\noverflow-checks = false\n\n[profile.ship]\ninherits = \"release\"\nopt-level = 3\nincremental = false\noverflow-checks = false\n\n[profile.ship-checked]\ninherits = \"ship\"\noverflow-checks = true\n");
    let toml_path = proj.join("Cargo.toml");
    if fs::read_to_string(&toml_path).ok().as_deref() != Some(toml.as_str()) {
        fs::write(&toml_path, toml).map_err(|e| format!("error: cannot write Cargo.toml: {}", e))?;
    }
    let main_rs = src_dir.join("main.rs");
    if !main_rs.exists() {
        fs::write(&main_rs, "fn main() {}\n").map_err(|e| format!("error: cannot write main.rs: {}", e))?;
    }
    Ok(proj)
}

/// One build directory for every Lume program on the machine, so a crate
/// compiled for one program serves the next. `LUME_CACHE_DIR` overrides it.
fn shared_target_dir() -> PathBuf {
    if let Ok(d) = env::var("LUME_CACHE_DIR") {
        return PathBuf::from(d).join("target");
    }
    // Windows has no `HOME` of its own, only in a shell that makes one
    let home = env::var("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|_| env::var("HOME").map(|h| PathBuf::from(h).join(".cache")))
        .or_else(|_| env::var("LOCALAPPDATA").map(PathBuf::from))
        .unwrap_or_else(|_| PathBuf::from(".lume-cache"));
    home.join("lume").join("target")
}

/// A cargo command inside a program's project, building into the shared cache.
fn cargo_in(proj: &Path) -> Command {
    let mut c = Command::new("cargo");
    c.current_dir(proj).env("CARGO_TARGET_DIR", shared_target_dir());
    c
}

/// Builds through cargo when the program imports Rust crates or uses async.
fn build_with_cargo(path: &Path, compiled: &Compiled, stem: &str, bin: &Path, mode: Mode) -> Result<(), String> {
    let (rust, deps) = (&compiled.rust, &compiled.deps);
    let proj = write_cargo_project(path, deps)?;
    let src_dir = proj.join("src");
    fs::write(src_dir.join("main.rs"), rust).map_err(|e| format!("error: cannot write main.rs: {}", e))?;
    let profile = match mode {
        Mode::Ship => "ship",
        Mode::ShipChecked => "ship-checked",
        Mode::Iterate => "release",
    };
    let out = cargo_in(&proj)
        .args(["build", "--profile", profile, "-q"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| format!("error: cannot run cargo: {}\n  help: install Rust from https://rustup.rs", e))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let generated = src_dir.join("main.rs");
        return Err(RustcFailure { program: path, generated: &generated, rust, sources: &compiled.sources, has_rust_blocks: compiled.has_rust_blocks, tool: "cargo", err: &err, stem }.message());
    }
    let built = shared_target_dir().join(profile).join(format!("{}{}", cargo_bin_name(path), env::consts::EXE_SUFFIX));
    // copied beside it, then renamed over it: a new file, never the old one
    // written in place. macOS kills a program whose file was rewritten
    // after it ran, its code signature no longer the one it remembers.
    let fresh = bin.with_extension("new");
    fs::copy(&built, &fresh).map_err(|e| format!("error: cannot copy `{}` to `{}`: {}", built.shown(), fresh.shown(), e))?;
    if fs::rename(&fresh, bin).is_err() {
        let _ = fs::remove_file(bin);
        fs::rename(&fresh, bin).map_err(|e| format!("error: cannot put the program at `{}`: {}", bin.shown(), e))?;
    }
    prune_shared_cache(&shared_target_dir().join(profile));
    Ok(())
}

/// Ends `lume` as the program it ran ended: with its exit code, or, for one a
/// signal stopped, saying which, with the code a shell gives it (128 + n).
fn exit_as(bin: &Path, status: process::ExitStatus) -> ! {
    if let Some(code) = status.code() {
        process::exit(code);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        if let Some(sig) = status.signal() {
            let what = match sig {
                9 => " (killed)",
                11 => " (a crash: segmentation fault)",
                6 => " (aborted)",
                15 => " (terminated)",
                _ => "",
            };
            eprintln!("error: `{}` was stopped by signal {}{}", bin.shown(), sig, what);
            process::exit(128 + sig);
        }
    }
    process::exit(1)
}

/// How many programs the shared cache keeps the build of, per profile:
/// `LUME_CACHE_KEEP`, or 300. Fewer keeps the cache small on a small disk,
/// at the cost of rebuilding more often.
fn keep_programs() -> usize {
    env::var("LUME_CACHE_KEEP").ok().and_then(|v| v.trim().parse::<usize>().ok()).unwrap_or(300).max(1)
}

/// The shared cache keeps the programs built most recently, as a cache
/// does: past `keep_programs()`, the oldest programs' binaries, compiled
/// objects and incremental state go, down to nine in ten of the limit.
/// The crates every program shares stay, and cargo rebuilds a program it
/// finds missing. Without this, each new program left its build behind
/// for good: a busy machine's cache reached 13 GB.
fn prune_shared_cache(dir: &Path) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    // a program's binary is `<stem>_<8 hex digits>` (`.exe` on Windows),
    // with a `.d` beside it (and a `.pdb` on Windows)
    let mut bins: Vec<(std::time::SystemTime, String)> = rd
        .flatten()
        .filter_map(|e| {
            let file = e.file_name().to_string_lossy().to_string();
            let name = file.strip_suffix(env::consts::EXE_SUFFIX).filter(|_| !env::consts::EXE_SUFFIX.is_empty()).unwrap_or(&file).to_string();
            if !e.file_type().ok()?.is_file() || !is_program_name(&name) || file != format!("{}{}", name, env::consts::EXE_SUFFIX) {
                return None;
            }
            Some((e.metadata().ok()?.modified().ok()?, name))
        })
        .collect();
    let keep = keep_programs();
    if bins.len() <= keep {
        return;
    }
    bins.sort();
    let gone: std::collections::HashSet<String> = bins[..bins.len() - keep * 9 / 10].iter().map(|(_, n)| n.clone()).collect();
    for n in &gone {
        let _ = fs::remove_file(dir.join(format!("{}{}", n, env::consts::EXE_SUFFIX)));
        let _ = fs::remove_file(dir.join(format!("{}.d", n)));
        let _ = fs::remove_file(dir.join(format!("{}.pdb", n)));
    }
    // `deps/<name>-<hash>` and `incremental/<name>-<id>`
    for sub in ["deps", "incremental"] {
        let Ok(rd) = fs::read_dir(dir.join(sub)) else { continue };
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            let owner = name.rsplit_once('-').map(|(a, _)| a).unwrap_or("");
            if gone.contains(owner) {
                let p = e.path();
                let _ = if p.is_dir() { fs::remove_dir_all(&p) } else { fs::remove_file(&p) };
            }
        }
    }
}

/// `deps_6f1a2b3c`: what `cargo_bin_name` makes.
fn is_program_name(name: &str) -> bool {
    match name.rsplit_once('_') {
        Some((stem, hash)) => !stem.is_empty() && hash.len() == 8 && hash.chars().all(|c| c.is_ascii_hexdigit()),
        None => false,
    }
}

/// `Iterate` is `lume run`/`lume test`: the fastest turnaround that still
/// runs at full speed (rustc keeps an incremental cache; through cargo the
/// program crate is built at opt-level 1 on top of fully optimised crates).
/// `Ship` is `lume build`: everything at opt-level 3, no incremental state.
#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Iterate,
    /// `lume build`: as `cargo build --release` has it, no overflow checks
    Ship,
    /// `lume build --checked`: fully optimised, and an overflow still stops
    ShipChecked,
}

/// A small stable hash of the generated program, or of the binary made from
/// it, to skip compiling when nothing changed since the binary was made.
fn fingerprint(bytes: &[u8]) -> String {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    bytes.hash(&mut h);
    format!("{:016x}", h.finish())
}

fn build(path: &Path, out: Option<PathBuf>, quiet: bool, test_mode: bool, mode: Mode) -> Result<PathBuf, String> {
    let t0 = Instant::now();
    // warnings are shown when the program is compiled, as cargo shows them,
    // not again on every run of a program that has not changed
    let (compiled, warnings) = diag::collecting(|| compile_to_rust(path, test_mode));
    let mut compiled = compiled?;
    if env::var("LUME_RUSTC_FAILURE_TEST").is_ok() {
        compiled.rust = broken_for_test(&compiled.rust);
    }
    let show_warnings = || {
        for w in &warnings {
            eprint!("{}", w);
        }
    };
    let rust = compiled.rust.clone();
    let mut stem = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or("out".into());
    if test_mode {
        stem.push_str("-test");
    }
    let dir = path.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| PathBuf::from("."));
    let build_dir = dir.join(".lume");
    fs::create_dir_all(&build_dir).map_err(|e| format!("error: cannot create `{}`: {}", build_dir.shown(), e))?;
    let rs_path = build_dir.join(format!("{}.rs", stem));
    fs::write(&rs_path, &rust).map_err(|e| format!("error: cannot write `{}`: {}", rs_path.shown(), e))?;
    // `fib` here, `fib.exe` on Windows, as rustc and cargo name a program
    let bin = out.unwrap_or_else(|| build_dir.join(format!("{}{}", stem, env::consts::EXE_SUFFIX)));

    // Nothing changed since the last build of this program in this mode, and
    // the file asked for is the one that build made? Run what we have. The
    // file is looked at as well as the code: `-o` may name one that an older
    // build made, with the last one written somewhere else.
    let stamp_path = build_dir.join(format!("{}.stamp", stem));
    let code = format!("{} {} {:?}", fingerprint(rust.as_bytes()), fingerprint(format!("{:?}", compiled.deps).as_bytes()), mode as u8);
    let stamp = || fs::read(&bin).ok().map(|made| format!("{} {}\n", code, fingerprint(&made)));
    let last = fs::read_to_string(&stamp_path).ok().filter(|s| s.starts_with(&code));
    if last.is_some() && last == stamp() {
        drop(show_warnings);
        if !quiet {
            eprintln!("up to date: {}", bin.shown());
        }
        return Ok(bin);
    }
    let _ = fs::remove_file(&stamp_path);
    show_warnings();

    if !compiled.deps.is_empty() {
        build_with_cargo(path, &compiled, &stem, &bin, mode)?;
        let _ = stamp().map(|s| fs::write(&stamp_path, s));
        if !quiet {
            eprintln!("compiled {} -> {} in {:.2}s (cargo, {} crate{})", path.shown(), bin.shown(), t0.elapsed().as_secs_f64(), compiled.deps.len(), if compiled.deps.len() == 1 { "" } else { "s" });
        }
        return Ok(bin);
    }

    let mut cmd = Command::new("rustc");
    // As Rust has it: `lume run` and `lume test` check every `Int` operation
    // for overflow, as a debug build does; `lume build` does not, as
    // `cargo build --release` does not, unless it is given `--checked`.
    let checks = if mode == Mode::Ship { "overflow-checks=off" } else { "overflow-checks=on" };
    cmd.args(["--edition", "2021", "-O", "-C", "debuginfo=0", "-C", checks]);
    if mode == Mode::Iterate {
        // rustc's incremental cache: a rebuild after an edit takes a fraction of a fresh compile
        // rustc's incremental state makes the next build after an edit quick,
        // and is most of what a build leaves: `LUME_INCREMENTAL=0` keeps none,
        // for a machine that builds each program once, as the test suite does
        if env::var("LUME_INCREMENTAL").map(|v| v.trim() != "0").unwrap_or(true) {
            let inc = build_dir.join(format!("inc-{}", stem));
            cmd.arg("-C").arg(format!("incremental={}", inc.shown()));
        }
    }
    let status = cmd
        .arg("-o")
        .arg(&bin)
        .arg(&rs_path)
        .stdout(Stdio::inherit())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| format!("error: cannot run rustc: {}\n  help: install Rust from https://rustup.rs", e))?;
    if !status.status.success() {
        let err = String::from_utf8_lossy(&status.stderr);
        return Err(RustcFailure { program: path, generated: &rs_path, rust: &compiled.rust, sources: &compiled.sources, has_rust_blocks: compiled.has_rust_blocks, tool: "rustc", err: &err, stem: &stem }.message());
    }
    let _ = stamp().map(|s| fs::write(&stamp_path, s));
    if !quiet {
        eprintln!("compiled {} -> {} in {:.2}s", path.shown(), bin.shown(), t0.elapsed().as_secs_f64());
    }
    Ok(bin)
}

/// Formats one file; false when it could not, or `--check` found it
/// needs formatting.
fn fmt_file(file: &Path, mode: &str) -> bool {
    let src = match fs::read_to_string(file) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: cannot read `{}`: {}", file.shown(), e);
            return false;
        }
    };
    let formatted = match fmt::format_source(&src) {
        Ok(f) => f,
        Err(e) => {
            eprint!("{}", e.render(&file.shown().to_string(), &src));
            return false;
        }
    };
    match mode {
        "--stdout" => print!("{}", formatted),
        "--check" => {
            if formatted != src {
                eprintln!("would reformat {}", file.shown());
                return false;
            }
        }
        _ => {
            if formatted != src {
                if let Err(e) = fs::write(file, &formatted) {
                    eprintln!("error: cannot write `{}`: {}", file.shown(), e);
                    return false;
                }
                eprintln!("formatted {}", file.shown());
            }
        }
    }
    true
}

/// Every `.lume` file of the package at `dir`: not build output, and not a
/// package kept inside it (a folder with a `lume.toml` of its own).
fn package_files(dir: &Path, out: &mut Vec<PathBuf>) {
    // the package in the current folder has the root `` (so paths print as `main.lume`)
    let entries = match fs::read_dir(if dir.as_os_str().is_empty() { Path::new(".") } else { dir }) {
        Ok(e) => e,
        Err(_) => return,
    };
    for e in entries.flatten() {
        let p = dir.join(e.file_name());
        let name = e.file_name().to_string_lossy().to_string();
        if p.is_dir() {
            if !name.starts_with('.') && !p.join(manifest::FILE).exists() {
                package_files(&p, out);
            }
        } else if p.extension().map(|x| x == "lume").unwrap_or(false) {
            out.push(p);
        }
    }
}

/// `lume run` and the rest with no file: the package the current folder is
/// in, and the file of it the command means.
fn package_entry(cmd: &str) -> Result<(PathBuf, PathBuf), String> {
    let toml = match manifest::find(Path::new(".")) {
        Some(t) => t,
        None => {
            return Err(format!(
                "error: `lume {}` needs a file, or a package: no `lume.toml` here or in a folder above\n  help: name the file, as in `lume {} main.lume`, or make a package with `lume new <name>`\n",
                cmd, cmd
            ))
        }
    };
    let m = manifest::read(&toml)?;
    let (main, lib) = (m.root.join("main.lume"), m.root.join("lib.lume"));
    let pick = match cmd {
        // a library is imported, not run
        "run" | "build" => main.is_file().then_some(main),
        _ => [main, lib].into_iter().find(|f| f.is_file()),
    };
    match pick {
        Some(f) => Ok((f, m.root.clone())),
        None if cmd == "fmt" || cmd == "clean" => Ok((m.root.join("main.lume"), m.root.clone())),
        None if cmd == "run" || cmd == "build" => Err(format!(
            "error: package `{}` has no `main.lume` to {}\n  help: a library is imported by other packages, not run; `lume test` runs its tests\n",
            m.name, cmd
        )),
        None => Err(format!("error: package `{}` has neither `main.lume` nor `lib.lume`\n  help: a program starts at `main.lume`, a library at `lib.lume`, both next to `lume.toml`\n", m.name)),
    }
}

/// `lume update [name]`: moves git dependencies — all, or the one named —
/// to the commits their `lume.toml` asks for now, and rewrites `lume.lock`.
fn update_package(args: &[String]) -> Result<(), String> {
    let only = match args {
        [] => None,
        [n] if !n.starts_with('-') => Some(n.clone()),
        _ => return Err("usage: lume update [<package>]\n".into()),
    };
    let (entry, _) = package_entry("update")?;
    let update = match &only {
        Some(n) => fetch::Update::One(n.clone()),
        None => fetch::Update::All,
    };
    let (loaded, moved) = loader::load_updating(&entry, update)?;
    let from_git: Vec<&manifest::Manifest> = loaded.packages.iter().filter(|m| m.origin.is_some()).collect();
    if let Some(n) = &only {
        if !from_git.iter().any(|m| m.name == *n) {
            let known = loaded.packages.iter().any(|m| m.name == *n);
            return Err(if known {
                format!("error: `{}` comes from a path, so there is nothing to update\n  help: `lume update` moves packages that come from git\n", n)
            } else {
                format!("error: this program uses no package `{}`\n", n)
            });
        }
    }
    for m in &from_git {
        if only.as_ref().map(|n| *n != m.name).unwrap_or(false) {
            continue;
        }
        let commit = &m.origin.as_ref().unwrap().commit;
        match moved.iter().find(|(n, _, _)| *n == m.name) {
            Some((_, Some(old), new)) => eprintln!("updated `{}`: {} -> {}", m.name, fetch::short(old), fetch::short(new)),
            Some((_, None, new)) => eprintln!("locked `{}` at {}", m.name, fetch::short(new)),
            None => eprintln!("`{}` is up to date at {}", m.name, fetch::short(commit)),
        }
    }
    if from_git.is_empty() {
        eprintln!("no packages from git: nothing to update");
    }
    Ok(())
}

/// `lume new <name> [--lib]`: a folder with a `lume.toml` and a first file.
fn new_package(args: &[String]) -> Result<(), String> {
    let mut name = None;
    let mut lib = false;
    for a in args {
        match a.as_str() {
            "--lib" => lib = true,
            _ if name.is_none() && !a.starts_with('-') => name = Some(a.clone()),
            _ => return Err("usage: lume new <name> [--lib]\n".into()),
        }
    }
    let path = PathBuf::from(name.ok_or("usage: lume new <name> [--lib]\n")?);
    let pkg = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    if let Some(m) = manifest::check_name(&pkg) {
        return Err(format!("error: {}\n", m));
    }
    if path.exists() {
        return Err(format!("error: `{}` already exists\n", path.shown()));
    }
    fs::create_dir_all(&path).map_err(|e| format!("error: cannot create `{}`: {}\n", path.shown(), e))?;
    let toml = format!("[package]\nname = \"{}\"\nversion = \"0.1.0\"\n\n[dependencies]\n", pkg);
    let (file, body) = if lib {
        ("lib.lume", format!("# The package `{p}`: what is `pub` here, other packages can use.\n\npub def greeting(name: Str) -> Str = \"Hello, #{{name}}!\"\n\ntest \"greeting\":\n  assert greeting(\"{p}\") == \"Hello, {p}!\"\n", p = pkg))
    } else {
        ("main.lume", "def main:\n  puts \"Hello, world!\"\n".to_string())
    };
    for (f, text) in [(manifest::FILE, toml), (file, body)] {
        fs::write(path.join(f), text).map_err(|e| format!("error: cannot write `{}`: {}\n", path.join(f).shown(), e))?;
    }
    eprintln!("made {} `{}` in {}", if lib { "library" } else { "program" }, pkg, path.shown());
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    // The two flags everyone types first. Asking for help is not a mistake,
    // so it goes to stdout and exits 0.
    match args[0].as_str() {
        "--version" | "-V" | "version" => {
            println!("lume {}", env!("CARGO_PKG_VERSION"));
            process::exit(0);
        }
        "--help" | "-h" | "help" => {
            println!("{}", help_text());
            process::exit(0);
        }
        _ => {}
    }
    let cmd = args[0].as_str();
    if cmd == "lsp" {
        lsp::serve();
        return;
    }
    if cmd == "update" {
        if let Err(e) = update_package(&args[1..]) {
            eprint!("{}", e);
            process::exit(1);
        }
        return;
    }
    if cmd == "new" {
        if let Err(e) = new_package(&args[1..]) {
            eprint!("{}", e);
            process::exit(1);
        }
        return;
    }
    // `lume check --json main.lume`, the options first, means what
    // `lume check main.lume --json` does: the file goes where it is read
    let args = {
        let mut a = args.clone();
        if a.get(1).map(|x| x.starts_with('-')).unwrap_or(false) {
            if let Some(at) = a.iter().skip(2).position(|x| x.ends_with(".lume")) {
                let f = a.remove(at + 2);
                a.insert(1, f);
            }
        }
        a
    };
    // A file, or — with none — the package the current folder is in.
    let named = args.get(1).filter(|f| !f.starts_with('-') && !(cmd == "crate" && !f.ends_with(".lume") && args.len() == 2) && !(cmd == "test" && !f.ends_with(".lume")));
    let (file, pkg_root, args): (PathBuf, Option<PathBuf>, Vec<String>) = match named {
        Some(f) => {
            let file = PathBuf::from(f);
            if file.extension().map(|e| e != "lume").unwrap_or(true) {
                eprintln!("error: `{}` is not a .lume file", file.shown());
                process::exit(2);
            }
            (file, None, args.clone())
        }
        None => match package_entry(cmd) {
            Ok((file, root)) => {
                // the commands below read their options from `args[2..]`
                let mut a = vec![args[0].clone(), file.shown().to_string()];
                a.extend(args[1..].iter().cloned());
                (file, Some(root), a)
            }
            Err(e) => {
                eprint!("{}", e);
                process::exit(2);
            }
        },
    };

    match cmd {
        "emit" => match compile_to_rust(&file, false) {
            Ok(c) => print!("{}", without_marks(&c.rust)),
            Err(e) => {
                eprint!("{}", e);
                process::exit(1);
            }
        },
        // `check` compiles the tests too, so they are checked along with the program
        // `--json`: every error and warning as data, for editors and tools
        "check" if args[2..].iter().any(|a| a == "--json") => {
            let (r, warnings) = diag::collecting(|| compile_to_rust(&file, true));
            let mut ds: Vec<diag::Diagnostic> = warnings.iter().flat_map(|w| diag::parse(w)).collect();
            let failed = r.is_err();
            if let Err(e) = r {
                ds.extend(diag::parse(&e));
            }
            let json = serde_json::json!({ "ok": !failed, "diagnostics": ds.iter().map(diag::to_json).collect::<Vec<_>>() });
            println!("{}", serde_json::to_string_pretty(&json).unwrap());
            process::exit(if failed { 1 } else { 0 });
        }
        "check" => match compile_to_rust(&file, true) {
            Ok(_) => eprintln!("ok: {}", file.shown()),
            Err(e) => {
                eprint!("{}", e);
                process::exit(1);
            }
        },
        "build" => {
            let mut out = None;
            let mut mode = Mode::Ship;
            let mut i = 2;
            while i < args.len() {
                if args[i] == "-o" {
                    out = args.get(i + 1).map(PathBuf::from);
                    i += 2;
                } else if args[i] == "--checked" {
                    mode = Mode::ShipChecked;
                    i += 1;
                } else {
                    usage();
                }
            }
            // `-o out/app`: the folder is made, as cargo makes its own
            if let Some(dir) = out.as_ref().and_then(|o| o.parent()).filter(|d| !d.as_os_str().is_empty()) {
                if let Err(e) = fs::create_dir_all(dir) {
                    eprintln!("error: cannot make the folder `{}` for the program: {}", dir.shown(), e);
                    process::exit(1);
                }
            }
            if let Err(e) = build(&file, out, false, false, mode) {
                eprint!("{}", e);
                process::exit(1);
            }
        }
        "run" => {
            let prog_args: Vec<&String> = {
                let rest = &args[2..];
                match rest.iter().position(|a| a == "--") {
                    Some(p) => rest[p + 1..].iter().collect(),
                    None => rest.iter().collect(),
                }
            };
            let bin = match build(&file, None, true, false, Mode::Iterate) {
                Ok(b) => b,
                Err(e) => {
                    eprint!("{}", e);
                    process::exit(1);
                }
            };
            let status = Command::new(&bin)
                .args(prog_args)
                .status()
                .unwrap_or_else(|e| {
                    eprintln!("error: cannot run `{}`: {}", bin.shown(), e);
                    process::exit(1);
                });
            exit_as(&bin, status);
        }
        "fmt" if pkg_root.is_some() => {
            let mode = args.get(2).map(|s| s.as_str()).unwrap_or("");
            if !matches!(mode, "" | "--check") {
                if mode == "--stdout" {
                    eprintln!("error: `--stdout` formats one file: name it, as in `lume fmt main.lume --stdout`");
                    process::exit(2);
                }
                usage();
            }
            let mut files = Vec::new();
            package_files(pkg_root.as_deref().unwrap(), &mut files);
            files.sort();
            let mut failed = false;
            for f in &files {
                failed |= !fmt_file(f, mode);
            }
            if failed {
                process::exit(1);
            }
        }
        "fmt" => {
            let mode = args.get(2).map(|s| s.as_str()).unwrap_or("");
            if !matches!(mode, "" | "--check" | "--stdout") {
                usage();
            }
            if !fmt_file(&file, mode) {
                process::exit(1);
            }
        }
        "clean" => {
            let dir = file.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| PathBuf::from(".")).join(".lume");
            if dir.exists() {
                if let Err(e) = fs::remove_dir_all(&dir) {
                    eprintln!("error: cannot remove `{}`: {}", dir.shown(), e);
                    process::exit(1);
                }
                eprintln!("removed {}", dir.shown());
            }
            if args.get(2).map(|a| a == "--cache").unwrap_or(false) {
                let cache = shared_target_dir();
                if cache.exists() {
                    if let Err(e) = fs::remove_dir_all(&cache) {
                        eprintln!("error: cannot remove `{}`: {}", cache.shown(), e);
                        process::exit(1);
                    }
                    eprintln!("removed {}", cache.shown());
                }
            }
        }
        // `lume crate <file.lume> <crate>`: what Lume can call in a crate the file imports
        "crate" => {
            let krate = match args.get(2) {
                Some(k) => k.clone(),
                None => usage(),
            };
            // make sure the project (and so the crate) exists, then describe it
            let deps: Vec<(String, String)> = match loader::load(&file).and_then(|l| crate_requirements(&l.modules, &l.packages)) {
                Ok(c) => c.into_iter().map(|(k, v, _)| (k, v)).collect(),
                Err(e) => {
                    eprint!("{}", e);
                    process::exit(1);
                }
            };
            if !deps.iter().any(|(k, _)| *k == krate) {
                eprintln!("error: `{}` does not import crate `{}`", file.shown(), krate);
                if pkg_root.is_some() {
                    eprintln!("  help: add `{} = \"<version>\"` under `[rust]` in lume.toml, and `import rust.{}` to a file", krate, krate);
                } else {
                    eprintln!("  help: add `import rust.{} = \"<version>\"` to the file first", krate);
                }
                process::exit(1);
            }
            let proj = match write_cargo_project(&file, &deps) {
                Ok(p) => p,
                Err(e) => {
                    eprint!("{}", e);
                    process::exit(1);
                }
            };
            match bridge::load_crate(&proj, &krate, &krate, &shared_target_dir()) {
                Ok(info) => print!("{}", info.describe(&krate)),
                Err(e) => {
                    eprint!("{}", e);
                    process::exit(1);
                }
            }
        }
        "test" => {
            let bin = match build(&file, None, true, true, Mode::Iterate) {
                Ok(b) => b,
                Err(e) => {
                    eprint!("{}", e);
                    process::exit(1);
                }
            };
            // `lume test [file.lume] [name]`: the rest is a filter on the names
            let status = Command::new(&bin).args(args.get(2..).unwrap_or(&[])).status().unwrap_or_else(|e| {
                eprintln!("error: cannot run `{}`: {}", bin.shown(), e);
                process::exit(1);
            });
            exit_as(&bin, status);
        }
        _ => usage(),
    }
}
