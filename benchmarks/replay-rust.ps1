param([Parameter(Mandatory = $true)] [string] $OutputDirectory)

$ErrorActionPreference = 'Stop'
if (Test-Path -LiteralPath $OutputDirectory) {
    throw 'Use a new output directory to avoid accepting stale artifacts.'
}
$output = (New-Item -ItemType Directory -Path $OutputDirectory).FullName
$repo = Split-Path -Parent $PSScriptRoot
$obj = Join-Path $output 'obj'
$samples = Join-Path $output 'samples.csv'
Push-Location $repo
try {
    git rev-parse HEAD > (Join-Path $output 'revision.txt')
    if ($LASTEXITCODE) { throw 'Could not record the source revision.' }
    rustc --version --verbose > (Join-Path $output 'rustc.txt')
    if ($LASTEXITCODE) { throw 'Could not record the Rust version.' }
    cargo test --locked
    if ($LASTEXITCODE) { throw 'Rust tests failed.' }
    cargo clippy --locked --all-targets -- -D warnings
    if ($LASTEXITCODE) { throw 'Clippy failed.' }
    cargo run --locked --release --bin bench-rust -- $obj > $samples
    if ($LASTEXITCODE) { throw 'The benchmark runner failed.' }

    $expected = @{}
    foreach ($row in (Import-Csv benchmarks/obj-v1-sha256.csv)) {
        $expected.Add($row.case, $row.sha256)
    }
    $observed = Import-Csv $samples | Group-Object case -AsHashTable -AsString
    $verdicts = foreach ($case in (Import-Csv benchmarks/v1.csv)) {
        $rows = @($observed[$case.case] | Where-Object { $_ })
        $file = Join-Path $obj "$($case.case).obj"
        $hash = if (Test-Path -LiteralPath $file -PathType Leaf) {
            (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant()
        } else { '' }
        $passes = if ($case.expected_volume_um3 -eq 'reject') {
            $rows.Count -eq 1 -and $rows[0].classification -eq 'reject' -and
                $rows[0].violation -and !$hash
        } else {
            $rows.Count -eq 30 -and
                @($rows | Where-Object { $_.classification -ne 'valid' -or
                    $_.volume_um3 -ne $case.expected_volume_um3 }).Count -eq 0 -and
                $hash -and $hash -eq $expected[$case.case]
        }
        [pscustomobject]@{case = $case.case; pass = [bool]$passes; sha256 = $hash}
    }
    $verdicts | Export-Csv -LiteralPath (Join-Path $output 'verdicts.csv')
    $verdicts
    if (@($verdicts | Where-Object { !$_.pass }).Count -gt 0 -or
        $observed.Count -ne $verdicts.Count -or
        @(Get-ChildItem -LiteralPath $obj -Filter '*.obj' -File).Count -ne $expected.Count) {
        throw 'Replay did not match the frozen classification and artifact manifest.'
    }
} finally {
    Pop-Location
}
