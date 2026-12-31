# Fresh x64 PowerShell 7, Rust MSVC 1.92.0 and VS 2022 14.44.
param([Parameter(Mandatory)][string]$Reference,[Parameter(Mandatory)][string]$Out,
 [string]$VS='C:\Program Files\Microsoft Visual Studio\2022\Community')
$ErrorActionPreference='Stop'
$ref=(Resolve-Path -LiteralPath $Reference).Path
$out=[IO.Path]::GetFullPath($Out)
if(Test-Path -LiteralPath $out){throw 'Use a fresh build directory'}
if((rustc -V) -ne 'rustc 1.92.0 (ded5c06cf 2025-12-08)'){throw 'Use Rust 1.92.0 MSVC'}
if(!(rustc -vV | Select-String '^host: x86_64-pc-windows-msvc$')){throw 'Use Windows x64'}
if(!$env:CARGO_HOME){$env:CARGO_HOME="$HOME\.cargo"}
$env:CARGO_TARGET_DIR="$out\target"
$gen="$out\generated"
$dir="$out\donors"
New-Item -ItemType Directory "$out\dist",$gen |Out-Null
Push-Location $gen
try {
 python -B -X utf8 "$PSScriptRoot\..\prepare.py" $gen
 if($LASTEXITCODE){throw 'Generation failed'}
 python -B -X utf8 "$PSScriptRoot\Donors.py" $ref $gen $dir
 if($LASTEXITCODE){throw 'Specialization failed'}
 & "$VS\VC\Tools\MSVC\14.44.35207\bin\Hostx64\x64\ml64.exe" /nologo /c Rims.asm
 if($LASTEXITCODE){throw 'Assembly failed'}
 Set-Location $dir
 [IO.File]::WriteAllText("$dir\Cargo.toml",([IO.File]::ReadAllText("$PSScriptRoot\Cargo.in").Replace('@REF@',$ref.Replace('\','/'))))
 Copy-Item "$PSScriptRoot\Cargo.lock" "$dir\Cargo.lock"
$ErrorActionPreference='Stop'
function Set-Paths([string]$folder,[string]$ref){
 $env:CARGO_ENCODED_RUSTFLAGS=(@('-Awarnings','-Clink-arg=/Brepro','-Cdebuginfo=0',"--remap-path-prefix=$folder=/project","--remap-path-prefix=$ref=/reference","--remap-path-prefix=$env:CARGO_HOME=/registry","--remap-path-prefix=$($env:CARGO_HOME.Replace('\','/'))=/registry","--remap-path-prefix=$env:CARGO_TARGET_DIR=/build") -join [char]31)
 $env:CARGO_INCREMENTAL=0
 $env:CARGO_PROFILE_RELEASE_DEBUG=0
 $env:CARGO_BUILD_JOBS=4
}

 Set-Paths $dir $ref
 cargo build --locked --offline --release
 if($LASTEXITCODE){throw 'Build failed'}
 Copy-Item "$env:CARGO_TARGET_DIR\release\rims.exe","$env:CARGO_TARGET_DIR\release\rims03.dll" -Destination $gen
 python -B -X utf8 "$PSScriptRoot\..\package.py" $gen
 if($LASTEXITCODE){throw 'Profile failed'}
 python -B -X utf8 "$PSScriptRoot\Distribute.py" $gen "$out\dist"
 if($LASTEXITCODE){throw 'Distribution failed'}
} finally {Pop-Location}

