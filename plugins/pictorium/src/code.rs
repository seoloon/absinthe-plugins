//! What is written in the file for an icon: a component and its import where the set has a package for the framework,
//! the SVG itself otherwise.

use crate::catalog::{base, Icon, HEROICONS, LUCIDE, MATERIAL, PHOSPHOR, RADIX, TABLER};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Format {
    React,
    Vue,
    Svelte,
    Svg,
    Name,
}

pub const FORMATS: [(Format, &str, &str); 5] = [(Format::React, "react", "React"), (Format::Vue, "vue", "Vue"), (Format::Svelte, "svelte", "Svelte"), (Format::Svg, "svg", "SVG"), (Format::Name, "name", "Name")];

impl Format {
    pub fn id(self) -> &'static str {
        FORMATS.iter().find(|f| f.0 == self).map_or("svg", |f| f.1)
    }

    pub fn of(id: &str) -> Option<Self> {
        FORMATS.iter().find(|f| f.1 == id).map(|f| f.0)
    }
}

#[derive(Debug, PartialEq)]
pub struct Snippet {
    pub code: String,
    /// `(name, module)` to import.
    pub import: Option<(String, String)>,
    /// What to add to `package.json`.
    pub package: Option<&'static str>,
}

fn pascal(name: &str) -> String {
    name.split('-').flat_map(|p| {
        let mut c = p.chars();
        c.next().map(|f| f.to_ascii_uppercase()).into_iter().chain(c)
    }).collect()
}

pub fn snippet(icon: &Icon, format: Format) -> Snippet {
    let name = icon.name.as_str();
    let plain = |code: String| Snippet { code, import: None, package: None };
    if format == Format::Name {
        return plain(name.to_string());
    }
    let component = |component: String, module: &str, package: &'static str, props: &str| Snippet {
        code: format!("<{component}{props} />"),
        import: Some((component, module.to_string())),
        package: Some(package),
    };
    let ending = &name[base(icon.set, name).len()..];
    let found = match (icon.set, format) {
        (LUCIDE, Format::React) => Some(component(pascal(name), "lucide-react", "lucide-react", "")),
        (LUCIDE, Format::Vue) => Some(component(pascal(name), "lucide-vue-next", "lucide-vue-next", "")),
        (LUCIDE, Format::Svelte) => Some(component(pascal(name), "@lucide/svelte", "@lucide/svelte", "")),
        (TABLER, Format::React) => Some(component(format!("Icon{}", pascal(name)), "@tabler/icons-react", "@tabler/icons-react", "")),
        (TABLER, Format::Vue) => Some(component(format!("Icon{}", pascal(name)), "@tabler/icons-vue", "@tabler/icons-vue", "")),
        (TABLER, Format::Svelte) => Some(component(format!("Icon{}", pascal(name)), "@tabler/icons-svelte", "@tabler/icons-svelte", "")),
        (PHOSPHOR, Format::React | Format::Vue | Format::Svelte) => {
            let weight = if ending.is_empty() { String::new() } else { format!(" weight=\"{}\"", &ending[1..]) };
            let base = pascal(base(PHOSPHOR, name));
            Some(match format {
                Format::React => component(format!("{base}Icon"), "@phosphor-icons/react", "@phosphor-icons/react", &weight),
                Format::Vue => component(format!("Ph{base}"), "@phosphor-icons/vue", "@phosphor-icons/vue", &weight),
                _ => component(base, "phosphor-svelte", "phosphor-svelte", &weight),
            })
        }
        (HEROICONS, Format::React | Format::Vue) => {
            let folder = match ending {
                "-solid" => "24/solid",
                "-20-solid" => "20/solid",
                "-16-solid" => "16/solid",
                _ => "24/outline",
            };
            let (scope, package) = if format == Format::React { ("react", "@heroicons/react") } else { ("vue", "@heroicons/vue") };
            Some(component(format!("{}Icon", pascal(base(HEROICONS, name))), &format!("@heroicons/{scope}/{folder}"), package, ""))
        }
        (RADIX, Format::React) => {
            let filled = if ending.is_empty() { "" } else { "Filled" };
            Some(component(format!("{}{filled}Icon", pascal(base(RADIX, name))), "@radix-ui/react-icons", "@radix-ui/react-icons", ""))
        }
        // Material Symbols and the others have no package of their own here: the drawing itself.
        (MATERIAL, _) | (HEROICONS, _) | (RADIX, _) | (_, Format::Svg | Format::Name) => None,
        _ => None,
    };
    found.unwrap_or_else(|| {
        let svg = icon.svg("currentColor", 24);
        // JSX takes attributes in camel case.
        plain(if format == Format::React { jsx(&svg) } else { svg })
    })
}

