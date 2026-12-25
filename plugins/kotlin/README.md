# Kotlin

Kotlin support for Absinthe.

## Requirements

1. [Node.js](https://nodejs.org/) on the `PATH`.
2. A JDK 25 or later, on `JAVA_HOME` or the `PATH`, to run and build.
3. The standalone [kotlin-lsp](https://github.com/Kotlin/kotlin-lsp/releases) unpacked into `~/.absinthe/kotlin-lsp` (or
   `KOTLIN_LSP_HOME`). It has its own licence: read and accept it as its release page says.
4. To run files, `kotlinc` on the `PATH` or unpacked into `~/.absinthe/kotlinc`.

The project must be trusted. Restart Absinthe after installing.

## What it does

- Completion, hover, go to definition, references, rename, diagnostics and formatting (kotlin-lsp).
- `.kt`, `.kts`; snippets (`main`, `data`, `when`, `ext`, `test`…).
- Commands: run the current file, build and test the project (the wrapper first, else `gradle` or `mvn`).

## Limits

- kotlin-lsp is in Alpha; it is made for JVM Gradle and Maven projects, with sources under `src/main/kotlin`.
- A JDK newer than the project's Kotlin plugin can target makes the Gradle build fail: update the plugin.
- Absinthe does not add the imports a completion asks for.
- No debugger.

## Project panel

A Kotlin button on the tool bar opens a panel with the project's commands and its files (pom.xml, build.gradle, build.gradle.kts, settings.gradle, settings.gradle.kts).
Needs Absinthe's plugin API 1.8.
