# Run from a Windows x64 checkout with Rust, Visual C++ and Windows SDK installed.
[CmdletBinding()]
param(
    [switch]$WithZen3,
    [string]$LauncherCargoHome = $env:CARGO_HOME,
    [string]$SourcePrefix = (Split-Path -Parent $PSScriptRoot)
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$target = 'x86_64-pc-windows-msvc'
$oldFlags = $env:CARGO_ENCODED_RUSTFLAGS
$oldPath = $env:PATH
$oldHome = $env:CARGO_HOME
$oldRc = $env:LARP_PURPLE_REQUIRE_RC
$oldDir = $env:CARGO_TARGET_DIR
$oldJobs = $env:CARGO_BUILD_JOBS

function Build-PurpleBinary($workspace, $package, $profile, $feature) {
    $env:CARGO_TARGET_DIR = Join-Path $workspace 'target'
    $env:CARGO_ENCODED_RUSTFLAGS = @(
        '-C', $feature, "--remap-path-prefix=$SourcePrefix=/build", "--remap-path-prefix=$env:USERPROFILE=/home"
    ) -join [char]31
    $manifest = Join-Path $workspace 'Cargo.toml'
    cargo build --manifest-path $manifest --locked --profile $profile --target $target -p $package
    if ($LASTEXITCODE) { throw "Failed to build $package ($profile)" }
}

Push-Location $root
try {
    if (!(Get-Command rc.exe -ErrorAction SilentlyContinue)) {
        $sdk = Get-ChildItem "${env:ProgramFiles(x86)}/Windows Kits/10/bin/*/x64/rc.exe" |
            Sort-Object { [version]$_.Directory.Parent.Name } -Descending |
            Select-Object -First 1
        if (!$sdk) { throw 'Install the Windows SDK or run from a Developer PowerShell.' }
        $env:PATH = "$($sdk.Directory.FullName);$oldPath"
    }
    $env:LARP_PURPLE_REQUIRE_RC = '1'
    if (!$env:CARGO_BUILD_JOBS) { $env:CARGO_BUILD_JOBS = '4' }
    Build-PurpleBinary $root 'larp' 'release' 'target-cpu=x86-64-v3'
    if ($WithZen3) { Build-PurpleBinary $root 'larp' 'release-znver3' 'target-cpu=znver3' }
    if ($LauncherCargoHome) { $env:CARGO_HOME = $LauncherCargoHome }
    Build-PurpleBinary "$root/launcher" 'larp-launcher' 'release' 'target-feature=+crt-static'
    $out = if ($WithZen3) { "$root/target/purple-zen3" } else { "$root/target/purple" }
    $files = @("$out/bin/larp.exe","$out/larp-launcher.exe")
    New-Item -ItemType Directory -Force "$out/bin" | Out-Null
    Copy-Item -LiteralPath "target/$target/release/larp.exe" -Destination "$out/bin/larp.exe"
    if ($WithZen3) {
        Copy-Item -LiteralPath "target/$target/release-znver3/larp.exe" -Destination "$out/bin/larp-znver3.exe"
        $files += "$out/bin/larp-znver3.exe"
    }
    Copy-Item -LiteralPath "launcher/target/$target/release/larp-launcher.exe" -Destination $out
    Copy-Item -LiteralPath 'LICENSE','CREDITS.md','MASTER_PLAN.md' -Destination $out
    Get-FileHash -Algorithm SHA256 -LiteralPath $files
} finally {
    $env:PATH = $oldPath
    $env:CARGO_HOME = $oldHome
    $env:LARP_PURPLE_REQUIRE_RC = $oldRc
    $env:CARGO_ENCODED_RUSTFLAGS = $oldFlags
    $env:CARGO_TARGET_DIR = $oldDir
    $env:CARGO_BUILD_JOBS = $oldJobs
    Pop-Location
}
