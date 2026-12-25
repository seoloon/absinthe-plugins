# Swift and SwiftUI for Absinthe

One plugin covers both Swift and SwiftUI. SwiftUI is Apple's UI framework, written in Swift, so SwiftUI source files use the same language support as every other `.swift` file.

## Features

- Swift syntax highlighting, `//` comments, four-space indentation, and a Swift file icon.
- SourceKit-LSP completion, hover, go to definition, references, rename, diagnostics, quick fixes, inlay hints, and formatting.
- Swift and SwiftUI snippets for views, state, forms, lists, navigation, previews, app entry points, protocols, enums, async code, and tests.
- Swift Package Manager commands to build, build for release, test, run, resolve dependencies, and clean build output. Build, test, and run are also available from the Swift editor menu.
- LLDB DAP debugging for Swift executables.

## Requirements

Install a Swift toolchain and make `swift` and `sourcekit-lsp` available on `PATH`. For debugging, use Swift 6 or later and make `lldb-dap` available on `PATH`; on macOS, `xcrun -f lldb-dap` locates the adapter. SourceKit-LSP and LLDB DAP are included with the Swift toolchain. SwiftUI app builds need Xcode and its platform SDKs on macOS.

Open a Swift file inside a project containing `Package.swift` or a Git checkout for language-server features. Trust the project in Absinthe when prompted so the server, debugger, and package commands can run.

## Package commands

Use the command palette or the Swift editor menu for **Build package**, **Test package**, and **Run package**. The other package commands are available from the command palette. These commands use the current project root and target Swift Package Manager projects containing `Package.swift`.

## Debugging

Build the executable first, then add a configuration to `.absinthe/launch.toml` in the project:

```toml
[[configuration]]
name = "Debug my Swift executable"
type = "swift"
request = "launch"
program = "${workspaceFolder}/.build/debug/my-executable"
cwd = "${workspaceFolder}"
```

Replace `my-executable` with the executable product name from your package. Absinthe asks you to approve the launch configuration before the first run and whenever it changes.

## Project panel

A Swift button on the tool bar opens a panel with the project's commands and its files (Package.swift).
Needs Absinthe's plugin API 1.8.
