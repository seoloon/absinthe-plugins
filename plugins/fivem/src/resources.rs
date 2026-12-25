//! The resources of a FiveM project and what their manifests declare. Pure: it reads a folder, says what is wrong.

use std::collections::BTreeSet;
use std::path::Path;

const MAX_DIRS: usize = 3000;
const MAX_DEPTH: usize = 10;
const SKIP: [&str; 9] = [".git", ".svn", ".idea", ".vscode", "node_modules", "target", "cache", "dist", "stream"];

#[derive(Clone, Debug, PartialEq)]
pub struct Issue {
    /// From 0, in the manifest.
    pub line: u32,
    pub en: String,
    pub fr: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Resource {
    /// Its folder, from the project (`""`: the project itself).
    pub path: String,
    /// The manifest, from the project.
    pub manifest: String,
    pub issues: Vec<Issue>,
}

#[derive(Debug)]
enum Token {
    Ident(String),
    String(String),
    Symbol(char),
}

/// A small Lua lexer: enough for the literal arguments of `fxmanifest.lua`'s directives. Each token with its line.
fn lex(source: &str) -> Vec<(u32, Token)> {
    let chars: Vec<char> = source.chars().collect();
    let (mut out, mut i, mut line) = (Vec::new(), 0, 0u32);
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            line += u32::from(c == '\n');
            i += 1;
        } else if c == '-' && chars.get(i + 1) == Some(&'-') {
            // `--[[ … ]]` over lines, else to the end of the line.
            if chars.get(i + 2) == Some(&'[') && chars.get(i + 3) == Some(&'[') {
                i += 4;
                while i < chars.len() && !(chars[i] == ']' && chars.get(i + 1) == Some(&']')) {
                    line += u32::from(chars[i] == '\n');
                    i += 1;
                }
                i += 2;
            } else {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
            }
        } else if c == '\'' || c == '"' {
            i += 1;
            let mut value = String::new();
            while i < chars.len() && chars[i] != c && chars[i] != '\n' {
                if chars[i] == '\\' && i + 1 < chars.len() {
                    i += 1;
                }
                value.push(chars[i]);
                i += 1;
            }
            i += 1;
            out.push((line, Token::String(value)));
        } else if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            out.push((line, Token::Ident(chars[start..i].iter().collect())));
        } else {
            out.push((line, Token::Symbol(c)));
            i += 1;
        }
    }
    out
}

/// The literal strings given to `directive`, each with its line.
fn values(tokens: &[(u32, Token)], directive: &str) -> Vec<(u32, String)> {
    let mut found = Vec::new();
    for (i, (_, token)) in tokens.iter().enumerate() {
        if !matches!(token, Token::Ident(name) if name == directive) {
            continue;
        }
        match tokens.get(i + 1) {
            Some((line, Token::String(v))) => found.push((*line, v.clone())),
            Some((_, Token::Symbol('{' | '('))) => {
                let mut depth = 0;
                for (line, t) in &tokens[i + 1..] {
                    match t {
                        Token::String(v) => found.push((*line, v.clone())),
                        Token::Symbol('{' | '(') => depth += 1,
                        Token::Symbol('}' | ')') => depth -= 1,
                        _ => {}
                    }
                    if depth == 0 {
                        break;
                    }
                }
            }
            _ => {}
        }
    }
    found
}

/// A path inside the resource; `None` for one that leaves it or is absolute.
fn safe_relative(path: &str) -> Option<String> {
    let path = path.replace('\\', "/");
    if path.starts_with('/') || path.contains(':') {
        return None;
    }
    let parts: Vec<&str> = path.split('/').filter(|p| !matches!(*p, "" | ".")).collect();
    (!parts.is_empty() && !parts.contains(&"..")).then(|| parts.join("/"))
}

/// Not a file to look for: a pattern, a page on the web, or `@another-resource/file`.
fn elsewhere(value: &str) -> bool {
    value.starts_with('@') || value.starts_with("http://") || value.starts_with("https://") || value.contains(['*', '?', '['])
}

fn inspect(dir: &Path, path: &str, name: &str) -> Resource {
    let join = |f: &str| if path.is_empty() { f.to_string() } else { format!("{path}/{f}") };
    let mut resource = Resource { path: path.into(), manifest: join(name), issues: Vec::new() };
    let tokens = lex(&String::from_utf8_lossy(&std::fs::read(dir.join(name)).unwrap_or_default()));
    let mut issue = |line, en: String, fr: String| resource.issues.push(Issue { line, en, fr });
    if name == "__resource.lua" {
        issue(0, "Legacy __resource.lua: move to fxmanifest.lua.".into(), "Ancien __resource.lua : passez à fxmanifest.lua.".into());
    } else {
        if values(&tokens, "fx_version").is_empty() {
            issue(0, "No fx_version.".into(), "fx_version manquant.".into());
        }
        if values(&tokens, "game").is_empty() && values(&tokens, "games").is_empty() {
            issue(0, "No game or games.".into(), "game ou games manquant.".into());
        }
    }
    let listed: BTreeSet<String> = ["file", "files"].iter().flat_map(|d| values(&tokens, d)).filter_map(|(_, v)| safe_relative(&v)).collect();
    let patterns = ["file", "files"].iter().any(|d| values(&tokens, d).iter().any(|(_, v)| v.contains(['*', '?', '['])));
    for directive in ["client_script", "client_scripts", "server_script", "server_scripts", "shared_script", "shared_scripts", "file", "files", "ui_page"] {
        for (line, value) in values(&tokens, directive) {
            if elsewhere(&value) {
                continue;
            }
            let Some(clean) = safe_relative(&value) else {
                issue(line, format!("Unsafe path: {value}"), format!("Chemin non sûr : {value}"));
                continue;
            };
            if !dir.join(&clean).is_file() {
                issue(line, format!("Missing file: {clean}"), format!("Fichier manquant : {clean}"));
            } else if directive == "ui_page" && !patterns && !listed.contains(&clean) {
                issue(line, format!("ui_page is not listed in files: {clean}"), format!("ui_page absente de files : {clean}"));
            }
        }
    }
    resource
}

