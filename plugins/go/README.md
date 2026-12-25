# Go

Go support for Absinthe.

## Requirements

1. [Go](https://go.dev/dl/) on the `PATH` (`winget install --id GoLang.Go -e`, `brew install go`).
2. The language server and the debugger, once: run **Go: install or update gopls** and
   **Go: install or update Delve (dlv)** from the command palette, then restart
   Absinthe so that the server starts.

`go install` puts them in `$(go env GOPATH)/bin`, which must be on the `PATH` (the Windows installer adds it; on
macOS and Linux add it yourself). The project must be trusted. Restart Absinthe after installing.

## What it does

- Completion, hover, go to definition, rename and type errors (gopls).
- Lint (staticcheck analyses), quick fixes and formatting (gofmt, through gopls). `Shift+Alt+F` formats; format on
  save is chosen in *Settings*.
- `.go`; `//` comments; tab indentation; snippets (`pkgmain`, `func`, `iferr`, `forr`, `test`, `ttest`…).
- Commands: run the project (`F4`) or the current file, tests (plain or verbose with coverage), `go vet`, `go fmt`,
  `go mod tidy`.

## Debugging

Add a configuration to `.absinthe/launch.toml`, then set breakpoints and press `F5`:

```toml
[[configuration]]
name = "Go: main package"
type = "go"
request = "launch"
mode = "debug"
program = "${workspaceFolder}"
outputMode = "remote"
```

`outputMode = "remote"` shows the program's output in the debug console. To debug tests, use `mode = "test"` and set
`program` to the package's folder. Other
[Delve options](https://github.com/go-delve/delve/blob/master/Documentation/api/dap/README.md) (`args`, `env`,
`buildFlags`…) are passed as written. The program cannot read the keyboard there: run it with `F4`.

## Limits

- **Run the current file** works for a single-file program; a package of several files is run with **Run the project**,
  which needs `main` at the project root.
- `go.mod` and `go.work` are not highlighted or completed.

## Project panel

A Go button on the tool bar opens a panel with the project's commands and its files (go.mod, go.work).
Needs Absinthe's plugin API 1.8.
