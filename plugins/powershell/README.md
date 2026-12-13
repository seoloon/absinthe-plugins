# PowerShell

PowerShell support for Absinthe.

## Requirements

1. [PowerShell 7](https://github.com/PowerShell/PowerShell) (`pwsh`) on the `PATH`
   (`winget install -e --id Microsoft.PowerShell`, `brew install powershell`).
2. [PowerShell Editor Services](https://github.com/PowerShell/PowerShellEditorServices/releases/latest), its
   `PowerShellEditorServices.zip` unzipped into `~/.absinthe/powershell-editor-services` (or any folder named by the
   `PSES_BUNDLE_PATH` environment variable). In `pwsh`:

   ```powershell
   $zip = Join-Path ([IO.Path]::GetTempPath()) 'pses.zip'
   Invoke-WebRequest https://github.com/PowerShell/PowerShellEditorServices/releases/latest/download/PowerShellEditorServices.zip -OutFile $zip
   Expand-Archive $zip (Join-Path $HOME '.absinthe/powershell-editor-services')
   ```

3. To run tests, Pester 5 or later: `Install-Module Pester -Scope CurrentUser -Force -SkipPublisherCheck`.

The project must be trusted. Restart Absinthe after installing.

## What it does

- Completion, hover, go to definition, references and rename (PowerShell Editor Services).
- Diagnostics, quick fixes and formatting (PSScriptAnalyzer, shipped in the same zip).
- `.ps1`, `.psm1`, `.psd1`; `#` comments; snippets (`pwsh`, `advfn`, `help`, `try`, `splat`, `describe`…).
- Commands: run the script, analyze the file, run its Pester tests.

## Limits

- No debugger.
- Windows PowerShell 5.1 is not used; `#Requires -Version 5.1` scripts are still analyzed by PowerShell 7.
- A `PSScriptAnalyzerSettings.psd1` is not read by the server unless named in its settings.
