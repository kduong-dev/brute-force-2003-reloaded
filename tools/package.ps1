<#
.SYNOPSIS
    Builds Brute Force Reloaded's release exe and packs the zip a player downloads (#765).

.DESCRIPTION
    Builds bf_play with cargo's release profile (viewer/Cargo.toml: optimised, stripped, thin LTO; no
    console window and no icon in a release build) and writes BruteForceReloaded-v<version>-windows-x64.zip,
    a BruteForceReloaded folder holding exactly these files and nothing of the game's:

        BruteForceReloaded.exe   bf_play.exe, named for the project (the product owner's naming, #44)
        README.txt               the player's README (tools/package/README.txt)
        LICENSE.txt              the project's licence (LICENSE)
        CHANGELOG.md             the release notes (CHANGELOG.md)

    It checks that the exe is a Windows program (no console window) and that the zip holds those four
    files and no others, then prints them, the zip's size and its SHA-256, and writes the zip's path as
    its output. viewer/docs/release.md has the details.

    Run it from anywhere; cargo's own settings apply (CARGO_TARGET_DIR, the .cargo\config.toml files).
    A path with a space in it breaks the GNU toolchain's dlltool, so on this project's machines the
    target folder is outside the repository (README.md, "Building").

.PARAMETER OutDir
    The folder the zip is written to, made if it isn't there. Default: `package` in cargo's target
    folder, outside the repository.

.PARAMETER Target
    A Windows x64 target for cargo's --target: x86_64-pc-windows-msvc (the release workflow's, whose C
    runtime is linked statically: .cargo\config.toml) or x86_64-pc-windows-gnu. Default: the toolchain's
    own.

.EXAMPLE
    powershell -ExecutionPolicy Bypass -File tools\package.ps1 -OutDir C:\Temp\reloaded
#>
[CmdletBinding()]
param(
    [string]$OutDir,
    [string]$Target
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

# The zip's folder, and the exe's name in it: the project's.
$Name = 'BruteForceReloaded'
$Repo = Split-Path -Parent $PSScriptRoot
$Manifest = Join-Path $Repo 'viewer\Cargo.toml'

if ($Target -and $Target -notmatch '^x86_64-pc-windows-') {
    throw "package.ps1 makes the Windows x64 zip, and $Target isn't a Windows x64 target"
}

# The version (viewer/Cargo.toml's) and cargo's target folder, as cargo itself has them.
$meta = & cargo metadata --format-version 1 --no-deps --manifest-path $Manifest | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { throw "cargo metadata failed with $LASTEXITCODE" }
$Version = @($meta.packages | Where-Object { $_.name -eq 'bf_viewer' })[0].version
if (-not $OutDir) { $OutDir = Join-Path $meta.target_directory 'package' }

# The zip's other files, by their name in it, checked before the build (a missing one stops it here).
$Files = [ordered]@{
    'README.txt'   = Join-Path $Repo 'tools\package\README.txt'
    'LICENSE.txt'  = Join-Path $Repo 'LICENSE'
    'CHANGELOG.md' = Join-Path $Repo 'CHANGELOG.md'
}
foreach ($source in $Files.Values) {
    if (-not (Test-Path -LiteralPath $source -PathType Leaf)) { throw "$source isn't there, and the zip needs it" }
}

# The release build. cargo's JSON messages name the exe it made; its progress and warnings go to the
# console as usual.
Write-Host "Building bf_play v$Version (release) ..."
$cargoArgs = @('build', '--release', '--locked', '--bin', 'bf_play', '--manifest-path', $Manifest,
               '--message-format', 'json-render-diagnostics')
if ($Target) { $cargoArgs += @('--target', $Target) }
$Exe = & cargo @cargoArgs | ForEach-Object {
    if ($_ -like '*"reason":"compiler-artifact"*' -and $_ -like '*"name":"bf_play"*') {
        $message = $_ | ConvertFrom-Json
        if ($message.executable) { $message.executable }
    }
} | Select-Object -Last 1
if ($LASTEXITCODE -ne 0) { throw "cargo build failed with $LASTEXITCODE" }
if (-not $Exe) { throw "cargo didn't name bf_play's exe" }

# A Windows program, not a console one: the PE optional header's Subsystem (at e_lfanew + 0x5C) is 2,
# IMAGE_SUBSYSTEM_WINDOWS_GUI (play.rs `windows_subsystem` in a release build).
$stream = [System.IO.File]::OpenRead($Exe)
try {
    $head = New-Object byte[] 4096
    [void]$stream.Read($head, 0, $head.Length)
} finally {
    $stream.Dispose()
}
$subsystem = [BitConverter]::ToUInt16($head, [BitConverter]::ToInt32($head, 0x3C) + 0x5C)
if ($subsystem -ne 2) { throw "$Exe is a console program (subsystem $subsystem), not a Windows one: not a release build?" }

# The zip: each file as BruteForceReloaded/<name>, its entries named with forward slashes (Windows
# PowerShell's Compress-Archive writes backslashes, which other unzippers take as part of the name).
Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$Zip = Join-Path (Resolve-Path -LiteralPath $OutDir).Path "$Name-v$Version-windows-x64.zip"
if (Test-Path -LiteralPath $Zip) { Remove-Item -LiteralPath $Zip -Force }
$entries = [ordered]@{ "$Name.exe" = $Exe }
foreach ($key in $Files.Keys) { $entries[$key] = $Files[$key] }
$archive = [System.IO.Compression.ZipFile]::Open($Zip, [System.IO.Compression.ZipArchiveMode]::Create)
try {
    foreach ($key in $entries.Keys) {
        [void][System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile($archive, $entries[$key], "$Name/$key",
            [System.IO.Compression.CompressionLevel]::Optimal)
    }
} finally {
    $archive.Dispose()
}

# The check: the zip holds exactly the listed files, read back from it.
$want = @($entries.Keys | ForEach-Object { "$Name/$_" })
$archive = [System.IO.Compression.ZipFile]::OpenRead($Zip)
try {
    $got = @($archive.Entries | ForEach-Object { $_.FullName })
    if ($got.Count -ne $want.Count -or @(Compare-Object $want $got).Count -ne 0) {
        throw "the zip holds $($got -join ', ') where it should hold $($want -join ', ')"
    }
    Write-Host "Packed ${Zip}:"
    foreach ($entry in $archive.Entries) {
        Write-Host ('  {0,13:N0}  {1}' -f $entry.Length, $entry.FullName)
    }
} finally {
    $archive.Dispose()
}
$size = (Get-Item -LiteralPath $Zip).Length
$sha = (Get-FileHash -LiteralPath $Zip -Algorithm SHA256).Hash.ToLowerInvariant()
Write-Host ('  {0:N0} bytes ({1:N1} MB), SHA-256 {2}' -f $size, ($size / 1MB), $sha)
Write-Output $Zip
