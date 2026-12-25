//! Astro: the project panel (commands and project files). Everything else the plugin brings is declared.

#[path = "../../../shared/project_panel.rs"]
mod panel;

use panel::{Action, Config};

const CONFIG: Config = Config {
    actions: &[
        Action { id: "dev", en: "Start the dev server", fr: "Lancer le serveur de développement", icon: "player-play", argv: &["npm", "run", "dev"] },
        Action { id: "build", en: "Build the project", fr: "Compiler le projet", icon: "hammer", argv: &["npm", "run", "build"] },
    ],
    tools: &[
        Action { id: "install-server", en: "Add the language server to the project", fr: "Ajouter le serveur de langage au projet", icon: "download", argv: &["npm", "install", "-D", "@astrojs/language-server", "typescript@5"] },
    ],
    markers: &["package.json", "astro.config.mjs", "astro.config.ts", "tsconfig.json"],
};
