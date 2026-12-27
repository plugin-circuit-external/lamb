# lamb

A WCLAP port of [lamb](https://github.com/magnetophon/lamb-rs) 2.1.0 by Bart Brouns (AGPL-3.0). It is not an official build.

Build: `scripts/build-port.sh ../lamb` in `circuit-forge`. It fetches Rust 1.94.1 by itself. The versions of the crates are those of the
original's `Cargo.lock`.

## What works

Tried by script in the kit's test page, in Chromium: all sliders, typing a value, all switches, the graphs with sound, loading a state while the
editor is open, damaged states, reopening the editor. The editor looks like the original's picture, `images/lamb.png`.

The sound was compared with the original, built natively for arm64: 186 renders with every parameter, random settings and moving
parameters, 44.1 to 192 kHz, blocks of 64 to 1024 samples. 181 are identical to the bit, and the others differ by less than -145 dB. With the
same maths library in both, all 186 are identical. Input and output are limited to 40 dBFS, which the original's extreme gains can exceed: its
samples above that were limited, too, for this comparison.

One NaN, infinite or huge sample doesn't silence it for good. With "adaptive release" at 100 %, lamb is a slow leveler: after a single peak of 20 dBFS
it takes 7 to 8 seconds until the level is back, after one of 40 dBFS 16 to 25. That is the original's release, not a fault. A reset ends it at once.

## What to know

- lamb is heavy, as its author says. At 192 kHz it takes several times as much as at 48 kHz.
- In the latency mode "minimal", the latency changes with attack, release hold and lookahead. The host then starts the plugin again, and the sound
  has a gap. The mode "fixed", the default, doesn't have this.
- The corner resizes the window. A state with another size, loaded while the editor is open, doesn't change the size.
- Not tested: the page in a native host, touch.

## What was changed

- `src/lib.rs`: in the module `wclap/src/module.rs` takes the place of the editor. The original gives its graphs every sample under a
  lock. The module writes the peaks and the smallest gain of every 8 samples to a buffer of a fixed size, without a lock, and counts the
  histogram's bins itself. The editor in the page (`wclap/src/page.rs`) puts them into the original's graphs.
- Fixed, as the original has them, too:
  - A sample that is no finite number ended the plugin when the editor was open. It counts as 0 now, and a huge one comes out with 40 dBFS at most.
  - `reset()` left up to 100 ms of old sound in the delays.
  - The graphs "left" and "right" were shown when the editor opened, also when they were switched off.
  - A new time for the graphs waited for the audio to run.
- The latency is known before the first block. The original reports it after it, and hosts start it a second time then.
- The table of the attack and release shapes, 7 to 29 MB, is calculated once for all instances instead of at each start.
- [cyma](https://github.com/magnetophon/cyma), the graphs, is in `wclap/cyma`: the address in `Cargo.toml` no longer exists. The commit is
  the same and its source is unchanged.
- [anymap](https://github.com/chris-morgan/anymap) is in `wclap/anymap` with one line changed, which today's Rust refuses to compile.
- `faust-types` comes without JACK, NIH-plug without its standalone program and VST3.
- New are this folder, `.github/workflows/wclap.yml` and a line in the README. The original's workflow, which would run on every push, is gone.

NIH-plug, VIZIA, baseview and femtovg are patched by the kit when it builds, not here.
