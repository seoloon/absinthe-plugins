[CmdletBinding()]
param(
    [Parameter(Mandatory = $true, Position = 0)]
    [string] $PluginPath,

    [string] $AbsintheRepo = 'D:\DEV\AbsintheIDE',
    [string] $KeyPath = 'D:\DEV\_release-keys\absinthe-plugins.key',
    [string] $Repository = 'seoloon/absinthe-plugins'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$repoRoot = (Resolve-Path -LiteralPath $PSScriptRoot).Path
$plugin = (Resolve-Path -LiteralPath $PluginPath).Path
$manifestPath = Join-Path $plugin 'absinthe-plugin.toml'
$key = (Resolve-Path -LiteralPath $KeyPath).Path

if (-not (Test-Path -LiteralPath $manifestPath -PathType Leaf)) {
    throw "Plugin manifest not found: $manifestPath"
}
if (-not (Test-Path -LiteralPath (Join-Path $AbsintheRepo 'Cargo.toml') -PathType Leaf)) {
    throw "Absinthe repository not found: $AbsintheRepo"
}

$manifest = Get-Content -Raw -LiteralPath $manifestPath
$id = [regex]::Match($manifest, '(?m)^\s*id\s*=\s*"([^"]+)"').Groups[1].Value
$version = [regex]::Match($manifest, '(?m)^\s*version\s*=\s*"([^"]+)"').Groups[1].Value
if ([string]::IsNullOrWhiteSpace($id) -or [string]::IsNullOrWhiteSpace($version)) {
    throw 'The plugin manifest must define id and version.'
}

$packageName = "$id-$version.absplugin"
$package = Join-Path $repoRoot $packageName
$tag = "$id-$version"
$assetUrl = "https://github.com/$Repository/releases/download/$tag/$packageName"

Push-Location $repoRoot
try {
    & cargo run --manifest-path (Join-Path $AbsintheRepo 'Cargo.toml') --offline -p absinthe-plugins --bin absinthe-plugin -- pack $plugin $package
    if ($LASTEXITCODE -ne 0) { throw 'Plugin packaging failed.' }

    & gh release create $tag $package --repo $Repository --title $tag --notes "Absinthe plugin $id $version"
    if ($LASTEXITCODE -ne 0) { throw 'GitHub release creation failed.' }

    & cargo run --manifest-path (Join-Path $AbsintheRepo 'Cargo.toml') --offline -p absinthe-plugins --bin absinthe-plugin -- index add index.json $package $assetUrl
    if ($LASTEXITCODE -ne 0) { throw 'Index update failed.' }

    & cargo run --manifest-path (Join-Path $AbsintheRepo 'Cargo.toml') --offline -p absinthe-plugins --bin absinthe-plugin -- index sign index.json $key
    if ($LASTEXITCODE -ne 0) { throw 'Index signing failed.' }

    & git add -- index.json index.json.minisig
    & git commit -m "publish($id): $version"
    if ($LASTEXITCODE -ne 0) { throw 'Index commit failed.' }

    Write-Output "Published $id $version. Review and push the index commit when ready."
}
finally {
    if (Test-Path -LiteralPath $package -PathType Leaf) {
        Remove-Item -LiteralPath $package -Force
    }
    Pop-Location
}