fn jsx(svg: &str) -> String {
    let mut out = String::new();
    let mut rest = svg;
    // ` stroke-width="2"` → ` strokeWidth="2"`: attribute names only, up to each `="`.
    while let Some(i) = rest.find("=\"") {
        let (head, tail) = rest.split_at(i);
        let start = head.rfind(' ').map_or(0, |s| s + 1);
        out.push_str(&head[..start]);
        let name = &head[start..];
        if name == "class" {
            out.push_str("className");
        } else if name.starts_with("data-") || name.starts_with("aria-") {
            out.push_str(name);
        } else {
            let mut up = false;
            for c in name.chars() {
                match c {
                    '-' | ':' => up = true,
                    c if up => {
                        out.push(c.to_ascii_uppercase());
                        up = false;
                    }
                    c => out.push(c),
                }
            }
        }
        let end = tail[2..].find('"').map_or(tail.len(), |e| e + 3);
        out.push_str(&tail[..end]);
        rest = &tail[end..];
    }
    out + rest
}

/// A change to a file: from `(line, character)` to `(line, character)`, from 0.
#[derive(Debug, PartialEq)]
pub struct Edit {
    pub start: (u32, u32),
    pub end: (u32, u32),
    pub text: String,
}

/// What adds `import { name } from "module"` to `text`, a file named `file`; `None` when it is there already, or
/// there is nowhere to put it (a Vue or Svelte file without `<script>`).
pub fn import(text: &str, file: &str, name: &str, module: &str) -> Option<Edit> {
    let lines: Vec<&str> = text.split('\n').map(|l| l.trim_end_matches('\r')).collect();
    let line = if module == "phosphor-svelte" { format!("import {{ {name} }} from \"{module}\"") } else { format!("import {{ {name} }} from \"{module}\"") };
    let at = |line: usize, text: String| Some(Edit { start: (line as u32, 0), end: (line as u32, 0), text });
    let (from, to) = if file.ends_with(".vue") || file.ends_with(".svelte") {
        let open = lines.iter().position(|l| l.trim_start().starts_with("<script"))?;
        let close = lines.iter().skip(open + 1).position(|l| l.contains("</script>")).map_or(lines.len(), |i| open + 1 + i);
        (open + 1, close)
    } else {
        (0, lines.len())
    };
    let mut after = from;
    for (i, l) in lines.iter().enumerate().take(to).skip(from) {
        let t = l.trim_start();
        if t.starts_with("import ") && (l.contains(&format!("\"{module}\"")) || l.contains(&format!("'{module}'"))) {
            // `import { A, B } from "module"` on one line takes one more name.
            if let (Some(open), Some(close)) = (l.find('{'), l.find('}')) {
                if l[open + 1..close].split(',').any(|n| n.trim() == name) {
                    return None;
                }
                let names = l[open + 1..close].trim().trim_end_matches(',');
                let merged = format!("{}{{ {names}, {name} }}{}", &l[..open], &l[close + 1..]);
                return Some(Edit { start: (i as u32, 0), end: (i as u32, l.encode_utf16().count() as u32), text: merged });
            }
        }
        // After the last import, its own end when it takes several lines.
        if t.starts_with("import ") || (t.starts_with("} from ") && after > from) || t.starts_with("\"use ") || t.starts_with("'use ") {
            after = i + 1;
        }
        if t.starts_with("import {") && !t.contains("from") {
            after = lines.iter().skip(i).position(|l| l.contains(" from ")).map_or(after, |n| i + n + 1);
        }
    }
    at(after.min(lines.len()), format!("{line}\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::Catalog;

    #[test]
    fn each_framework_gets_its_component_or_the_drawing() {
        let c = Catalog::load();
        let of = |set: &str, name: &str, f| snippet(&c.icons[c.find(set, name).unwrap()], f);
        assert_eq!(of("lucide", "arrow-left", Format::React).code, "<ArrowLeft />");
        assert_eq!(of("tabler", "heart-filled", Format::Vue).import, Some(("IconHeartFilled".into(), "@tabler/icons-vue".into())));
        assert_eq!(of("ph", "heart-bold", Format::React).code, "<HeartIcon weight=\"bold\" />");
        assert_eq!(of("heroicons", "heart-20-solid", Format::React).import, Some(("HeartIcon".into(), "@heroicons/react/20/solid".into())));
        let raw = of("material-symbols", "home", Format::Vue);
        assert!(raw.code.starts_with("<svg") && raw.package.is_none());
        let react = of("material-symbols", "home", Format::React).code;
        assert!(react.contains("viewBox") && !react.contains("fill-rule="), "{react}");
        assert_eq!(jsx(r#"<path stroke-width="2" d="a-b"/>"#), r#"<path strokeWidth="2" d="a-b"/>"#);
    }

    #[test]
    fn an_import_is_added_once_where_it_belongs() {
        let edit = |text: &str, file: &str| import(text, file, "Heart", "lucide-react");
        assert_eq!(edit("\"use client\"\nimport x from \"y\"\n\nfn()", "a.tsx"), Some(Edit { start: (2, 0), end: (2, 0), text: "import { Heart } from \"lucide-react\"\n".into() }));
        assert_eq!(edit("import { Star } from 'lucide-react';\n", "a.tsx").unwrap().text, "import { Star, Heart } from 'lucide-react';");
        assert_eq!(edit("import { Heart } from \"lucide-react\"\n", "a.tsx"), None);
        assert_eq!(edit("<template/>\n<script setup>\nconst a = 1\n</script>", "a.vue").unwrap().start, (2, 0));
        assert_eq!(edit("<template/>", "a.vue"), None);
    }
}
