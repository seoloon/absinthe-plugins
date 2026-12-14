wit_bindgen::generate!({ world: "plugin", path: "../../wit" });

use absinthe::plugin::host;
use absinthe_plugin_ui::{button, heading, input, row, table, text, view, Event, Style, Styled, TableRow};
use serde_json::Value;
use std::collections::BTreeSet;

const MAX_DIRS: usize = 1800;
const MAX_DEPTH: usize = 10;

#[derive(Clone, Debug, Default)]
struct Resource {
    path: String,
    issues: Vec<String>,
    checked: usize,
}

#[derive(Default)]
struct Panel {
    resources: Vec<Resource>,
    selected: Option<String>,
    status: String,
    name: String,
}

#[derive(Debug)]
enum Token {
    Ident(String),
    String(String),
    Symbol(char),
}

fn safe_relative(path: &str) -> Option<String> {
    let path = path.replace('\\', "/");
    if path.starts_with('/') || path.contains(':') || path.contains('\0') {
        return None;
    }
    let mut parts = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => return None,
            other => parts.push(other),
        }
    }
    Some(parts.join("/"))
}

fn join(base: &str, child: &str) -> String {
    if base.is_empty() || base == "." { child.to_string() } else { format!("{base}/{child}") }
}

fn read_text(path: &str) -> Result<String, String> {
    host::read_file(path)
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .map_err(|e| format!("{path}: {e:?}"))
}

/// A small Lua lexer sufficient to collect literal arguments from common fxmanifest directives.
fn lex(source: &str) -> Vec<Token> {
    let chars: Vec<char> = source.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
        } else if c == '-' && chars.get(i + 1) == Some(&'-') {
            i += 2;
            while i < chars.len() && chars[i] != '\n' { i += 1; }
        } else if c == '\'' || c == '"' {
            let quote = c;
            i += 1;
            let mut value = String::new();
            while i < chars.len() && chars[i] != quote {
                if chars[i] == '\\' && i + 1 < chars.len() {
                    i += 1;
                    value.push(match chars[i] { 'n' => '\n', 'r' => '\r', 't' => '\t', x => x });
                } else {
                    value.push(chars[i]);
                }
                i += 1;
            }
            if i < chars.len() { i += 1; }
            out.push(Token::String(value));
        } else if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            i += 1;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') { i += 1; }
            out.push(Token::Ident(chars[start..i].iter().collect()));
        } else {
            out.push(Token::Symbol(c));
            i += 1;
        }
    }
    out
}

fn manifest_values(source: &str, directive: &str) -> Vec<String> {
    let tokens = lex(source);
    let mut found = Vec::new();
    for (i, token) in tokens.iter().enumerate() {
        if !matches!(token, Token::Ident(name) if name == directive) { continue; }
        match tokens.get(i + 1) {
            Some(Token::String(value)) => found.push(value.clone()),
            Some(Token::Symbol(open @ ('{' | '('))) => {
                let expected = if *open == '{' { '}' } else { ')' };
                let mut stack = vec![expected];
                let mut j = i + 2;
                while j < tokens.len() && !stack.is_empty() {
                    match &tokens[j] {
                        Token::String(value) => found.push(value.clone()),
                        Token::Symbol('{') => stack.push('}'),
                        Token::Symbol('(') => stack.push(')'),
                        Token::Symbol('[') => stack.push(']'),
                        Token::Symbol(close @ ('}' | ')' | ']')) if stack.last() == Some(close) => { stack.pop(); }
                        _ => {}
                    }
                    j += 1;
                }
            }
            _ => {}
        }
    }
    found
}

fn inspect_resource(path: &str) -> Result<Resource, String> {
    let manifest = join(path, "fxmanifest.lua");
    let (manifest_name, source) = match read_text(&manifest) {
        Ok(text) => ("fxmanifest.lua", text),
        Err(_) => {
            let legacy = join(path, "__resource.lua");
            ("__resource.lua", read_text(&legacy)?)
        }
    };
    let mut report = Resource { path: path.to_string(), ..Resource::default() };
    if manifest_name == "__resource.lua" {
        report.issues.push("Legacy __resource.lua: consider migrating to fxmanifest.lua.".into());
    }
    if manifest_values(&source, "fx_version").is_empty() {
        report.issues.push("No fx_version declaration found.".into());
    }

    let files = manifest_values(&source, "files");
    let ui_pages = manifest_values(&source, "ui_page");
    let mut declared_files = BTreeSet::new();
    for file in &files {
        if let Some(clean) = normalized_manifest_path(file) { declared_files.insert(clean); }
    }

    for directive in ["client_script", "client_scripts", "server_script", "server_scripts", "shared_script", "shared_scripts", "files", "ui_page"] {
        for value in manifest_values(&source, directive) {
            if is_url(&value) || has_glob(&value) { continue; }
            let Some(clean) = normalized_manifest_path(&value) else {
                report.issues.push(format!("Cannot check unsafe or absolute path in {directive}: {value}"));
                continue;
            };
            report.checked += 1;
            let target = join(path, &clean);
            if read_text(&target).is_err() {
                report.issues.push(format!("Missing file referenced by {directive}: {clean}"));
            }
        }
    }
    for page in ui_pages {
        if is_url(&page) || has_glob(&page) { continue; }
        if let Some(clean) = normalized_manifest_path(&page) {
            if !declared_files.contains(&clean) {
                report.issues.push(format!("Local ui_page is not listed in files: {clean}"));
            }
        }
    }
    Ok(report)
}

