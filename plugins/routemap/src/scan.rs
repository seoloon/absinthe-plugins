//! Routes, calls and external services read from the code: APIcity's `scan/` in Rust, with what HyperJS adds (a
//! `prefix` given to `new Hyper`, a local helper that makes routes, the guards of a route).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::OnceLock;

use regex::Regex;
use serde::Deserialize;

use crate::{components, rust};

const MOST_FILES: usize = 6_000;

#[derive(Deserialize, Default, Debug, Clone)]
pub struct Config {
    pub apps: Vec<AppConfig>,
    #[serde(default)]
    pub externals: Vec<External>,
    #[serde(default)]
    pub links: Vec<Declared>,
    #[serde(default)]
    pub ignore: Vec<String>,
}

#[derive(Deserialize, Default, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub name: String,
    pub dir: String,
    pub talks_to: Option<Vec<String>>,
    #[serde(default)]
    pub mounts: Vec<Mount>,
    #[serde(default)]
    pub bases: Vec<Base>,
    #[serde(default)]
    pub relays: Vec<Relay>,
    #[serde(default)]
    pub route_patterns: Vec<String>,
}

#[derive(Deserialize, Default, Debug, Clone)]
pub struct Mount {
    pub files: String,
    pub prefix: String,
}

#[derive(Deserialize, Default, Debug, Clone)]
pub struct Base {
    pub files: String,
    pub base: String,
}

#[derive(Deserialize, Default, Debug, Clone)]
pub struct Relay {
    pub from: String,
    pub to: String,
    pub target: String,
}

#[derive(Deserialize, Default, Debug, Clone)]
pub struct External {
    pub name: String,
    #[serde(default)]
    pub detect: Vec<String>,
}

