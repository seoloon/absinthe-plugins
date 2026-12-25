//! FiveM's natives as definition files the Lua language server reads, from the official `natives.json` files.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

pub const SOURCES: [&str; 2] = ["https://runtime.fivem.net/doc/natives.json", "https://runtime.fivem.net/doc/natives_cfx.json"];
/// The language server ignores files over 500 KB.
const FILE: usize = 450_000;
const DOC: usize = 1500;

#[derive(Deserialize)]
struct Native {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    params: Vec<Param>,
    #[serde(default)]
    results: String,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    apiset: Option<String>,
    #[serde(default)]
    aliases: Vec<String>,
}

#[derive(Deserialize)]
struct Param {
    #[serde(default)]
    name: String,
    #[serde(default, rename = "type")]
    kind: String,
}

/// FiveM's own rule: `GET_GROUND_Z_FOR_3D_COORD` → `GetGroundZFor_3dCoord`, an unnamed one → `N_0x…`.
pub fn lua_name(name: &str) -> String {
    let lower = name.to_ascii_lowercase().replace("0x", "n_0x");
    let mut out = String::new();
    let mut chars = lower.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '_' && chars.peek().is_some_and(char::is_ascii_alphabetic) {
            out.extend(chars.next().map(|c| c.to_ascii_uppercase()));
        } else {
            out.push(c);
        }
    }
    let mut first = out.chars();
    first.next().map(|c| c.to_ascii_uppercase().to_string() + first.as_str()).unwrap_or_default()
}

fn lua_type(kind: &str) -> &'static str {
    match kind.trim_end_matches('*') {
        "char" => "string",
        "float" => "number",
        "BOOL" | "bool" => "boolean",
        "Vector3" => "vector3",
        "func" => "function",
        "Any" | "object" => "any",
        _ => "integer",
    }
}

/// A pointer the Lua binding returns instead of taking; a handle's pointer is still given.
fn is_output(kind: &str) -> bool {
    matches!(kind, "int*" | "float*" | "bool*" | "BOOL*" | "Vector3*" | "Hash*")
}

fn identifier(name: &str, index: usize) -> String {
    let clean: String = name.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
    const WORDS: [&str; 22] = ["and", "break", "do", "else", "elseif", "end", "false", "for", "function", "goto", "if", "in", "local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while"];
    if clean.is_empty() || clean.starts_with(|c: char| c.is_ascii_digit()) {
        format!("p{index}")
    } else if WORDS.contains(&clean.as_str()) {
        format!("{clean}_")
    } else {
        clean
    }
}

fn definition(name: &str, native: &Native, sides: &BTreeSet<String>) -> String {
    let mut out = format!("--- **[{}]**\n", sides.iter().cloned().collect::<Vec<_>>().join(", "));
    let text = native.description.as_deref().unwrap_or_default().trim();
    let cut = text.char_indices().nth(DOC).map_or(text, |(end, _)| &text[..end]);
    for line in cut.lines() {
        // A line starting with `@` would be read as an annotation.
        let line = line.trim_end();
        let mark = if line.trim_start().starts_with('@') { "› " } else { "" };
        out.push_str(&format!("--- {mark}{line}\n"));
    }
    let mut args = Vec::new();
    let mut returned: Vec<&str> = if matches!(native.results.as_str(), "" | "void") { vec![] } else { vec![lua_type(&native.results)] };
    // A last boolean may be left out in game: `GetEntityCoords(ped)`.
    let needed = native.params.iter().rposition(|p| !is_output(&p.kind) && lua_type(&p.kind) != "boolean").map_or(0, |i| i + 1);
    for (i, p) in native.params.iter().enumerate() {
        if is_output(&p.kind) {
            returned.push(lua_type(&p.kind));
            continue;
        }
        let arg = identifier(&p.name, i);
        let optional = if i >= needed { "?" } else { "" };
        out.push_str(&format!("---@param {arg}{optional} {}\n", lua_type(&p.kind)));
        args.push(arg);
    }
    for r in returned {
        out.push_str(&format!("---@return {r}\n"));
    }
    out.push_str(&format!("function {name}({}) end\n\n", args.join(", ")));
    out
}

