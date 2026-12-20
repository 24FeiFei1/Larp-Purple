# Package a standard Windows x64 overlay from an existing build, using PowerShell 7.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$RuntimePath,
    [Parameter(Mandatory)][string]$LauncherPath,
    [Parameter(Mandatory)][string]$NoticesDirectory,
    [Parameter(Mandatory)][string]$OutputDirectory,
    [Parameter(Mandatory)][ValidatePattern('^v\d+\.\d+\.\d+-purple\.\d+$')][string]$Version,
    [Parameter(Mandatory)][ValidatePattern('^[a-f0-9]{40}$')][string]$SourceCommit,
    [Parameter(Mandatory)][ValidatePattern('^\d+\.\d+\.\d+$')][string]$RustVersion,
    [ValidatePattern('^\d+\.\d+\.\d+-hotfix\d+$')][string]$BaseVersion = '0.7.0-hotfix2',
    [ValidateSet('NONE', 'PARTIAL', 'FULL')][string]$CacheImpact = 'NONE',
    [string]$LicensePath = (Join-Path $PSScriptRoot '../LICENSE'),
    [string]$CreditsPath = (Join-Path $PSScriptRoot '../CREDITS.md')
)
$ErrorActionPreference = 'Stop'

function Get-PackageFile([string]$Path, [string]$Name) {
    $file = Get-Item -LiteralPath $Path -Force
    if ($file -isnot [System.IO.FileInfo] -or $file.Name -cne $Name -or
        $file.Attributes.HasFlag([System.IO.FileAttributes]::ReparsePoint) -or $file.Length -eq 0) {
        throw "Expected a nonempty regular file named $Name at $Path"
    }
    $file
}

function Add-PackageEntry($Archive, [string]$Name, [byte[]]$Bytes) {
    $entry = $Archive.CreateEntry($Name, [System.IO.Compression.CompressionLevel]::Optimal)
    $stream = $entry.Open()
    try {
        $stream.Write($Bytes, 0, $Bytes.Length)
    } finally {
        $stream.Dispose()
    }
}

$files = [ordered]@{
    'bin/larp.exe' = Get-PackageFile $RuntimePath 'larp.exe'
    'larp-launcher.exe' = Get-PackageFile $LauncherPath 'larp-launcher.exe'
    'LICENSE' = Get-PackageFile $LicensePath 'LICENSE'
    'CREDITS.md' = Get-PackageFile $CreditsPath 'CREDITS.md'
}
$notices = Get-Item -LiteralPath $NoticesDirectory -Force
$reparsePoint = [System.IO.FileAttributes]::ReparsePoint
if ($notices -isnot [System.IO.DirectoryInfo] -or $notices.Attributes.HasFlag($reparsePoint)) {
    throw 'NoticesDirectory must point to a regular directory of reviewed license notices.'
}