/// Every resource under `root`, by path. A resource does not hold another.
pub fn scan(root: &Path) -> Vec<Resource> {
    fn walk(dir: &Path, path: String, depth: usize, seen: &mut usize, found: &mut Vec<Resource>) {
        if *seen >= MAX_DIRS {
            return;
        }
        *seen += 1;
        if let Some(manifest) = ["fxmanifest.lua", "__resource.lua"].into_iter().find(|m| dir.join(m).is_file()) {
            found.push(inspect(dir, &path, manifest));
            return;
        }
        if depth == 0 {
            return;
        }
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if e.file_type().is_ok_and(|t| t.is_dir()) && !SKIP.contains(&name.as_str()) {
                let child = if path.is_empty() { name } else { format!("{path}/{name}") };
                walk(&e.path(), child, depth - 1, seen, found);
            }
        }
    }
    let mut found = Vec::new();
    walk(root, String::new(), MAX_DEPTH, &mut 0, &mut found);
    found.sort_by_key(|r| r.path.to_lowercase());
    found
}

/// What the server calls it: its folder's name.
pub fn name<'a>(resource: &'a Resource, project: &'a str) -> &'a str {
    resource.path.rsplit('/').next().filter(|n| !n.is_empty()).unwrap_or(project)
}

/// A new resource's folder name, from what was typed.
pub fn safe_name(input: &str) -> Option<String> {
    let name: String = input.trim().chars().map(|c| if c == ' ' { '-' } else { c.to_ascii_lowercase() }).collect();
    (!name.is_empty() && name.len() <= 48 && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')).then_some(name)
}

pub const TEMPLATE: [(&str, &str); 4] = [
    ("fxmanifest.lua", "fx_version 'cerulean'\ngame 'gta5'\n\nauthor 'Your name'\ndescription 'A FiveM resource'\nversion '1.0.0'\n\nshared_script 'shared/config.lua'\nclient_script 'client/main.lua'\nserver_script 'server/main.lua'\n"),
    ("shared/config.lua", "Config = {}\n\nConfig.Debug = false\n"),
    ("client/main.lua", "CreateThread(function()\n    print(('^2[%s]^7 client started'):format(GetCurrentResourceName()))\nend)\n"),
    ("server/main.lua", "CreateThread(function()\n    print(('^2[%s]^7 server started'):format(GetCurrentResourceName()))\nend)\n"),
];

/// A console line without ANSI sequences and FiveM's `^0`…`^9` colours.
pub fn plain(line: &str) -> String {
    let mut out = String::new();
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\x1b' => {
                if chars.next_if_eq(&'[').is_some() {
                    for c in chars.by_ref() {
                        if c.is_ascii_alphabetic() {
                            break;
                        }
                    }
                }
            }
            '^' if chars.peek().is_some_and(char::is_ascii_digit) => {
                chars.next();
            }
            '\r' => {}
            _ => out.push(c),
        }
    }
    out
}

/// A remote console datagram (`rcon <password> <command>`).
pub fn rcon(password: &str, command: &str) -> Vec<u8> {
    [&[0xff; 4][..], format!("rcon {password} {command}").as_bytes()].concat()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(root: &Path, file: &str, text: &str) {
        let p = root.join(file);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    #[test]
    fn resources_and_their_problems_are_found_at_their_line() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(root, "resources/[local]/good/fxmanifest.lua", "fx_version 'cerulean'\ngame 'gta5'\nclient_scripts { 'a.lua', '@ox_lib/init.lua', 'x/*.lua' }\nui_page 'web/index.html'\nfiles { 'web/**' }\n");
        write(root, "resources/[local]/good/a.lua", "");
        write(root, "resources/[local]/good/web/index.html", "");
        write(root, "resources/bad/fxmanifest.lua", "--[[ game\n 'x' ]]\nfx_version 'cerulean'\nserver_script 'gone.lua' -- 'ignored.lua'\nshared_script '../out.lua'\n");
        let found = scan(root);
        assert_eq!(found.iter().map(|r| r.path.as_str()).collect::<Vec<_>>(), ["resources/[local]/good", "resources/bad"]);
        assert_eq!(found[0].issues, []);
        let bad: Vec<(u32, &str)> = found[1].issues.iter().map(|i| (i.line, i.en.as_str())).collect();
        assert_eq!(bad, [(0, "No game or games."), (3, "Missing file: gone.lua"), (4, "Unsafe path: ../out.lua")]);
        assert_eq!(name(&found[1], "p"), "bad");
    }

    #[test]
    fn names_console_lines_and_rcon_are_clean() {
        assert_eq!(safe_name(" My Shop "), Some("my-shop".into()));
        assert_eq!(safe_name("../x"), None);
        assert_eq!(plain("\x1b[32m^2[shop]^7 ok\r"), "[shop] ok");
        assert_eq!(rcon("pw", "ensure shop"), b"\xff\xff\xff\xffrcon pw ensure shop");
    }
}