/// The definition files (name, content) of the natives of `sources`, and how many natives they hold.
pub fn generate(sources: &[&[u8]]) -> Result<(Vec<(String, String)>, usize), String> {
    let mut all: BTreeMap<String, (String, Native, BTreeSet<String>)> = BTreeMap::new();
    for source in sources {
        let parsed: BTreeMap<String, BTreeMap<String, Native>> = serde_json::from_slice(source).map_err(|e| e.to_string())?;
        for (space, natives) in parsed {
            for (hash, native) in natives {
                let name = lua_name(native.name.as_deref().filter(|n| !n.is_empty()).unwrap_or(&hash));
                if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                    continue;
                }
                // The same function on both sides: one definition that says both.
                let side = native.apiset.clone().unwrap_or_else(|| "client".into());
                all.entry(name).or_insert_with(|| (space.clone(), native, BTreeSet::new())).2.insert(side);
            }
        }
    }
    let count = all.len();
    let mut spaces: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let names: BTreeSet<String> = all.keys().cloned().collect();
    for (name, (space, native, sides)) in &all {
        let mut text = definition(name, native, sides);
        for alias in &native.aliases {
            let alias = lua_name(alias);
            if !names.contains(&alias) && alias.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && !alias.starts_with("N_0x") && !alias.is_empty() {
                text.push_str(&format!("---@deprecated\n{alias} = {name}\n\n"));
            }
        }
        let parts = spaces.entry(space.clone()).or_insert_with(|| vec![String::new()]);
        if parts.last().is_some_and(|p| p.len() + text.len() > FILE) {
            parts.push(String::new());
        }
        if let Some(last) = parts.last_mut() {
            last.push_str(&text);
        }
    }
    let mut files = vec![("runtime.lua".to_string(), RUNTIME.to_string())];
    for (space, parts) in spaces {
        let space: String = space.chars().filter(char::is_ascii_alphanumeric).collect();
        files.extend(parts.into_iter().enumerate().map(|(i, body)| (format!("{space}-{}.lua", i + 1), format!("---@meta\n\n{body}"))));
    }
    Ok((files, count))
}

/// What the scripting runtime adds to Lua, which is in no list of natives.
pub const RUNTIME: &str = r#"---@meta

---@class vector2
---@field x number
---@field y number
---@operator add(vector2): vector2
---@operator sub(vector2): vector2
---@operator mul(number): vector2
---@operator div(number): vector2
---@operator unm: vector2
---@operator len: number

---@class vector3
---@field x number
---@field y number
---@field z number
---@field xy vector2
---@operator add(vector3): vector3
---@operator sub(vector3): vector3
---@operator mul(number): vector3
---@operator div(number): vector3
---@operator unm: vector3
---@operator len: number

---@class vector4
---@field x number
---@field y number
---@field z number
---@field w number
---@field xy vector2
---@field xyz vector3
---@operator add(vector4): vector4
---@operator sub(vector4): vector4
---@operator mul(number): vector4
---@operator div(number): vector4
---@operator len: number

---@param x number
---@param y number
---@return vector2
function vector2(x, y) end
---@param x number
---@param y number
---@param z number
---@return vector3
function vector3(x, y, z) end
---@param x number
---@param y number
---@param z number
---@param w number
---@return vector4
function vector4(x, y, z, w) end
vec2, vec3, vec4 = vector2, vector3, vector4
---@return vector2|vector3|vector4
function vec(...) end
---@return any
function quat(...) end

Citizen = {}
---@param handler fun()
function Citizen.CreateThread(handler) end
---@param ms integer
function Citizen.Wait(ms) end
---@param ms integer
---@param handler fun()
function Citizen.SetTimeout(ms, handler) end
---@param promise any
---@return any
function Citizen.Await(promise) end
---@param hash integer
---@return any
function Citizen.InvokeNative(hash, ...) end
---@param handler fun()
function CreateThread(handler) end
---@param ms integer
function Wait(ms) end
---@param ms integer
---@param handler fun()
function SetTimeout(ms, handler) end

---@param name string
---@param handler function
---@return table
function AddEventHandler(name, handler) end
---@param data table
function RemoveEventHandler(data) end
---@param name string
---@param handler? function
function RegisterNetEvent(name, handler) end
RegisterServerEvent = RegisterNetEvent
---@param name string
function TriggerEvent(name, ...) end
---@param name string
function TriggerServerEvent(name, ...) end
---@param name string
---@param target integer
function TriggerClientEvent(name, target, ...) end
---@param name string
---@param bps integer
function TriggerLatentServerEvent(name, bps, ...) end
---@param name string
---@param target integer
---@param bps integer
function TriggerLatentClientEvent(name, target, bps, ...) end
function CancelEvent() end
---@return boolean
function WasEventCanceled() end

---@param url string
---@param handler fun(status: integer, body: string, headers: table, error?: string)
---@param method? string
---@param data? string
---@param headers? table
function PerformHttpRequest(url, handler, method, data, headers) end

---@param name string
---@param handler fun(data: any, cb: fun(result: any))
function RegisterNUICallback(name, handler) end
---@param message table
function SendNUIMessage(message) end

---@param text string
---@return integer
function joaat(text) end

json = {}
---@param value any
---@return string
function json.encode(value, options) end
---@param text string
---@return any
function json.decode(text) end

msgpack = {}
---@return string
function msgpack.pack(...) end
---@return any
function msgpack.unpack(data) end

promise = {}
---@return table
function promise.new() end

---@type any
exports = nil
---@type integer
source = nil
---@type table<string, any>
GlobalState = nil
---@type { state: table<string, any> }
LocalPlayer = nil
---@param id integer|string
---@return { state: table<string, any> }
function Player(id) end
---@param handle integer
---@return { state: table<string, any> }
function Entity(handle) end
---@param name string
---@param value any
function AddStateBagChangeHandler(name, value, ...) end
"#;

