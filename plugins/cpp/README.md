# C / C++

C and C++ support for Absinthe.

## Requirements

[LLVM](https://llvm.org/) (`clangd`, `clang-format`), [CMake](https://cmake.org/) and
[Ninja](https://ninja-build.org/) on the `PATH`, with a compiler:

- Windows: `winget install LLVM.LLVM Kitware.CMake Ninja-build.Ninja`, plus the Visual Studio Build Tools (C++).
  The LLVM installer does not add itself to the `PATH`: add `C:\Program Files\LLVM\bin` yourself.
- macOS: `brew install llvm cmake ninja`, then add `$(brew --prefix llvm)/bin` to the `PATH`.
- Linux: `apt install clangd clang-format cmake ninja-build g++`.

Restart Absinthe after installing. The project must be trusted.

## What it does

- Completion, hover, go to definition, rename, errors, clang-tidy checks and formatting (clangd, configured by your
  `.clangd`, `.clang-tidy` and `.clang-format`). `Shift+Alt+F` formats.
- `.c` is C; `.h`, `.cpp`, `.cc`, `.cxx`, `.hpp` and the module files are C++. `//` comments, 4-space indentation,
  snippets.
- Commands: configure, build (`Ctrl+F8`), rebuild, CTest, clang-format.

**Configure** first: it writes `build/compile_commands.json`, which clangd needs to find headers and compile
options. It assumes a `CMakeLists.txt` at the project root.

## Debugging

Install the debugger once in *Settings › Modules › codelldb*. Build, then add a configuration to
`.absinthe/launch.toml`, set breakpoints and press `F5` (`Ctrl+F5` runs without debugging):

```toml
[[configuration]]
name = "C++: app"
type = "lldb"
request = "launch"
program = "${workspaceFolder}/build/app.exe"
cwd = "${workspaceFolder}"
terminal = "console"
```

Without `.exe` on macOS and Linux. On Windows, LLDB reads programs built with Microsoft's compiler less completely
than Clang or GCC ones (some standard library types show as raw fields).

## Limits

- Without CMake, give clangd the compile options in a `compile_flags.txt` at the project root.
- The Visual Studio CMake generator writes no `compile_commands.json`: hence Ninja. On Windows, configure from a
  shell where your compiler is found (a *Developer PowerShell* for MSVC).

## Project panel

A C/C++ button on the tool bar opens a panel with the project's commands and its files (CMakeLists.txt, CMakePresets.json).
Needs Absinthe's plugin API 1.8.
