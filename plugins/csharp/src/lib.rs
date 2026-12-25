//! C#: the project panel (commands and project files). Everything else the plugin brings is declared.

#[path = "../../../shared/project_panel.rs"]
mod panel;

use panel::{Action, Config};

const CONFIG: Config = Config {
    actions: &[
        Action { id: "run", en: "Run the project", fr: "Lancer le projet", icon: "player-play", argv: &["dotnet", "run"] },
        Action { id: "build", en: "Build", fr: "Compiler", icon: "hammer", argv: &["dotnet", "build"] },
        Action { id: "test", en: "Run the tests", fr: "Lancer les tests", icon: "test-pipe", argv: &["dotnet", "test"] },
        Action { id: "format", en: "Format the project (dotnet format)", fr: "Formater (dotnet format)", icon: "align-left", argv: &["dotnet", "format"] },
        Action { id: "restore", en: "Restore packages", fr: "Restaurer les paquets", icon: "package", argv: &["dotnet", "restore"] },
    ],
    tools: &[
        Action { id: "install-server-net8", en: "Install csharp-ls (.NET 8 SDK)", fr: "Installer csharp-ls (.NET 8)", icon: "download", argv: &["dotnet", "tool", "update", "-g", "csharp-ls", "--version", "0.16.0"] },
        Action { id: "install-server-net10", en: "Install csharp-ls (.NET 10 SDK)", fr: "Installer csharp-ls (.NET 10)", icon: "download", argv: &["dotnet", "tool", "update", "-g", "csharp-ls", "--version", "0.28.0"] },
    ],
    markers: &[".sln", ".slnx", ".csproj"],
};