#[derive(Deserialize, Default, Debug, Clone)]
pub struct Declared {
    pub from: String,
    pub to: String,
    pub label: String,
    pub route: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Route {
    pub method: String,
    pub path: String,
    /// From the project's folder.
    pub file: String,
    /// From 0.
    pub line: u32,
    /// The middlewares of the route: who may call it, and the rest.
    pub guards: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct App {
    pub name: String,
    pub external: bool,
    pub routes: Vec<Route>,
    /// A component: the app that mounts it.
    pub host: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Link {
    pub from: String,
    pub to: String,
    /// The route aimed at, or the label of an external link.
    pub path: String,
    pub declared: bool,
    /// `(file, line from 0)`.
    pub evidence: Vec<(String, u32)>,
}

#[derive(Clone, Debug)]
pub struct Issue {
    pub app: String,
    pub path: String,
    pub file: String,
    pub line: u32,
}

#[derive(Default, Debug)]
pub struct Map {
    pub apps: Vec<App>,
    pub links: Vec<Link>,
    /// Calls to a route that does not exist.
    pub broken: Vec<Issue>,
}

/// A regex written in this file, compiled once.
macro_rules! re {
    ($text:expr) => {{
        static R: OnceLock<Regex> = OnceLock::new();
        R.get_or_init(|| Regex::new($text).expect("a fixed regex"))
    }};
}

pub(crate) fn line_at(text: &str, index: usize) -> u32 {
    text[..index].matches('\n').count() as u32
}

fn blank(s: &str) -> String {
    s.chars().filter(|c| *c == '\n').collect()
}

/// `//` and `/* */` erased, strings kept, lines kept.
pub(crate) fn strip_comments(text: &str) -> String {
    re!(r#"("(?:\\.|[^"\\\n])*"|'(?:\\.|[^'\\\n])*'|`(?:\\.|[^`\\])*`)|//[^\n]*|/\*[\s\S]*?\*/"#)
        .replace_all(text, |c: &regex::Captures| c.get(1).map_or_else(|| blank(&c[0]), |s| s.as_str().to_string()))
        .into_owned()
}

/// `#[cfg(test)]` modules erased. shortcut: a module closed by `}` at the start of a line, at its own indent.
fn strip_rust_tests(text: &str) -> String {
    let mut out = String::new();
    let mut closing: Option<String> = None;
    let mut pending = false;
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim();
        if let Some(end) = &closing {
            if line.trim_end() == end {
                closing = None;
            }
            out.push('\n');
            continue;
        }
        if trimmed == "#[cfg(test)]" {
            pending = true;
        } else if pending && (trimmed.starts_with("mod ") || trimmed.starts_with("pub mod ") || trimmed.starts_with("pub(crate) mod ")) && trimmed.ends_with('{') {
            closing = Some(format!("{}}}", &line[..line.len() - line.trim_start().len()]));
            pending = false;
            out.push('\n');
            continue;
        } else {
            pending = false;
        }
        out.push_str(line);
    }
    out
}

pub(crate) fn braces(path: &str) -> String {
    re!(r":(\w+)").replace_all(path, "{${1}}").into_owned()
}

/// The names given to `.use(…)` between a route and its handler.
fn guards(chain: &str) -> Vec<String> {
    let end = chain.find(".handle(").unwrap_or(chain.len());
    re!(r"\.use\(\s*([A-Za-z_]\w*)(\([^()]*\))?")
        .captures_iter(&chain[..end])
        .map(|c| match c.get(2) {
            // `app("core")` says which; `rateLimit({…})` only its name.
            Some(args) if re!(r#"^\(\s*["'][^"']*["']\s*\)$"#).is_match(args.as_str()) => format!("{}{}", &c[1], args.as_str()),
            _ => c[1].to_string(),
        })
        .collect()
}

/// What follows a route, up to the next one.
fn chain(text: &str, from: usize) -> &str {
    let rest = &text[from..];
    let next = re!(r"\broute\.\w+\(|\.(?:get|post|put|patch|delete|head|options|ws)\(").find_iter(rest).nth(1).map_or(rest.len(), |m| m.start());
    &rest[..next]
}

fn hyper_routes(text: &str, file: &str) -> Vec<Route> {
    let vars: Vec<&str> = re!(r"\b(?:const|let)\s+(\w+)\s*=\s*new Hyper\b").captures_iter(text).map(|c| c.get(1).unwrap().as_str()).collect();
    // Only after a call, `route` or an instance: `client.get("/x")` is not a route.
    let receiver = format!(r"(?:\)|\b(?:route|{}))", if vars.is_empty() { "route".to_string() } else { vars.join("|") });
    let Ok(call) = Regex::new(&format!(r#"{receiver}\s*\.(get|post|put|patch|delete|head|options|ws)\(\s*["'`](/[^"'`$]*)["'`]"#)) else { return Vec::new() };
    let prefix = re!(r"new Hyper\(\s*\{[^}]*?\bprefix:\s*([A-Za-z_]\w*|[\x22'][^\x22']*[\x22'])").captures(text).and_then(|c| {
        let v = c.get(1)?.as_str();
        if v.starts_with(['"', '\'']) {
            return Some(v.trim_matches(['"', '\'']).to_string());
        }
        let constant = Regex::new(&format!(r#"\bconst\s+{v}\s*=\s*["']([^"']*)["']"#)).ok()?;
        Some(constant.captures(text)?[1].to_string())
    });
    let prefix = prefix.unwrap_or_default();
    let route = |method: &str, path: &str, at: usize, guards: Vec<String>| Route { method: method.to_uppercase(), path: braces(&format!("{prefix}{path}")), file: file.to_string(), line: line_at(text, at), guards };
    let mut out: Vec<Route> = call.captures_iter(text).map(|c| {
        let at = c.get(1).unwrap().start() - 1;
        route(&c[1], &c[2], at, guards(chain(text, at)))
    }).collect();
    // `const endpoint = (path) => route.post(path)…`, then `endpoint("/x")`.
    for helper in re!(r"\bconst\s+(\w+)\s*=\s*\(\s*(\w+)[^)]*\)\s*(?::[^=]+)?=>\s*route\.(get|post|put|patch|delete)\(\s*(\w+)\s*\)([^\n]*)").captures_iter(text) {
        if helper[2] != helper[4] {
            continue;
        }
        let Ok(uses) = Regex::new(&format!(r#"\b{}\(\s*["'`](/[^"'`$]*)["'`]"#, &helper[1])) else { continue };
        let own = guards(&helper[5]);
        out.extend(uses.captures_iter(text).map(|c| route(&helper[3], &c[1], c.get(0).unwrap().start(), own.clone())));
    }
    out
}

pub fn extract_routes(file: &str, text: &str, patterns: &[String]) -> Vec<Route> {
    let route = |method: &str, path: String, at: usize| Route { method: method.to_uppercase(), path, file: file.to_string(), line: line_at(text, at), guards: Vec::new() };
    let mut out = Vec::new();
    for pattern in patterns.iter().filter_map(|p| Regex::new(&p.replace("(?<", "(?P<")).ok()) {
        for c in pattern.captures_iter(text) {
            if let Some(path) = c.name("path") {
                out.push(route(c.name("method").map_or("any", |m| m.as_str()), braces(path.as_str()), c.get(0).unwrap().start()));
            }
        }
    }
    if let Some(next) = re!(r"(?:^|/)app/(.*?)/?route\.[tj]sx?$").captures(file) {
        let path: Vec<String> = next[1]
            .split('/')
            .filter(|s| !s.is_empty() && !(s.starts_with('(') && s.ends_with(')')))
            .map(|s| re!(r"^\[\[?\.\.\.(\w+)\]?\]$").replace(s, "{*${1}}").into_owned())
            .map(|s| re!(r"^\[(\w+)\]$").replace(&s, "{${1}}").into_owned())
            .collect();
        let path = format!("/{}", path.join("/"));
        for c in re!(r"export\s+(?:async\s+)?(?:function|const)\s+(GET|POST|PUT|PATCH|DELETE)\b|export\s+const\s*\{([^}]*)\}").captures_iter(text) {
            let at = c.get(0).unwrap().start();
            match c.get(1) {
                Some(m) => out.push(route(m.as_str(), path.clone(), at)),
                None => out.extend(re!("GET|POST|PUT|PATCH|DELETE").find_iter(&c[2]).map(|m| route(m.as_str(), path.clone(), at))),
            }
        }
    } else if file.ends_with(".rs") {
    } else if re!(r"\bnew Hyper\b|\broute\.(?:get|post|put|patch|delete|head|options)\(").is_match(text) {
        out.extend(hyper_routes(text, file));
    } else {
        // Express, Fastify, Hono: usual names, and every variable made by one of them.
        let mut names = vec!["app", "router", "server", "fastify"];
        names.extend(re!(r"\b(?:const|let|var)\s+(\w+)\s*(?::[^=\n]+)?=\s*(?:await\s+)?(?:new\s+)?(?:[\w$]+\.)?(?:Router|Server|Hono|express|fastify)\s*\(").captures_iter(text).map(|c| c.get(1).unwrap().as_str()));
        let call = format!(r#"\b(?:{})\.(get|post|put|patch|del|delete|any|all)\(\s*["'`](/[^"'`$]*)["'`]\s*,"#, names.join("|"));
        if let Ok(call) = Regex::new(&call) {
            for c in call.captures_iter(text) {
                let method = match &c[1] {
                    "del" => "delete",
                    "all" => "any",
                    m => m,
                };
                out.push(route(method, braces(&c[2]), c.get(0).unwrap().start()));
            }
        }
    }
    out
}

pub(crate) fn join(dir: &str, relative: &str) -> String {
    let mut parts: Vec<&str> = dir.split('/').filter(|p| !p.is_empty()).collect();
    for p in relative.split('/') {
        match p {
            "" | "." => {}
            ".." => drop(parts.pop()),
            p => parts.push(p),
        }
    }
    parts.join("/")
}

/// The prefix `.use("/x", sub)` (or Hono's `.route`) adds to the routes of each imported file.
fn mounted(sources: &[(String, String)]) -> BTreeMap<String, String> {
    let known: BTreeSet<&str> = sources.iter().map(|s| s.0.as_str()).collect();
    let mut parents: BTreeMap<String, (String, String)> = BTreeMap::new();
    for (file, text) in sources.iter().filter(|s| !s.0.ends_with(".rs")) {
        for c in re!(r#"\.(?:use|route)\(\s*["'`](/[^"'`$]*)["'`]\s*,\s*([A-Za-z_]\w*)\s*\)"#).captures_iter(text) {
            let name = &c[2];
            let Ok(import) = Regex::new(&format!(r#"import\s+(?:\{{[^}}]*\b{name}\b[^}}]*\}}|(?:\*\s*as\s+)?{name})\s+from\s+["'](\.[^"']+)["']"#)) else { continue };
            let Some(from) = import.captures(text) else { continue };
            let base = join(file.rsplit_once('/').map_or("", |d| d.0), &from[1]);
            let target = [base.clone(), format!("{base}.ts"), format!("{base}.tsx"), format!("{base}.js"), format!("{base}/index.ts"), base.replace(".js", ".ts")].into_iter().find(|t| known.contains(t.as_str()));
            if let Some(target) = target {
                parents.insert(target, (file.clone(), c[1].trim_end_matches('/').to_string()));
            }
        }
    }
    parents.keys().map(|file| {
        let (mut at, mut prefix, mut seen) = (file, String::new(), BTreeSet::new());
        while let Some((from, p)) = parents.get(at).filter(|_| seen.insert(at.clone())) {
            prefix = format!("{p}{prefix}");
            at = from;
        }
        (file.clone(), prefix)
    }).collect()
}

/// The code files under `dir`, `/`-separated from it.
fn files(dir: &Path, relative: &str, out: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir.join(relative)) else { return };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        if out.len() >= MOST_FILES {
            return;
        }
        let name = e.file_name().to_string_lossy().into_owned();
        let path = if relative.is_empty() { name.clone() } else { format!("{relative}/{name}") };
        let Ok(kind) = e.file_type() else { continue };
        if kind.is_dir() {
            let skipped = name.starts_with('.') || ["node_modules", "target", "dist", "build", "out", "vendor", "gen", "coverage", "sourcemaps", "test", "tests", "__tests__", "e2e", "fixtures", "docs", "claude", "generated", "bench"].contains(&name.as_str());
            // HyperJS copies its own sources into `src/hyper`: the framework is not the app.
            let framework = name == "hyper" && dir.join(&path).join("core").is_dir();
            if !skipped && !framework {
                files(dir, &path, out);
            }
        } else if re!(r"\.(ts|tsx|js|jsx|mjs|rs|py|go|cs|swift|kt|java|php|lua)$").is_match(&name)
            && !re!(r"\.(test|spec|e2e|min|d)\.\w+$|(^|[._])test[A-Z_.]|_tests?\.\w+$").is_match(&name)
            && e.metadata().is_ok_and(|m| m.len() < 1_000_000)
        {
            out.push(path);
        }
    }
}

struct Literal {
    path: String,
    /// Behind a base or given to `fetch`: a call for sure.
    sure: bool,
    line: u32,
}

/// The strings that look like a path, their variable parts as `*`.
fn literals(text: &str) -> Vec<Literal> {
    let mut out = Vec::new();
    for c in re!(r#""((?:\\.|[^"\\\n])*)"|'((?:\\.|[^'\\\n])*)'|`((?:\\.|[^`\\])*)`"#).captures_iter(text) {
        let Some(found) = c.get(1).or_else(|| c.get(2)).or_else(|| c.get(3)) else { continue };
        let mut s = found.as_str().to_string();
        if !s.contains('/') || s.len() > 200 {
            continue;
        }
        let at = c.get(0).unwrap().start();
        let mut from = at.saturating_sub(30);
        while !text.is_char_boundary(from) {
            from -= 1;
        }
        let mut sure = re!(r#"(?:fetch|\bapi)\(\s*(?:["']\w+["']\s*,\s*)?$"#).is_match(&text[from..at]);
        // A Sentry DSN names the route its reports go to.
        s = re!(r"^https?://[^@/\s]+@[^/\s]+/(\d+)$").replace(&s, "{}/api/${1}/envelope").into_owned();
        if let Some(base) = re!(r"^(?:\$?\{[^{}]*\}|https?://[^/\s]+)/").find(&s) {
            sure = true;
            s = s[base.end() - 1..].to_string();
        }
        s = s.split(['?', '#']).next().unwrap_or_default().to_string();
        s = re!(r"\$\{[^{}]*\}|\{[^{}]*\}").replace_all(&s, "*").into_owned();
        s = re!(r"([^/*])\*$").replace(&s, "${1}").into_owned();
        s = s.strip_suffix('/').unwrap_or(&s).to_string();
        if re!(r"^/[\w\-.*]+(/[\w\-.*]+)*$").is_match(&s) && re!(r"/[\w\-.]").is_match(&s) {
            out.push(Literal { path: s, sure, line: line_at(text, at) });
        }
    }
    out
}

/// How many fixed segments `route` and `call` share, `None` when they do not match. `loose`: a `*` of the call may
/// stand for a fixed segment.
fn score(route: &str, call: &str, loose: bool) -> Option<usize> {
    let (r, c): (Vec<&str>, Vec<&str>) = (route.split('/').collect(), call.split('/').collect());
    let mut n = 0;
    for i in 1..r.len() {
        // A catch-all with no fixed segment would swallow any path.
        if r[i].starts_with("{*") {
            return (c.len() > i && n > 0).then_some(n);
        }
        let part = *c.get(i)?;
        if r[i].starts_with('{') || (loose && part == "*") {
            continue;
        }
        if r[i] != part {
            return None;
        }
        n += 1;
    }
    (r.len() == c.len()).then_some(n)
}

struct Source {
    file: String,
    text: String,
}

/// The map of `root`, the project's folder.
pub fn scan(config: &Config, root: &Path) -> Map {
    let mut map = Map::default();
    let mut sources: Vec<Vec<Source>> = Vec::new();
    for a in &config.apps {
        let dir = root.join(&a.dir);
        let mut names = Vec::new();
        files(&dir, "", &mut names);
        let read: Vec<(String, String)> = names.into_iter().filter_map(|file| {
            let raw = std::fs::read_to_string(dir.join(&file)).ok()?;
            let text = if file.ends_with(".rs") { strip_comments(&strip_rust_tests(&raw)) } else { strip_comments(&raw) };
            Some((file, text))
        }).collect();
        let prefixes = mounted(&read);
        let shown = |file: &str| join(&a.dir, file);
        let found = read.iter().flat_map(|(file, text)| {
            let prefix = prefixes.get(file).cloned().unwrap_or_default();
            extract_routes(file, text, &a.route_patterns).into_iter().map(move |r| (prefix.clone(), r))
        });
        let routes = found.chain(rust::routes(&read)).map(|(read_prefix, mut r)| {
            // A prefix the description gives wins over the one read.
            let prefix = a.mounts.iter().find(|m| r.file.contains(&m.files)).map_or(read_prefix, |m| m.prefix.clone());
            r.path = format!("{prefix}{}", r.path);
            if r.path.len() > 1 && r.path.ends_with('/') {
                r.path.pop();
            }
            r.file = shown(&r.file);
            r
        }).collect();
        map.apps.push(App { name: a.name.clone(), external: false, routes, host: None });
        sources.push(read.into_iter().map(|(file, text)| Source { file, text }).collect());
    }

    // After the apps: their places match the description's.
    let mut mounts = Vec::new();
    for (a, src) in config.apps.iter().zip(&sources) {
        for found in components::find(root, &a.dir, src.iter().map(|s| (s.file.as_str(), s.text.as_str()))) {
            let name = if config.apps.len() > 1 { format!("{} · {}", found.name, a.name) } else { found.name.to_string() };
            let at = found.routes.first().map(|r| (r.file.clone(), r.line));
            // The catch-all an app writes to mount it is the component's.
            if let Some(host) = map.apps.iter_mut().find(|h| h.name == a.name) {
                host.routes.retain(|r| !found.routes.iter().any(|c| c.path == r.path));
            }
            mounts.push((a.name.clone(), name.clone(), at));
            map.apps.push(App { name, external: false, routes: found.routes, host: Some(a.name.clone()) });
        }
    }

    let ignore: Vec<Regex> = config.ignore.iter().filter_map(|p| Regex::new(p).ok()).collect();
    let mut links: BTreeMap<(String, String, String, bool), Vec<(String, u32)>> = BTreeMap::new();
    for (index, (a, src)) in config.apps.iter().zip(&sources).enumerate() {
        let own = &map.apps[index];
        let targets: Vec<&App> = map.apps.iter().filter(|t| {
            let owner = t.host.as_ref().unwrap_or(&t.name);
            a.talks_to.as_ref().is_none_or(|to| *owner == a.name || to.contains(owner))
        }).collect();
        for Source { file, text } in src {
            let shown = join(&a.dir, file);
            let bases: Vec<&str> = a.bases.iter().filter(|b| file.contains(&b.files)).map(|b| b.base.as_str()).collect();
            for lit in literals(text) {
                // The string of a route's own definition is not a call.
                let defines = own.routes.iter().any(|r| r.file == shown && r.line <= lit.line && r.line + 1 >= lit.line && re!(r"\{[^}]*\}").replace_all(&r.path, "*").ends_with(&lit.path));
                if defines || ignore.iter().any(|r| r.is_match(&lit.path)) {
                    continue;
                }
                let mut found = false;
                for path in std::iter::once(lit.path.clone()).chain(bases.iter().map(|b| format!("{b}{}", lit.path))) {
                    let relay = a.relays.iter().find(|r| path.starts_with(&r.from));
                    let (path, within): (String, Vec<&App>) = match relay {
                        Some(r) => (format!("{}{}", r.target, &path[r.from.len()..]), map.apps.iter().filter(|t| t.name == r.to).collect()),
                        None => (path, targets.clone()),
                    };
                    let matching = |loose: bool| -> Vec<(&str, &str, usize)> {
                        within.iter().flat_map(|app| app.routes.iter().filter_map(|r| score(&r.path, &path, loose).map(|n| (app.name.as_str(), r.path.as_str(), n)))).collect()
                    };
                    let mut hits = matching(false);
                    if hits.is_empty() && lit.sure {
                        hits = matching(true);
                    }
                    let Some(best) = hits.iter().map(|h| h.2).max() else { continue };
                    hits.retain(|h| h.2 == best);
                    if hits.iter().any(|h| h.0 == a.name) {
                        hits.retain(|h| h.0 == a.name);
                    }
                    // An app naming its own route does not call it for sure: it takes a fetch or a UI file.
                    // Its own components are its own routes too.
                    let own_route = hits[0].0 == a.name || map.apps.iter().any(|t| t.name == hits[0].0 && t.host.as_ref() == Some(&a.name));
                    if !own_route || lit.sure || file.ends_with("sx") {
                        for h in &hits {
                            let at = links.entry((a.name.clone(), h.0.to_string(), h.1.to_string(), false)).or_default();
                            if !at.contains(&(shown.clone(), lit.line)) {
                                at.push((shown.clone(), lit.line));
                            }
                        }
                    }
                    found = true;
                    break;
                }
                if !found && lit.sure && re!(r"^/(api|v\d|dl)/.").is_match(&lit.path) {
                    let start = format!("{}/", lit.path);
                    if !map.apps.iter().flat_map(|t| &t.routes).any(|r| r.path.starts_with(&start)) {
                        map.broken.push(Issue { app: a.name.clone(), path: lit.path, file: shown.clone(), line: lit.line });
                    }
                }
            }
        }
    }

    for external in &config.externals {
        let patterns: Vec<Regex> = external.detect.iter().filter_map(|p| Regex::new(p).ok()).collect();
        for (a, src) in config.apps.iter().zip(&sources) {
            for Source { file, text } in src {
                if let Some(m) = patterns.iter().find_map(|p| p.find(text)) {
                    links.entry((a.name.clone(), external.name.clone(), external.name.clone(), false)).or_default().push((join(&a.dir, file), line_at(text, m.start())));
                }
            }
        }
        if links.keys().any(|k| k.1 == external.name) {
            map.apps.push(App { name: external.name.clone(), external: true, routes: Vec::new(), host: None });
        }
    }
    for d in &config.links {
        let route = d.route.as_deref().and_then(|r| r.split_once(' '));
        // A described route may now be a component's.
        let to = map.apps.iter().filter(|a| a.name == d.to || a.host.as_ref() == Some(&d.to)).find(|a| {
            route.is_none_or(|(m, p)| a.routes.iter().any(|r| (r.method == m || r.method == "ANY") && r.path == p))
        });
        if let Some(to) = to {
            links.entry((d.from.clone(), to.name.clone(), route.map_or_else(|| d.label.clone(), |r| r.1.to_string()), true)).or_default();
        }
    }
    for (host, name, at) in mounts {
        links.entry((host, name.clone(), name, true)).or_default().extend(at);
    }
    map.links = links.into_iter().map(|((from, to, path, declared), evidence)| Link { from, to, path, declared, evidence }).collect();
    map
}

/// The services recognised without a description.
const KNOWN: [(&str, &str); 9] = [
    ("PostgreSQL", r#"@prisma/adapter-pg|@prisma/client|PgPool|from ["']pg["']"#),
    ("Polar", r"@polar-sh/|api\.polar\.sh"),
    ("Resend", r#"from ["']resend["']|api\.resend\.com"#),
    ("Stripe", r#"from ["']stripe["']|api\.stripe\.com"#),
    ("Sentry", r"@sentry/"),
    ("S3 / R2", r"aws_sdk_s3::|object_store::|@aws-sdk/client-s3"),
    ("Redis", r#"from ["'](ioredis|redis)["']|redis::"#),
    ("Discord", r#"discord\.com/api|from ["']discord\.js["']"#),
    ("GitHub", r"api\.github\.com"),
];

/// Without a description: the project's folder when it is one app, else each folder holding one.
pub fn guess(root: &Path, project: &str) -> Config {
    let is_app = |dir: &Path| dir.join("package.json").is_file() || dir.join("Cargo.toml").is_file();
    let app = |name: &str, dir: &str| AppConfig { name: name.into(), dir: dir.into(), ..AppConfig::default() };
    let mut apps = Vec::new();
    if is_app(root) {
        apps.push(app(project, ""));
    } else if let Ok(entries) = std::fs::read_dir(root) {
        let mut names: Vec<String> = entries.flatten().filter(|e| is_app(&e.path())).filter_map(|e| e.file_name().into_string().ok()).filter(|n| !n.starts_with(['.', '_', '#'])).collect();
        names.sort();
        apps.extend(names.iter().map(|n| app(n, n)));
    }
    Config { apps, externals: KNOWN.iter().map(|(n, p)| External { name: n.to_string(), detect: vec![p.to_string()] }).collect(), ..Config::default() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(root: &Path, file: &str, text: &str) {
        let path = root.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    #[test]
    fn a_hyper_api_and_its_caller_are_joined() {
        let dir = tempfile::tempdir().unwrap();
        write(dir.path(), "api/package.json", "{}");
        write(dir.path(), "api/src/license.ts", "export const PREFIX = \"/api/v1/license\"\nconst endpoint = (path: string) => route.post(path).use(licenceKey).use(rateLimit({ window: \"1m\" }))\nexport const r = new Hyper({ prefix: PREFIX }).use([\n  endpoint(\"/activation\").handle(f),\n])\n");
        write(dir.path(), "api/src/app.ts", "import { Resend } from \"resend\"\n// .get(\"/no\")\nexport default new Hyper().get(\"/users/:id\", { use: [] }, h)\nroute.get(\"/api/v1/me\").use(app(\"core\")).handle(h)\n");
        write(dir.path(), "api/src/hyper/core/x.ts", "new Hyper().get(\"/framework\", h)");
        write(dir.path(), "web/package.json", "{}");
        write(dir.path(), "web/src/a.ts", "fetch(`${API}/users/${id}`)\nfetch(\"/api/v1/license/activation\")\nfetch(\"/api/v1/gone\")\n");
        let map = scan(&guess(dir.path(), "p"), dir.path());
        let routes: Vec<String> = map.apps[0].routes.iter().map(|r| format!("{} {} {}", r.method, r.path, r.guards.join(","))).collect();
        assert_eq!(routes, ["GET /users/{id} ", "GET /api/v1/me app(\"core\")", "POST /api/v1/license/activation licenceKey,rateLimit"]);
        let links: Vec<String> = map.links.iter().map(|l| format!("{}>{} {}", l.from, l.to, l.path)).collect();
        assert_eq!(links, ["api>Resend Resend", "web>api /api/v1/license/activation", "web>api /users/{id}"]);
        assert_eq!(map.broken.iter().map(|b| (b.path.as_str(), b.line)).collect::<Vec<_>>(), [("/api/v1/gone", 2)]);
    }

    #[test]
    fn axum_prefixes_follow_nest_and_merge_across_modules() {
        let dir = tempfile::tempdir().unwrap();
        write(dir.path(), "Cargo.toml", "");
        write(dir.path(), "src/http/router.rs", r#"
const DL: &str = "/dl";
fn admin(state: &S) -> Router<S> {
    Router::new().merge(crate::audit::router()).route("/me", get(me))
}
pub fn build_router(state: S) -> Router {
    let v1 = crate::public::router()
        .layer(limit('{'));
    let dl = crate::public::download::router();
    let push = Router::new().route("/cdn-stats", post(push));
    Router::new()
        .route("/healthz", get(healthz))
        .merge(push)
        .nest("/v1", v1)
        .nest(DL, dl)
        .nest("/admin/api", admin(&state))
        .nest("/api", Router::new().route("/{id}/envelope", post(ingest)))
}
"#);
        write(dir.path(), "src/public/mod.rs", "pub mod download;\npub fn router() -> Router {\n    Router::new()\n        .route(\"/\", get(root))\n        .route(\"/catalog\", get(catalog))\n}\n");
        write(dir.path(), "src/public/download.rs", "pub fn router() -> Router {\n    Router::new().route(\"/{app}\", get(file))\n}\n");
        write(dir.path(), "src/audit.rs", "pub fn router() -> Router {\n    Router::new().route(\"/audit\", get(list))\n}\n");
        let map = scan(&guess(dir.path(), "p"), dir.path());
        let mut routes: Vec<String> = map.apps[0].routes.iter().map(|r| format!("{} {} {}:{}", r.method, r.path, r.file, r.line + 1)).collect();
        routes.sort();
        assert_eq!(routes, [
            "GET /admin/api/audit src/audit.rs:2",
            "GET /admin/api/me src/http/router.rs:4",
            "GET /dl/{app} src/public/download.rs:2",
            "GET /healthz src/http/router.rs:12",
            "GET /v1 src/public/mod.rs:4",
            "GET /v1/catalog src/public/mod.rs:5",
            "POST /api/{id}/envelope src/http/router.rs:17",
            "POST /cdn-stats src/http/router.rs:10",
        ]);

        // A prefix written in the description wins over the one read.
        let mut config = guess(dir.path(), "p");
        config.apps[0].mounts = vec![Mount { files: "audit".into(), prefix: "/x".into() }];
        assert!(scan(&config, dir.path()).apps[0].routes.iter().any(|r| r.path == "/x/audit"));
    }

    #[test]
    fn components_are_drawn_with_the_endpoints_of_the_installed_packages() {
        let dir = tempfile::tempdir().unwrap();
        write(dir.path(), "package.json", "{}");
        write(dir.path(), "src/auth.ts", "import { betterAuth } from \"better-auth\"\nimport { admin, jwt } from \"better-auth/plugins\"\nexport const auth = betterAuth({ plugins: [admin()] })\n");
        write(dir.path(), "src/app.ts", "import { health } from \"@hyper/health\"\nexport default new Hyper().use(health({ readinessPath: false }))\nfetch(\"/api/auth/admin/set-role\")\n");
        write(dir.path(), "node_modules/better-auth/dist/plugins/admin/routes.mjs", "const a = createAuthEndpoint(\"/admin/set-role\", {\n\tmethod: \"POST\",\n}, f)\n");
        write(dir.path(), "node_modules/better-auth/dist/plugins/jwt/index.mjs", "createAuthEndpoint(\"/jwks\", { method: \"GET\" }, f)");
        let map = scan(&guess(dir.path(), "p"), dir.path());
        let drawn: Vec<String> = map.apps.iter().filter(|a| a.host.is_some()).map(|a| format!("{}: {}", a.name, a.routes.iter().map(|r| r.path.as_str()).collect::<Vec<_>>().join(" "))).collect();
        // `jwt` is imported but not called.
        assert_eq!(drawn, ["Better Auth: /api/auth/{*all} /api/auth/admin/set-role", "Health: /livez /healthz"]);
        let links: Vec<String> = map.links.iter().map(|l| format!("{}>{} {}", l.from, l.to, l.path)).collect();
        assert_eq!(links, ["p>Better Auth /api/auth/admin/set-role", "p>Better Auth Better Auth", "p>Health Health"]);
    }
}
