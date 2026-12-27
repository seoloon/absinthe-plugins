//! axum routes with their full address: `.nest` and `.merge` followed from one function to another, across files.
//! shortcut: the text is read, not the types; a router handed over any other way keeps its own address.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use regex::Regex;

use crate::scan::{braces, line_at, Route};

/// Where the bracket opened just before `from` closes (the end of the text when it does not).
fn close(text: &str, from: usize) -> usize {
    let bytes = text.as_bytes();
    let (mut depth, mut i) = (1, from);
    while i < bytes.len() {
        match bytes[i] {
            b'(' | b'{' | b'[' => depth += 1,
            b')' | b'}' | b']' => depth -= 1,
            b'"' => {
                i += 1;
                while i < bytes.len() && bytes[i] != b'"' {
                    i += if bytes[i] == b'\\' { 2 } else { 1 };
                }
            }
            // A character, not a lifetime.
            b'\'' if bytes.get(i + 2) == Some(&b'\'') => i += 2,
            _ => {}
        }
        if depth == 0 {
            return i;
        }
        i += 1;
    }
    text.len()
}

/// Up to the `;` ending the statement begun at `from`, else to `end`.
fn statement_end(text: &str, from: usize, end: usize) -> usize {
    let mut i = from;
    while i < end {
        match text.as_bytes()[i] {
            b';' => return i,
            b'(' | b'{' | b'[' => i = close(text, i + 1),
            b'"' => i += 1 + text[i + 1..].find('"').unwrap_or(0),
            _ => {}
        }
        i += 1;
    }
    end
}

struct Fun {
    file: usize,
    name: String,
    body: Range<usize>,
    /// `let name = …;`, by name.
    lets: BTreeMap<String, Vec<Range<usize>>>,
}

struct Call {
    /// The whole `.nest(…)` or `.merge(…)`.
    whole: Range<usize>,
    /// The router handed over.
    router: Range<usize>,
    prefix: String,
}

struct Project<'a> {
    files: &'a [(String, String)],
    funs: Vec<Fun>,
    mount: Regex,
    route: Regex,
    method: Regex,
    base: Regex,
}

/// `(prefix, route)`: the route as its file writes it, and what `.nest` puts before it.
type Found = BTreeSet<(String, String, usize, usize, String)>;

/// Routers nesting one another twice multiply their addresses at each level: no more than this.
const MOST_ROUTES: usize = 4_000;

#[derive(Default)]
struct Walk {
    seen: Vec<(usize, usize, usize)>,
    /// Each piece is read once, whatever the number of its mounts.
    read: BTreeMap<(usize, usize, usize), Found>,
    /// The functions another one mounts.
    used: BTreeSet<usize>,
}

fn add(out: &mut Found, found: Found, prefix: &str) {
    for (p, path, file, at, method) in found {
        if out.len() >= MOST_ROUTES {
            return;
        }
        out.insert((format!("{prefix}{p}"), path, file, at, method));
    }
}

