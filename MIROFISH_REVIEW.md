# MiroFish advisory prompt for the passive aperture plate

Use the public [v0.1.0-rc.2 candidate](https://github.com/siddharthramputty/passive-optical-cad-benchmark/tree/v0.1.0-rc.2)
and the [metrology handoff](metrology/README.md) as the only inputs.
Discuss the passive flat optical coupon only.

- The geometry reviewer identifies what the arithmetic and surface checks
  establish about the nominal model.
- The metrology reviewer challenges whether the proposed setup can measure
  the five specified dimensions with the required uncertainty.
- The reproduction reviewer identifies what a second team must record when
  replaying the tagged Rust, AnTT, and FreeCAD workflows.

Have the reviewers respond to one another's findings. Return three
prioritized issues with the current evidence, the proposed observation,
and the person who would verify it. Report disagreements and unresolved
questions. The output is advisory and cannot count as physical readings
or independent release sign-off.
