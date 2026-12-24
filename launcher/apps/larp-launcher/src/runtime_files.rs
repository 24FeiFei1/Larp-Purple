//! Optional runtimes are fetched from their publishers and installed beside larp.exe.
use super::*;
use crate::updater::{HttpClient, UpdateProgress, UpdateStage};
use sha2::{Digest, Sha256};
use std::sync::{Arc, Mutex};

const SDK: &str = "https://github.com/NVIDIA-RTX/Streamline/releases/download/v2.14.16/streamline-sdk-v2.14.16.zip";
const SDK_SHA: &str = "32041e51db0cab709a271b72a352281b690c2abbd669a827809401a5dd23956b";
const D3D: &str = "https://api.nuget.org/v3-flatcontainer/microsoft.direct3d.d3d12/1.620.2/microsoft.direct3d.d3d12.1.620.2.nupkg";
const D3D_SHA: &str = "70489669c2bbeaf318b62d72b0ac3e753d521387bfc848c9763791c4e920bfcc";
const CORE_SHA: &str = "70a6d47d335b4a15180544c01a35b84474522a369dc582d85fe057313a3aeaa0";
const NVIDIA_FILES: &[&str] = &[
    "license.txt", "3rd-party-licenses.md", "bin/x64/nvngx_dlss.license.txt",
    "bin/x64/reflex.license.txt", "bin/x64/nis.license.txt",
    "bin/x64/sl.common.dll", "bin/x64/sl.interposer.dll", "bin/x64/sl.pcl.dll",
    "bin/x64/sl.reflex.dll", "bin/x64/sl.dlss.dll", "bin/x64/sl.dlss_g.dll",
    "bin/x64/sl.dlss_d.dll", "bin/x64/nvngx_dlss.dll", "bin/x64/nvngx_dlssg.dll",
    "bin/x64/nvngx_dlssd.dll",
];

fn verified(bytes: Vec<u8>, digest: &str) -> Result<zip::ZipArchive<std::io::Cursor<Vec<u8>>>> {
    ensure!(format!("{:x}", Sha256::digest(&bytes)) == digest, "Runtime checksum mismatch");
    Ok(zip::ZipArchive::new(std::io::Cursor::new(bytes))?)
}

pub fn streamline_installed(root: &Path) -> bool {
    let dir = root.join("bin/streamline");
    NVIDIA_FILES.iter().filter(|name| name.ends_with(".dll")).all(|name| {
        dir.join(Path::new(name).file_name().unwrap()).is_file()
    })
}

pub fn install_streamline(root: &Path, http: &dyn HttpClient, progress: Arc<Mutex<UpdateProgress>>) -> Result<()> {
    let bytes = http.get_bytes_with_progress(SDK, 280_000_000, &[], &mut |done, total| {
        if let Ok(mut state) = progress.lock() {
            state.stage = UpdateStage::Downloading;
            state.bytes_done = done;
            state.bytes_total = total;
            state.detail = "NVIDIA Streamline 2.14.16".into();
        }
    })?;
    if let Ok(mut state) = progress.lock() {
        state.stage = UpdateStage::Verifying;
        state.detail = "Checking NVIDIA files".into();
    }
    let mut sdk = verified(bytes, SDK_SHA)?;
    let dest = inside(root, Path::new("bin/streamline"))?;
    let bin = dest.parent().context("Missing bin folder")?;
    fs::create_dir_all(bin)?;
    let stage = tempfile::tempdir_in(bin)?;
    for name in NVIDIA_FILES {
        let path = stage.path().join(Path::new(name).file_name().context("File name")?);
        let mut output = fs::File::create(&path)?;
        std::io::copy(&mut sdk.by_name(name)?, &mut output)?;
        output.sync_all()?;
        drop(output);
        if name.ends_with(".dll") {
            nvidia::verify(&path, name.contains("nvngx_"))?;
        }
    }
    launch::ensure_idle(root)?;
    let backup = bin.join(format!("streamline-backup-{}", nonce()));
    let existing = dest.try_exists()?;
    if existing {
        ensure!(dest.is_dir(), "Expected a Streamline folder");
        fs::rename(&dest, &backup)?;
    }
    if let Err(e) = fs::rename(stage.path(), &dest) {
        if existing {
            fs::rename(&backup, &dest).with_context(|| format!("Previous files kept at {}", backup.display()))?;
        }
        return Err(e.into());
    }
    Ok(())
}

pub fn ensure_direct3d(root: &Path, http: &dyn HttpClient) -> Result<()> {
    let core = inside(root, Path::new("bin/D3D12/D3D12Core.dll"))?;
    if core.try_exists()? {
        ensure!(core.is_file(), "Invalid D3D12Core.dll path");
        return Ok(());
    }
    let mut package = verified(http.get_bytes(D3D, 64 << 20)?, D3D_SHA)?;
    let mut dll = Vec::new();
    package.by_name("build/native/bin/x64/D3D12Core.dll")?.read_to_end(&mut dll)?;
    ensure!(format!("{:x}", Sha256::digest(&dll)) == CORE_SHA, "Direct3D checksum mismatch");
    let mut license = Vec::new();
    package.by_name("LICENSE.txt")?.read_to_end(&mut license)?;
    fs::create_dir_all(core.parent().context("D3D12 folder")?)?;
    atomic(&core.with_file_name("LICENSE.txt"), &license)?;
    atomic(&core, &dll)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reject_corrupt_runtime() {
        assert!(verified(vec![1, 2, 3], SDK_SHA).is_err());
    }

    #[test]
    #[ignore = "Downloads the production runtimes from NVIDIA and Microsoft"]
    fn publisher_runtime_downloads() -> Result<()> {
        let d = tempfile::tempdir()?;
        let root = d.path();
        let http = updater::WinHttpClient;
        ensure_direct3d(root, &http)?;
        ensure_direct3d(root, &http)?;
        install_streamline(root, &http, Default::default())?;
        assert!(streamline_installed(root));
        assert!(root.join("bin/streamline/nvngx_dlss.license.txt").is_file());
        Ok(())
    }
}
