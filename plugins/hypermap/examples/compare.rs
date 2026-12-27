//! `cargo run --example compare -- <project> [apicity.yml]`: the routes and links found, as text.
use std::path::Path;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let root = Path::new(&a[1]);
    let config = match a.get(2) {
        Some(file) => serde_yaml::from_str(&std::fs::read_to_string(file).unwrap()).unwrap(),
        None => hypermap::scan::guess(root, "project"),
    };
    let map = hypermap::scan::scan(&config, root);
    for app in &map.apps {
        for r in &app.routes {
            println!("R {} {} {} [{}] {}:{}", app.name, r.method, r.path, r.guards.join(" "), r.file, r.line + 1);
        }
    }
    for l in &map.links {
        println!("L {} > {} {}", l.from, l.to, l.path);
    }
}