fn normalized_manifest_path(path: &str) -> Option<String> {
    if has_glob(path) { return None; }
    safe_relative(path).filter(|p| !p.is_empty())
}

fn has_glob(path: &str) -> bool { path.contains(['*', '?', '[']) }
fn is_url(path: &str) -> bool { path.starts_with("https://") || path.starts_with("http://") }

fn ignored_dir(name: &str) -> bool {
    matches!(name, ".git" | ".svn" | ".idea" | ".vscode" | "node_modules" | "target" | "build" | "dist" | "cache" | "stream")
}

fn walk_entries(path: &str, entries: Vec<String>, depth: usize, visited: &mut usize, found: &mut Vec<Resource>) {
    if depth > MAX_DEPTH || *visited >= MAX_DIRS { return; }
    *visited += 1;
    if entries.iter().any(|e| e == "fxmanifest.lua" || e == "__resource.lua") {
        if let Ok(report) = inspect_resource(path) { found.push(report); }
    }
    for entry in entries {
        if ignored_dir(&entry) || entry.starts_with('.') { continue; }
        // The host API deliberately exposes names, not file metadata. Probing a child directory is safe;
        // regular files simply return an error and are skipped.
        let child = join(path, &entry);
        if let Ok(children) = host::list_dir(&child) {
            walk_entries(&child, children, depth + 1, visited, found);
        }
    }
}

fn scan_workspace() -> Result<Vec<Resource>, String> {
    let mut found = Vec::new();
    let mut visited = 0;
    let entries = host::list_dir(".").map_err(|e| format!("Could not read the project root: {e:?}"))?;
    walk_entries(".", entries, 0, &mut visited, &mut found);
    found.sort_by(|a, b| a.path.to_lowercase().cmp(&b.path.to_lowercase()));
    if visited >= MAX_DIRS {
        for resource in &mut found { resource.issues.push("Workspace scan stopped at the directory limit.".into()); }
    }
    Ok(found)
}

fn safe_resource_name(input: &str) -> Option<String> {
    let mut name = String::new();
    for c in input.trim().chars() {
        if c.is_ascii_alphanumeric() { name.push(c.to_ascii_lowercase()); }
        else if c == ' ' { name.push('-'); }
        else if c == '-' || c == '_' { name.push(c); }
        else { return None; }
    }
    if name.is_empty() || name.len() > 48 || name.starts_with('.') { None } else { Some(name) }
}

fn create_resource(name: &str) -> Result<String, String> {
    let Some(name) = safe_resource_name(name) else {
        return Err("Use 1–48 letters, numbers, dashes or underscores for the resource name.".into());
    };
    let dir = format!("resources/[local]/{name}");
    if host::list_dir(&dir).is_ok() {
        return Err(format!("{dir} already exists. Choose another name; existing files were left untouched."));
    }
    let files = [
        ("fxmanifest.lua", "fx_version 'cerulean'\ngame 'gta5'\n\nauthor 'Your name'\ndescription 'A FiveM resource'\nversion '1.0.0'\n\nshared_scripts {\n    'shared/config.lua',\n}\n\nclient_scripts {\n    'client/main.lua',\n}\n\nserver_scripts {\n    'server/main.lua',\n}\n"),
        ("shared/config.lua", "Config = {}\n\nConfig.Debug = false\n"),
        ("client/main.lua", "CreateThread(function()\n    print(('^2[%s]^7 client started'):format(GetCurrentResourceName()))\nend)\n"),
        ("server/main.lua", "CreateThread(function()\n    print(('^2[%s]^7 server started'):format(GetCurrentResourceName()))\nend)\n"),
    ];
    for (relative, contents) in files {
        let target = format!("{dir}/{relative}");
        host::write_file(&target, contents.as_bytes())
            .map_err(|e| format!("Could not create {target}: {e:?}"))?;
    }
    Ok(format!("Created {dir} with an fxmanifest, shared config, client script and server script."))
}

fn format_report(report: &Resource) -> String {
    if report.issues.is_empty() {
        format!("{}: OK — {} literal file path(s) checked.", report.path, report.checked)
    } else {
        let mut lines = vec![format!("{}: {} issue(s); {} literal path(s) checked.", report.path, report.issues.len(), report.checked)];
        lines.extend(report.issues.iter().map(|issue| format!("• {issue}")));
        lines.join("\n")
    }
}

