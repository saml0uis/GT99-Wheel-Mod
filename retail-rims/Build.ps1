# Maintainer script. Use a fresh PowerShell, the standalone manager's build
# prerequisites, the matching compiled OVol/title crates and a clean output path.
param(
 [Parameter(Mandatory)][string]$Manager,
 [Parameter(Mandatory)][string]$Reference,
 [Parameter(Mandatory)][string]$Original,
 [Parameter(Mandatory)][string]$Libraries,
 [Parameter(Mandatory)][string]$Out,
 [string]$VS='C:\Program Files\Microsoft Visual Studio\2022\Community'
)
$ErrorActionPreference='Stop'
$mm=(Resolve-Path -LiteralPath $Manager).Path
$src=(Resolve-Path -LiteralPath $Reference).Path
$build=(Resolve-Path -LiteralPath $Libraries).Path
$exe=(Resolve-Path -LiteralPath $Original).Path
$mgr="$mm/tools/gt99-compat/manager"
$ml="$VS/VC/Tools/MSVC/14.44.35207/bin/Hostx64/x64/ml64.exe"
$ros="$VS/MSBuild/Current/Bin/Roslyn/csc.exe"
$wd=[IO.Path]::GetFullPath($Out)
if (Test-Path -LiteralPath $wd){throw 'New build folder required'}
foreach ($dir in @($mm,$src,(Split-Path $PSScriptRoot -Parent),(Split-Path $exe -Parent))) {
 if ($wd.StartsWith($dir+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Choose an external build folder'}
}
if ((Get-FileHash $exe).Hash -ne '21B71D34A7C3946BEC9318A795DD2DC41867DBC88DD95F6ED786E3B9B989A599'){throw 'Expected retail 0.9.3'}
if ((rustc -V) -ne 'rustc 1.92.0 (ded5c06cf 2025-12-08)'){throw 'Use Rust 1.92.0 MSVC'}
if (!$env:CARGO_HOME){$env:CARGO_HOME="$HOME/.cargo"}
$env:PYTHONDONTWRITEBYTECODE=1
$env:CARGO_TARGET_DIR="$wd/target"
$env:GT99_WORKER_PROFILE="$wd/worker.json"
$dep="$build/deps"
New-Item -ItemType Directory "$wd/work"|Out-Null
Push-Location "$wd/work"
try {
 python -B "$PSScriptRoot/prepare.py" "$wd/work"
 if($LASTEXITCODE){throw 'preparation'}
 & $ml /nologo /c Rims.asm
 if($LASTEXITCODE){throw 'assembling'}
 $libs=@()
 foreach($crate in 'title_gt3','title_gt4','serde_json','flate2','ovol','cardb'){
  $item=(Get-ChildItem "$dep/lib$crate-*.rlib"|Sort-Object Length |Select-Object -First 1)
  if(!$item){throw "Missing $crate"}
  $libs+=@('--extern',"$crate=$($item.FullName)")
 }
 $z=(Get-ChildItem "$build/build/zstd-sys-*/out/zstd.lib"|Select-Object -First 1).DirectoryName
 if(!$z){throw 'Missing zstd'}
 rustc --edition 2024 -Awarnings -C opt-level=2 --remap-path-prefix "$wd=." --remap-path-prefix "$src=/reference" --remap-path-prefix "$env:CARGO_HOME=/cargo" -L "dependency=$dep" -L "native=$z" @libs compiler.rs -o rims.exe
 if($LASTEXITCODE){throw 'compiler'}
 python -B "$PSScriptRoot/package.py" "$wd/work"
 if($LASTEXITCODE){throw 'package'}
 $env:RIM_PACKAGE=(Get-FileHash 'Rims-0.9.3.gtmod').Hash.ToLowerInvariant()
 Set-Location $src
 cargo tree --locked --offline -p cardb -p title-gt3 -p title-gt4 --target x86_64-pc-windows-msvc -e normal,build --prefix none --format '{p}' |Set-Content -Encoding UTF8 "$wd/deptree.txt"
 if($LASTEXITCODE){throw 'dependency tree'}
 Set-Location $wd
 python -B "$PSScriptRoot/notices.py" $src
 if($LASTEXITCODE){throw 'notices'}
 Set-Location $mm
 python -B "$mgr/MeasureProfile.py" $mm $ml $exe $env:GT99_WORKER_PROFILE
 if($LASTEXITCODE -or (Get-FileHash $env:GT99_WORKER_PROFILE).Hash -ne 'b77754318affed034ceb6f96fe0a13642ae6a12283893324a7376046c45e3627'){throw 'evaluator'}
 python -B "$mgr/Compatibility.py" $mm $ml $ros $exe "$wd/Events-0.9.3.gtmod"
 if($LASTEXITCODE){throw 'events'}
 cargo build --release --locked --offline -p gt99-compat
 if($LASTEXITCODE){throw 'adapter'}
 & "$mgr/Build.ps1" -Adapter "$wd/target/release/gt99-compat.exe" -Compatibility "$wd/Events-0.9.3.gtmod" -Benchmarks "$mm/benchmarks" -OutputFolder "$wd/Portable" -Roslyn $ros
 Copy-Item "$wd/work/rims.exe","$wd/work/Rims-0.9.3.gtmod" -Destination "$wd/Portable/support"
 python -B "$PSScriptRoot/archive.py" $mgr "$wd/Portable"
 if($LASTEXITCODE){throw 'archive'}
} finally {Pop-Location}
