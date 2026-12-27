# Virtual prototype of the optical aperture coupon

The prototype is the centered 60 × 45 × 3 mm plate with a 20 × 15 mm
through-opening. Use the [editable parameters](examples/centered.params),
[Rust OBJ](examples/centered.obj), [supplier STL](metrology/centered-optical-coupon.stl),
[FreeCAD solid](examples/freecad-centered.FCStd), [STEP](examples/freecad-centered.step),
and [inspection drawing](metrology/centered-inspection.pdf).

## Geometric optical simulation

The ideal ray model assumes an opaque plate, a rectangular opening with
parallel walls, and parallel rays. Let each input angle describe the slope
relative to the plate normal in its own coordinate plane. Across thickness
`t`, the lateral shifts are `t tan(θx)` and `t tan(θy)`. The entrance
area admitting rays through both faces is the overlap of two translated
rectangles. Multiply the two remaining spans after subtracting the absolute
shifts and clipping each span at zero.

| Component angles | Clear entrance area | Fraction of normal-incidence clear area |
| --- | ---: | ---: |
| 0°, 0° | 300.00 mm² | 100% |
| 30°, 30° | 242.38 mm² | 80.8% |
| 60°, 60° | 145.13 mm² | 48.4% |
| 0°, 80° | 0 mm² | 0% |

The fractions describe straight-line geometric overlap in the entrance
plane. Diffraction, scattering, coating and material effects are outside
this model.

## Virtual inspection

The synthetic worksheets use assumed 0.050 mm expanded uncertainty and
three invented readings per dimension except in the pending case.

| Case | Aperture-width outcome | Expected process decision |
| --- | --- | --- |
| Pass | 20.040 mm corrected mean, 0.090 mm acceptance bound | Pass all five simulated dimensions |
| Fail | 20.230 mm corrected mean, 0.280 mm acceptance bound | Fail aperture width under the 0.250 mm rule |
| Pending | One aperture-width reading missing | Keep the inspection unresolved |

From the repository root, run:

```text
cargo run --locked --bin virtual-coupon -- target/virtual-coupon
cargo run --locked --bin check-metrology -- target/virtual-coupon/synthetic-pass.csv
cargo run --locked --bin check-metrology -- target/virtual-coupon/synthetic-fail.csv
cargo run --locked --bin check-metrology -- target/virtual-coupon/synthetic-pending.csv
```

Choose an unused output directory. The expected checker exit codes are
0, 1 and 2, respectively. The generated centered OBJ matches the benchmark
hash. Run the [digital replay](benchmarks/README.md#full-digital-replay) for
the full geometry and proof checks. These virtual results exercise the
prototype workflow. No physical measurements are included.
