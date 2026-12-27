# Project goal for the passive optical CAD benchmark

Deliver a finished passive optical CAD product that a second team can
reproduce and extend. The final tagged release includes the Rust aperture
plate generator, editable parameter files and geometry exports, checked
Rattle/AnTT contracts, a FreeCAD benchmark, a measured physical coupon,
and an independent reproduction report. A new user must be able to
regenerate the design family, verify the artifacts, inspect the physical
results, and trace material claims to their evidence. Use the frozen
[v1 protocol](PROTOCOL.md) and
[`v0.1.0-rc.3`](https://github.com/siddharthramputty/passive-optical-cad-benchmark/releases/tag/v0.1.0-rc.3)
as the review baseline.

## Bottleneck committee

When a bottleneck threatens the next milestone, Codex records the issue,
exact candidate revision, observed failure or missing evidence, and the
next decision it prevents. Ask Antigravity for a bounded second opinion
through the project-specific collaboration route. Bring in geometry,
verification, or metrology reviewers when their expertise addresses that
bottleneck. Codex coordinates the committee, continues available work,
and verifies findings before accepting them.

Keep the discussion going through successive, evidence-producing
handoffs while there is useful work. Record who received each task, what
they returned, and the next checkpoint. Reopen the committee discussion
when new evidence arrives or another bottleneck appears. Only report a
round as executed after a response or run is verified.

The current Antigravity request is CAD-RC3-01, bridge message 4178, for
the physical measurement and independent replay issues. A reply has yet
to be confirmed. The bridge is a handoff channel; continuous background
execution has not been established.

## Scope and evidence

The [first-principles design review](DESIGN_REVIEW.md) connects the
coupon geometry, fabrication handoff, and measurement plan.

1. **Specify.** Keep the parameter schema, units, domain, degenerate cases,
   and acceptance tolerances traceable to the frozen protocol. Record any
   amendment and preserve the original comparison.
2. **Prove and test.** Maintain the mathematical obligation register with
   assumptions, implementation links, checked contracts, boundary tests,
   and counterexamples. Document which properties are machine-checked.
3. **Generate.** Rebuild editable parameter records and deterministic OBJ
   models. Verify input rejection, geometry, topology, dimensional fidelity,
   and interchange for the entire frozen case set.
4. **Compare.** Reproduce the FreeCAD reference models and round trips.
   Publish per-case errors, validity, runtime, edit timings, and memory with
   the observation boundary and uncertainty. Limit comparative claims to
   equivalent operations and supporting evidence.
5. **Audit.** Link sources, licenses, tool versions, commands, revisions,
   results, and remaining findings. Replay the Rust tests, Clippy, Rattle
   checks, and external CAD checks from the candidate tag.
6. **Measure.** Build the centered coupon and publish calibrated raw
   observations against the predefined physical acceptance rule.
7. **Review and release.** Obtain an independent reproduction and disposition
   for each material claim. Publish the reviewed tag with the source,
   models, exports, raw data, audit records, and technical report.

## Ownership

| Workstream | GitHub coordinator | Evidence required |
| --- | --- | --- |
| [Physical build and metrology](https://github.com/siddharthramputty/passive-optical-cad-benchmark/issues/2) | `siddharthramputty` | Name the operator. Produce the centered coupon, record its source revision and OBJ hash, and attach three raw readings per dimension, calibration evidence, uncertainty, and the v1 acceptance decision. |
| [Independent replay](https://github.com/siddharthramputty/passive-optical-cad-benchmark/issues/3) | `siddharthramputty` | Name a reviewer independent of implementation. Reproduce the tagged Rust, Rattle and FreeCAD results, record versions and artifact hashes, and report per-case discrepancies and review dispositions. |

The coordinator may designate different people to execute each workstream.
Record the confirmed operator and reviewer in the relevant issue when they
accept the assignment.

The [maintainer technical review](MAINTAINER_REVIEW.md) records current
dispositions and evidence for handoff.

## Work that can continue before final acceptance

Advance the computational and review work independently of specimen
availability. Prioritize changes that help a second team reproduce results
or resolve a specific open obligation. Keep each change traceable to the
candidate revision and the frozen protocol.

| Next improvement | Evidence of progress |
| --- | --- |
| Make the replay easier to verify | A clean checkout produces a case-by-case verdict and artifact checksums, with commands and tool versions recorded. |
| Tighten the mathematical audit | Each material claim points to its assumptions, a checked statement or test, and the exact implementation it covers. |
| Prepare the physical handoff | The inspection drawing, editable model, blank measurement sheet, and quote requirements are linked from one place. |
| Review candidate findings as they arrive | Record the reviewer, checked revision, evidence, and disposition. Use advisory reviews to improve checks and retain outside reproduction as a release requirement. |

Record software and documentation improvements on main. Publish a new
candidate when a material replay or evidence defect warrants one. The
reviewed release still requires the physical and independent evidence
listed above.

## Keeping the goal current

Treat the tagged release and its issue records as the source of release
status. At each handoff and before changing the release status, check the
current candidate tag, the linked issue evidence, and the obligation
register. Update this document when the candidate, acceptance evidence,
ownership, or protocol changes. Record the revision and reason when an
acceptance criterion changes, keeping the original protocol available.

The candidate remains a prerelease. Issues #2 and #3 track physical and
independent evidence, respectively. The candidate packages the
[digital replay](benchmarks/README.md#full-digital-replay),
[Lean 4 cross-check](contracts/Aperture.lean), and
[measurement handoff](metrology/README.md).

Release only when both issues contain checkable evidence and every material
claim in the [obligation register](OBLIGATIONS.md) has a recorded disposition.
Publish the reviewed tag with editable inputs, geometry exports, contracts,
raw results, and replay instructions. State any unsupported comparison
explicitly in the final report.
