# Benchmark run record

## Full digital replay

On Windows with PowerShell 7.4+, the pinned Lean toolchain, the
[pinned Rattle checkout and AnTT checker](../contracts/README.md) in WSL,
and the extracted FreeCAD portable build, run from a clean checkout:

```powershell
./benchmarks/replay-digital.ps1 -OutputDirectory target/digital-replay -FreeCadRoot $fcRoot
```

Use a fresh output directory. The wrapper runs the Rust replay below,
the seven AnTT and three Lean arithmetic declarations, the FreeCAD
native and STEP baseline, the OBJ import, and both directions of the
retained-document edit. Logs, case verdicts, hashes, and FreeCAD results
are kept under the output directory. Pass `-WslDistribution` and
`-RattleRoot` if the pinned checkout is mounted differently.

Peak working-set sampling and physical measurement use the separate
procedures documented below and in the [measurement handoff](../metrology/README.md).

## Rust clean-checkout replay

From the repository root in PowerShell 7.4 or later, choose a new output
directory and run:

```powershell
./benchmarks/replay-rust.ps1 -OutputDirectory target/replay
```

The wrapper records the Git revision and Rust version, runs the locked
tests and Clippy, and invokes the existing Rust benchmark and exporter.
Its `verdicts.csv` checks all eleven frozen cases and matches the seven
valid OBJ exports against the [maintainer interchange run hashes](obj-v1-sha256.csv).
Rejected cases must report a violation and produce no OBJ file. The
wrapper uses PowerShell for orchestration and the operating system's hash
utility. The geometry and benchmark code remain in Rust. Run the
[AnTT checks](../contracts/README.md) and external FreeCAD checks separately.

### Linux Rust replay

