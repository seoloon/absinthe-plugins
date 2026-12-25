# Zig

Zig support for Absinthe.

## Requirements

1. [Zig](https://ziglang.org/download/) on the `PATH` (`winget install --id zig.zig -e`, `brew install zig`).
2. [zls](https://github.com/zigtools/zls), **of the same version as Zig** (`winget install --id zigtools.zls -e`,
   `brew install zls`).

The project must be trusted. Restart Absinthe after installing.

## What it does

- Completion, hover, go to definition, rename, diagnostics and formatting (zls).
- `.zig`, `.zon`; `//` comments; snippets (`main`, `fn`, `struct`, `test`…).
- Commands: run, test or format the current file, `zig build`, `zig build run`, `zig build test`.

## Limits

- No debugging configuration: build, then debug the binary with the IDE's `lldb`.

## Project panel

A Zig button on the tool bar opens a panel with the project's commands and its files (build.zig, build.zig.zon).
Needs Absinthe's plugin API 1.8.
