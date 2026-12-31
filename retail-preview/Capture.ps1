# Maintainer-only scripted reproduction. Uses a brand-new private directory.
# It cannot be pointed at an existing output or a user's career.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$StockFixture,
    [Parameter(Mandatory)][string]$DonorVolume,
    [Parameter(Mandatory)][string]$Tool,
    [Parameter(Mandatory)][string]$Output
)
$ErrorActionPreference='Stop'
$stock=(Resolve-Path -LiteralPath $StockFixture).Path
$donor=(Resolve-Path -LiteralPath $DonorVolume).Path
$builder=(Resolve-Path -LiteralPath $Tool).Path
$root=[IO.Path]::GetFullPath($Output)
if ($root -notmatch '^[A-Za-z]:\\[A-Za-z0-9_\\-]+$' -or (Test-Path -LiteralPath $root)) {
    throw 'Choose a NEW local scratch directory without spaces.'
}
foreach ($inputRoot in @($stock,$donor)) {
    if ($root.StartsWith($inputRoot+'\',[StringComparison]::OrdinalIgnoreCase)) {throw 'Separate output required.'}
}
$expected='21B71D34A7C3946BEC9318A795DD2DC41867DBC88DD95F6ED786E3B9B989A599'
function Get-WheelHash([string]$Path) { (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash }
if ((Get-WheelHash "$stock\game.exe") -ne $expected) {throw 'Use a verified unpatched 0.9.3 fixture.'}
foreach ($tree in 'game','gt2') {
    $inputFolder=Get-Item -LiteralPath "$stock\content\$tree"
    if (($inputFolder.Attributes -band [IO.FileAttributes]::ReparsePoint) -or
        (Get-ChildItem -LiteralPath $inputFolder.FullName -Recurse -Attributes ReparsePoint)) {
        throw 'Use a plain disposable GT2 fixture without links.'
    }
}
New-Item -ItemType Directory -Path $root | Out-Null
$game="$root\game"
foreach ($sub in 'game\content','work','temp','local','roaming') {
    New-Item -ItemType Directory -Path "$root\$sub" | Out-Null
}
foreach ($sub in 'WHEEL-LAB','work\WHEEL-LAB') {New-Item -ItemType File -Path "$root\$sub" | Out-Null}
Copy-Item -LiteralPath "$stock\game.exe" -Destination $game
foreach ($tree in 'game','gt2') {
    Copy-Item -LiteralPath "$stock\content\$tree" -Recurse -Destination "$game\content"
}
$base="$game\content\gt2\gt2"
Copy-Item -LiteralPath $base -Recurse -Destination "$root\work"
Copy-Item -LiteralPath "$PSScriptRoot\shop.txt" -Destination $root
$changed=@('base.ovf','cars\gt2-hnsrn.ovf','index.ovi')
function Save-WheelCapture([string]$Run) {
    if ((Get-WheelHash "$game\game.exe") -ne $expected) {throw 'Changed executable'}
    $argsForGame="--headless $root\$Run --size 1600x900 --quality low --test-garage gt2-hnsrn --script $root\shop.txt --no-record"
    $task=Start-Process -FilePath "$game\game.exe" -WorkingDirectory $game -WindowStyle Hidden -ArgumentList $argsForGame -Wait -PassThru -RedirectStandardOutput "$root\$Run.out" -RedirectStandardError "$root\$Run.log"
    Copy-Item -LiteralPath "$game\logs\game.log" -Destination "$root\$Run-game.log"
    if ($task.ExitCode -ne 0 -or !(Select-String -LiteralPath "$root\$Run-game.log" -SimpleMatch 'expect credits 10000: yes' -Quiet)) {throw "Capture failed: $Run"}
}
$prior=@($env:TEMP,$env:TMP,$env:APPDATA,$env:LOCALAPPDATA)
Push-Location $root
try {
    $env:TEMP="$root\temp"
    $env:TMP=$env:TEMP
    $env:APPDATA="$root\roaming"
    $env:LOCALAPPDATA="$root\local"
    Save-WheelCapture original
    foreach ($name in 'matched','bare') {
        $inputs=@($base,'gt2-hnsrn',$donor,'gt4-hond0001','bb001--s')
        if ($name -eq 'bare') {$inputs+='--image-only'}
        & $builder @inputs
        if ($LASTEXITCODE) {throw 'Staging failed'}
        try {
            foreach ($file in $changed) {
                Copy-Item -LiteralPath "$root\work\gt2\$file" -Destination "$base\$file" -Force
                if ((Get-WheelHash "$base\$file") -ne (Get-WheelHash "$root\work\gt2\$file")) {throw "Stage mismatch $file"}
            }
            Save-WheelCapture $name
        } finally {
            foreach ($file in $changed) {
                $original="$stock\content\gt2\gt2\$file"
                Copy-Item -LiteralPath $original -Destination "$base\$file" -Force
                if ((Get-WheelHash "$base\$file") -ne (Get-WheelHash $original)) {throw "Restore mismatch $file"}
            }
        }
    }
    Save-WheelCapture restored
} finally {
    $env:TEMP,$env:TMP,$env:APPDATA,$env:LOCALAPPDATA=$prior
    Pop-Location
}
