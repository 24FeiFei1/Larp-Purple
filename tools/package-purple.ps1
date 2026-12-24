# Package a Windows x64 overlay or standalone build from an existing build, using PowerShell 7.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$RuntimePath,
    [Parameter(Mandatory)][string]$LauncherPath,
    [Parameter(Mandatory)][string]$NoticesDirectory,
    [Parameter(Mandatory)][string]$OutputDirectory,
    [Parameter(Mandatory)][ValidatePattern('^v\d+\.\d+\.\d+(?:-purple\.\d+)?$')][string]$Version,
    [Parameter(Mandatory)][ValidatePattern('^[a-f0-9]{40}$')][string]$SourceCommit,
    [Parameter(Mandatory)][ValidatePattern('^\d+\.\d+\.\d+$')][string]$RustVersion,
    [ValidatePattern('^\d+\.\d+\.\d+-hotfix\d+$')][string]$BaseVersion = '0.7.0-hotfix2',
    [ValidateSet('NONE', 'PARTIAL', 'FULL')][string]$CacheImpact = 'NONE',
    [ValidateSet('Overlay', 'Standalone')][string]$Mode = 'Overlay',
    [string]$ReviewedDependencies,
    [ValidatePattern('^[A-Za-z0-9][A-Za-z0-9_.-]{0,30}[A-Za-z0-9]$')][string]$CacheEpoch = 'v070-a',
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
        $relative -notmatch '^(cargo/[A-Za-z0-9_.+-]+|upstream(/[A-Za-z0-9_.+-]+)+)/((LICENSE|LICENCE|COPYING|UNLICENSE|NOTICE)([._-][A-Za-z0-9_.+-]+)?|NOTICES\.txt|Inter-LICENSE\.txt|THIRD-PARTY\.txt)$') {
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

$runtimeHashes = @{}
$runtimeDependencies = [ordered]@{}
$generated = [ordered]@{}
if ($Mode -eq 'Standalone') {
    if (!$ReviewedDependencies -or $Version -cnotmatch '^v0\.[78]\.(0|[1-9]\d*)(?:-purple\.(0|[1-9]\d*))?$') {
        throw 'Standalone requires a reviewed DLL manifest and a launcher-compatible v0.7.x or v0.8.x Purple version.'
    }
    # Review the exact source and license of each file before adding it to the JSON manifest.
    # Only the entries named in the manifest are packaged.
    $allowed = @(
        'bin/SDL3.dll'
        'bin/D3D12/D3D12Core.dll'
        'bin/msvcp140.dll'
        'bin/vcruntime140.dll'
        'bin/vcruntime140_1.dll'
        'bin/dlss/nvngx_dlssd.dll'
        'bin/streamline/nvngx_dlss.dll'
        'bin/streamline/nvngx_dlssg.dll'
        'bin/streamline/sl.common.dll'
        'bin/streamline/sl.dlss.dll'
        'bin/streamline/sl.dlss_g.dll'
        'bin/streamline/sl.interposer.dll'
        'bin/streamline/sl.pcl.dll'
        'bin/streamline/sl.reflex.dll'
        'bin/fsr/amd_fidelityfx_loader_dx12.dll'
        'bin/fsr/amd_fidelityfx_upscaler_dx12.dll'
        'bin/fsr/amd_fidelityfx_framegeneration_dx12.dll'
    )
    $review = Get-Item -LiteralPath $ReviewedDependencies -Force
    if ($review -isnot [IO.FileInfo] -or $review.Attributes.HasFlag($reparsePoint)) {
        throw 'ReviewedDependencies must be a regular JSON file.'
    }
    $entries = Get-Content -LiteralPath $review.FullName -Raw | ConvertFrom-Json -AsHashtable -NoEnumerate
    if ($entries -isnot [array]) {
        throw 'Expected an array of individually reviewed DLLs.'
    }
    foreach ($entry in $entries) {
        $destination = $entry.destination
        if ($entry -isnot [System.Collections.IDictionary] -or $destination -isnot [string] -or
            $destination -cnotin $allowed -or $runtimeDependencies.Contains($destination)) {
            throw "Unexpected or duplicate runtime destination: $destination"
        }
        if ($entry.sha256 -cnotmatch '^[0-9a-f]{64}$' -or $entry.notice_sha256 -cnotmatch '^[0-9a-f]{64}$' -or
            $entry.source -notmatch '^https://[^\s]+$') {
            throw "Provide the official HTTPS source and lowercase SHA-256 values for $destination and its notice."
        }
        $file = Get-PackageFile ([IO.Path]::GetFullPath($entry.path, $review.DirectoryName)) (Split-Path -Leaf $destination)
        $notice = Get-Item -LiteralPath ([IO.Path]::GetFullPath($entry.notice_path, $review.DirectoryName)) -Force
        if ($notice -isnot [IO.FileInfo] -or $notice.Attributes.HasFlag($reparsePoint) -or
            $notice.Length -lt 1 -or $notice.Length -gt 4MB) {
            throw "Expected a regular text license notice for $destination"
        }
        $noticeDestination = "notices/runtime/$($destination.Substring(4)).license.txt"
        $files.Add($destination, $file)
        $files.Add($noticeDestination, $notice)
        $runtimeHashes.Add($destination, $entry.sha256)
        $runtimeHashes.Add($noticeDestination, $entry.notice_sha256)
        $runtimeDependencies.Add($destination, [ordered]@{
            source = $entry.source
            sha256 = $entry.sha256
            notice = $noticeDestination
        })
    }
    if (!$runtimeDependencies.Contains('bin/SDL3.dll')) {
        throw 'Standalone requires the official SDL3.dll and its license notice.'
    }
    $generated['bin/version.json'] = [ordered]@{
        version = $Version
        compat_version = $Version
        min_launcher = if ($Version.StartsWith('v0.8.')) { '0.8.2' } else { '0.7.0' }
        config_schema = 1
        release_api = 'https://api.github.com/repos/24FeiFei1/Larp-Purple/releases/latest'
        release_url = "https://github.com/24FeiFei1/Larp-Purple/releases/tag/$Version"
        cache_epoch = $CacheEpoch
    } | ConvertTo-Json
    $generated['Setup.cmd'] = (Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot 'Setup.cmd')).Replace("`r`n", "`n").Replace("`n", "`r`n")
    # Keep the engine and launcher's graphics defaults in sync on the first run.
    # Use the monitor's output instead of falling back to the console's 4K mode.
    $generated['lmb.toml'] = @(
        '[display]'
        'resolution = "match_monitor"'
        'window_mode = "windowed"'
        'frame_pacing = "manual"'
        'vsync = false'
        'frame_rate = 0'
        'hdr_auto = true'
        'hdr_tonemap = "renodrt"'
        ''
        '[graphics]'
        'upscaler = "off"'
        'upscaler_mode = "native"'
        'frame_generation = "off"'
        'aniso_16 = true'
        'weather_fix = true'
        'hair_tile_shadows = true'
        'prewarm_tier = "fast"'
        'low_memory = "auto"'
        'reflex = "boost"'
        'movies = "intro"'
    ) -join "`n"
} elseif ($ReviewedDependencies) {
    throw 'ReviewedDependencies applies only to Standalone mode.'
}

