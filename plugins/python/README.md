# Python

Python support for Absinthe.

## Requirement

[uv](https://docs.astral.sh/uv/) on the `PATH` (`winget install --id astral-sh.uv -e`, `brew install uv`). uv
downloads basedpyright, ruff, debugpy and pytest the first time each is used, so that first use needs the network and
is slower. The project must be trusted. Restart Absinthe after installing.

## What it does

- Completion, hover, go to definition, rename and type errors (basedpyright).
- Lint, quick fixes and formatting (ruff, configured by your `pyproject.toml` or `ruff.toml`). `Shift+Alt+F` formats;
  format on save is chosen in *Settings*.
- `.py`, `.pyi`, `.pyw`; `#` comments; 4-space indentation; snippets (`ifmain`, `def`, `class`, `dataclass`, `test`…).
- Commands: run the file (`F8`), pytest (project or current file), ruff check, ruff fix.

Run, test and debug use the project's environment through `uv run`. In a project with a `pyproject.toml`, that creates
or syncs `.venv` and `uv.lock`.

## Debugging

Add a configuration to `.absinthe/launch.toml`, then set breakpoints and press `F5`:

```toml
[[configuration]]
name = "Python: main.py"
type = "python"
request = "launch"
program = "${workspaceFolder}/main.py"
```

Other [debugpy options](https://github.com/microsoft/debugpy/wiki/Debug-configuration-settings) (`args`, `env`,
`module`, `justMyCode`…) are passed as written. The program's output shows in the debug console; `input()` cannot be
typed there, so run such a program with `F8`.

## Limits

One language server per project: in a monorepo with a `.venv` per sub-folder, open the sub-folder as the project.

## Project panel

A Python button on the tool bar opens a panel with the project's commands and its files (pyproject.toml, requirements.txt, uv.lock).
Needs Absinthe's plugin API 1.8.

## Requirements

Absinthe downloads `uv` itself, after asking: nothing to install. basedpyright, ruff and debugpy are run through it. The project must be trusted. Restart Absinthe after installing.
