//! JSON a type has from its fields. In a program that uses the `json`
//! package, a struct or enum whose fields can all be written as JSON gets
//! `to_json`, and one whose fields can all be read gets `T.from_json(doc)`
//! and `T.from_json_at(doc, at)`, unless it has its own. Nothing is
//! declared: as with an interface, having the parts is enough.
//!
//! The methods are written as Lume, against the package's own functions
//! (`json.obj`, `json.str_at`, `json.list_at`, ...), parsed, and added to the
//! type before codegen sees it, so they are checked like any other code.
//! Only what is known to work is written: a field of a type that cannot be
//! read or written leaves its type without the method, and calling it then
//! says so as it would for any missing method.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use crate::ast::{EnumDef, FnDef, Item, Param, SelfKind, StructDef, Type};
use crate::loader::{Module, Resolved};
use crate::{lexer, parser};

thread_local! {
    /// Why a type got no `to_json` or `from_json`, by its name: for the
    /// message when one is called.
    static WHY: std::cell::RefCell<HashMap<(String, &'static str), String>> = std::cell::RefCell::new(HashMap::new());
}

/// Why `type_name` has no `method` (`to_json` or `from_json`), when the
/// program uses json and its fields are why.
pub fn why(type_name: &str, method: &str) -> Option<String> {
    let name = type_name.rsplit('.').next().unwrap_or(type_name).to_string();
    let method: &'static str = if method == "to_json" { "to_json" } else if method.starts_with("from_json") { "from_json" } else { return None };
    WHY.with(|w| w.borrow().get(&(name, method)).cloned())
}

/// What a type has of its own: methods written by hand win.
#[derive(Default, Clone)]
struct Own {
    to_json: bool,
    from_json: bool,
    from_json_at: bool,
}

/// A struct or an enum, by its fields.
#[derive(Clone)]
enum Shape {
    Struct(Vec<Param>),
    /// each variant's name and fields
    Enum(Vec<(String, Vec<Param>)>),
}

#[derive(Clone)]
struct TypeInfo {
    shape: Shape,
    generic: bool,
    own: Own,
    /// whether this module gets methods made for it
    derived: bool,
}

struct Program {
    json_id: String,
    /// (module id, type name)
    types: HashMap<(String, String), TypeInfo>,
    /// each module's imports, to resolve a name it writes
    imports: HashMap<String, Vec<Resolved>>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Way {
    Write,
    Read,
}

impl Program {
    /// The module and the item a type name written in `module` means.
    fn resolve(&self, module: &str, name: &str) -> Option<(String, String)> {
        let imports = self.imports.get(module)?;
        if let Some((alias, item)) = name.split_once('.') {
            return imports.iter().find_map(|r| match r {
                Resolved::Module { alias: a, id, .. } if a == alias => Some((id.clone(), item.to_string())),
                _ => None,
            });
        }
        if self.types.contains_key(&(module.to_string(), name.to_string())) {
            return Some((module.to_string(), name.to_string()));
        }
        imports.iter().find_map(|r| match r {
            Resolved::Single { local, id, item, .. } if local == name => Some((id.clone(), item.clone())),
            _ => None,
        })
    }

    fn is_json(&self, module: &str, name: &str) -> bool {
        matches!(self.resolve(module, name), Some((id, item)) if id == self.json_id && item == "Json")
    }

    /// Whether a value of type `t`, as `module` writes it, can go `way`.
    fn can(&self, way: Way, module: &str, t: &Type, visiting: &mut HashSet<(String, String)>) -> bool {
        match t {
            Type::Int | Type::Float | Type::Bool | Type::Str => true,
            Type::List(e) | Type::Option(e) => self.can(way, module, e, visiting),
            // an object: its keys are text
            Type::Map(k, v) => **k == Type::Str && self.can(way, module, v, visiting),
            Type::Named(n) => {
                if self.is_json(module, n) {
                    return true;
                }
                match self.resolve(module, n) {
                    Some(key) => self.type_can(way, &key, visiting),
                    None => false,
                }
            }
            _ => false,
        }
    }

    /// Whether a type has the method, its own or made from its fields.
    fn type_can(&self, way: Way, key: &(String, String), visiting: &mut HashSet<(String, String)>) -> bool {
        let Some(info) = self.types.get(key) else { return false };
        let own = match way {
            Way::Write => info.own.to_json,
            Way::Read => info.own.from_json || info.own.from_json_at,
        };
        if own {
            return true;
        }
        if !info.derived || info.generic {
            return false;
        }
        // a type that holds itself, through a list or an option: assume it
        // can, and let the other fields decide
        if !visiting.insert(key.clone()) {
            return true;
        }
        let ok = self.fields_can(way, &key.0, info, visiting);
        visiting.remove(key);
        ok
    }

    fn fields_can(&self, way: Way, module: &str, info: &TypeInfo, visiting: &mut HashSet<(String, String)>) -> bool {
        match &info.shape {
            Shape::Struct(fields) => !fields.is_empty() && fields.iter().all(|f| self.can(way, module, &f.ty, visiting)),
            Shape::Enum(variants) => {
                let any_fields = variants.iter().any(|(_, fs)| !fs.is_empty());
                // the variant goes under `kind`, so no field may be called that
                let kind_clash = variants.iter().any(|(_, fs)| fs.iter().any(|f| f.name == "kind"));
                !variants.is_empty() && !(any_fields && kind_clash) && variants.iter().all(|(_, fs)| fs.iter().all(|f| self.can(way, module, &f.ty, visiting)))
            }
        }
    }
}

impl Program {
    /// Why a type cannot have the method, in words: its first field that
    /// cannot go that way.
    fn reason(&self, way: Way, module: &str, info: &TypeInfo, key: &(String, String)) -> String {
        let method = if way == Way::Write { "to_json" } else { "from_json" };
        let t = &key.1;
        if info.generic {
            return format!("`{t}` takes type parameters, so it gets no `{method}` from its fields: write its own");
        }
        let fields: Vec<&Param> = match &info.shape {
            Shape::Struct(fs) => {
                if fs.is_empty() {
                    return format!("`{t}` has no fields to make a `{method}` from: write its own");
                }
                fs.iter().collect()
            }
            Shape::Enum(vs) => {
                if vs.iter().any(|(_, fs)| !fs.is_empty()) && vs.iter().any(|(_, fs)| fs.iter().any(|f| f.name == "kind")) {
                    return format!("`{t}` gets no `{method}` from its fields: a variant is written under `kind`, so no field of one may be called that");
                }
                vs.iter().flat_map(|(_, fs)| fs.iter()).collect()
            }
        };
        for f in fields {
            if !self.can(way, module, &f.ty, &mut HashSet::from([key.clone()])) {
                return format!(
                    "`{t}` gets no `{method}` from its fields: `{}` is {}, which has none. Text, numbers, `Bool`, `json.Json`, lists, optional values and `{{Str: T}}` maps of them, and types with `{method}` have one",
                    f.name,
                    crate::codegen::a_type_pub(&f.ty)
                );
            }
        }
        format!("`{t}` gets no `{method}` from its fields")
    }
}

/// `ReadOnly` -> `read_only`: how a variant is written in JSON.
pub fn snake(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Writes the Lume of the methods for one module.
struct Writer<'a> {
    program: &'a Program,
    module: &'a str,
    /// what this module calls the json package
    j: &'a str,
}

impl Writer<'_> {
    /// An expression giving `t or Error`: the JSON `v`, found at `at`, read
    /// as a `t`. `depth` keeps the names of nested blocks apart.
    fn read(&self, t: &Type, v: &str, at: &str, depth: usize) -> String {
        let j = self.j;
        match t {
            Type::Str => format!("{j}.str_at({v}, {at})"),
            Type::Int => format!("{j}.int_at({v}, {at})"),
            Type::Float => format!("{j}.num_at({v}, {at})"),
            Type::Bool => format!("{j}.bool_at({v}, {at})"),
            Type::List(e) => {
                let (vn, an) = (format!("v{}", depth), format!("at{}", depth));
                format!("{j}.list_at({v}, {at}) {{ |{vn}, {an}| {} }}", self.read(e, &vn, &an, depth + 1))
            }
            Type::Map(_, e) => {
                let (vn, an) = (format!("v{}", depth), format!("at{}", depth));
                format!("{j}.map_at({v}, {at}) {{ |{vn}, {an}| {} }}", self.read(e, &vn, &an, depth + 1))
            }
            Type::Option(e) => {
                let vn = format!("v{}", depth);
                format!("{j}.opt_at({v}) {{ |{vn}| {} }}", self.read(e, &vn, at, depth + 1))
            }
            Type::Named(n) if self.program.is_json(self.module, n) => format!("{j}.value_at({v}, {at})"),
            Type::Named(n) => {
                let own = self.program.resolve(self.module, n).and_then(|k| self.program.types.get(&k)).map(|i| i.own.clone()).unwrap_or_default();
                if own.from_json && !own.from_json_at {
                    format!("{j}.within({n}.from_json({v}), {at})")
                } else {
                    format!("{n}.from_json_at({v}, {at})")
                }
            }
            _ => unreachable!("only types that can be read reach here"),
        }
    }

    /// Statements binding `{prefix}{field}` to each field read from `j`.
    fn read_fields(&self, fields: &[Param], prefix: &str, indent: &str) -> String {
        let j = self.j;
        let mut out = String::new();
        for f in fields {
            let at = format!("{j}.at_key(at, {})", quote(&f.name));
            let value = match &f.ty {
                // missing or `null` is `None`, as serde reads an `Option`
                Type::Option(e) => {
                    format!("{j}.opt_at({j}.field_or_null(j, {})) {{ |v1| {} }}", quote(&f.name), self.read(e, "v1", &at, 2))
                }
                t => self.read(t, &format!("{j}.field_at(j, {}, at)?", quote(&f.name)), &at, 1),
            };
            out += &format!("{indent}{prefix}{} = {value}?\n", f.name);
        }
        out
    }

    fn pairs(&self, fields: &[Param], value: impl Fn(&str) -> String) -> Vec<String> {
        fields.iter().map(|f| format!("({}, {}.to_json)", quote(&f.name), value(&f.name))).collect()
    }

    fn struct_methods(&self, name: &str, fields: &[Param], write: bool, read: bool, own_at: bool) -> String {
        let j = self.j;
        let mut out = String::new();
        if write {
            let pairs = self.pairs(fields, |f| format!("self.{}", f));
            out += &format!("  def to_json -> {j}.Json = {j}.obj([{}])\n\n", pairs.join(", "));
        }
        if read {
            out += &format!("  def self.from_json(j: {j}.Json) -> {name} or Error = {name}.from_json_at(j, \"\")\n\n");
            if !own_at {
                out += &format!("  def self.from_json_at(j: {j}.Json, at: Str) -> {name} or Error:\n");
                out += &self.read_fields(fields, "f_", "    ");
                let args: Vec<String> = fields.iter().map(|f| format!("{}: f_{}", f.name, f.name)).collect();
                out += &format!("    {name}({})\n\n", args.join(", "));
            }
        }
        out
    }

    fn enum_methods(&self, name: &str, variants: &[(String, Vec<Param>)], write: bool, read: bool, own_at: bool) -> String {
        let j = self.j;
        let plain = variants.iter().all(|(_, fs)| fs.is_empty());
        let names: Vec<String> = variants.iter().map(|(v, _)| quote(&snake(v))).collect();
        let mut out = String::new();
        if write {
            out += &format!("  def to_json -> {j}.Json:\n    match self:\n");
            for (v, fs) in variants {
                let tag = quote(&snake(v));
                if plain {
                    out += &format!("      {v} -> {tag}.to_json\n");
                } else {
                    let binds: Vec<String> = fs.iter().map(|f| format!("f_{}", f.name)).collect();
                    let pat = if fs.is_empty() { v.clone() } else { format!("{v}({})", binds.join(", ")) };
                    let mut pairs = vec![format!("(\"kind\", {tag}.to_json)")];
                    pairs.extend(self.pairs(fs, |f| format!("f_{}", f)));
                    out += &format!("      {pat} -> {j}.obj([{}])\n", pairs.join(", "));
                }
            }
            out += "\n";
        }
        if read {
            out += &format!("  def self.from_json(j: {j}.Json) -> {name} or Error = {name}.from_json_at(j, \"\")\n\n");
            if !own_at {
                out += &format!("  def self.from_json_at(j: {j}.Json, at: Str) -> {name} or Error:\n");
                if plain {
                    out += &format!("    tag = {j}.name_at(j, at, [{}])?\n", names.join(", "));
                } else {
                    out += &format!("    tag = {j}.kind_at(j, at, [{}])?\n", names.join(", "));
                }
                out += "    match tag:\n";
                for (i, (v, fs)) in variants.iter().enumerate() {
                    // the last arm takes what is left: `kind_at` has refused
                    // any other name already
                    let pat = if i + 1 == variants.len() { "_".to_string() } else { quote(&snake(v)) };
                    if fs.is_empty() {
                        out += &format!("      {pat} -> {name}.{v}\n");
                    } else {
                        out += &format!("      {pat} ->\n");
                        out += &self.read_fields(fs, "f_", "        ");
                        let args: Vec<String> = fs.iter().map(|f| format!("f_{}", f.name)).collect();
                        out += &format!("        {name}.{v}({})\n", args.join(", "));
                    }
                }
                out += "\n";
            }
        }
        out
    }
}

/// Parses methods written for a type, placed at the type's own line so a
/// message about them points there.
fn parse_methods(src: &str, line: usize, path: &PathBuf) -> Result<Vec<FnDef>, String> {
    let pad = "\n".repeat(line.saturating_sub(3));
    let text = format!("{pad}struct LumeDerived:\n  x: Int\n\n{src}");
    let fail = |m: String| format!("{}: the JSON methods made for a type there do not parse: {}\n{}", path.display(), m, src);
    let toks = lexer::lex(&text).map_err(|e| fail(e.msg.clone()))?;
    let items = parser::parse_program(toks).map_err(|e| fail(e.msg.clone()))?;
    match items.into_iter().next() {
        Some(Item::Struct(s)) => Ok(s.methods.into_iter().map(|m| FnDef { derived: true, ..m }).collect()),
        _ => Err(fail("no struct".into())),
    }
}

fn own_of(methods: &[FnDef]) -> Own {
    let mut own = Own::default();
    for m in methods {
        match (m.name.as_str(), m.self_kind) {
            ("to_json", SelfKind::Read) => own.to_json = true,
            ("from_json", SelfKind::Static) => own.from_json = true,
            ("from_json_at", SelfKind::Static) => own.from_json_at = true,
            _ => {}
        }
    }
    own
}

/// Gives the types of a program that uses `json` their JSON methods.
pub fn add_json(modules: &mut Vec<Module>) -> Result<(), String> {
    // the json package, as a dependency: its own tests make nothing
    let Some(at) = modules.iter().position(|m| m.from_dependency && m.package.as_deref() == Some("json") && m.id == "json") else {
        return Ok(());
    };
    // it imports nothing, so it can go first, before every file that will
    // now use it
    if modules[at].imports.is_empty() {
        let m = modules.remove(at);
        let first = modules.iter().position(|m| m.id != "lume").unwrap_or(modules.len());
        modules.insert(first, m);
    }
    let json_at = modules.iter().position(|m| m.id == "json").unwrap();
    let json_id = "json".to_string();
    // the program's own files: a package's types are as its author wrote
    // them, and one that should be JSON says so with its own `to_json`
    let derived: HashSet<String> = modules
        .iter()
        .enumerate()
        .filter(|(i, m)| *i > json_at && m.id != "lume" && !m.from_dependency)
        .map(|(_, m)| m.id.clone())
        .collect();
    if derived.is_empty() {
        return Ok(());
    }

    let mut types = HashMap::new();
    for m in modules.iter() {
        let mut extends: HashMap<String, Own> = HashMap::new();
        for it in &m.items {
            if let Item::Extend(x) = it {
                if let Type::Named(n) = &x.target {
                    let e = extends.entry(n.clone()).or_default();
                    let o = own_of(&x.methods);
                    e.to_json |= o.to_json;
                    e.from_json |= o.from_json;
                    e.from_json_at |= o.from_json_at;
                }
            }
        }
        for it in &m.items {
            let (name, shape, generic, mut own) = match it {
                Item::Struct(s) => (s.name.clone(), Shape::Struct(s.fields.clone()), !s.generics.is_empty(), own_of(&s.methods)),
                Item::Enum(e) => (
                    e.name.clone(),
                    Shape::Enum(e.variants.iter().map(|v| (v.name.clone(), v.fields.clone())).collect()),
                    !e.generics.is_empty(),
                    own_of(&e.methods),
                ),
                _ => continue,
            };
            if let Some(x) = extends.get(&name) {
                own.to_json |= x.to_json;
                own.from_json |= x.from_json;
                own.from_json_at |= x.from_json_at;
            }
            types.insert((m.id.clone(), name), TypeInfo { shape, generic, own, derived: derived.contains(&m.id) });
        }
    }
    let mut imports: HashMap<String, Vec<Resolved>> = modules.iter().map(|m| (m.id.clone(), m.imports.clone())).collect();

    // what each file calls the package: its own name for it, or one of ours
    let mut alias_of: HashMap<String, String> = HashMap::new();
    for m in modules.iter() {
        if !derived.contains(&m.id) {
            continue;
        }
        let alias = m.imports.iter().find_map(|r| match r {
            Resolved::Module { alias, id, .. } if *id == json_id => Some(alias.clone()),
            _ => None,
        });
        let alias = alias.unwrap_or_else(|| "lume_json".to_string());
        alias_of.insert(m.id.clone(), alias.clone());
        if alias == "lume_json" {
            imports.get_mut(&m.id).unwrap().push(Resolved::Module { alias, id: json_id.clone(), line: 0, col: 0 });
        }
    }
    let program = Program { json_id: json_id.clone(), types, imports };

    for m in modules.iter_mut() {
        if !derived.contains(&m.id) {
            continue;
        }
        let w = Writer { program: &program, module: &m.id, j: &alias_of[&m.id] };
        let mut wanted = false;
        for it in m.items.iter_mut() {
            let (name, line) = match it {
                Item::Struct(s) => (s.name.clone(), s.line),
                Item::Enum(e) => (e.name.clone(), e.line),
                _ => continue,
            };
            let key = (m.id.clone(), name.clone());
            let info = &program.types[&key];
            if info.generic {
                for (own, method, way) in [(info.own.to_json, "to_json", Way::Write), (info.own.from_json, "from_json", Way::Read)] {
                    if !own {
                        let r = program.reason(way, &m.id, info, &key);
                        WHY.with(|w| w.borrow_mut().insert((name.clone(), method), r));
                    }
                }
                continue;
            }
            let write = !info.own.to_json && program.fields_can(Way::Write, &m.id, info, &mut HashSet::from([key.clone()]));
            let read = !info.own.from_json && program.fields_can(Way::Read, &m.id, info, &mut HashSet::from([key.clone()]));
            for (way, made, own, method) in [(Way::Write, write, info.own.to_json, "to_json"), (Way::Read, read, info.own.from_json, "from_json")] {
                if !made && !own {
                    let r = program.reason(way, &m.id, info, &key);
                    WHY.with(|w| w.borrow_mut().insert((name.clone(), method), r));
                }
            }
            if !write && !read {
                continue;
            }
            let src = match &info.shape {
                Shape::Struct(fields) => w.struct_methods(&name, fields, write, read, info.own.from_json_at),
                Shape::Enum(variants) => w.enum_methods(&name, variants, write, read, info.own.from_json_at),
            };
            let methods = parse_methods(&src, line, &m.path)?;
            match it {
                Item::Struct(StructDef { methods: ms, .. }) | Item::Enum(EnumDef { methods: ms, .. }) => ms.extend(methods),
                _ => {}
            }
            wanted = true;
        }
        if wanted && alias_of[&m.id] == "lume_json" {
            m.imports.push(Resolved::Module { alias: "lume_json".into(), id: json_id.clone(), line: 0, col: 0 });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::snake;

    #[test]
    fn variant_names() {
        assert_eq!(snake("Admin"), "admin");
        assert_eq!(snake("ReadOnly"), "read_only");
        assert_eq!(snake("A"), "a");
    }
}
