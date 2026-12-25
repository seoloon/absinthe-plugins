//! What a running server and a saved file say. Pure but for reading the project.

use std::collections::BTreeMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::Path;

/// Files whose change asks for a restart. Not `.json`: resources save their data there, which would loop.
const CODE: [&str; 9] = ["lua", "js", "mjs", "cjs", "html", "css", "dll", "xml", "meta"];
const SKIP: [&str; 6] = ["node_modules", ".git", ".fivem", "cache", "target", "data"];
const MOST: usize = 4000;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Stamp {
    pub code: u64,
    pub manifest: u64,
}

/// What the code of the resource in `dir` looks like now.
pub fn stamp(dir: &Path) -> Stamp {
    fn walk(dir: &Path, depth: usize, out: &mut BTreeMap<String, (u128, u64)>) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for e in entries.flatten() {
            if out.len() >= MOST {
                return;
            }
            let (path, name) = (e.path(), e.file_name().to_string_lossy().into_owned());
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                if depth > 0 && !SKIP.contains(&name.as_str()) {
                    walk(&path, depth - 1, out);
                }
            } else if path.extension().is_some_and(|x| CODE.iter().any(|c| x.eq_ignore_ascii_case(c))) {
                let Ok(meta) = e.metadata() else { continue };
                let at = meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos());
                out.insert(path.to_string_lossy().into_owned(), (at, meta.len()));
            }
        }
    }
    let mut files = BTreeMap::new();
    walk(dir, 8, &mut files);
    let hash = |manifest: bool| {
        let mut h = DefaultHasher::new();
        let is_manifest = |p: &str| p.ends_with("fxmanifest.lua") || p.ends_with("__resource.lua");
        files.iter().filter(|(p, _)| is_manifest(p) == manifest).for_each(|f| f.hash(&mut h));
        h.finish()
    };
    Stamp { code: hash(false), manifest: hash(true) }
}

/// The commands that bring the server up to date from `before` to `now` (resource name → stamp). `running`: the
/// resources the server says it runs, when known; a stopped one is left alone.
pub fn restarts(before: &BTreeMap<String, Stamp>, now: &BTreeMap<String, Stamp>, running: Option<&[String]>) -> Vec<String> {
    let mut refresh = false;
    let mut ensure = Vec::new();
    for (name, stamp) in now {
        match before.get(name) {
            None => refresh = true,
            Some(old) if old != stamp => {
                refresh |= old.manifest != stamp.manifest;
                if running.is_none_or(|r| r.contains(name)) {
                    ensure.push(format!("ensure {name}"));
                }
            }
            _ => {}
        }
    }
    refresh.then(|| "refresh".to_string()).into_iter().chain(ensure).collect()
}

#[derive(Clone, Debug, PartialEq)]
pub struct ScriptError {
    pub resource: String,
    /// In the resource.
    pub file: String,
    /// From 0.
    pub line: u32,
    pub message: String,
}

