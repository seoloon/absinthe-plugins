# Publishes every plugin and theme whose version is not in index.json yet, asking for the signing password once.
# Nothing reaches GitHub before the index is signed. After a failure, run it again.
#   .\publish-all.ps1            build, pack, sign, release, commit, push
#   .\publish-all.ps1 -DryRun    build and pack only: no password, no network, nothing changed
[CmdletBinding()]
param(
    [switch] $DryRun,
    [string] $AbsintheRepo = 'D:\DEV\AbsintheIDE',
    [string] $KeyPath = 'D:\DEV\_release-keys\absinthe-plugins.key',
    [string] $Repository = 'seoloon/absinthe-plugins',
    [string] $BuildRoot = 'D:\DEV\_build'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Assert-Ok([string] $What) { if ($LASTEXITCODE -ne 0) { throw "$What failed." } }
# Whether a command succeeds, quietly. Windows PowerShell 5.1 would stop on a redirected error output.
function Test-Quiet([scriptblock] $Command) { $ErrorActionPreference = 'Continue'; & $Command 2>&1 | Out-Null; $LASTEXITCODE -eq 0 }

Push-Location $PSScriptRoot
$previousTarget = $env:CARGO_TARGET_DIR
$restore = $false
try {
    if (git status --porcelain --untracked-files=no) { throw 'Commit or discard your changes first: this script commits what it builds.' }
    if ((git rev-parse --abbrev-ref HEAD) -ne 'main') { throw 'Be on main.' }

    $index = Get-Content -Raw -Encoding UTF8 index.json | ConvertFrom-Json
    $todo = foreach ($toml in Get-ChildItem plugins\*\absinthe-plugin.toml, themes\*\absinthe-plugin.toml) {
        $text = Get-Content -Raw -Encoding UTF8 $toml
        $id = [regex]::Match($text, '(?m)^\s*id\s*=\s*"([^"]+)"').Groups[1].Value
        $version = [regex]::Match($text, '(?m)^\s*version\s*=\s*"([^"]+)"').Groups[1].Value
        if (-not $id -or -not $version) { throw "id or version missing: $toml" }
        $published = @($index.plugins | Where-Object id -EQ $id | ForEach-Object { $_.versions.version })
        if ($version -notin $published) {
            [pscustomobject]@{
                Id = $id; Version = $version; Dir = $toml.DirectoryName
                Wasm = [regex]::Match($text, '(?m)^\s*wasm\s*=\s*"([^"]+)"').Groups[1].Value
                Package = Join-Path $BuildRoot "absinthe-publish\$id-$version.absplugin"
            }
        }
    }
    $todo = @($todo)
    if (-not $todo) { Write-Host 'Everything is already published.'; return }
    Write-Host "To publish ($($todo.Count)):"
    $todo | ForEach-Object { Write-Host "  $($_.Id) $($_.Version)" }
    if (-not $DryRun) {
        $key = (Resolve-Path -LiteralPath $KeyPath).Path
        if (-not (Test-Quiet { gh auth status })) { throw 'Not signed in to GitHub: run gh auth login.' }
    }

    $env:CARGO_TARGET_DIR = Join-Path $BuildRoot 'absinthe'
    cargo build --manifest-path "$AbsintheRepo\Cargo.toml" --offline -q -p absinthe-plugins --bin absinthe-plugin
    Assert-Ok 'Building absinthe-plugin'
    $tool = Join-Path $env:CARGO_TARGET_DIR 'debug\absinthe-plugin.exe'

    # One shared folder for the components: they have the same dependencies.
    $env:CARGO_TARGET_DIR = Join-Path $BuildRoot 'absinthe-gallery'
    New-Item -ItemType Directory -Force (Join-Path $BuildRoot 'absinthe-publish') | Out-Null
    $restore = $true
    foreach ($p in $todo) {
        Write-Host "Building $($p.Id) $($p.Version)"
        $cargoToml = Join-Path $p.Dir 'Cargo.toml'
        if ($p.Wasm -and (Test-Path $cargoToml)) {
            $metadata = cargo metadata --manifest-path $cargoToml --offline --no-deps --format-version 1 | ConvertFrom-Json
            Assert-Ok "cargo metadata ($($p.Id))"
            $name = @($metadata.packages[0].targets | Where-Object { $_.kind -contains 'cdylib' })[0].name
            cargo build --manifest-path $cargoToml --offline -q --release --target wasm32-wasip2
            Assert-Ok "Building $($p.Id)"
            Copy-Item "$env:CARGO_TARGET_DIR\wasm32-wasip2\release\$($name -replace '-', '_').wasm" (Join-Path $p.Dir $p.Wasm) -Force
        }
        & $tool pack $p.Dir $p.Package | Out-Null
        Assert-Ok "Packing $($p.Id)"
    }
    if ($DryRun) { Write-Host "Dry run: $($todo.Count) packages built. Nothing signed or published."; return }

    foreach ($p in $todo) {
        $file = Split-Path $p.Package -Leaf
        & $tool index add index.json $p.Package "https://github.com/$Repository/releases/download/$($p.Id)-$($p.Version)/$file"
        Assert-Ok "Adding $($p.Id) to the index"
    }

    Write-Host "`nSigning the index (the only time the password is asked):"
    for ($try = 1; ; $try++) {
        & $tool index sign index.json $key
        if ($LASTEXITCODE -eq 0) { break }
        if ($try -eq 3) { throw 'Index signing failed: nothing was published.' }
    }

    foreach ($p in $todo) {
        $tag = "$($p.Id)-$($p.Version)"
        if (Test-Quiet { gh release view $tag --repo $Repository }) { gh release upload $tag $p.Package --repo $Repository --clobber }
        else { gh release create $tag $p.Package --repo $Repository --title $tag --notes "Absinthe plugin $($p.Id) $($p.Version)" }
        Assert-Ok "GitHub release $tag"
    }

    git add -u
    git add -- index.json index.json.minisig
    git commit -q -m "publish: $($todo.Count) extensions"
    Assert-Ok 'Commit'
    $restore = $false
    git push origin main
    Assert-Ok 'Push (the commit is made: run git push again)'
    $todo | ForEach-Object { Remove-Item $_.Package -Force }
    Write-Host "Published $($todo.Count) extensions."
}
finally {
    # The tree was clean at the start, so this only undoes what the script itself changed.
    if ($restore) { git checkout -q -- . }
    $env:CARGO_TARGET_DIR = $previousTarget
    Pop-Location
}