foreach ($item in Get-ChildItem -LiteralPath $notices.FullName -Recurse -Force | Sort-Object FullName) {
    $relative = [IO.Path]::GetRelativePath($notices.FullName, $item.FullName).Replace('\', '/')
    if ($item.Attributes.HasFlag($reparsePoint)) {
        throw "Reparse point in notices: $relative"
    }
    if ($item -is [IO.DirectoryInfo]) {
        if ($relative -notmatch '^(cargo|upstream)(/[A-Za-z0-9_.+-]+)*$') {
            throw "Unexpected notices directory: $relative"
        }
        continue
    }
    if ($relative -ne 'cargo-dependencies.txt' -and
        $relative -notmatch '^(cargo/[A-Za-z0-9_.+-]+|upstream(/[A-Za-z0-9_.+-]+)+)/(LICENSE([_-][A-Za-z0-9_.+-]+)?(\.(txt|md))?|COPYING|UNLICENSE|NOTICES\.txt|Inter-LICENSE\.txt|THIRD-PARTY\.txt)$') {
        throw "Unexpected notices file: $relative"
    }
    if ($item.Length -lt 1 -or $item.Length -gt 4MB) {
        throw "Unexpected notice size: $relative"
    }
    $files.Add("notices/$relative", $item)
}
if (!$files.Contains('notices/cargo-dependencies.txt') -or
    !($files.Keys -like 'notices/cargo/*') -or !($files.Keys -like 'notices/upstream/*')) {
    throw 'Include the dependency inventory and both Cargo and upstream license notices.'
}

$outputPath = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputDirectory)
if (Test-Path -LiteralPath $outputPath) {
    throw 'OutputDirectory must be a new directory.'
}
$output = New-Item -Path $outputPath -ItemType Directory
$zipName = "Larp-Purple-$Version-windows-x64.zip"
$zipPath = Join-Path $output.FullName $zipName
$temporaryZip = Join-Path $output.FullName "$zipName.partial"
$sourceUrl = "https://github.com/24FeiFei1/Larp-Purple/tree/$SourceCommit"
$checksums = [ordered]@{}
$archive = [IO.Compression.ZipFile]::Open($temporaryZip, [IO.Compression.ZipArchiveMode]::Create)
try {
    foreach ($name in $files.Keys) {
        $bytes = [IO.File]::ReadAllBytes($files[$name].FullName)
        if ($name.EndsWith('.exe')) {
            if ($bytes.Length -lt 64 -or $bytes[0] -ne 0x4d -or $bytes[1] -ne 0x5a) {
                throw "Invalid executable: $name"
            }
            $header = [BitConverter]::ToInt32($bytes, 0x3c)
            if ($header -lt 64 -or $header -gt ($bytes.Length - 6) -or
                [BitConverter]::ToUInt32($bytes, $header) -ne 0x4550 -or
                [BitConverter]::ToUInt16($bytes, $header + 4) -ne 0x8664) {
                throw "Expected a Windows x64 executable: $name"
            }
        } elseif ([Array]::IndexOf($bytes, [byte]0) -ge 0) {
            throw "Expected a text notice: $name"
        }
        $checksums.Add($name, [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)).ToLowerInvariant())
        Add-PackageEntry $archive $name $bytes
    }

    $metadata = [ordered]@{
        release = $Version
        source = $sourceUrl
        commit = $SourceCommit
        base = $BaseVersion
        target = 'x86_64-pc-windows-msvc'
        rustc = $RustVersion
        engine = 'release, ThinLTO, x86-64-v3'
        launcher = 'release, crt-static'
        license = 'GPL-3.0-or-later'
        cache = $CacheImpact
        checksums = [ordered]@{
            'bin/larp.exe' = $checksums['bin/larp.exe']
            'larp-launcher.exe' = $checksums['larp-launcher.exe']
        }
    } | ConvertTo-Json -Depth 4
    $install = @"
Larp-Purple $Version | Windows x64 preview overlay

Requires a clean $BaseVersion distribution with its runtime libraries
and bin/version.json. Source and build instructions: $sourceUrl

1. Close the runtime and launcher. Back up your saves.
2. Copy the base installation to a separate test folder.
3. Compare the ZIP's SHA-256 with the published SHA256SUMS.txt.
4. Extract the overlay into the copy and open larp-launcher.exe.
5. If the base includes other CPU variants, run larp-launcher.exe --play --force-v3.
6. To roll back, close the preview and use the original installation.
   Keep progress made in the test copy separate until you verify the saves.

Use only title files you are legally entitled to use. Game files, SDKs,
and runtime libraries are outside this overlay. See LICENSE, CREDITS.md,
and notices/ for the applicable license terms and attribution.
"@
    foreach ($entry in ([ordered]@{ 'BUILD.json' = $metadata; 'INSTALL.txt' = $install }).GetEnumerator()) {
        $bytes = [Text.Encoding]::UTF8.GetBytes($entry.Value + "`n")
        $checksums.Add($entry.Key, [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)).ToLowerInvariant())
        Add-PackageEntry $archive $entry.Key $bytes
    }
    $manifest = foreach ($name in $checksums.Keys | Sort-Object) {
        "$($checksums[$name])  $name"
    }
    Add-PackageEntry $archive 'SHA256SUMS.txt' ([Text.Encoding]::UTF8.GetBytes(($manifest -join "`n") + "`n"))
} finally {
    $archive.Dispose()
}

$hash = (Get-FileHash -LiteralPath $temporaryZip -Algorithm SHA256).Hash.ToLowerInvariant()
Move-Item -LiteralPath $temporaryZip -Destination $zipPath
"$hash  $zipName" | Set-Content -LiteralPath (Join-Path $output.FullName 'SHA256SUMS.txt') -Encoding ascii
Get-Item -LiteralPath $zipPath
