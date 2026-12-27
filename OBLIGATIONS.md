# Mathematical and verification obligations

Revision v1 of the [protocol](PROTOCOL.md) defines the domain, test inputs and acceptance tolerances. The roles below are review assignments to fill. Evidence is open until there is a reproducible result with the applicable revision and artifacts.

| ID | Claim and assumptions | Derivation or independent check | Implementation target | Status |
| --- | --- | --- | --- | --- |
| O1 | Validation accepts precisely the specified dimension, opening and wall domain. | Boundary tests on every inequality, valid and rejected protocol inputs, and checked arithmetic for all parsed integers. | Rust parameter validator, Rattle domain contract | Open |
| O2 | Valid integer inputs have a positive exact reference volume with no overflow. | Strict containment implies a positive cross-section and thickness is positive. The product is at most 100000³ µm³, which fits signed 64-bit arithmetic. Compare computed and reference values by independent calculation. | Rust reference calculation, Rattle bounds contract | Open |
| O3 | A valid model has one embedded closed orientable boundary of genus one. | The planar base is a rectangular ring. Its extrusion is a solid torus. Verify edge incidence and orientations, local vertex neighborhoods, connectedness, Euler characteristic and intersections for exported triangulation. | Rust geometry and validator | Open |
| O4 | Export preserves coordinates, indices, topology and measured dimensions within protocol tolerances. | For integer µm coordinates, three decimal positions in mm suffice to encode vertices exactly as decimal literals. Independently re-import, check units, calculate bounds and signed volume, and inspect aperture and topology. Round-trip checks must cover the exported artifact. | Rust exporter and independent reader | Open |
| O5 | Changing only the prescribed parameter regenerates the corresponding aperture while preserving other bounds. | Compare paired inputs, validate both exports and measure the aperture edge displacement against the prescribed edit. | Rust CLI benchmark runner | Open |
| O6 | One physical specimen agrees with the design within the declared dimensional tolerance. | Independent measurements with repeated setup, calibrated instrument and uncertainty budget. | Metrology worksheet and reviewed report | Open |

## Review assignments

The initial Rust domain and analytic volume checks are implemented in
`src/lib.rs`. The seven accepted and four rejected protocol cases pass
`cargo test --locked`, including a separate extreme-coordinate check.
`cargo clippy --locked --all-targets -- -D warnings` passes. The
[AnTT contracts](contracts/README.md) establish span and volume properties in
the natural-number model, including the implication from positive validator
distances to strict containment. The accompanying maintainer correspondence
argument links accepted Rust values and intermediate i64 bounds to those
hypotheses. O1 and O2 remain open for independent review.

The indexed OBJ generator is in `src/mesh.rs`; the CLI is in `src/main.rs`.
The tests independently parse the exported decimal vertices and face indices
for each valid input. They verify dimensions, exact signed volume, positive
triangle area, paired edge orientation, connectedness, cyclic vertex links,
Euler characteristic and repeatability. A negative fixture joins two closed
tetrahedral shells at one shared vertex and is rejected by the link test.

For O3, the analytic construction partitions each horizontal ring into four
convex trapezoids by joining corresponding outer and inner corners. Each
joining segment lies in a separate corner rectangle because the aperture is
strictly interior. The patch interiors are disjoint, and a diagonal splits
each convex trapezoid into two triangles. The inner and outer vertical walls
lie above distinct planar perimeter edges and meet the rings only at their
boundary edges. The exported coordinates and faces are now matched to that
partition, accepting either diagonal per patch and requiring each triangle
exactly once. A regression fixture with a face bridging the aperture is
rejected. This is a geometry-specific check of the exported aperture family.
O3 remains open for independent review. For O4,
[FreeCAD independently imported and measured](benchmarks/freecad-obj-v1.json)
all seven OBJ exports within the protocol tolerances. For O5 the paired
input passed full regeneration. The
[FreeCAD retained-document edit](benchmarks/freecad-edit-v1.json) also passed
shape and dimension checks both ways. Independent review of the results is pending.

| Workstream | Owner | Reviewer |
| --- | --- | --- |
| Benchmark protocol and Rust implementation | Codex, initial implementation | Open |
| Mathematical obligations and Rattle contracts | Open | Open |
| FreeCAD baseline and interchange validation | Open | Open |
| Physical specimen and dimensional metrology | Open | Open |
| Independent replay and release acceptance | Open | Open |