fn resource_for_file(file: &str) -> Result<Resource, String> {
    let Some(file) = safe_relative(file) else { return Err("The active file path is not a safe project-relative path.".into()) };
    if file.is_empty() { return Err("Open a file inside a FiveM resource first.".into()); }
    let mut parts: Vec<&str> = file.split('/').collect();
    parts.pop();
    for _ in 0..=MAX_DEPTH {
        let dir = parts.join("/");
        for manifest in ["fxmanifest.lua", "__resource.lua"] {
            if read_text(&join(&dir, manifest)).is_ok() { return inspect_resource(&dir); }
        }
        if parts.pop().is_none() { break; }
    }
    Err("No fxmanifest.lua or __resource.lua found above the active file.".into())
}

fn check_command(args: &str) -> Result<String, String> {
    let value: Value = serde_json::from_str(args).unwrap_or(Value::Null);
    let file = value.get("file").and_then(Value::as_str).unwrap_or("");
    resource_for_file(file).map(|report| format_report(&report))
}

fn show(panel: &Panel) -> String {
    let mut items = vec![heading("FiveM Resources")];
    items.push(text(if panel.status.is_empty() { "Scan this workspace for FiveM resources.".into() } else { panel.status.clone() }));
    items.push(row([
        button("refresh", "Scan workspace").icon("refresh"),
        button("create", "Create resource").icon("plus").primary(),
    ]));
    items.push(row([
        input("resource-name").value(panel.name.clone()).placeholder("my-resource").on_change(),
    ]));
    if let Some(selected) = &panel.selected {
        if let Some(resource) = panel.resources.iter().find(|r| &r.path == selected) {
            items.push(heading(resource.path.clone()));
            if resource.issues.is_empty() {
                items.push(text(format!("No issues found. {} literal file path(s) checked.", resource.checked)));
            } else {
                for issue in &resource.issues { items.push(text(format!("• {issue}"))); }
                items.push(text(format!("{} literal file path(s) checked.", resource.checked)).muted());
            }
            items.push(text("Static check only: glob patterns and expressions are skipped.").muted());
            items.push(button("back", "Show all resources"));
        }
    } else if panel.resources.is_empty() {
        items.push(text("No resources found yet. Select Scan workspace to search for fxmanifest.lua."));
    } else {
        let rows = panel.resources.iter().map(|resource| TableRow {
            id: resource.path.clone(),
            cells: vec![resource.path.clone(), if resource.issues.is_empty() { "OK".into() } else { format!("{} issue(s)", resource.issues.len()) }],
        });
        items.push(table("resources", ["Resource", "Check"], rows));
    }
    let mut result = view(items);
    result.style = Some(Style::default().p(10.).gap(8.));
    result.to_json()
}

struct FiveM;

impl Guest for FiveM {
    fn activate() -> Result<(), String> { Ok(()) }

    fn run_command(id: String, args: String) -> Result<String, String> {
        match id.as_str() {
            "check-resource" => check_command(&args),
            other => Err(format!("Unknown command: {other}")),
        }
    }

    fn on_event(_kind: String, _path: String) {}

    fn on_panel_message(panel: String, message: String) -> Option<String> {
        if panel != "resources" { return None; }
        let event = Event::parse(&message)?;
        let mut state = Panel { name: "my-resource".into(), ..Panel::default() };
        if let Some(saved) = host::storage_get("panel-state") {
            if let Ok(old) = serde_json::from_str::<PanelState>(&saved) { state.name = old.name; }
        }
        match (event.event.as_str(), event.id.as_str()) {
            ("open", _) | ("click", "refresh") => match scan_workspace() {
                Ok(resources) => {
                    let count = resources.len();
                    state.resources = resources;
                    state.status = format!("Found {count} resource(s). Select a row to inspect its manifest.");
                }
                Err(error) => state.status = format!("Could not scan this workspace: {error}"),
            },
            ("change", "resource-name") => state.name = event.value("resource-name").to_string(),
            ("click", "create") => {
                state.name = event.value("resource-name").to_string();
                match create_resource(&state.name) {
                    Ok(message) => {
                        state.status = message;
                        state.resources = scan_workspace().unwrap_or_default();
                        state.selected = Some(format!("resources/[local]/{}", safe_resource_name(&state.name).unwrap_or_default()));
                    }
                    Err(error) => state.status = error,
                }
            }
            ("select", "resources") => state.selected = Some(event.item.clone()),
            ("click", "back") => state.selected = None,
            _ => return None,
        }
        let saved = serde_json::to_string(&PanelState { name: state.name.clone() }).ok()?;
        let _ = host::storage_set("panel-state", Some(&saved));
        Some(show(&state))
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
struct PanelState { name: String }

export!(FiveM);
