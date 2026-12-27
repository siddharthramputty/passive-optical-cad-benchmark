# Benchmark run record

The [v1 inputs](v1.csv) transcribe the frozen protocol at revision
`a66e5aa`. The [Rust samples](rust-v1.csv) are an initial maintainer run on
Windows 10.0.26200.0, Intel Core Ultra 9 275HX, Rust 1.99.0
(`b940084d7`), release LTO and `-C target-cpu=native`.
The measured runner source is included in this commit.

The CSV contains 30 recorded samples for each of seven valid cases, after
five warmups per case, and a diagnostic row for each of four invalid cases.
Timing covers Rust validation and in-memory OBJ serialization. The timing
does not isolate geometry creation from formatting or measure a persistent
CAD document update. Peak working set remains pending. Single-run timing variation is visible in the raw samples;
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
both runs is a new build of the altered parameters. A persistent-document
edit comparison and independent OBJ import remain open.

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
