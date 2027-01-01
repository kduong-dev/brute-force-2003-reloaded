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
        THIRD-PARTY-NOTICES.txt  the licences of the crates, the code Bevy carries from other projects,
                                 the font and the runtime in the exe (#817), made here by cargo-about
                                 from Cargo.lock for the target it builds

    Before the build it writes the notices (cargo-about 0.9.3, tools/package/about.toml and the templates
    in tools/package/notices), and stops on a licence about.toml doesn't accept or on any warning. It
    checks that the exe is a Windows program (no console window), that its manifest asks for Windows'
    segment heap (#1058), that it imports none of the C runtime's or MinGW's DLLs (which a fresh Windows
    doesn't have), and that the zip holds those five files and no others, then prints them, the zip's
    size and its SHA-256, and writes the zip's path as its output.
    viewer/docs/release.md has the details.

    It can be started from any folder: it runs cargo in viewer\, because cargo reads its
    .cargo\config.toml files from the folder it starts in and the ones above it, not from
    --manifest-path. From viewer\ that is viewer\.cargo\config.toml (each machine's own, git-ignored:
    the target folder) and the repository's .cargo\config.toml (the MSVC target's static C runtime).
    CARGO_TARGET_DIR, when set, still names the target folder. A path with a space in it breaks the GNU
    toolchain's dlltool, so on this project's machines the target folder is outside the repository
    (viewer/docs/building.md, "The toolchain").

.PARAMETER OutDir
    The folder the zip is written to, made if it isn't there; a relative path is taken from the folder
    the script was started in. Default: `package` in cargo's target folder, outside the repository.

.PARAMETER Target
    A Windows x64 target for cargo's --target: x86_64-pc-windows-msvc (the release workflow's, whose C
    runtime is linked statically: .cargo\config.toml) or x86_64-pc-windows-gnu. Default: the toolchain's
    own (rustc's host). It also names the notices' template (tools/package/notices/<target>.hbs).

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

# The zip's folder, and the exe's name in it: the project's. Read-only, as PowerShell's names ignore case:
# a $name anywhere below would be this one.
Set-Variable -Name Name -Value 'BruteForceReloaded' -Option ReadOnly
$Repo = Split-Path -Parent $PSScriptRoot
$Viewer = Join-Path $Repo 'viewer'
$Manifest = Join-Path $Viewer 'Cargo.toml'

if ($Target -and $Target -notmatch '^x86_64-pc-windows-') {
    throw "package.ps1 makes the Windows x64 zip, and $Target isn't a Windows x64 target"
}

# -OutDir as the caller meant it: from the folder the script was started in, before it moves to viewer\.
if ($OutDir) { $OutDir = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutDir) }

# The zip's other files, by their name in it, checked before the build (a missing one stops it here).
$Files = [ordered]@{
    'README.txt'   = Join-Path $Repo 'tools\package\README.txt'
    'LICENSE.txt'  = Join-Path $Repo 'LICENSE'
    'CHANGELOG.md' = Join-Path $Repo 'CHANGELOG.md'
}
foreach ($source in $Files.Values) {
    if (-not (Test-Path -LiteralPath $source -PathType Leaf)) { throw "$source isn't there, and the zip needs it" }
}

# The third-party notices' tools (#817, viewer/docs/release.md "The third-party notices"): cargo-about at
# this version (the template data and the licence scan are its own, so another version can write another
# file), its settings (the accepted licences, the clarifications) and its templates, one per target.
Set-Variable -Name AboutVersion -Value '0.9.3' -Option ReadOnly
$AboutConfig = Join-Path $Repo 'tools\package\about.toml'
$Templates = Join-Path $Repo 'tools\package\notices'
if (-not (Test-Path -LiteralPath $AboutConfig -PathType Leaf)) { throw "$AboutConfig isn't there, and the notices need it" }

# Runs a program and returns what it wrote to its output and its error stream, as lines of text, with its
# exit code in $LASTEXITCODE. The error preference is relaxed in here: Windows PowerShell 5.1 makes each
# line a program writes to a redirected error stream an error record, which 'Stop' would throw on. Such a
# record's line is its exception's message: as text, a blank line's record reads as the exception's type
# name ("System.Management.Automation.RemoteException"), which would land in the error message below.
function Invoke-Program([string]$Program, [string[]]$Arguments) {
    $ErrorActionPreference = 'Continue'
    & $Program @Arguments 2>&1 | ForEach-Object {
        if ($_ -is [System.Management.Automation.ErrorRecord]) { $_.Exception.Message } else { "$_" }
    }
}