/// `SCRIPT ERROR: @shop/client/main.lua:12: attempt to…`, and the other errors that name a script and a line.
pub fn script_error(line: &str) -> Option<ScriptError> {
    if !line.to_ascii_lowercase().contains("error") {
        return None;
    }
    line.match_indices('@').find_map(|(at, _)| {
        let rest = &line[at + 1..];
        let (path, after) = rest.split_once(':')?;
        let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
        let (resource, file) = path.split_once('/')?;
        if digits.is_empty() || resource.contains(' ') || file.split('/').any(|p| p == "..") {
            return None;
        }
        let message = after[digits.len()..].trim_start_matches(':').trim();
        Some(ScriptError { resource: resource.into(), file: file.into(), line: digits.parse::<u32>().ok()?.saturating_sub(1), message: message.into() })
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct Player {
    pub id: i64,
    pub name: String,
    pub ping: i64,
}

/// `players.json`.
pub fn players(body: &[u8]) -> Option<Vec<Player>> {
    let list: Vec<serde_json::Value> = serde_json::from_slice(body).ok()?;
    Some(list.iter().map(|p| Player { id: p["id"].as_i64().unwrap_or(0), name: p["name"].as_str().unwrap_or("?").into(), ping: p["ping"].as_i64().unwrap_or(0) }).collect())
}

/// `info.json`: the running resources and the number of places.
pub fn info(body: &[u8]) -> Option<(Vec<String>, Option<u32>)> {
    let value: serde_json::Value = serde_json::from_slice(body).ok()?;
    let resources = value["resources"].as_array()?.iter().filter_map(|r| r.as_str().map(str::to_string)).collect();
    let places = value["vars"]["sv_maxClients"].as_str().and_then(|s| s.parse().ok());
    Some((resources, places))
}

/// The value `server.cfg` gives to `key` (`rcon_password`, `endpoint_add_tcp`), outside comments.
pub fn cfg_value(config: &str, key: &str) -> Option<String> {
    config.lines().filter_map(|l| {
        let l = l.trim();
        let l = l.strip_prefix("set ").or_else(|| l.strip_prefix("sets ")).unwrap_or(l);
        let (name, value) = l.split_once(char::is_whitespace)?;
        (name == key).then(|| {
            let value = value.trim();
            match value.strip_prefix('"') {
                Some(quoted) => quoted.split('"').next().unwrap_or_default().to_string(),
                None => value.split_whitespace().next().unwrap_or_default().to_string(),
            }
        })
    }).filter(|v| !v.is_empty()).last()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_file_restarts_its_resource_only() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("client")).unwrap();
        for f in ["fxmanifest.lua", "client/a.lua", "save.json"] {
            std::fs::write(dir.path().join(f), "1").unwrap();
        }
        let first = stamp(dir.path());
        std::fs::write(dir.path().join("save.json"), "data written by the server").unwrap();
        assert_eq!(stamp(dir.path()), first);
        std::fs::write(dir.path().join("client/a.lua"), "longer").unwrap();
        let code = stamp(dir.path());
        assert!(code.code != first.code && code.manifest == first.manifest);
        let map = |s: Stamp| BTreeMap::from([("shop".to_string(), s)]);
        assert_eq!(restarts(&map(first), &map(code), None), ["ensure shop"]);
        assert_eq!(restarts(&map(first), &map(code), Some(&[])), [] as [&str; 0]);
        assert_eq!(restarts(&map(first), &map(Stamp { manifest: 0, ..first }), None), ["refresh", "ensure shop"]);
        assert_eq!(restarts(&BTreeMap::new(), &map(first), None), ["refresh"]);
    }

    #[test]
    fn the_server_is_understood() {
        let e = script_error("SCRIPT ERROR: @shop/client/main.lua:12: attempt to call a nil value").unwrap();
        assert_eq!((e.resource.as_str(), e.file.as_str(), e.line, e.message.as_str()), ("shop", "client/main.lua", 11, "attempt to call a nil value"));
        assert_eq!(script_error("> fn (@shop/client/main.lua:3)"), None);
        assert_eq!(script_error("error: mail a@b.com"), None);
        assert_eq!(players(br#"[{"id":2,"name":"Ana","ping":31}]"#), Some(vec![Player { id: 2, name: "Ana".into(), ping: 31 }]));
        assert_eq!(info(br#"{"resources":["shop"],"vars":{"sv_maxClients":"48"}}"#), Some((vec!["shop".into()], Some(48))));
        let cfg = "# rcon_password no\nrcon_password \"s e\" # c\nendpoint_add_tcp \"0.0.0.0:30125\"\n";
        assert_eq!(cfg_value(cfg, "rcon_password").as_deref(), Some("s e"));
        assert_eq!(cfg_value(cfg, "endpoint_add_tcp").as_deref(), Some("0.0.0.0:30125"));
    }
}
