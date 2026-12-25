# C#

C# support for Absinthe.

## Requirements

1. The [.NET SDK](https://dotnet.microsoft.com/download) on the `PATH` (`winget install --id Microsoft.DotNet.SDK.10 -e`).
2. The language server [csharp-ls](https://github.com/razzmatazz/csharp-language-server), once. Its version must
   match your SDK: run **C#: install csharp-ls (.NET 8 SDK)** or **(.NET 10 SDK)** from the command palette. With
   another SDK: `dotnet tool update -g csharp-ls --version 0.20.0` (.NET 9), or without `--version` (the latest
   needs .NET 11). `dotnet --list-sdks` shows yours.
3. For debugging only: [netcoredbg](https://github.com/Samsung/netcoredbg/releases), unzipped, its folder on the
   `PATH`.

Restart Absinthe after installing. The project must be trusted.

## What it does

- Completion, hover, go to definition, rename, errors and formatting (csharp-ls). `Shift+Alt+F` formats; format on
  save is chosen in *Settings*.
- `.cs`, `.csx`; `//` comments; 4-space indentation; snippets (`ns`, `class`, `ctor`, `prop`, `cw`, `fact`…).
- Commands: run (`Shift+F8`), build, test, `dotnet format` (whole project), restore. In a solution, right-click a
  `.csproj` › **C#: run this project**.

## Debugging

Build first (**C#: build**), add a configuration to `.absinthe/launch.toml`, set breakpoints and press `F5`:

```toml
[[configuration]]
name = "C#: app"
type = "coreclr"
request = "launch"
program = "${workspaceFolder}/bin/Debug/net8.0/app.dll"
cwd = "${workspaceFolder}"
```

## Limits

- csharp-ls is not the server of Microsoft's VS Code extension, and Microsoft's debugger (`vsdbg`) is only licensed
  for Microsoft products.
- **Run the project** needs a single `.csproj` in the root folder. Build and test also take a solution.
- Errors of a file opened while the project is still loading show at the first edit.
- Debugging does not build: build again after a change.

## Project panel

A C# button on the tool bar opens a panel with the project's commands and its files (.sln, .slnx, .csproj).
Needs Absinthe's plugin API 1.8.
