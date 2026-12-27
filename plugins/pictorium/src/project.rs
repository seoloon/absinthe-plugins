//! The project around the open file: its framework, and whether a package is there.

use std::path::Path;

use serde_json::Value;

use crate::code::Format;

/// The closest `package.json` above `file`: its folder (relative, `""` at the root) and its content.
pub fn package_of(root: &Path, file: &str) -> Option<(String, Value)> {
    let mut dir = Path::new(file).parent();
    while let Some(d) = dir {
        if let Ok(text) = std::fs::read_to_string(root.join(d).join("package.json")) {
            return Some((d.to_string_lossy().replace('\\', "/"), serde_json::from_str(&text).ok()?));
        }
        dir = d.parent();
    }
    None
}

pub fn depends(package: &Value, name: &str) -> bool {
    ["dependencies", "devDependencies", "peerDependencies"].iter().any(|k| package[k].get(name).is_some())
}

pub fn format_for(file: &str, package: Option<&Value>) -> Format {
    let has = |names: &[&str]| package.is_some_and(|p| names.iter().any(|n| depends(p, n)));
    match file.rsplit('.').next().unwrap_or_default() {
        "tsx" | "jsx" => Format::React,
        "vue" => Format::Vue,
        "svelte" => Format::Svelte,
        "ts" | "js" | "mdx" if has(&["react", "next"]) => Format::React,
        "ts" | "js" if has(&["vue", "nuxt"]) => Format::Vue,
        "ts" | "js" if has(&["svelte"]) => Format::Svelte,
        _ => Format::Svg,
    }
}

/// Means nothing to any shell.
pub fn plain(word: &str) -> bool {
    word.chars().all(|c| c.is_alphanumeric() || "_./@-".contains(c))
}

/// The command that adds `name` to the package in `dir`, with the manager the project's lockfile says.
pub fn install(root: &Path, dir: &str, name: &str) -> (&'static str, Vec<String>) {
    let mut at = Some(Path::new(dir));
    let mut manager = "npm";
    while let Some(d) = at {
        let has = |f: &str| root.join(d).join(f).exists();
        if has("bun.lock") || has("bun.lockb") {
            manager = "bun";
        } else if has("pnpm-lock.yaml") {
            manager = "pnpm";
        } else if has("yarn.lock") {
            manager = "yarn";
        } else if !has("package-lock.json") {
            at = d.parent();
            continue;
        }
        break;
    }
    let args: Vec<&str> = match (manager, dir) {
        ("pnpm", "") if root.join("pnpm-workspace.yaml").exists() => vec!["add", name, "-w"],
        ("bun" | "pnpm" | "yarn", "") => vec!["add", name],
        (_, "") => vec!["install", name],
        ("bun", _) => vec!["add", name, "--cwd", dir],
        ("pnpm", _) => vec!["add", name, "--dir", dir],
        ("yarn", _) => vec!["--cwd", dir, "add", name],
        _ => {
            let workspaces = std::fs::read_to_string(root.join("package.json")).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).is_some_and(|p| p.get("workspaces").is_some());
            vec!["install", name, if workspaces { "--workspace" } else { "--prefix" }, dir]
        }
    };
    (manager, args.into_iter().map(String::from).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_closest_package_says_the_framework_and_the_manager() {
        let t = tempfile::tempdir().unwrap();
        let write = |f: &str, s: &str| {
            std::fs::create_dir_all(t.path().join(f).parent().unwrap()).unwrap();
            std::fs::write(t.path().join(f), s).unwrap();
        };
        write("package.json", r#"{"workspaces":["apps/*"]}"#);
        write("bun.lock", "");
        write("apps/web/package.json", r#"{"dependencies":{"react":"19"}}"#);
        let (dir, package) = package_of(t.path(), "apps/web/src/a.ts").unwrap();
        assert_eq!((dir.as_str(), format_for("apps/web/src/a.ts", Some(&package))), ("apps/web", Format::React));
        assert!(depends(&package, "react") && !depends(&package, "lucide-react"));
        let (manager, args) = install(t.path(), &dir, "lucide-react");
        assert_eq!((manager, args.join(" ").as_str()), ("bun", "add lucide-react --cwd apps/web"));
        assert!(args.iter().all(|a| plain(a)) && plain("@tabler/icons-react"));
        assert!(!["a;calc", "a b", "$(x)", "a&b", "a\nb", "a'b"].into_iter().any(plain));
    }
}
