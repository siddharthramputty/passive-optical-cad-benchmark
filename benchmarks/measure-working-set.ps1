param(
    [Parameter(Mandatory = $true)] [string] $FreeCadRoot,
    [Parameter(Mandatory = $true)] [string] $OutputDirectory
)
$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$outputPath = New-Item -ItemType Directory -Force -Path $OutputDirectory
$freeCad = (Resolve-Path -LiteralPath $FreeCadRoot).Path

function Measure-Workload {
    param([string] $Name, [string] $Executable, [string[]] $Arguments, [int] $Trial)

    $ready = Join-Path $outputPath.FullName "$Name-$Trial.ready"
    if (Test-Path -LiteralPath $ready) {
        throw "Use a fresh output directory. Marker already exists: $ready"
    }

    $start = [System.Diagnostics.ProcessStartInfo]::new($Executable)
    $start.WorkingDirectory = $repo
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    $start.RedirectStandardInput = $true
    $start.RedirectStandardOutput = $true
    $start.RedirectStandardError = $true
    $start.Environment['CAD_BENCHMARK_MEMORY_READY'] = $ready
    if ($Name -eq 'freecad') {
        $start.Environment['PATH'] = "$freeCad/bin;$freeCad/lib;$env:Path"
        $start.Environment['PYTHONPATH'] = "$freeCad/lib;$freeCad/bin"
        $start.Environment['APERTURE_CASES'] = Join-Path $repo 'benchmarks/v1.csv'
        $start.Environment['APERTURE_BASELINE_OUTPUT'] = Join-Path $outputPath.FullName "freecad-$Trial"
    }
    foreach ($argument in $Arguments) { $start.ArgumentList.Add($argument) }

    $process = [System.Diagnostics.Process]::Start($start)
    try {
        $stdout = $process.StandardOutput.ReadToEndAsync()
        $stderr = $process.StandardError.ReadToEndAsync()
        $clock = [System.Diagnostics.Stopwatch]::StartNew()
        while (!(Test-Path -LiteralPath $ready)) {
            if ($process.HasExited) { throw "$Name exited before reporting readiness: $($stderr.Result)" }
            if ($clock.Elapsed.TotalSeconds -gt 60) { throw "$Name readiness timeout" }
            Start-Sleep -Milliseconds 50
        }
        $process.Refresh()
        $bytes = $process.PeakWorkingSet64
        if ($bytes -le 0) { throw "$Name returned an invalid peak working set" }
        $process.StandardInput.WriteLine()
        if (!$process.WaitForExit(10000)) { throw "$Name did not finish after measurement" }
        if ($process.ExitCode -ne 0) { throw "$Name returned $($process.ExitCode): $($stderr.Result)" }
        [IO.File]::WriteAllText((Join-Path $outputPath.FullName "$Name-$Trial.stdout"), $stdout.Result)
        [pscustomobject]@{ workload = $Name; trial = $Trial; peak_working_set_bytes = $bytes }
    } finally {
        if (!$process.HasExited) { $process.Kill() }
        $process.Dispose()
    }
}

$measurements = foreach ($trial in 1..3) {
    Measure-Workload -Name 'rust' -Executable (Join-Path $repo 'target/release/bench-rust.exe') -Trial $trial
    Measure-Workload -Name 'freecad' -Executable (Join-Path $freeCad 'bin/python.exe') -Arguments @('benchmarks/freecad_baseline.py') -Trial $trial
}
$measurements | Export-Csv -Path (Join-Path $outputPath.FullName 'working-set-v1.csv')
$measurements
