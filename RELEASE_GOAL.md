# Release goal for the passive optical CAD benchmark

Ship a reviewed, reproducible release of the Rust aperture plate generator,
Rattle/AnTT arithmetic contracts, and FreeCAD comparison. Use the frozen
[v1 protocol](PROTOCOL.md) and
[`v0.1.0-rc.2`](https://github.com/siddharthramputty/passive-optical-cad-benchmark/releases/tag/v0.1.0-rc.2)
as the review baseline.

| Workstream | GitHub coordinator | Evidence required |
| --- | --- | --- |
| [Physical build and metrology](https://github.com/siddharthramputty/passive-optical-cad-benchmark/issues/2) | `siddharthramputty` | Name the operator. Produce the centered coupon, record its source revision and OBJ hash, and attach three raw readings per dimension, calibration evidence, uncertainty, and the v1 acceptance decision. |
| [Independent replay](https://github.com/siddharthramputty/passive-optical-cad-benchmark/issues/3) | `siddharthramputty` | Name a reviewer independent of implementation. Reproduce the tagged Rust, Rattle and FreeCAD results, record versions and artifact hashes, and report per-case discrepancies and review dispositions. |

The coordinator may designate different people to execute each workstream.
Record the confirmed operator and reviewer in the relevant issue when they
accept the assignment.

Release only when both issues contain checkable evidence and every material
claim in the [obligation register](OBLIGATIONS.md) has a recorded disposition.
Publish the reviewed tag with editable inputs, geometry exports, contracts,
raw results, and replay instructions. State any unsupported comparison
explicitly in the final report.
