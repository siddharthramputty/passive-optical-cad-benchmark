# Aperture arithmetic contracts

The AnTT checker admitted all seven declarations in
[`Aperture.antt`](Aperture.antt) with zero rejections and zero holes. The
natural-number model proves bounds on aperture spans, positivity of the
volume under the stated containment assumptions, and an upper bound of the
cube of the dimension cap. The two additional validator-facing declarations
derive strict ordering from positive minimum differences and apply that
derivation to plate volume. The proof uses the standard natural-number library.
This check does not enable native extensions or trusted interface mode.

## Rust correspondence argument

An accepted `Plate` has positive width, height, thickness, left wall and
bottom wall by the explicit tests in `TryFrom<Parameters>`. The opening
tests imply that `right` exceeds `left` and `top` exceeds `bottom`, so
all seven accepted fields are nonnegative and can be interpreted as naturals.
The validator widens to i128 before evaluating the signed distances.
An accepted right wall, top wall and vertical opening are each at least
1000 µm, satisfying the corresponding three premises of
`volume-positive-from-validator-bounds`.

For accepted inputs both opening spans are bounded by the outer dimensions.
Each area product fits below or at (10^{10}) µm². Positivity of the gap
prevents subtraction underflow, and `plate-volume-bounded` bounds the final
product by (10^{15}) µm³. These bounds fit i64. This is a maintainer
correspondence argument supported by Rust boundary tests. The checker
does not execute the Rust code or prove implementation equivalence.

## Reproduction

Use the Rattle checkout at
[`3237c1496bb7566637d2bacf51c67d8c984d4e56`](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56)
and its AnTT standard library. On the tested Linux host the checkout
was at `/root/rattle`, with `antt` on PATH. From this repository's root:

```sh
work=$(mktemp -d)
mkdir "$work/src"
cp contracts/*.antt "$work/src/"
printf '%s\n' '{"name":"aperture","mounts":{"std":"/root/rattle/antt/lib"}}' > "$work/antt-project.json"
cd "$work"
antt check --no-cache src/Aperture.antt
```

Adjust the mount to the pinned checkout's actual standard library path.
The verified WSL checker reported build
`src-84206f3683e9863fa6b36ad2603925dcde76001f6a97e32112480b8f396e57ec.bid-74e978aad8f90636f1dd0d3b6ead630d97501e06`.

## Lean 4 cross-check

[`Aperture.lean`](Aperture.lean) checks positive volume, the symbolic cap,
and the final i64 bound using only Lean's bundled library. Run
`lean Aperture.lean` from this directory to use the pinned Lean 4.35.0.
Lean reports `propext` and `Quot.sound` for the positivity theorem.
The symbolic and concrete bound theorems report no axioms. The source
of the mathematical model is the [frozen benchmark protocol](../PROTOCOL.md).
The [source notes](SOURCE_NOTES.md) identify the cross-section and calculus
references used to review the volume derivation.

The checked file also includes a concrete centered-plate volume witness,
zero-volume controls for zero thickness and an aperture that fills the
plate, and a reversed-bounds counterexample. That last case retains
positive volume under natural-number subtraction. It illustrates why
the O2 proof cannot establish O1 parameter acceptance.

### Leanstral check

A local Leanstral 128×3.9B IQ3_XXS run proposed a positivity theorem for
the same passive plate arithmetic. With a 384-token output cap, its draft
used a left-multiplication lemma where the goal required right
multiplication and left the area and final product goals unsolved.
Lean 4.35.0 rejected it. The checked source above was written separately.
The model run is recorded as a failed candidate, with no accepted proof
attributed to Leanstral.
