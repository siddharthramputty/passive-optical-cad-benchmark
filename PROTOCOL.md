# Passive optical aperture plate benchmark

Protocol v1. This document fixes the comparison before either implementation is run. The plate is a passive optical bench coupon with a single rectangular opening. Its geometry has an exact analytic reference, an editable solid-CAD construction, a nontrivial through-hole topology, and dimensions that can be measured on a physical specimen.

## Parameter domain

Use integer micrometres in the versioned input model and right-handed XYZ coordinates. The outer plate is the closed box from the origin to `(width, height, thickness)`. The aperture in XY is `[left, right] × [bottom, top]` and runs through the thickness. The intended solid is the closure of the box minus the aperture interior. Outer dimensions each lie in `[1, 100000]` µm. The opening spans at least 1000 µm on each axis. Wall distances to all four outer sides are at least 1000 µm. Reject infeasible inputs before constructing or exporting geometry.

The reference volume in µm³ is `(width × height − (right − left) × (top − bottom)) × thickness`. Compute exact integer reference values before converting to mm³. Mesh exports use millimetres. For v1 use indexed OBJ with an explicit unit comment and an editable parameter file as the design source.

## Fixed case set

Column order is width, height, thickness, left, right, bottom, top, in µm.

| Case | Input | Classification |
| --- | --- | --- |
| centered | 60000, 45000, 3000, 20000, 40000, 15000, 30000 | valid |
| offset | 57000, 43000, 2700, 2500, 27500, 3700, 28700 | valid |
| minimum-wall | 20000, 18000, 2000, 1000, 19000, 1000, 17000 | valid |
| minimum-opening | 20000, 18000, 2000, 8000, 9000, 5000, 6000 | valid |
| fractional-mm | 61111, 43333, 3333, 1111, 33333, 2222, 34444 | valid |
| maximum-size | 100000, 100000, 100000, 1000, 99000, 1000, 99000 | valid |
| changed-centered | 60000, 45000, 3000, 19000, 40000, 15000, 30000 | valid paired edit |
| touching | 20000, 18000, 2000, 0, 19000, 1000, 17000 | reject wall |
| reversed | 20000, 18000, 2000, 9000, 8000, 5000, 6000 | reject aperture |
| zero-thickness | 20000, 18000, 0, 8000, 9000, 5000, 6000 | reject dimension |
| oversized | 100001, 18000, 2000, 8000, 9000, 5000, 6000 | reject dimension |

## Professional baseline and comparison

Use FreeCAD Part Box for the outer plate, a second Box placed at the prescribed XY coordinates with Z extent from 1 mm below to 1 mm above the plate, and an editable Part Cut. Validate using FreeCAD's shape checks and inspect the resulting bounds and volume. Apply the same input validation rules before using either generator. Record FreeCAD and OCCT versions, release origin, host, and settings. The FreeCAD executable is not yet resolved on this host.

The primary comparison is each implementation versus the exact reference. Compare representation-neutral properties: bounds, volume, connectedness and through-opening topology. Report STEP results for FreeCAD and OBJ results for Rust by format. An indexed surface mesh with editable source parameters and a parametric boundary representation support different downstream editing operations.

| Metric | Criterion or reporting rule |
| --- | --- |
| Input classification | All 11 rows must match. Report each violation for rejected cases. |
| Dimensions and aperture | Absolute error at most 0.001 mm per tested extent after export and re-import. Verify the aperture by its rim or an intersecting XY interior slice. |
| Volume | Absolute error at most max(0.001 mm³, 1e-8 × exact reference volume in mm³). |
| Topology | One connected closed oriented boundary with genus one. For triangle output, check nonzero area, consistent winding, two incident triangles per edge, vertex neighborhoods, and no unexpected intersections. |
| Determinism | Identical Rust input and revision produce byte-identical parameter and OBJ output on repeated runs with the pinned toolchain. |
| Performance | Report process startup separately where observable. Use 5 warmups and 30 measured operations per valid case for in-process measurements. Report median and interquartile range, peak working set and measurement scope, and separately report the paired edit. Record unavailable metrics. Make speed claims only for equivalent operations and observation boundaries. |

## Physical check

Select the centered specimen before running the comparison. Measure overall width, height, thickness, and aperture width and height with a calibrated instrument. Record instrument identity, resolution, calibration status, material, build method, specimen ID, and room temperature. Measure each dimension three times, repositioning the instrument between readings. The aperture walls are measured at the same height on both sides. Retain raw readings and the uncertainty estimate. Proposed acceptance is an absolute error plus expanded uncertainty of at most 0.25 mm for each measured dimension. Record the coverage factor and uncertainty components used. This check concerns dimensional fidelity only.

## Sources

- [FreeCAD Part Box documentation](https://github.com/FreeCAD/FreeCAD-documentation/blob/0499378a238ce4c77c643b9cc4a03d0947381e45/wiki/Part_Box.md), parametric cuboid and coordinate placement.
- [FreeCAD Part Cut documentation](https://github.com/FreeCAD/FreeCAD-documentation/blob/0499378a238ce4c77c643b9cc4a03d0947381e45/wiki/Part_Cut.md), editable subtraction.
- [FreeCAD shape export documentation](https://github.com/FreeCAD/FreeCAD-documentation/blob/0499378a238ce4c77c643b9cc4a03d0947381e45/wiki/Topological_data_scripting.md), shape inspection and interchange context.

The project uses these sources as references. No upstream code or model has been incorporated. Confirm licenses at the relevant revision before incorporating material.
