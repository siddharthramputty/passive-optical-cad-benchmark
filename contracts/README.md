# Aperture arithmetic contracts

The AnTT checker admitted all five declarations in
[`Aperture.antt`](Aperture.antt) with zero rejections and zero holes. The
natural-number model proves bounds on aperture spans, positivity of the
volume under the stated containment assumptions, and an upper bound of the
cube of the dimension cap. It uses the standard natural-number library.
This check does not enable native extensions or trusted interface mode.

The Rust validator's correspondence to the hypotheses is reviewed separately.
The checker result does not prove implementation equivalence, mesh topology,
or fixed-width conversion correctness.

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
