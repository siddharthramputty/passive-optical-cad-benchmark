# First-principles design review

The finished product is a reproducible passive optical aperture benchmark
with a fabricated and measured reference coupon. For the first specimen,
keep the geometry simple enough to derive exactly, fabricate as one piece,
and inspect with five direct measurements.

## Requirements and consequences

| Requirement | Design choice | Evidence |
| --- | --- | --- |
| Define a rectangular clear opening | One centered 20 × 15 mm through-opening | Verify both spans at a marked common depth. Centering and clear-through depth need separate observations if claimed. |
| Provide a reproducible external boundary | One flat 60 × 45 × 3 mm plate | Compare width, height, and thickness against the frozen protocol. |
| Preserve a checkable geometry reference | Straight walls and a constant section | The cross section is 60 × 45 − 20 × 15 = 2400 mm². At 3 mm thickness the nominal volume is 7200 mm³, with side margins of 20 mm and end margins of 15 mm. |
| Hand the design to manufacturing and inspection | Editable Rust parameters, unit-labelled files, and five numbered drawing callouts | Compare the imported CAD bounds before fabrication and identify the exact specimen and artifact afterward. |

The selected benchmark has no defined load, wavelength, mounting interface,
or surface requirement. Its 3 mm thickness is a frozen benchmark dimension.
Strength, optical throughput, and fabrication yield require their own
requirements and evidence before optimization.

## Product and process decisions

1. **Challenge each feature.** Retain the opening, outer boundary, and
   thickness because each has a measurable role. Leave fasteners, ribs,
   finishing operations, and assembly fixtures outside the first coupon.
2. **Design the inspection with the part.** Feed the same geometry and
   numbered dimensions into the build and inspection handoffs. Compare
   feasible fabrication routes by delivered part, measurement coverage,
   uncertainty, lead time, and total cost. Record any geometry compensation
   before fabrication.
3. **Build one, then act on the evidence.** Freeze the specimen file and
   compare three repositioned readings per dimension with the agreed
   rule. If a dimension misses, distinguish instrument or setup bias from
   geometry conversion or fabrication error before revising the design.
4. **Automate repeatable checks.** Use the Rust worksheet checker and
   existing digital replay for deterministic work. Keep the physical
   reading, uncertainty assessment, and independent review tied to the
   responsible operator or reviewer.

The operating approach borrows from Tesla's public discussion of designing
the product and manufacturing process together and reducing unnecessary
operations. [Tesla Investor Day, vehicle design and manufacturing](https://www.youtube.com/watch?v=Hl1zEzVUV7w)

## SpaceX-inspired test and revision cycle

SpaceX publicly describes setting test objectives, gathering data from real
hardware, and using findings to choose corrective actions. The practice
applies here to the passive coupon's first-article test.
[SpaceX test and corrective-action update](https://www.spacex.com/launches/starship-flight-7/)

| Checkpoint | Evidence and decision |
| --- | --- |
| Before fabrication | Pin the CAD file and checksum. Agree on units, measurement locations, uncertainty inputs, and the report the operator will return. |
| First specimen | Inspect the five dimensions using the frozen rule. Record every reading, the calibration reference, and any visible defect. |
| Disposition | If all five pass with sufficient evidence, retain the specimen and its record. If a result fails, identify which part of the build or measurement chain explains it. If the evidence is incomplete, request the missing measurement or uncertainty information. |
| Next iteration | Change one identified cause where practical. Record the change and expected effect before retesting. Repeat the original checks and preserve the first run alongside the new result. |

Run the independent digital replay in parallel with fabrication. It can
resolve a reproducibility finding before the specimen arrives, while
physical acceptance still depends on the measured coupon.

## Next decision

Select a build and inspection provider or a local operator who can return
the raw readings, calibration evidence, and uncertainty in the
[measurement handoff](metrology/README.md). Price, lead time, process
capability, and physical conformance are still open. Record the decision
and evidence in [issue #2](https://github.com/siddharthramputty/passive-optical-cad-benchmark/issues/2).
