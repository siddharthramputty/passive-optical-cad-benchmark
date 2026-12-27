# Maintainer technical review of v0.1.0-rc.2

Codex reviewed the release candidate as a contributor to the implementation.
This review and its checks are available to the independent reviewer.

| Obligation | Maintainer disposition | Evidence and scope |
| --- | --- | --- |
| O1 Domain | Accept for the implemented v1 validator | The CLI, rejection fixtures, and extreme signed inputs were checked. A supplementary test checks the two minimum opening spans, four minimum walls, lower thickness and all three upper size boundaries at one-micrometre increments. |
| O2 Arithmetic | Accept for validated plate inputs | Seven AnTT declarations passed again without cache, holes, or rejections. The Rust correspondence argument bounds individual area products by 10¹⁰ and the volume by 10¹⁵ in µm units. The checker is evidence for the mathematical model; the code correspondence is based on inspection and tests. |
| O3 Geometry | Accept for the rectangular aperture family | The export tests check oriented edge incidence, connectivity, cyclic vertex links, Euler characteristic, and matching triangles to each disjoint region of the expected surface. The negative fixtures check a pinched vertex and a face bridging the aperture. |
| O4 Interchange | Accept for the tested OBJ and STEP workflows | FreeCAD reports seven passing OBJ reconstructions and seven passing baseline STEP round trips. Bounds, aperture slices, and volume were checked under the frozen tolerances. |
| O5 Parameter update | Accept for the frozen paired case | Full regeneration passes for both inputs. The retained FreeCAD document passed both edit directions. Timing scopes differ, so this evidence supports no cross-tool speed claim. |
| O6 Physical validation | Evidence pending | The centered OBJ hash matches the handoff. No fabricated specimen, calibrated instrument reading, or uncertainty record was accessible in this review. |

The current source passed seven Rust tests and Clippy with warnings denied.
The candidate's runtime behavior is unchanged by the supplementary test.
The reviewed tag still requires the
[independent reproduction](https://github.com/siddharthramputty/passive-optical-cad-benchmark/issues/3)
and the [physical measurement record](https://github.com/siddharthramputty/passive-optical-cad-benchmark/issues/2).

## Magnitude advisory review

Magnitude identified five review topics: clean-checkout replay, scope of
the AnTT contracts, geometric coverage of the FreeCAD comparison,
correlated readings, and the limits of dimensional acceptance.
The checked contracts support arithmetic claims. The exported surface
partition and FreeCAD import checks provide separate geometric evidence.
The FreeCAD comparison records bounds, midplane aperture slices, and
volume. No full-surface distance result is claimed for the FreeCAD solids.
The metrology handoff now explains how to record shared bias and
supplementary geometric observations. Magnitude provided an advisory
response. It did not reproduce the candidate or measure a specimen.

## Cross-review of the physical handoff

The source and metrology reviewers exchanged findings directly. They
agreed that the cross-section derivation establishes exact nominal volume.
For the physical aperture-width check, mark a common height on the
opposing walls and retain all three separately repositioned readings,
the calibration reference, and expanded uncertainty. Keep the other four
measurements and record centering or flatness observations separately.

The [MiroFish advisory prompt](MIROFISH_REVIEW.md) is ready for an
authorized isolated project. No MiroFish output was used for this review.

## Focused three-audit pass on O1 and O2

1. **Semantic fidelity.** A swarm reviewer identified a gap between domain
   acceptance and the positivity theorem. The Lean file now checks four
   concrete cases, including a reversed opening that has positive
   natural-number-model volume. Rust rejects such bounds. The checked
   arithmetic cannot replace the Rust acceptance predicate.
2. **Kernel replay.** Lean 4.35.0 compiled `Aperture.olean` and
   `leanchecker -v Aperture` replayed it successfully. The proof axiom
   reports were unchanged. Rust tests and Clippy passed, and a no-cache
   AnTT run admitted all seven declarations with zero rejections or holes.
3. **Source and claim review.** The mathematical rationale is traceable to
   the frozen protocol and the [source notes](contracts/SOURCE_NOTES.md).
   The arithmetic is a cross-check of an established volume formula.
   No novelty, physical conformance, or independent sign-off is claimed.

This pass covers the passive aperture arithmetic only. DeepCode and a
separate Swarm connector were not available; the second review came from
a bounded Codex subagent.
