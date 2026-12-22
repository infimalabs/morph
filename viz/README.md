# Morph visualizer

**What changes the answer: a new reading, a new limit, or a change to the state itself?**

## Run

Install Trunk once with `cargo install trunk`. From `viz/` run:

```sh
trunk serve --release
```

Open the local address in a WebGL2 browser. Choose **Guide → Tour of every
view**, then pick a question. The prompt above the controls tells you what
to change. Start with **Can two equal energies hide a difference?**:
press **Capture ports 1 & 2**, then compare **Sum ÷ √2** and **Difference ÷ √2**
at 10. Try [the same rows in a different order](docs/views.md#does-the-order-matter)
with **Capture with steps**.

Try [a repriced cut under a motion limit](docs/views.md#search-cut-after-repricing),
[a service forecast with uncertain durations](docs/views.md#service-horizon),
or [the next turn after a restart](docs/views.md#credit). The [viewer
reference](docs/views.md) gives the matching Rust calls and replay cases.
The links set controls, not live captures, histories or accounts.

### Can a radius pick out just the eight gold dots?

In the same Guide, choose **Radius test**. Move **Progress** one step left
to 0.99. Open **Via** and add **sphere**. Both trips keep the same eight
nearest. [Which leaves a gap?](docs/lab.md#what-does-bend-keep)

Remove the stop. Return to 1. Press **Next point here**, then move back
one step. The pin follows arrival 8, not 0.
[Check the centres without drawing](docs/sources.md#read-lab-addresses-without-a-browser).

`trunk build --release` writes `dist/`. The viewer calls `morph` through
WebAssembly, not the reverse. The checkout includes the Wasm target in
`rust-toolchain.toml`; select `-p morph-viz` or `--workspace` from the root.

## Check

`cargo test -p morph-viz` checks native geometry and camera. For rendered
checks, run `trunk serve --release --no-autoreload` here and open these
paths at `http://127.0.0.1:8080` in a WebGL2 browser. Each reports PASS or
FAIL; use `--port` to change the local port.

- [Tour](tests/tour.html) follows every stop at desktop and phone widths and checks the named library calls or the decisions they drive.
- [Knife](tests/knife.html) compares disk labels with pixels inside and outside a bore.
- [Rate walks](tests/walks.html) checks [when Progress pauses and what links restore](docs/views.md#rate-keyboard-and-snapping).
- [Spacing](tests/spacing.html) checks [stale replies and chart cutoffs](docs/lab.md#why-cant-an-old-spacing-reply-overwrite-a-new-one).
- [Memory](tests/memory.html?picture=square:100000:plastic&picture=disk:4096) switches from square to disk, then compares the disk’s spacing readings with a fresh viewer’s.
- [Service](tests/service.html) checks per-job caps and a shared longest-first pool, including refusal and restored controls at desktop and narrow widths.
- [Paired projection](tests/projection.html) checks energies, peak steps and turn choices against raw rows at desktop and phone widths, including partial rows, overflow and recovery.

See [Lab spacing](docs/lab.md#color-and-spacing) for what the figures mean and how to replay their checks.
