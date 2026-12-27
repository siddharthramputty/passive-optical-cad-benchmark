# Generative CAD benchmark report

Release candidate v0.1.0-rc.3. The subject is a passive rectangular optical
aperture plate. The [protocol](PROTOCOL.md) was frozen at [a66e5aa](https://github.com/siddharthramputty/passive-optical-cad-benchmark/commit/a66e5aa)
before execution. This candidate is available for independent reproduction.
It has no physical specimen measurements or independent release sign-off.
This candidate packages the [one-command digital replay](benchmarks/README.md#full-digital-replay),
the [Lean cross-check and witnesses](contracts/Aperture.lean), and the
[inspection packet](metrology/README.md). The frozen cases, tolerances,
and geometry format are unchanged from rc.2.

## Results

| Check | Observation | Evidence |
| --- | --- | --- |
| Domain classification | Seven accepted and four rejected as specified. A separate fixture checks malformed coordinates at the i64 limits. | [Frozen cases](benchmarks/v1.csv), [tests](tests/protocol.rs) |
| Exact arithmetic | For all seven accepted cases, the signed volume of the re-read OBJ equals the analytic integer reference. | [Rust validation and export tests](tests/protocol.rs) |
| Mathematical contracts | Seven Rattle AnTT declarations admitted with zero rejections and holes. | [Contract sources and reproduction](contracts/README.md) |
| Topology and embedding | The seven exports pass connectedness, cyclic vertex links, consistently oriented edge incidence, and exact surface tiling. Negative fixtures cover pinched vertices and faces across the aperture. | [Tests](tests/protocol.rs), [construction argument](OBLIGATIONS.md) |
| Professional baseline | FreeCAD 26.3 built seven valid editable Part Cut solids. All seven native solids and STEP rereads meet the prescribed checks. Maximum observed volume discrepancy is about 1.17 × 10⁻¹⁰ mm³. | [Baseline data](benchmarks/freecad-v1.json) |
| Third-party OBJ import | Seven Rust exports pass FreeCAD reconstruction and the prescribed bounds, section and volume checks. Maximum observed volume discrepancy is about 0.000108 mm³ after reconstruction. | [Import data](benchmarks/freecad-obj-v1.json) |
| Runtime | Rust validation and in-memory OBJ serialization had per-case medians from 5.3 to 7.1 µs. FreeCAD editable document feature construction had medians from 16.6 to 24.4 ms. Retained FreeCAD edits had medians of 18.63 and 19.02 ms in the two directions. | [Raw results and timing scope](benchmarks/README.md) |
| Peak working set | Three fresh starts per workload gave medians of 6.28 MiB for Rust and 84.82 MiB for FreeCAD. | [Samples and measurement scope](benchmarks/README.md#peak-working-set) |

The FreeCAD native B-rep exposes editable features and can write STEP. The
Rust pipeline exports exact decimal mesh coordinates and retains editable
source parameters. The execution scopes and representations differ, so
these observations support per-workflow baselines. They do not support a
general speed, memory, or accuracy ranking. The observed re-import deviation
is within the v1 tolerance. No broad performance or manufacturability
conclusion follows from one bounded plate family.

## Source and license inventory

| Material | Revision and use | Distribution status |
| --- | --- | --- |
| FreeCAD documentation | [0499378](https://github.com/FreeCAD/FreeCAD-documentation/tree/0499378a238ce4c77c643b9cc4a03d0947381e45), referenced for Box, Cut and interchange. | Linked only. |
| FreeCAD portable and OCCT | [FreeCAD 26.3](https://github.com/FreeCAD/FreeCAD/releases/tag/26.3) and OCCT 8.0.2, external baseline. See the [upstream license](https://github.com/FreeCAD/FreeCAD/blob/bdfd04f951df2520c80ef7229a83e37b1d89d4a2/LICENSE). | Executables are not bundled. Repository artifacts contain generated plate geometry and observations. |
| Rattle AnTT | [3237c14](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56), linked standard library for proof checking. | Reference and mount instructions only. |
| JCGM 100:2008 | [Uncertainty guidance](metrology/README.md) for documenting physical checks. | Linked only. |
| Original project source and data | Rust, AnTT contracts, external API adapters, the protocol and generated plate evidence in this repository. | Public repository. A project-wide reuse license has not been selected. |

## Release acceptance

1. Independently clone the candidate tag and run the commands in
   [README.md](README.md), [contracts/README.md](contracts/README.md) and
   [benchmarks/README.md](benchmarks/README.md). Record the commit, tool versions,
   artifact hashes, observed errors and rejects, and deviations from this report.
2. Review the mathematical correspondence and geometry argument in the
   [obligation register](OBLIGATIONS.md). A passing kernel check and a passing
   Rust test suite should each be tied to the claims they cover.
3. Build the centered specimen and record readings and uncertainty using
   the [metrology handoff](metrology/README.md). Keep the
   [physical validation issue](https://github.com/siddharthramputty/passive-optical-cad-benchmark/issues/2)
   open until evidence is available.
4. Record reviewer dispositions and open findings before cutting the
   reviewed baseline release.