impl Project<'_> {
    fn text(&self, file: usize) -> &str {
        &self.files[file].1
    }

    /// The `.nest` and `.merge` written in `range`, the outer ones only.
    fn calls(&self, file: usize, range: Range<usize>) -> Vec<Call> {
        let text = self.text(file);
        let mut out: Vec<Call> = Vec::new();
        for c in self.mount.captures_iter(&text[range.clone()]) {
            let (start, open) = (range.start + c.get(0).unwrap().start(), range.start + c.get(0).unwrap().end());
            if out.last().is_some_and(|l| start < l.whole.end) {
                continue;
            }
            let end = close(text, open);
            let (mut from, mut prefix) = (open, String::new());
            if &c[1] == "nest" {
                let Some(comma) = text[open..end].find(',') else { continue };
                let written = text[open..open + comma].trim().trim_start_matches('&');
                let value = match written.strip_prefix('"') {
                    Some(v) => v.trim_end_matches('"').to_string(),
                    None => self.constant(file, written),
                };
                prefix = value.trim_end_matches('/').to_string();
                from = open + comma + 1;
            }
            out.push(Call { whole: start..(end + 1).min(text.len()), router: from..end, prefix });
        }
        out
    }

    fn constant(&self, file: usize, name: &str) -> String {
        let name = regex::escape(name.rsplit("::").next().unwrap_or(name));
        let Ok(r) = Regex::new(&format!(r#"\b(?:const|static)\s+{name}\s*:[^=]*=\s*"([^"]*)""#)) else { return String::new() };
        let own = std::iter::once(self.text(file)).chain(self.files.iter().map(|f| f.1.as_str()));
        own.filter_map(|t| r.captures(t)).next().map_or_else(String::new, |c| c[1].to_string())
    }

    /// The function `path name` names, seen from `file`.
    fn resolve(&self, file: usize, path: &str, name: &str) -> Option<usize> {
        let wanted: Vec<&str> = path.split("::").filter(|s| !["", "crate", "self", "super", "Self"].contains(s)).collect();
        let module = |f: usize| {
            let file = self.files[f].0.trim_end_matches(".rs");
            let mut parts: Vec<&str> = file.split('/').collect();
            if parts.last().is_some_and(|p| ["mod", "lib", "main"].contains(p)) {
                parts.pop();
            }
            parts
        };
        // The crate's folder: what comes before `src`.
        let krate = |f: usize| self.files[f].0.split("src/").next().unwrap_or_default();
        self.funs.iter().enumerate().filter(|(_, f)| f.name == name && module(f.file).ends_with(&wanted)).min_by_key(|(_, f)| (wanted.is_empty() && f.file != file, krate(f.file) != krate(file), module(f.file).len())).map(|(i, _)| i)
    }

    /// The routes of the router written in `range` of `fun`.
    fn expr(&self, fun: usize, range: Range<usize>, walk: &mut Walk) -> Found {
        let key = (fun, range.start, range.end);
        if let Some(found) = walk.read.get(&key) {
            return found.clone();
        }
        let mut out = Found::new();
        if walk.seen.contains(&key) || walk.seen.len() > 32 {
            return out;
        }
        walk.seen.push(key);
        let file = self.funs[fun].file;
        let text = self.text(file);
        let calls = self.calls(file, range.clone());
        for call in &calls {
            add(&mut out, self.expr(fun, call.router.clone(), walk), &call.prefix);
        }
        for c in self.route.captures_iter(&text[range.clone()]) {
            let (at, open) = (range.start + c.get(0).unwrap().start(), range.start + c.get(0).unwrap().end());
            if calls.iter().any(|k| k.whole.contains(&at)) {
                continue;
            }
            let body = &text[open..close(text, range.start + c.get(0).unwrap().as_str().find('(').unwrap() + c.get(0).unwrap().start() + 1)];
            let mut methods: Vec<&str> = self.method.captures_iter(body).map(|m| m.get(1).unwrap().as_str()).collect();
            if methods.is_empty() {
                methods.push("any");
            }
            add(&mut out, methods.iter().map(|m| (String::new(), braces(&c[1]), file, at, m.to_uppercase())).collect(), "");
        }
        // What the expression starts from: a function's router, or one kept in a variable.
        if let Some(c) = self.base.captures(&text[range.clone()]) {
            let (path, name) = (c.get(1).map_or("", |m| m.as_str()), &c[2]);
            if c.get(3).is_some() {
                if let Some(target) = self.resolve(file, path, name) {
                    walk.used.insert(target);
                    add(&mut out, self.body(target, walk), "");
                }
            } else if let Some(lets) = self.funs[fun].lets.get(name) {
                for l in lets.clone() {
                    add(&mut out, self.expr(fun, l, walk), "");
                }
            }
        }
        walk.seen.pop();
        walk.read.insert(key, out.clone());
        out
    }

    /// The routes of the router `fun` builds: its statements, less the variables mounted elsewhere in it.
    fn body(&self, fun: usize, walk: &mut Walk) -> Found {
        let mut out = Found::new();
        let f = &self.funs[fun];
        let text = self.text(f.file);
        let mounted: BTreeSet<&str> = self.calls(f.file, f.body.clone()).iter().filter_map(|c| {
            let found = self.base.captures(&text[c.router.clone()])?;
            found.get(3).is_none().then(|| found.get(2).unwrap().as_str())
        }).collect();
        let mut skip: Vec<Range<usize>> = f.lets.iter().filter(|l| mounted.contains(l.0.as_str())).flat_map(|l| l.1.clone()).collect();
        skip.sort_by_key(|r| r.start);
        let mut from = f.body.start;
        for s in skip.iter().chain(std::iter::once(&(f.body.end..f.body.end))) {
            if s.start >= from {
                add(&mut out, self.expr(fun, from..s.start, walk), "");
                from = s.end;
            }
        }
        // The value returned.
        let mut tail = f.body.start;
        loop {
            let end = statement_end(text, tail, f.body.end);
            if end >= f.body.end || text[end + 1..f.body.end].trim().is_empty() {
                break;
            }
            tail = end + 1;
        }
        add(&mut out, self.expr(fun, tail..f.body.end, walk), "");
        out
    }
}

/// The routes of an app's Rust files, each with the prefix read for it.
pub fn routes(files: &[(String, String)]) -> Vec<(String, Route)> {
    let fixed = |r: &str| Regex::new(r).expect("a fixed regex");
    let mut project = Project {
        files,
        funs: Vec::new(),
        mount: fixed(r"\.(nest|merge)\s*\("),
        route: fixed(r#"\.route\(\s*"([^"]+)"\s*,"#),
        method: fixed(r"\b(get|post|put|patch|delete|any)(?:_method)?\s*\("),
        base: fixed(r"^\s*(?:return\s+)?&?((?:\w+::)*)(\w+)\s*(\()?"),
    };
    let (fun, binding) = (fixed(r"\bfn\s+(\w+)"), fixed(r"\blet\s+(?:mut\s+)?(\w+)\s*(?::[^=;]+)?=|(?m:^)\s*(\w+)\s*="));
    for (index, (_, text)) in files.iter().enumerate().filter(|(_, f)| f.0.ends_with(".rs")) {
        let mut after = 0;
        for c in fun.captures_iter(text) {
            let named = c.get(0).unwrap();
            if named.start() < after {
                continue;
            }
            let Some(paren) = text[named.end()..].find('(').map(|i| named.end() + i) else { continue };
            let args = close(text, paren + 1);
            let Some(open) = text[args..].find(['{', ';']).map(|i| args + i).filter(|i| text[*i..].starts_with('{')) else { continue };
            let body = open + 1..close(text, open + 1);
            after = body.end;
            let mut lets: BTreeMap<String, Vec<Range<usize>>> = BTreeMap::new();
            for l in binding.captures_iter(&text[body.clone()]) {
                let from = body.start + l.get(0).unwrap().end();
                let name = l.get(1).or_else(|| l.get(2)).unwrap().as_str();
                // `x = …` only for a variable already bound.
                if l.get(1).is_some() || lets.contains_key(name) {
                    lets.entry(name.to_string()).or_default().push(from..statement_end(text, from, body.end));
                }
            }
            project.funs.push(Fun { file: index, name: c[1].to_string(), body, lets });
        }
    }

    // Every function read once; those mounted by another one only count from there.
    let mut walk = Walk::default();
    let each: Vec<Found> = (0..project.funs.len()).map(|i| project.body(i, &mut walk)).collect();
    let mut found = Found::new();
    for (_, f) in each.into_iter().enumerate().filter(|(i, _)| !walk.used.contains(i)) {
        add(&mut found, f, "");
    }
    found.into_iter().map(|(prefix, path, file, at, method)| {
        let (name, text) = &files[file];
        (prefix, Route { method, path, file: name.clone(), line: line_at(text, at), guards: Vec::new() })
    }).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn routers_mounted_over_and_over_are_read_once() {
        let chain: String = (0..30).map(|i| format!("fn r{i}() -> Router {{ let mut a = Router::new(); a = a.merge(r{n}()); a = a.merge(r{n}()); a.nest(\"/a\", r{n}()).nest(\"/b\", r{n}()) }}\n", n = i + 1)).collect();
        let files = [("src/a.rs".to_string(), format!("{chain}fn r30() -> Router {{ Router::new().route(\"/x\", get(x)) }}"))];
        let found = super::routes(&files);
        assert!(!found.is_empty() && found.len() <= super::MOST_ROUTES);
    }
}