A maintainer replay of [rc.3](https://github.com/siddharthramputty/passive-optical-cad-benchmark/releases/tag/v0.1.0-rc.3)
in x86-64 WSL used Rust 1.99.0-nightly (`d453bdd8f`). All seven tests
and Clippy passed. The Rust runner rejected all four invalid cases and
all seven regenerated OBJ files matched the Windows SHA-256 manifest.
This run covered the Rust component on the same physical host.
From a clean rc.3 checkout on Linux:

```sh
set -eu
cargo test --locked --offline
cargo clippy --locked --offline --all-targets -- -D warnings
cargo run --locked --offline --release --bin bench-rust -- target/obj > target/samples.csv
tail -n +2 benchmarks/obj-v1-sha256.csv | tr -d '\r' | while IFS=, read -r name hash; do
  printf '%s  target/obj/%s.obj\n' "$hash" "$name"
done > target/expected-sha256.txt
sha256sum -c target/expected-sha256.txt
test "$(find target/obj -maxdepth 1 -name '*.obj' -type f | wc -l)" -eq 7
test "$(awk -F, '$2 == "reject" {count++} END {print count}' target/samples.csv)" -eq 4
```

The [hosted digital replay](https://github.com/siddharthramputty/passive-optical-cad-benchmark/actions/runs/52080715309)
reproduced all seven Rust OBJ hashes and replayed Lean on Linux. Its
Windows job reproduced the seven FreeCAD native and STEP cases, seven
Rust OBJ reconstructions, and 30 retained-document edits per direction.
The [workflow](../.github/workflows/rust-replay.yml) is manually
dispatched with an explicit candidate tag or commit. Its checks ran
off-host. AnTT is covered by the separate local digital replay.

## Per-case geometry errors

The [error table](geometry-error-v1.csv) derives 21 comparisons from the
archived FreeCAD observations, covering seven cases across native FreeCAD,
STEP re-import and Rust OBJ reconstruction. For each coordinate group it
takes the largest absolute observed-minus-nominal value. The bounds
reference is `[0, 0, 0, width, height, thickness]`. The two midplane
section references are `[0, 0, width, height]` and
`[left, bottom, right, top]`. Nominal coordinates are converted from µm
to mm and volumes from µm³ to mm³ before comparison.

All 21 rows meet the frozen dimension and volume tolerances. The largest
aperture-coordinate difference was about 0.000000763 mm for the offset OBJ
case. The largest volume difference was about 0.000108 mm³ for the
fractional-mm OBJ case. These are differences from analytic nominal
geometry after import, with no claim about physical accuracy or a
full-surface distance.

The [v1 inputs](v1.csv) transcribe the frozen protocol at revision
`a66e5aa`. The [Rust samples](rust-v1.csv) are an initial maintainer run on
Windows 10.0.26200.0, Intel Core Ultra 9 275HX, Rust 1.99.0
(`b940084d7`), release LTO and `-C target-cpu=native`.
The measured runner source is included in this commit.

The CSV contains 30 recorded samples for each of seven valid cases, after
five warmups per case, and a diagnostic row for each of four invalid cases.
Timing covers Rust validation and in-memory OBJ serialization. The timing
does not isolate geometry creation from formatting or measure a persistent
CAD document update. Single-run timing variation is visible in the raw samples;
between-run and cross-host uncertainty have not been evaluated.

## FreeCAD comparison

[FreeCAD 26.3 portable for Windows](https://github.com/FreeCAD/FreeCAD/releases/tag/26.3)
was extracted into the ignored benchmark build directory after checking
the published SHA-256 digest `097f7bb05e43770583599ed9f079ae3a70649be23a776fa7c426cb33c3413a5a`.
The run used FreeCAD revision `bdfd04f951df2520c80ef7229a83e37b1d89d4a2`
and OCCT 8.0.2 on the same host as the Rust run. The embedded Python
[adapter](freecad_baseline.py) is used only to call the external FreeCAD
document and inspection APIs.

All seven valid native Part Cut models and all seven STEP re-imports met
the dimensional, aperture-slice, volume, solid and shell checks in the
adapter. The [JSON results](freecad-v1.json) contain the observed values
and 30 raw timing samples per valid case after five warmups. Invalid rows
were excluded using the frozen input classifications. The Rust run
independently checks those classifications.

FreeCAD timing covers adding the two editable boxes and the cut feature
to an empty document and recomputing that document. It excludes document
creation, STEP export and re-import, and the subsequent geometry inspection.
The Rust timings cover validation and in-memory OBJ serialization, so the
two timing series support separate workflow baselines. The paired edit in
both construction runs is a new build of the altered parameters. The
retained-document measurements below cover the actual FreeCAD edit.

Representative artifacts: [editable centered model](../examples/freecad-centered.FCStd)
and [centered STEP export](../examples/freecad-centered.step).

To reproduce from this repository root in PowerShell, use an extracted
official FreeCAD portable build and set `$fcRoot` to its directory:

```powershell
$env:Path = "$fcRoot/bin;$fcRoot/lib;$env:Path"
$env:PYTHONPATH = "$fcRoot/lib;$fcRoot/bin"
$env:APERTURE_CASES = (Resolve-Path benchmarks/v1.csv).Path
$env:APERTURE_BASELINE_OUTPUT = Join-Path $PWD 'target/freecad-results'
& "$fcRoot/bin/python.exe" benchmarks/freecad_baseline.py
```

## Rust OBJ interchange

The [third-party import record](freecad-obj-v1.json) covers all seven valid
Rust exports. FreeCAD 26.3 imported each OBJ as a closed 32-facet manifold.
A solid reconstructed from that mesh passed the same shape validity,
single solid and shell, bounds, interior slice and volume tolerances as the
FreeCAD STEP baseline. The mesh-to-shape sewing tolerance was 0.00001 mm.
FreeCAD's mesh manifold check concerns topology. The separate Rust export
test checks that the triangles tile the expected disjoint surface patches
for this family. See [O3 in the obligation register](../OBLIGATIONS.md).

After setting up the FreeCAD environment as above:

```powershell
cargo run --locked --release --bin bench-rust -- target/obj-v1 > target/obj-check-timings.csv
$env:APERTURE_OBJ_INPUT = (Resolve-Path target/obj-v1).Path
& "$fcRoot/bin/python.exe" benchmarks/freecad_obj_check.py
```

## Retained FreeCAD document edit

The [edit run](freecad-edit-v1.json) alternated between the centered and
changed-centered inputs in one FreeCAD document. Each timed step updates
the aperture tool width and placement, then recomputes the existing cut.
After each step, including warmups, the measured result passed the shape,
bounds, aperture, and volume checks outside the timed region.

| Edit target | Samples | Median | IQR |
| --- | ---: | ---: | ---: |
| changed-centered | 30 | 18.627 ms | 4.185 ms |
| centered | 30 | 19.016 ms | 4.946 ms |

IQR uses the median of each half of the sorted 30 samples. The Rust paired
case regenerates an OBJ from retained input parameters; FreeCAD updates an
existing feature graph. These measurements describe separate operations.
Run `benchmarks/freecad_edit.py` with the same FreeCAD environment as above.

## Peak working set

The [working-set samples](working-set-v1.csv) come from three fresh starts
per workload on the same Windows benchmark host. Windows reports the
child process's resident-memory high-water mark through
`Process.PeakWorkingSet64`. The observer queries the counter after the
workload writes a readiness marker and before it exits. The metric includes
runtime and library loading. It reports the monitored process rather than
its process tree.

| Workload | Median peak | Observed range |
| --- | ---: | ---: |
| Rust | 6.28 MiB | 6,586,368–6,590,464 bytes |
| FreeCAD | 84.82 MiB | 88,743,936–88,965,120 bytes |

The Rust workload validates cases and serializes OBJ into memory. The
FreeCAD workload builds editable features, inspects shapes, exports and
re-imports STEP, and saves models. The measurements characterize their
respective runs; they cannot establish memory efficiency for equivalent
operations.

Build the native release Rust runner and invoke the Windows observer with
an unused output directory:

```powershell
$env:RUSTFLAGS = '-C target-cpu=native'
cargo build --locked --release --bin bench-rust
./benchmarks/measure-working-set.ps1 -FreeCadRoot $fcRoot -OutputDirectory target/working-set-replay
```
