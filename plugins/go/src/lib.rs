//! Go: the project panel (commands and project files). Everything else the plugin brings is declared.

#[path = "../../../shared/project_panel.rs"]
mod panel;

use panel::{Action, Config};

const CONFIG: Config = Config {
    actions: &[
        Action { id: "run", en: "Run the project", fr: "Lancer le projet", icon: "player-play", argv: &["go", "run", "."] },
        Action { id: "test", en: "Run the tests", fr: "Lancer les tests", icon: "test-pipe", argv: &["go", "test", "./..."] },
        Action { id: "test-verbose", en: "Run the tests (verbose, with coverage)", fr: "Tests détaillés avec couverture", icon: "test-pipe", argv: &["go", "test", "-v", "-cover", "./..."] },
        Action { id: "vet", en: "Vet the project", fr: "Vérifier (go vet)", icon: "search", argv: &["go", "vet", "./..."] },
        Action { id: "tidy", en: "Tidy go.mod", fr: "Ranger go.mod", icon: "package", argv: &["go", "mod", "tidy"] },
    ],
    tools: &[
        Action { id: "install-gopls", en: "Install or update gopls", fr: "Installer ou mettre à jour gopls", icon: "download", argv: &["go", "install", "golang.org/x/tools/gopls@latest"] },
        Action { id: "install-dlv", en: "Install or update Delve (dlv)", fr: "Installer ou mettre à jour Delve", icon: "download", argv: &["go", "install", "github.com/go-delve/delve/cmd/dlv@latest"] },
    ],
    markers: &["go.mod", "go.work"],
};