# cargo runs in viewer\, whichever folder this was started in (the help above): its config files are
# found from there.
Push-Location -LiteralPath $Viewer
try {
    # The version (viewer/Cargo.toml's) and cargo's target folder, as cargo itself has them.
    $meta = & cargo metadata --format-version 1 --no-deps --manifest-path $Manifest | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) { throw "cargo metadata failed with $LASTEXITCODE" }
    $Version = @($meta.packages | Where-Object { $_.name -eq 'bf_viewer' })[0].version
    Write-Host "cargo's target folder: $($meta.target_directory)"
    if (-not $OutDir) { $OutDir = Join-Path $meta.target_directory 'package' }

    # The target this build is for: -Target, or else the toolchain's own (rustc's host, which cargo builds
    # for when it isn't told another). It names the notices' template.
    $Triple = $Target
    if (-not $Triple) {
        $Triple = @(& rustc -vV | Where-Object { $_ -like 'host: *' }) -replace '^host: ', '' | Select-Object -First 1
        if ($LASTEXITCODE -ne 0 -or -not $Triple) { throw "rustc -vV didn't name the toolchain's host" }
    }
    $template = Join-Path $Templates "$Triple.hbs"
    if (-not (Test-Path -LiteralPath $template -PathType Leaf)) {
        throw "tools\package\notices has no $Triple.hbs: package.ps1 makes the Windows x64 zip, for x86_64-pc-windows-msvc or -gnu"
    }

    # The third-party notices (#817), before the build, so that a licence problem stops the script in a
    # minute rather than after the build: cargo-about reads Cargo.lock's crates for this target (cargo
    # metadata, which may download the other platforms' crates the first time), the licence files in their
    # sources, and about.toml. --locked: Cargo.lock as committed; --fail: a crate whose licence can't be
    # read is an error. It writes to standard error only to warn or fail (a licence about.toml doesn't
    # accept, a clarification whose file changed, a crate named there that isn't in the build), and any of
    # those stops the package: the notices would be missing a crate's terms.
    $Notices = Join-Path $meta.target_directory 'THIRD-PARTY-NOTICES.txt'
    # cargo-about writes into the target folder, which a fresh checkout (the release workflow's) doesn't
    # have yet: the notices are written before anything is built.
    New-Item -ItemType Directory -Force -Path $meta.target_directory | Out-Null
    $aboutSays = @(Invoke-Program 'cargo' @('about', '--version'))
    if ($LASTEXITCODE -ne 0) {
        throw "cargo-about isn't installed; the notices need it: cargo install cargo-about --locked --features cli --version $AboutVersion"
    }
    if ($aboutSays -notcontains "cargo-about $AboutVersion") {
        throw "this is $($aboutSays -join ' '), and the notices are made with cargo-about $($AboutVersion): cargo install cargo-about --locked --features cli --version $AboutVersion --force"
    }
    Write-Host "Writing the third-party notices for $Triple (cargo-about $AboutVersion) ..."
    if (Test-Path -LiteralPath $Notices) { Remove-Item -LiteralPath $Notices -Force }
    $aboutSays = @(Invoke-Program 'cargo' @('about', '--color', 'never', 'generate', '--locked', '--fail',
                                            '-c', $AboutConfig, '-m', $Manifest, '--target', $Triple,
                                            '-n', $Triple, '-o', $Notices, $Templates))
    $aboutExit = $LASTEXITCODE
    # Its log lines carry ANSI colour codes whatever --color says (the codes are cargo-about's logger's own).
    $aboutSays = @($aboutSays | ForEach-Object { $_ -replace "$([char]27)\[[0-9;]*m", '' } | Where-Object { $_.Trim() })
    if ($aboutExit -ne 0 -or $aboutSays.Count -or -not (Test-Path -LiteralPath $Notices -PathType Leaf)) {
        throw ("cargo about failed (exit $aboutExit) or warned, and the zip needs complete notices " +
               "(tools/package/about.toml; viewer/docs/release.md, `"The third-party notices`"):`n" + ($aboutSays -join "`n"))
    }
    # Windows line ends throughout, as the zip's other text files have (the templates' and the crates'
    # licence files' differ), in UTF-8 without a byte-order mark, as cargo-about wrote it.
    $text = [System.IO.File]::ReadAllText($Notices, [System.Text.Encoding]::UTF8) -replace "`r?`n", "`r`n"
    [System.IO.File]::WriteAllText($Notices, $text, (New-Object System.Text.UTF8Encoding $false))
    $crates = [regex]::Match($text, '(?s)\r\n1\. The crates\r\n.*?\r\n2\. The licence texts\r\n').Value
    Write-Host ("  {0}: {1:N0} bytes, {2} crates" -f $Notices, (Get-Item -LiteralPath $Notices).Length,
                [regex]::Matches($crates, '(?m)^  \S+ \S+: ').Count)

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
} finally {
    Pop-Location
}

# The notices are for the target the exe was built for. cargo puts an exe built for a target it was told
# of in <target folder>\<target>\release, so a config's build.target that isn't the toolchain's own shows
# here (the notices would be the host's).
$builtFor = Split-Path -Leaf (Split-Path -Parent (Split-Path -Parent $Exe))
if ($builtFor -like 'x86_64-pc-windows-*' -and $builtFor -ne $Triple) {
    throw "cargo built $Exe for $builtFor, and the notices are for ${Triple}: run package.ps1 with -Target $builtFor"
}

# The exe's PE headers (the Windows SDK's winnt.h): the optional header after the 24-byte file header at
# e_lfanew (0x3C), its data directories at +112 (PE32+) or +96 (PE32), 8 bytes each, and the section
# table after the optional header, 40 bytes a section.
$bytes = [System.IO.File]::ReadAllBytes($Exe)
$pe = [BitConverter]::ToInt32($bytes, 0x3C)
$optional = $pe + 24
$directories = $optional + $(if ([BitConverter]::ToUInt16($bytes, $optional) -eq 0x20B) { 112 } else { 96 })
$sectionTable = $optional + [BitConverter]::ToUInt16($bytes, $pe + 20)
$sectionCount = [BitConverter]::ToUInt16($bytes, $pe + 6)

# A Windows program, not a console one: the optional header's Subsystem (at +68, e_lfanew + 0x5C) is 2,
# IMAGE_SUBSYSTEM_WINDOWS_GUI (play.rs `windows_subsystem` in a release build).
$subsystem = [BitConverter]::ToUInt16($bytes, $optional + 68)
if ($subsystem -ne 2) { throw "$Exe is a console program (subsystem $subsystem), not a Windows one: not a release build?" }

# Its manifest (viewer\bf_play.manifest, which viewer\build.rs has the linker put in) asks for Windows' segment
# heap: without it the exe runs, and is bigger after every restart of a match (#1058,
# viewer/docs/testtools/memory.md). The word is nowhere else in the exe.
if ([System.Text.Encoding]::GetEncoding(28591).GetString($bytes).IndexOf('SegmentHeap', [StringComparison]::Ordinal) -lt 0) {
    throw "$Exe has no manifest that asks for the segment heap: did viewer\build.rs warn about bf_play.manifest?"
}

# The DLLs it imports, by name: the import directory's (1) descriptors, 20 bytes each, the name's RVA at
# +12, and the delay-load directory's (13), 32 bytes each, the name's RVA at +4, each list ended by a
# descriptor whose name is 0. An RVA is found in the file through the section that holds it.
function Get-Offset([uint32]$Rva) {
    for ($i = 0; $i -lt $sectionCount; $i++) {
        $section = $sectionTable + 40 * $i
        $start = [BitConverter]::ToUInt32($bytes, $section + 12)
        $length = [Math]::Max([BitConverter]::ToUInt32($bytes, $section + 8), [BitConverter]::ToUInt32($bytes, $section + 16))
        if ($Rva -ge $start -and $Rva -lt $start + $length) {
            return [int]($Rva - $start + [BitConverter]::ToUInt32($bytes, $section + 20))
        }
    }
    throw "$Exe's imports point outside its sections (RVA $Rva): not a PE file cargo made?"
}
function Get-Name([uint32]$Rva) {
    $at = Get-Offset $Rva
    [System.Text.Encoding]::ASCII.GetString($bytes, $at, [Array]::IndexOf($bytes, [byte]0, $at) - $at)
}
$Imports = @()
foreach ($table in @(@{ Directory = 1; Size = 20; Name = 12 }, @{ Directory = 13; Size = 32; Name = 4 })) {
    $directoryRva = [BitConverter]::ToUInt32($bytes, $directories + 8 * $table.Directory)
    if (-not $directoryRva) { continue }
    $at = Get-Offset $directoryRva
    while (($dllName = [BitConverter]::ToUInt32($bytes, $at + $table.Name)) -ne 0) {
        $Imports += Get-Name $dllName
        $at += $table.Size
    }
}
$bytes = $null
Write-Host ("Imports: " + (($Imports | Sort-Object -Unique) -join ', '))

# No C runtime linked as DLLs. The Visual C++ runtime's VCRUNTIME* and MSVCP* (the Visual C++
# Redistributable's, which a fresh Windows doesn't have) mean the static C runtime is off (a RUSTFLAGS
# variable replaces .cargo\config.toml's, #766). So do the Universal CRT's api-ms-win-crt-* sets: Windows
# 10 and 11 have those, but an exe imports them only with the dynamic C runtime, VCRUNTIME140.dll with
# them. MinGW's libgcc_s*, libwinpthread* or libstdc++* (none of them Windows') mean a GNU toolchain
# linking its runtime dynamically.
$runtime = @($Imports | Where-Object { $_ -match '^(vcruntime|msvcp|api-ms-win-crt-|libgcc_s|libwinpthread|libstdc\+\+)' })
if ($runtime.Count) {
    throw "$Exe imports $($runtime -join ', '): its C runtime is linked as DLLs, and a fresh Windows lacks some of them (VCRUNTIME140.dll, MinGW's). Link the C runtime statically (.cargo\config.toml's crt-static, and no RUSTFLAGS over it)"
}

# The zip: each file as BruteForceReloaded/<name>, its entries named with forward slashes (Windows
# PowerShell's Compress-Archive writes backslashes, which other unzippers take as part of the name).
Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$Zip = Join-Path (Resolve-Path -LiteralPath $OutDir).Path "$Name-v$Version-windows-x64.zip"
if (Test-Path -LiteralPath $Zip) { Remove-Item -LiteralPath $Zip -Force }
$entries = [ordered]@{ "$Name.exe" = $Exe }
foreach ($key in $Files.Keys) { $entries[$key] = $Files[$key] }
$entries['THIRD-PARTY-NOTICES.txt'] = $Notices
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
