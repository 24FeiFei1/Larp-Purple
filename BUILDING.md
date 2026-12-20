# Build and test

## Build on GitHub

Open [Windows build](https://github.com/24FeiFei1/Larp-Purple/actions/workflows/windows-build.yml) in **Actions**, select **Run workflow** and choose the branch to build. The Windows runner uses the pinned Rust toolchain and both lockfiles. Download the commit-specific artifact from the run summary within 14 days. It contains the x86-64-v3 runtime, the launcher, checksums, source revision and license notices.

For development, copy a working 0.7.x standalone installation to a separate folder. Close the game and launcher and replace only `bin/larp.exe` and `larp-launcher.exe` in that copy. Keep the runtime libraries, `bin/version.json`, settings and saves. The artifact identifies its revision in `BUILD.json`. For a fresh installation, use the [standalone release](https://github.com/24FeiFei1/Larp-Purple/releases/latest).

## Build locally

Use Windows x64, Rustup, Visual C++ Build Tools with the Desktop development with C++ workload, and the Windows SDK. Open a Developer PowerShell if the compiler or SDK tools are absent from your normal shell. Rustup selects the toolchain and MSVC target from [rust-toolchain.toml](rust-toolchain.toml).

From the root of the checkout:

```powershell
rustc --version --verbose
.\tools\build-purple.ps1
```

The script builds the runtime at the root and builds the launcher from its separate Cargo workspace. It stages the x86-64-v3 runtime, launcher, and project notices in `target/purple` and prints SHA-256 hashes for the executables. This staging directory is a Windows overlay. Use a separate copy of the base distribution to run it. See [release packaging](docs/releases.md).

To build the experimental Zen 3 variant alongside x86-64-v3, pass `-WithZen3`. The script writes both variants to `target/purple-zen3`. Results from that variant belong in a separate test series. The public v0.7.0-purple.1 ZIP contains the standard variant.

## Package an existing build

Use PowerShell 7 and an output path that does not exist. Prepare a reviewed
notices directory with the Cargo dependency inventory, dependency license
texts, and upstream notices. Supply the exact source commit and compiler
version used for the input executables.

```powershell
.\tools\package-purple.ps1 -RuntimePath .\target\purple\bin\larp.exe `
  -LauncherPath .\target\purple\larp-launcher.exe -NoticesDirectory .\reviewed-notices `
  -OutputDirectory .\target\purple-package -Version v0.7.0-purple.1 `
  -SourceCommit 1192e56897c710a19328c14732001f773862d425 -RustVersion 1.98.1
```

Use the example version and commit only when packaging those exact inputs.
The script writes a ZIP and its external checksum. The ZIP includes build
metadata, installation instructions, notices, and checksums for all other
entries. Verify that the release links to the corresponding source before
publishing.

### Standalone package

Use `-Mode Standalone -ReviewedDependencies <manifest.json>` with the same
build and notices arguments. Standalone mode expects a `v0.7.x-purple.N` tag,
generates `bin/version.json`, and writes a separate `-standalone.zip`.
It starts with the title's own upscaler and Frame Generation off.
The standard cache epoch is `v070-a`. Pass `-CacheEpoch` if the build changes
compatibility with that epoch.

The dependency manifest is a JSON array. For each reviewed file, supply
`destination`, `path`, `sha256`, `notice_path`, `notice_sha256`, and
`source`. The source is the HTTPS URL of the official distribution. Paths
are relative to the manifest directory or absolute. Use lowercase SHA-256
values and pair each DLL with its applicable redistribution notice. The
minimum manifest is a single official `bin/SDL3.dll` entry. Confirm provenance
and redistribution rights before listing any optional runtime. See the
allowlist in [package-purple.ps1](tools/package-purple.ps1).

Optional MSVC and DirectX Agility files can be omitted. Users can install
the [supported Microsoft x64 Visual C++ Redistributable](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist?view=msvc-170#latest-supported-redistributable-version)
if needed. The engine uses the system D3D12 runtime when Agility is absent. Extract into a fresh
directory and check that `larp-launcher.exe --inventory` returns `Verified`.
A title launch on physical hardware is a separate compatibility check.

## Tests

Run from the repository root. The frame report requires Python 3.9 or newer.

```powershell
cargo test --workspace
cargo check --workspace --features diagnostics
cargo clippy --locked --lib -p larp-pipeline
cargo test --locked -p larp-gpu --lib --features diagnostics -- deferred_ the_deferred legacy_windows_blobs_are_ignored_and_incomplete_identity_reuses_only_memory wake_requires_real_completion_before_reuse diagnostic_views_are_lazy_and_reset_between_lists
python -B -m unittest discover -s tools/frame-report
Push-Location launcher
try {
    cargo test --locked -p larp-settings -p larp-launcher --lib
} finally {
    Pop-Location
}
```

The [Stability workflow](.github/workflows/stability.yml) runs a focused set of Windows regressions. It can also build a verification overlay on manual dispatch. Run D3D12 hardware checks on a physical test host and record their results separately. See [benchmark and gameplay protocols](BENCHMARKS.md).