/// `.luarc.json` with what FiveM's Lua needs, keeping what is there. `Err`: the file cannot be read, so it is not touched.
pub fn luarc(existing: Option<&str>, library: &str) -> Result<String, String> {
    let mut config: serde_json::Map<String, serde_json::Value> = match existing.map(str::trim).filter(|s| !s.is_empty()) {
        Some(text) => serde_json::from_str(text).map_err(|e| e.to_string())?,
        None => Default::default(),
    };
    let symbols = ["`", "+=", "-=", "*=", "/=", "%=", "^=", "|=", "&=", "<<=", ">>=", "/**/"];
    let mut add = |section: &str, key: &str, values: &[&str]| {
        // Both spellings the server reads: `"workspace.library"` and `"workspace": { "library" }`.
        let nested = config.get(section).is_some_and(|s| s.is_object());
        let slot = match config.get_mut(section).and_then(|s| s.as_object_mut()) {
            Some(table) if nested => table.entry(key).or_insert_with(|| serde_json::json!([])),
            _ => config.entry(format!("{section}.{key}")).or_insert_with(|| serde_json::json!([])),
        };
        if let Some(list) = slot.as_array_mut() {
            for v in values {
                if !list.iter().any(|x| x == v) {
                    list.push((*v).into());
                }
            }
        }
    };
    add("workspace", "library", &[library]);
    add("runtime", "nonstandardSymbol", &symbols);
    if !config.contains_key("runtime") {
        config.entry("runtime.version").or_insert("Lua 5.4".into());
    }
    serde_json::to_string_pretty(&config).map(|s| s + "\n").map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn natives_become_lua_functions() {
        assert_eq!(lua_name("GET_GROUND_Z_FOR_3D_COORD"), "GetGroundZFor_3dCoord");
        assert_eq!(lua_name("_GET_X"), "GetX");
        assert_eq!(lua_name("0xE8E3FCF72EAC0EF8"), "N_0xe8e3fcf72eac0ef8");
        let gta = br#"{"MISC":{"0x1":{"name":"GET_GROUND_Z","params":[{"name":"x","type":"float"},{"name":"end","type":"float*"}],"results":"BOOL","description":"Finds it.\n@param no"},"0x2":{"name":"DELETE_ENTITY","params":[{"name":"entity","type":"Entity*"}],"results":"void","aliases":["_OLD_DELETE"]}}}"#;
        let cfx = br#"{"CFX":{"0x3":{"name":"DELETE_ENTITY","params":[],"results":"void","apiset":"server"}}}"#;
        let (files, count) = generate(&[gta, cfx]).unwrap();
        assert_eq!(count, 2);
        let text: String = files.iter().skip(1).map(|f| f.1.as_str()).collect();
        assert!(text.contains("---@param x number\n---@return boolean\n---@return number\nfunction GetGroundZ(x) end"), "{text}");
        assert!(text.contains("--- **[client, server]**") && text.contains("function DeleteEntity(entity) end") && text.contains("OldDelete = DeleteEntity"), "{text}");
        assert!(text.contains("--- › @param no"));
    }

    #[test]
    fn luarc_keeps_what_the_project_set() {
        let fresh: serde_json::Value = serde_json::from_str(&luarc(None, ".fivem/natives").unwrap()).unwrap();
        assert_eq!(fresh["workspace.library"][0], ".fivem/natives");
        assert_eq!(fresh["runtime.version"], "Lua 5.4");
        let kept = luarc(Some(r#"{"workspace":{"library":["lib"]},"diagnostics.globals":["ESX"]}"#), ".fivem/natives").unwrap();
        let kept: serde_json::Value = serde_json::from_str(&kept).unwrap();
        assert_eq!(kept["workspace"]["library"], serde_json::json!(["lib", ".fivem/natives"]));
        assert_eq!(kept["diagnostics.globals"][0], "ESX");
        assert!(luarc(Some("// comment\n{}"), "x").is_err());
    }

    /// With the official files at `NATIVES_DIR`, writes the definitions to `OUT_DIR` for the language server to read.
    #[test]
    fn the_official_files_are_read() {
        let (Ok(dir), Ok(out)) = (std::env::var("NATIVES_DIR"), std::env::var("OUT_DIR_DEFS")) else { return };
        let read = |f: &str| std::fs::read(format!("{dir}/{f}")).unwrap();
        let (files, count) = generate(&[&read("natives.json"), &read("natives_cfx.json")]).unwrap();
        std::fs::create_dir_all(&out).unwrap();
        for (name, body) in &files {
            assert!(body.len() < 500_000, "{name}");
            std::fs::write(format!("{out}/{name}"), body).unwrap();
        }
        println!("{count} natives, {} files", files.len());
    }
}
