# Passive Optical CAD Benchmark

Generate the editable rectangular aperture plate specified by the
[benchmark protocol](PROTOCOL.md). The seven numeric fields in a v1 parameter
record are width, height, thickness, left, right, bottom and top, in µm.
The CLI writes indexed OBJ in millimetres and reports invalid input on stderr.

```powershell
$plateParameters = (Get-Content examples/centered.params -Raw).Trim() -split '\s+'
cargo run --locked --release -- @plateParameters > centered.obj
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

Use PowerShell 7.4 or later for native byte-preserving redirection. In other
shells, pass the fields in the same order and use byte-preserving redirection.

The current tests cover all eleven protocol cases and re-read every valid OBJ
to check decimal coordinates, outward signed volume, face area, oriented edge
incidence, Euler characteristic and repeated output. The
[obligation register](OBLIGATIONS.md) tracks additional evidence required.

The [staffing plan](STAFFING.md) defines the recruiting coordinator, expert
agent work samples, and review responsibilities.

The [physical measurement handoff](metrology/README.md) specifies what to
record for the centered prototype. No physical readings have been reported.
The [release candidate report](REPORT.md) records the benchmark results and
the remaining independent acceptance checks.

## Timing replay

```powershell
$env:RUSTFLAGS = '-C target-cpu=native'
cargo run --locked --release --bin bench-rust > target/rust-v1.csv
```

The Rust runner reads the frozen case table embedded from
[`benchmarks/v1.csv`](benchmarks/v1.csv). Each sample measures validation
and writing OBJ into a reused in-memory buffer. Process creation, compilation,
filesystem I/O, logging and warmups are outside the measurement. The paired
edit runs as a full regeneration with the changed input. FreeCAD is an
independent external comparator; these timings alone cannot establish a
speed advantage. See the [run record](benchmarks/README.md).
