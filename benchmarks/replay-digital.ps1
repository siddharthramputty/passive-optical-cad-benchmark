param(
    [Parameter(Mandatory = $true)] [string] $OutputDirectory,
    [Parameter(Mandatory = $true)] [string] $FreeCadRoot,
    [string] $WslDistribution = 'rattle-linux',
    [string] $RattleRoot = '/root/rattle'
)

$ErrorActionPreference = 'Stop'
if (Test-Path -LiteralPath $OutputDirectory) {
    throw 'Use a new output directory to avoid accepting stale artifacts.'
}
$repo = Split-Path -Parent $PSScriptRoot
$freeCad = (Resolve-Path -LiteralPath $FreeCadRoot).Path
if (!(Test-Path -LiteralPath (Join-Path $freeCad 'bin/python.exe') -PathType Leaf)) {
    throw 'FreeCadRoot must point to the extracted official Windows portable build.'
}
if ($repo -notmatch '^[A-Za-z]:[/\\]') {
    throw 'Run the replay from a checkout on a Windows drive mounted under /mnt in WSL.'
}
$wslRepo = '/mnt/' + $repo.Substring(0, 1).ToLowerInvariant() + $repo.Substring(2).Replace('\', '/')
$out = (New-Item -ItemType Directory -Path $OutputDirectory).FullName

& "$PSScriptRoot/replay-rust.ps1" -OutputDirectory (Join-Path $out 'rust')

$anttScript = @'
set -eu
repo=$1
rattle=$2
revision=$(git -C "$rattle" rev-parse HEAD)
printf 'Rattle source: %s\n' "$revision"
test "$revision" = 3237c1496bb7566637d2bacf51c67d8c984d4e56
test -z "$(git -C "$rattle" status --porcelain -- antt/lib)"
antt --version
work=$(mktemp -d)
mkdir "$work/src"
cp "$repo"/contracts/*.antt "$work/src/"
printf '{"name":"aperture","mounts":{"std":"%s/antt/lib"}}\n' "$rattle" > "$work/antt-project.json"
cd "$work"
antt check --no-cache src/Aperture.antt
# end
'@
$anttLog = Join-Path $out 'antt.txt'
$anttScript.Replace([string][char]13, '') | wsl -d $WslDistribution -- bash -s -- $wslRepo $RattleRoot *> $anttLog
if ($LASTEXITCODE -or !(Select-String -LiteralPath $anttLog -Quiet -SimpleMatch '7 declaration(s) admitted, 0 rejected, 0 with holes')) {
    throw "AnTT replay failed. See $anttLog."
}

Push-Location (Join-Path $repo 'contracts')
try {
    $leanLog = Join-Path $out 'lean.txt'
    lean --version *> $leanLog
    if ($LASTEXITCODE) { throw "Could not identify Lean. See $leanLog." }
    lean Aperture.lean *>> $leanLog
    if ($LASTEXITCODE -or (Select-String -LiteralPath $leanLog -Quiet -Pattern 'sorryAx')) {
        throw "Lean proof replay failed. See $leanLog."
    }
} finally {
    Pop-Location
}

$settings = @{
    PATH = "$freeCad/bin;$freeCad/lib;$env:Path"
    PYTHONPATH = "$freeCad/lib;$freeCad/bin"
    APERTURE_CASES = (Join-Path $PSScriptRoot 'v1.csv')
    APERTURE_BASELINE_OUTPUT = (Join-Path $out 'freecad')
    APERTURE_OBJ_INPUT = (Join-Path $out 'rust/obj')
}
$originalSettings = @{}
try {
    foreach ($name in $settings.Keys) {
        $originalSettings[$name] = [Environment]::GetEnvironmentVariable($name)
        [Environment]::SetEnvironmentVariable($name, $settings[$name])
    }
    foreach ($name in 'freecad_baseline', 'freecad_obj_check', 'freecad_edit') {
        $log = Join-Path $out "$name.txt"
        & "$freeCad/bin/python.exe" "$PSScriptRoot/$name.py" *> $log
        if ($LASTEXITCODE) { throw "FreeCAD $name failed. See $log." }
    }
} finally {
    foreach ($name in $originalSettings.Keys) {
        [Environment]::SetEnvironmentVariable($name, $originalSettings[$name])
    }
}

foreach ($name in 'freecad-v1', 'freecad-obj-v1') {
    $report = Get-Content -LiteralPath (Join-Path $out "freecad/$name.json") -Raw | ConvertFrom-Json
    if (@($report.cases | Where-Object pass).Count -ne 7) { throw "Incomplete $name results." }
}
$edit = Get-Content -LiteralPath (Join-Path $out 'freecad/freecad-edit-v1.json') -Raw | ConvertFrom-Json
if ($edit.target_case_edit_ns.centered.Count -ne 30 -or
    $edit.target_case_edit_ns.'changed-centered'.Count -ne 30) {
    throw 'Incomplete retained-document edit results.'
}
"Digital replay passed. Evidence: $out"
