# Shell

Shell (`sh`, `bash`) support for Absinthe, with colouring and snippets for `zsh`.

## Requirements

1. [Node.js](https://nodejs.org/) on the `PATH`.
2. The language server and its two tools:

   ```sh
   npm install -g bash-language-server
   winget install -e --id koalaman.shellcheck    # macOS: brew install shellcheck
   winget install -e --id mvdan.shfmt            # macOS: brew install shfmt
   ```

3. To run scripts on Windows, [Git for Windows](https://git-scm.com/): its `bash` is used, not WSL's.

The project must be trusted. Restart Absinthe after installing.

## What it does

- Completion, hover, go to definition, references and rename (bash-language-server).
- Diagnostics and quick fixes (ShellCheck), formatting (shfmt).
- `.sh`, `.bash`, `.zsh`; `#` comments; snippets (`bash`, `fn`, `if`, `forf`, `wr`, `getopts`, `trap`…).
- Commands: run the script, check its syntax (`bash -n`), run ShellCheck.

## Limits

- `zsh` has no language server nor commands: none of these tools parses it.
- Files without an extension (`.bashrc`, a script known by its `#!` line only) are not recognised by the server.
