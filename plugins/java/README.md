# Java

Java support for Absinthe.

## Requirements

1. [Node.js](https://nodejs.org/) on the `PATH`.
2. A JDK 25 or later, on `JAVA_HOME` or the `PATH` (`winget install -e --id Microsoft.OpenJDK.25`).
3. [Eclipse JDT LS](https://download.eclipse.org/jdtls/snapshots/) unpacked into `~/.absinthe/jdtls` (or `JDTLS_HOME`).

The project must be trusted. Restart Absinthe after installing. The first opening of a project takes a while (import and indexing).

## What it does

- Completion, hover, go to definition, references, rename, diagnostics and formatting (Eclipse JDT LS), in Maven and Gradle projects or on loose files.
- Snippets (`main`, `record`, `sout`, `stream`, `test`…).
- Commands: run the current file (`java File.java`), build and test the project (the wrapper first, else `gradle` or `mvn`).

## Limits

- Absinthe does not add the imports a completion asks for: use the quick fix on the unresolved name.
- Completions insert the name without argument placeholders.
- No debugger. Build and test look for the project at the root of the workspace.

## Project panel

A Java button on the tool bar opens a panel with the project's commands and its files (pom.xml, build.gradle, build.gradle.kts, settings.gradle, settings.gradle.kts).
Needs Absinthe's plugin API 1.8.
