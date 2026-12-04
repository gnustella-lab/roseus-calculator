# Roseus Calculator

A GTK4 calculator for the [Roseus](https://github.com/gnustella-lab) Linux
distribution. It solves mathematical equations and is intended as the default
calculator of the distribution.

The project started as a fork of [GNOME Calculator](https://gitlab.gnome.org/GNOME/gnome-calculator)
and has since been rewritten in Rust. There is no Vala source left: the math
engine and the GTK front end are both Rust.

```sh
$ python3 tools/code-ratio.py
Rust                        223677 bytes
Vala (vendored fixture)      43221 bytes
C                              851 bytes

Code of this project: 224528 bytes
  Rust: 223677 bytes = 99.6%
  Vala fixture (not project source): 43221 bytes = 16.1% of code
```

The single remaining `.vala` file is `rust/gcalc-core/legacy/test-equation.vala`,
a verbatim copy of the upstream conformance suite kept as a test fixture. It is
not code of this project, and `.gitattributes` marks it `linguist-vendored` so
GitHub does not count it either. GitHub's language bar is computed over every
tracked byte and is therefore dominated by the 12 MB of translations under
`po/`; use the command above for the meaningful figure.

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
meson.build               Orchestrates the build: invokes cargo and installs
```

The UI is built in code. There are no `.blp` or `.ui` templates.

## Building

Requires Rust 1.92+ (as required by `gtk4-rs` 0.11) and the GMP, MPFR and MPC
development files.

```sh
# Debian/Ubuntu
sudo apt install build-essential m4 pkg-config \
                 libgmp-dev libmpfr-dev libmpc-dev

cd rust
cargo build --workspace --release
cargo test --workspace
```

Binaries land in `rust/target/release/`:
`roseus-calculator`, `gcalccmd`, `roseus-calculator-search-provider`.

The `gcalc-core` crate also builds as a `staticlib`/`cdylib` with a small C ABI
(`rust/gcalc-core/include/gcalc_core.h`, Vala binding in
`rust/gcalc-core/vala/gcalc_core.vapi`).

### The desktop application through meson

`meson.build` shells out to cargo and installs the desktop entry, icons,
GSettings schema, help and translations:

```sh
meson setup build
ninja -C build
meson test -C build
```

The GTK front end needs GTK 4.17+, libadwaita 1.8+ and GtkSourceView 5.3+.
libadwaita 1.8 is newer than what most distributions package, so the reliable
way to build the application is inside the GNOME SDK:

```sh
flatpak run --filesystem=host \
  --env=PATH=$HOME/.cargo/bin:/usr/bin:/bin \
  --command=meson org.gnome.Sdk//51 setup build .
ninja -C build
```

## What works

- Display, history, converter and a mode-switching keypad: Basic, Advanced,
  Financial, Programming, Keyboard and Conversion.
- Typing an expression, solving with Enter or `=`, a live preview of the running
  value, and error messages with the offending token underlined.
- `ans`, variable assignment, unit and currency conversion, angle units,
  arbitrary numeric bases, scientific and financial functions.
- Copy, paste, clear, new window, keyboard accelerators.

## Engine conformance

The upstream conformance suite is kept verbatim at
`rust/gcalc-core/legacy/test-equation.vala` (561 active cases) so the figure
below stays reproducible. `rust/gcalc-core/tools/legacy-cases.py` extracts the
cases and `tests/conformance.rs` evaluates them with the real engine:

```sh
cd rust
cargo test -p gcalc-core --test conformance -- --nocapture
# legacy suite: 426/561 passing (75.9%)
```

The test fails if parity drops below the recorded floor, so the number cannot
silently regress.

Remaining differences, grouped:

| Kind | Count | Meaning |
| --- | --- | --- |
| Unsupported input syntax | ~80 | Base conversion with pseudo units (`10 in hex`), Unicode notation (`sin²45`, `cos⁻¹`), subdigit literals (`2₁₀`), fraction and degree symbols |
| Different value | 5 | `(-8)^(1÷3)`, `(-1)^0.5`, `(-1)^(1/2)`, `1100 ⊙ 1010`, `sin 30 ^ 4` |
| Missing error | ~30 | The engine returns a value where the original raised (e.g. `0^0`, `tan 90`, `arg 0`) |
| Error code differs | ~10 | Both reject, with a different classification |

## Known gaps
- No gettext integration in the Rust front end, so UI strings are English only.
  The translated help and desktop entry still work.
- The search provider evaluates but is not yet wired to D-Bus.
- Financial mode inserts the function names; the original's dedicated argument
  dialogs are not implemented.
- No preferences dialog; the compiled defaults are used.

## Continuous integration

`.github/workflows/rust.yml` runs on every push touching `rust/` or the build
files:

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace --release --all-targets` (includes the legacy
  conformance suite, which fails on any parity regression)
- release build of all binaries
- C header syntax check
- `python3 tools/code-ratio.py` asserts the project stays Rust-only

## License

GPL-3.0-or-later. See [COPYING](COPYING).

This project derives from GNOME Calculator, Copyright (C) 1986-2026 The GNOME
Project and contributors, and retains its copyright notices and license.
