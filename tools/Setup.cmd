@echo off
setlocal
set "PSModulePath=%SystemRoot%\System32\WindowsPowerShell\v1.0\Modules"
set "PURPLE_FOLDER=%~dp0"
echo Larp-Purple - Direct3D 12 setup
echo Downloads Microsoft Direct3D 12 1.620.2 from NuGet (34 MB).
echo Microsoft license: https://www.nuget.org/packages/Microsoft.Direct3D.D3D12/1.620.2/License
echo Only this installation's bin\D3D12 folder is used. No administrator rights needed.
"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoLogo -NoProfile -NonInteractive -Command ^
 "$ErrorActionPreference='Stop'; $ProgressPreference='SilentlyContinue';" ^
 "$root=$env:PURPLE_FOLDER; $dir=Join-Path $root 'bin\D3D12'; $target=Join-Path $dir 'D3D12Core.dll';" ^
 "if (!(Test-Path -LiteralPath (Join-Path $root 'bin\larp.exe'))) {throw 'Extract the entire ZIP before running setup.'};" ^
 "function Digest($path) { $hash=[Security.Cryptography.SHA256]::Create(); try { [BitConverter]::ToString($hash.ComputeHash([IO.File]::ReadAllBytes($path))).Replace('-','') } finally {$hash.Dispose()} }; function Check-Core($file) { if ((Digest $file) -ne '70A6D47D335B4A15180544C01A35B84474522A369DC582D85FE057313A3AEAA0') {throw 'Unexpected D3D12Core.dll. Existing files have been preserved.'}; if ((Get-AuthenticodeSignature -LiteralPath $file).Status -ne 'Valid') {throw 'Microsoft signature verification failed.'} };" ^
 "if (Test-Path -LiteralPath $target) {Check-Core $target; exit 0};" ^
 "Add-Type -AssemblyName System.IO.Compression.FileSystem; [Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12;" ^
 "$null=[IO.Directory]::CreateDirectory($dir); $id=[guid]::NewGuid().ToString('N'); $pkg=Join-Path $dir ($id+'.zip'); $dll=Join-Path $dir ($id+'.dll');" ^
 "try {Invoke-WebRequest -UseBasicParsing -Uri 'https://api.nuget.org/v3-flatcontainer/microsoft.direct3d.d3d12/1.620.2/microsoft.direct3d.d3d12.1.620.2.nupkg' -OutFile $pkg -TimeoutSec 180;" ^
 "if ((Digest $pkg) -ne '70489669C2BBEAF318B62D72B0AC3E753D521387BFC848C9763791C4E920BFCC') {throw 'Package verification failed.'};" ^
 "$zip=[IO.Compression.ZipFile]::OpenRead($pkg); try {[IO.Compression.ZipFileExtensions]::ExtractToFile($zip.GetEntry('build/native/bin/x64/D3D12Core.dll'),$dll); $terms=Join-Path $dir 'LICENSE.txt'; if (!(Test-Path -LiteralPath $terms)) {[IO.Compression.ZipFileExtensions]::ExtractToFile($zip.GetEntry('LICENSE.txt'),$terms)}} finally {$zip.Dispose()};" ^
 "Check-Core $dll; [IO.File]::Move($dll,$target)} finally {[IO.File]::Delete($pkg); [IO.File]::Delete($dll)}"
if errorlevel 1 (
  echo Setup failed. Check your network connection and the error above.
  pause
  exit /b 1
)
echo Ready. Open larp-launcher.exe to play.
exit /b 0
