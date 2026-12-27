//! What an app serves without writing it: Better Auth, whose endpoints are read from the installed packages, and
//! HyperJS's health probes.

use std::collections::BTreeSet;
use std::path::Path;

use regex::Regex;

use crate::scan::{braces, join, line_at, strip_comments, Route};

pub struct Component {
    pub name: &'static str,
    pub routes: Vec<Route>,
}

fn route(method: &str, path: String, file: &str, line: u32, from: &str) -> Route {
    Route { method: method.to_string(), path, file: file.to_string(), line, guards: vec![from.to_string()] }
}

/// The JavaScript of `dir` and below: a package's build.
fn built(dir: &Path, relative: &str, out: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir.join(relative)) else { return };
    let mut names: Vec<(String, bool)> = entries.flatten().filter_map(|e| Some((e.file_name().into_string().ok()?, e.file_type().ok()?.is_dir()))).collect();
    names.sort();
    for (name, is_dir) in names {
        let path = if relative.is_empty() { name.clone() } else { format!("{relative}/{name}") };
        if is_dir {
            built(dir, &path, out);
        } else if (name.ends_with(".mjs") || name.ends_with(".js")) && !name.starts_with("client") {
            out.push(path);
        }
    }
}

/// The endpoints declared under `folder` (from the project), served under `base`.
fn endpoints(root: &Path, folder: &str, base: &str, from: &str, out: &mut Vec<Route>) {
    let Ok(declared) = Regex::new(r#"create\w*Endpoint\(\s*"(/[^"]*)"\s*,\s*\{[^}]*?\bmethod:\s*("\w+"|\[[^\]]*\])"#) else { return };
    let mut files = Vec::new();
    built(&root.join(folder), "", &mut files);
    for file in files {
        let shown = join(folder, &file);
        let Ok(text) = std::fs::read_to_string(root.join(&shown)) else { continue };
        for c in declared.captures_iter(&text) {
            let line = line_at(&text, c.get(0).unwrap().start());
            for method in c[2].split(',').map(|m| m.trim_matches(['[', ']', '"', ' '])).filter(|m| !m.is_empty()) {
                out.push(route(method, format!("{base}{}", braces(&c[1])), &shown, line, from));
            }
        }
    }
}

/// `node_modules/<package>`, beside the app or in a folder above it.
fn package(root: &Path, app: &str, name: &str) -> Option<String> {
    let mut at = app.to_string();
    loop {
        let folder = join(&at, &format!("node_modules/{name}"));
        if root.join(&folder).is_dir() {
            return Some(folder);
        }
        if at.is_empty() {
            return None;
        }
        at = at.rsplit_once('/').map_or_else(String::new, |p| p.0.to_string());
    }
}

/// `deviceAuthorization` → `device-authorization`.
fn kebab(name: &str) -> String {
    name.chars().flat_map(|c| if c.is_ascii_uppercase() { vec!['-', c.to_ascii_lowercase()] } else { vec![c] }).collect()
}

/// Better Auth, from the file that sets it up: its own routes, then those of each plugin it calls.
fn better_auth(root: &Path, app: &str, file: &str, text: &str) -> Component {
    let base = Regex::new(r#"\bbasePath:\s*["'](/[^"']*)["']"#).ok().and_then(|r| Some(r.captures(text)?[1].trim_end_matches('/').to_string())).unwrap_or_else(|| "/api/auth".into());
    let at = text.find("betterAuth(").map_or(0, |i| line_at(text, i));
    let mut routes = vec![route("ANY", format!("{base}/{{*all}}"), &join(app, file), at, "betterAuth")];
    if let Some(dist) = package(root, app, "better-auth") {
        endpoints(root, &format!("{dist}/dist/api/routes"), &base, "better-auth", &mut routes);
    }
    let mut read = BTreeSet::new();
    let imports = Regex::new(r#"import\s*\{([^}]*)\}\s*from\s*["']((?:@[\w.-]+/)?[\w.-]*(?:better-auth|@better-auth)[\w./@-]*)["']"#).expect("a fixed regex");
    for c in imports.captures_iter(text) {
        let from = &c[2];
        let called: Vec<&str> = c[1].split(',').filter_map(|n| n.split_whitespace().last()).filter(|n| text.contains(&format!("{n}("))).collect();
        if from == "better-auth/plugins" || from.starts_with("better-auth/plugins/") {
            for name in called {
                let Some(dist) = package(root, app, "better-auth") else { break };
                let folder = format!("{dist}/dist/plugins/{}", kebab(name));
                if read.insert(folder.clone()) {
                    endpoints(root, &folder, &base, name, &mut routes);
                }
            }
        } else if from != "better-auth" && !from.starts_with("better-auth/") && !called.is_empty() {
            // A plugin of its own package: all it declares.
            let name: Vec<&str> = from.split('/').take(if from.starts_with('@') { 2 } else { 1 }).collect();
            if let Some(folder) = package(root, app, &name.join("/")).map(|p| format!("{p}/dist")) {
                if read.insert(folder.clone()) {
                    endpoints(root, &folder, &base, &name.join("/"), &mut routes);
                }
            }
        }
    }
    let mut seen = BTreeSet::new();
    routes.retain(|r| seen.insert((r.method.clone(), r.path.clone())));
    Component { name: "Better Auth", routes }
}

/// `@hyper/health`: `/livez`, `/readyz`, `/healthz`, unless its options say otherwise.
fn health(app: &str, file: &str, text: &str, at: usize) -> Component {
    let options = &text[at..text[at..].find("}))").map_or(text.len(), |i| at + i)];
    let routes = [("livenessPath", "/livez"), ("readinessPath", "/readyz"), ("path", "/healthz")].into_iter().filter_map(|(key, default)| {
        let set = Regex::new(&format!(r#"\b{key}:\s*(false|["'](/[^"']*)["'])"#)).ok()?.captures(options);
        let path = match &set {
            Some(c) => c.get(2)?.as_str(),
            None => default,
        };
        Some(route("GET", path.to_string(), &join(app, file), line_at(text, at), "@hyper/health"))
    }).collect();
    Component { name: "Health", routes }
}

/// The components of the app in `app` (from the project), given its sources.
pub fn find<'a>(root: &Path, app: &str, sources: impl Iterator<Item = (&'a str, &'a str)>) -> Vec<Component> {
    let setup = Regex::new(r"\bbetterAuth\(\s*\{").expect("a fixed regex");
    let probes = Regex::new(r"\.use\(\s*health\(").expect("a fixed regex");
    let (mut auth, mut checks) = (None, None);
    for (file, text) in sources {
        if auth.is_none() && setup.is_match(text) && text.contains("better-auth") {
            auth = Some(better_auth(root, app, file, &strip_comments(text)));
        }
        if checks.is_none() && text.contains("@hyper/health") {
            checks = probes.find(text).map(|m| health(app, file, text, m.start()));
        }
    }
    auth.into_iter().chain(checks).collect()
}