$outputPath = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputDirectory)
if (Test-Path -LiteralPath $outputPath) {
    throw 'OutputDirectory must be a new directory.'
}
$output = New-Item -Path $outputPath -ItemType Directory
$zipName = "Larp-Purple-$Version-windows-x64.zip"
if ($Mode -eq 'Standalone') {
    $zipName = "Larp-Purple-$Version-windows-x64-standalone.zip"
}
$zipPath = Join-Path $output.FullName $zipName
$temporaryZip = Join-Path $output.FullName "$zipName.partial"
$sourceUrl = "https://github.com/24FeiFei1/Larp-Purple/tree/$SourceCommit"
$checksums = [ordered]@{}
$archive = [IO.Compression.ZipFile]::Open($temporaryZip, [IO.Compression.ZipArchiveMode]::Create)
try {
    foreach ($name in $files.Keys) {
        $bytes = [IO.File]::ReadAllBytes($files[$name].FullName)
        if ($name.EndsWith('.exe') -or $name.EndsWith('.dll')) {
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
        $hash = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)).ToLowerInvariant()
        if ($runtimeHashes.ContainsKey($name) -and $hash -cne $runtimeHashes[$name]) {
            throw "SHA-256 does not match the reviewed manifest: $name"
        }
        $checksums.Add($name, $hash)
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
    }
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
    if ($Mode -eq 'Standalone') {
        $metadata.Remove('base')
        $metadata.Add('package_mode', 'standalone')
        $metadata.Add('runtime_dependencies', $runtimeDependencies)
        $install = @"
Larp-Purple $Version | Windows x64 standalone

Requires an x86-64-v3 CPU, a supported Direct3D 12 GPU and driver, and a
legally obtained title directory. Source and build instructions: $sourceUrl

1. Verify the ZIP against the published SHA256SUMS.txt.
2. Extract to a permanent folder outside Temp. Open larp-launcher.exe.
   First Play downloads Microsoft Direct3D 12 1.620.2 from NuGet if missing.
   Setup.cmd also installs it manually. Internet access is needed once.
3. Select the title directory. Start with the title's own upscaler and
   Frame Generation off. The first launch builds shaders during loading.
   For NVIDIA DLSS, open Tools > Download Streamline (276 MB).
   Review the NVIDIA license at https://github.com/NVIDIA-RTX/Streamline/releases/tag/v2.14.16
4. If a Visual C++ runtime dependency is missing, install Microsoft's
   supported x64 Visual C++ Redistributable.
   https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist?view=msvc-170#latest-supported-redistributable-version
   Keep this folder in place to help the driver reuse its shader cache.

Tools > Save manager shows the active folder. Choose save location copies
the current title into an unused folder and leaves the original intact.
Tools > Shaders & pipelines shows both paths. Choose pipeline folder sets a
separate location without deleting the old cache.

No base distribution is needed. Back up saves and settings before
upgrading. See LICENSE, CREDITS.md, and notices/.
"@
    }
    $generated.Add('BUILD.json', ($metadata | ConvertTo-Json -Depth 6))
    $generated.Add('INSTALL.txt', $install)
    foreach ($entry in $generated.GetEnumerator()) {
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
