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
CAD document update. Peak working set and professional baseline results
are pending. Single-run timing variation is visible in the raw samples;
between-run and cross-host uncertainty have not been evaluated.
