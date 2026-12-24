# Run in a clean GitHub Actions checkout. Use only reviewed DLLs from the pinned Purple package.
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
if ($env:BUILD_RUN -notmatch '^\d+$') { throw 'Expected a numeric Windows build run ID' }
$run = gh api "repos/$env:GITHUB_REPOSITORY/actions/runs/$env:BUILD_RUN" | ConvertFrom-Json
if ($run.path -ne '.github/workflows/windows-build.yml' -or $run.conclusion -ne 'success' -or
    $run.event -ne 'workflow_dispatch' -or $run.head_repository.full_name -ne $env:GITHUB_REPOSITORY) {
    throw 'Expected a successful Windows build in this repository'
}
$sha = $run.head_sha
git merge-base --is-ancestor $sha HEAD
git diff --exit-code $sha HEAD -- apps crates launcher shaders locales Cargo.toml Cargo.lock .cargo rust-toolchain.toml tools/build-purple.ps1 .github/workflows/windows-build.yml
gh run download $env:BUILD_RUN -n "Larp-Purple-windows-x64-$sha" -D build
$info = Get-Content -Raw build/BUILD.json | ConvertFrom-Json
if ($info.commit -ne $sha -or $info.compiler -notmatch '^rustc (\d+\.\d+\.\d+)') { throw 'Unexpected build metadata' }
$compiler = $Matches[1]
function Test-Manifest([string]$Folder) {
    foreach ($line in Get-Content "$Folder/SHA256SUMS.txt") {
        $hash, $relative = $line -split '  ', 2
        if ((Get-FileHash -LiteralPath "$Folder/$relative").Hash -ne $hash) { throw "Checksum failed for $relative" }
    }
}
Test-Manifest build

$zip = 'Larp-Purple-v0.7.3-windows-x64-standalone.zip'
gh release download v0.7.3 --pattern $zip
if ((Get-FileHash $zip).Hash -ne '8bfd76df8394a31c45b4903e8eb56f6662a90289f898bcde30fc50b817af46f7') { throw 'Previous package digest changed' }
Expand-Archive $zip previous
$old = Get-Content -Raw previous/BUILD.json | ConvertFrom-Json -AsHashtable
$entries = foreach ($pair in $old.runtime_dependencies.GetEnumerator()) {
    $dll = $pair.Value
    @{
        destination = $pair.Key
        path = $pair.Key
        source = $dll.source
        sha256 = $dll.sha256
        notice_path = $dll.notice
        notice_sha256 = (Get-FileHash "previous/$($dll.notice)").Hash.ToLowerInvariant()
    }
}
ConvertTo-Json -InputObject @($entries) | Set-Content previous/review.json
$params = @{
    RuntimePath = 'build/bin/larp.exe'
    LauncherPath = 'build/larp-launcher.exe'
    NoticesDirectory = 'build/notices'
    OutputDirectory = 'dist'
    Version = 'v0.8.2'
    SourceCommit = $sha
    RustVersion = $compiler
    CacheImpact = 'FULL'
    Mode = 'Standalone'
    ReviewedDependencies = 'previous/review.json'
    CacheEpoch = 'v082-a'
}
./tools/package-purple.ps1 @params
Test-Manifest dist
Expand-Archive (Get-ChildItem dist/*.zip).FullName install
Test-Manifest install
Push-Location install
try {
    $probe = Start-Process ./larp-launcher.exe -ArgumentList '--check-update --json' -RedirectStandardOutput check.json -Wait -PassThru -WindowStyle Hidden
    $check = Get-Content -Raw check.json | ConvertFrom-Json
    if ($probe.ExitCode -ne 0 -or $check.status -ne 'up_to_date') { throw 'Update check failed before setup' }
    Write-Output $check
    foreach ($pass in 1..2) {
        cmd.exe /d /c 'Setup.cmd <nul'
        if (!(Test-Path bin/D3D12/D3D12Core.dll)) { throw 'Setup failed' }
    }
    $engineVersion = & ./bin/larp.exe --version
    if ($LASTEXITCODE -ne 0 -or $engineVersion -notmatch '0\.8\.2') { throw "Engine failed to start: $engineVersion" }
    Write-Output $engineVersion
    foreach ($test in '--inventory','--self-test') {
        $process = Start-Process ./larp-launcher.exe -ArgumentList $test -RedirectStandardOutput result.txt -Wait -PassThru -WindowStyle Hidden
        $result = Get-Content result.txt -Raw
        Write-Output $result
        $pattern = if ($test -eq '--inventory') { '^Verified v0\.8\.2 \(' } else { '^PASS ' }
        if ($process.ExitCode -ne 0 -or $result -notmatch $pattern) { throw "$test failed" }
    }
} finally {
    Pop-Location
}
Get-Content dist/SHA256SUMS.txt
