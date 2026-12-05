# Roseus Calculator

A GTK4 calculator, written in Rust, for the Roseus Linux distribution.

It began as a fork of GNOME Calculator. Then I deleted the Vala. All of it: the
math engine, the GTK front end, the public libraries that the app never used,
the hand-written GMP bindings. What is left is Rust, plus the translated help
and desktop files that were worth keeping.

Whether that was the right call depends on what you want from a calculator. The
original is more complete. This one is easier to work on.

## How much of it is actually Rust

`python3 tools/code-ratio.py`:

```
Rust                        223677 bytes
Vala (vendored fixture)      43221 bytes
C                              851 bytes

Code of this project: 224528 bytes
  Rust: 223677 bytes = 99.6%
```

One `.vala` file remains: `rust/gcalc-core/legacy/test-equation.vala`. That is
GNOME Calculator's own test suite, copied verbatim and kept as a fixture.
The conformance number below can be checked by anyone who runs it. It is not source of this
project, and `.gitattributes` marks it `linguist-vendored`.

GitHub's language bar will still disagree with you. It counts every tracked
byte, and 12 MB of translations under `po/` swamp the code, so the percentages
it shows are close to meaningless here. The command above is the honest one.

## Layout

```
rust/                     Cargo workspace
  gcalc-core/             Math engine: arbitrary-precision numbers
                          (MPC/MPFR/GMP via rug), lexer, Pratt parser,
                          built-in and financial functions, units,
                          currency, serializer, C FFI
  roseus-calculator/      GTK4 front end (gtk4-rs, libadwaita, GtkSourceView)
  gcalccmd/               Command-line front end
  search-provider/        GNOME Shell search provider (stub)

data/                     Desktop entry, icons, GSettings schema
help/                     User help (Mallard)
po/                       Translations
meson.build               Wraps cargo, then installs the rest
```

The UI is built in code. No `.blp`, no `.ui` templates, nothing for a builder to
parse at runtime.

## Building it

You need Rust 1.92 or newer (`gtk4-rs` 0.11 requires it) plus the GMP, MPFR and
MPC headers.

```sh
# Debian/Ubuntu
sudo apt install build-essential m4 pkg-config \
                 libgmp-dev libmpfr-dev libmpc-dev

cd rust
cargo build --workspace --release
cargo test --workspace
```

Three binaries come out in `rust/target/release/`: `roseus-calculator`,
`gcalccmd`, and `roseus-calculator-search-provider`.

The `gcalc-core` crate also builds as a `staticlib` and `cdylib`. Its C ABI is
small on purpose (evaluate, read the last error, free a string) and lives in
`rust/gcalc-core/include/gcalc_core.h`, with a Vala binding next to it.

### Installing the desktop app

`meson.build` calls cargo and then installs the desktop entry, icons, schema,
help and translations:

```sh
meson setup build
ninja -C build
meson test -C build
```

There is one snag. The GTK front end needs libadwaita 1.8, which most
distributions have not packaged yet. On a normal system this build fails on the
dependency. Use the GNOME SDK:

```sh
flatpak run --filesystem=host \
  --env=PATH=$HOME/.cargo/bin:/usr/bin:/bin \
  --command=meson org.gnome.Sdk//51 setup build .
ninja -C build
```

## What it does today

The window has a display, a history pane, a converter and a keypad you can
switch between six modes: Basic, Advanced, Financial, Programming, Keyboard and
Conversion.

Type an expression and it solves on Enter or `=`. While you type, the running
value appears underneath; when something is wrong, the error message names the
problem and the offending token gets underlined. `ans`, variables, unit and
currency conversion, angle units, arbitrary bases, the scientific and financial
functions. Copy, paste, clear, new window, accelerators for all of it.

## Engine conformance

This is the part that keeps me honest. GNOME Calculator's test suite sits at
`rust/gcalc-core/legacy/test-equation.vala`, untouched. `tools/legacy-cases.py`
pulls out the 561 active cases; `tests/conformance.rs` runs them through the
real engine.

```sh
cd rust
cargo test -p gcalc-core --test conformance -- --nocapture
# legacy suite: 426/561 passing (75.9%)
```

The test fails if the number drops below the recorded floor. A regression
breaks the build.

What is still wrong, grouped:

| Kind | Count | What it means |
| --- | --- | --- |
| Unsupported input syntax | ~80 | Base conversion with pseudo units (`10 in hex`), Unicode notation (`sin²45`, `cos⁻¹`), subdigit literals (`2₁₀`), fraction and degree symbols |
| Different value | 5 | `(-8)^(1÷3)`, `(-1)^0.5`, `(-1)^(1/2)`, `1100 ⊙ 1010`, `sin 30 ^ 4` |
| Missing error | ~30 | The engine returns a value where the original raised: `0^0`, `tan 90`, `arg 0` |
| Error code differs | ~10 | Both reject, with different classifications |

Seventy-five percent sounds bad next to the original. It mostly means people
typing `10 in hex` or `sin²45` will hit a wall. Ordinary arithmetic, functions,
units and money conversion work.

## What is missing

The front end is translated through gettext, but the catalog is small: 36
messages, of which `pt_BR` has all 36. Everything else in the UI is still
English.

Financial mode inserts function names like `pmt(` and you type the arguments
yourself. The original had a dialog for each one.

There is no preferences dialog. The settings the app does persist — button mode,
angle unit, history, window size — are written and read without a UI to change
them.

The engine is at 75.9% of the original test suite (see above). That is the real
remaining gap.

## Continuous integration

`.github/workflows/rust.yml` runs on any push that touches `rust/` or the build
files:

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace --release --all-targets`, which includes the legacy
  conformance suite
- release build of all three binaries
- a C header syntax check
- `tools/code-ratio.py` fails if any Vala source reappears

A second job fails outright if a `.vala` file appears anywhere outside
`rust/gcalc-core/legacy/`. Vala does not get to come back by accident.

## License

GPL-3.0-or-later. See [COPYING](COPYING).

This derives from GNOME Calculator, Copyright (C) 1986-2026 The GNOME Project
and contributors. Their copyright notices stay, and so does the license.
