//! C/C++: the project panel (commands and project files). Everything else the plugin brings is declared.

#[path = "../../../shared/project_panel.rs"]
mod panel;

use panel::{Action, Config};

const CONFIG: Config = Config {
    actions: &[
        Action { id: "configure", en: "Configure (CMake, Ninja, Debug)", fr: "Configurer (CMake, Ninja, Debug)", icon: "settings", argv: &["cmake", "-S", ".", "-B", "build", "-G", "Ninja", "-DCMAKE_BUILD_TYPE=Debug", "-DCMAKE_EXPORT_COMPILE_COMMANDS=ON"] },
        Action { id: "build", en: "Build (CMake)", fr: "Compiler (CMake)", icon: "hammer", argv: &["cmake", "--build", "build"] },
        Action { id: "clean", en: "Rebuild from clean", fr: "Recompiler depuis zéro", icon: "trash", argv: &["cmake", "--build", "build", "--clean-first"] },
        Action { id: "test", en: "Run the tests (CTest)", fr: "Lancer les tests (CTest)", icon: "test-pipe", argv: &["ctest", "--test-dir", "build", "--output-on-failure"] },
    ],
    tools: &[],
    markers: &["CMakeLists.txt", "CMakePresets.json"],
};
