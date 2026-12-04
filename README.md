# Roseus Calculator

A GTK4 calculator for the [Roseus](https://github.com/gnustella-lab) Linux
distribution. It solves mathematical equations and is intended as the default
calculator of the distribution.

The project started as a fork of [GNOME Calculator](https://gitlab.gnome.org/GNOME/gnome-calculator)
and is being ported to Rust. The math engine has already been ported; the GTK
front end is being rewritten on top of `gtk4-rs`.

## Status

| Component | Language | State |
| --- | --- | --- |
| Math engine (`rust/gcalc-core`) | Rust | Ported, 78% conformant with the original test suite |
| GTK front end (`rust/roseus-calculator`) | Rust | Early skeleton: display, basic/advanced/financial/programming panels, history, converter |
| GTK front end (`src/`, `lib/`) | Vala | Original implementation, fully working, still the reference |
| CLI (`rust/gcalccmd`) | Rust | Working |
| Search provider (`rust/search-provider`) | Rust | Stub |

The Vala implementation is currently the complete, working application. The Rust
front end is incomplete and not yet at feature parity — see
[Known gaps](#known-gaps).

### Engine conformance

The Rust engine is measured against the original engine's own test suite
(`tests/test-equation.vala`, 561 active cases):

```
438 / 561  passing (78.1%)
```

The 123 remaining failures break down as:

| Kind | Count | Meaning |
| --- | --- | --- |
| Rust rejects, Vala resolves | 90 | Unsupported input syntax — mostly base conversion and pseudo-units (`10 in hex`), Unicode notation (`sin²45`, `cos⁻¹`), subdigit literals (`2₁₀`), fractions and degree notation |
| Different value | 5 | Listed below |
| Rust resolves, Vala errors | 6 | Cases the upstream engine rejects |
| Different error code | 22 | Both reject, with a different classification (e.g. `0bA`) |

The five value mismatches:

| Expression | Expected | Got |
| --- | --- | --- |
| `(-8)^(1÷3)` | `-2` | `1-1.732i` |
| `(-1)^(1/2)` | `i` | `-i` |
| `(-1)^0.5` | `i` | `-i` |
| `1100 ⊙ 1010` | `1001` | `-111` |
| `sin 30 ^ 4` | `0.0625` | `0` |

## Repository layout

```
rust/                     Cargo workspace
  gcalc-core/             Math engine: numbers (MPC/MPFR/GMP via rug),
                          lexer, Pratt parser, functions, financial,
                          units, currency, serializer, C FFI
  roseus-calculator/      GTK4 front end (gtk4-rs, libadwaita, GtkSourceView)
  gcalccmd/               Command-line front end
  search-provider/        GNOME Shell search provider

lib/                      Vala math engine (reference implementation)
src/                      Vala GTK front end
gcalc/, gci/              Vala public calculator libraries
data/, help/, po/         Desktop entry, icons, user help, translations
```

## Building the Rust workspace

Requires Rust 1.92 or newer (as required by `gtk4-rs` 0.11) and the GMP, MPFR
and MPC development files.

```sh
# Debian/Ubuntu
sudo apt install build-essential m4 pkg-config \
                 libgmp-dev libmpfr-dev libmpc-dev

# For the GTK front end, additionally:
sudo apt install libgtk-4-dev libadwaita-1-dev libgtksourceview-5-dev

cd rust
cargo build --workspace --release
cargo test --workspace
```

Binaries: `rust/target/release/{roseus-calculator,gcalccmd,roseus-calculator-search-provider}`.

The `gcalc-core` crate also builds as a `staticlib` and `cdylib` and exposes a
small C ABI; the header is at `rust/gcalc-core/include/gcalc_core.h` and a Vala
binding at `rust/gcalc-core/vala/gcalc_core.vapi`.

## Building the Vala application

Requires GTK 4, libadwaita >= 1.8, GtkSourceView 5, MPC, MPFR, GMP and
blueprint-compiler.

```sh
meson setup build
ninja -C build
meson test -C build      # 7 test suites, includes the 561-case equation suite
```

In a Flatpak build environment (recommended, since libadwaita >= 1.8 is newer
than what most distributions ship):

```sh
flatpak run --filesystem=host --command=meson org.gnome.Sdk//51 setup build .
```

## Known gaps

The Rust port is in progress. Not yet implemented:

- Feature parity of the GTK front end with the Vala application:
  autocompletion, preferences dialog, financial dialogs, variable and function
  popovers, keyboard mode.
- Error spans: the engine reports an error, but not the token range that the
  display needs to underline it.
- Internationalization: the Rust front end is not wired to gettext yet.
- `Number` API gaps: factorization, arbitrary-base string parsing, and some
  integer helpers the Vala engine exposes.
- Currency refresh over the network (the Rust side parses provider payloads,
  but does not fetch them).
- 123 engine conformance cases, listed above.

The Rust front end also does not yet drive the Vala-style editing model
(cursor, selection, undo, superscript/subscript entry) through the GTK widgets;
it edits a plain text buffer.

## Continuous integration

`.github/workflows/rust.yml` builds and tests the Rust workspace on every push
touching `rust/`:

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace --release --all-targets`
- release build of all binaries
- C header syntax check

The Vala application is not covered by GitHub Actions yet.

## Contributing

This is a young fork. Issues and pull requests are welcome at
<https://github.com/gnustella-lab/roseus-calculator/issues>.

Translation catalogs under `po/` still carry upstream metadata; they are
regenerated from the source with `meson compile roseus-calculator-pot`.

## License

GPL-3.0-or-later. See [COPYING](COPYING).

This project derives from GNOME Calculator, Copyright (C) 1986-2026
The GNOME Project and contributors, and retains its copyright notices and
license. The files `vapi/mpc.vapi` and `vapi/gmp.vapi` keep their original
headers for that reason.
