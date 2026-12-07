project('roseus-calculator', ['c'],
  version: '0.3.2',
  meson_version: '>= 0.57.0',
  license: 'GPLv3+',
)

# Roseus Calculator is a Rust project. Meson orchestrates the build so that
# packaging, translations and the desktop entry stay conventional; the code
# itself is built by cargo.

gnome = import('gnome')
i18n = import('i18n')

if get_option('development')
  app_id = 'org.roseus.Calculator.Devel'
  name_prefix = '(Nightly) '
  vcs_tag = run_command('git', 'rev-parse', '--short', 'HEAD').stdout().strip()
  version_suffix = '-@0@'.format(vcs_tag)
else
  app_id = 'org.roseus.Calculator'
  name_prefix = ''
  version_suffix = ''
endif

libexec_dir = join_paths(get_option('prefix'), get_option('libexecdir'))
locale_dir = join_paths(get_option('prefix'), get_option('localedir'))
po_dir = join_paths(meson.project_source_root(), 'po')

# Configuration consumed by the desktop/os-release integration, if any.
conf = configuration_data()
conf.set_quoted('APP_ID', app_id)
conf.set_quoted('NAME_PREFIX', name_prefix)
conf.set_quoted('GETTEXT_PACKAGE', meson.project_name())
conf.set_quoted('LOCALE_DIR', locale_dir)
conf.set_quoted('VERSION', meson.project_version() + version_suffix)
conf.set10('DEVELOPMENT_BUILD', get_option('development'))
configure_file(output: 'config.h', configuration: conf)

# --- Rust build -------------------------------------------------------------

cargo = find_program('cargo', required: true)
cargo_target_dir = join_paths(meson.project_build_root(), 'cargo-target')

cargo_env = environment()
cargo_env.set('CARGO_TARGET_DIR', cargo_target_dir)
if get_option('libpath') != ''
  cargo_env.prepend('LIBRARY_PATH', get_option('libpath'))
endif

rust_manifest = join_paths(meson.project_source_root(), 'rust', 'Cargo.toml')

rust_build = custom_target('rust-build',
  output: 'rust-build.stamp',
  build_always_stale: true,
  build_by_default: true,
  command: [
    find_program('build-rust.sh'),
    rust_manifest,
    cargo_target_dir,
    '@OUTPUT@',
  ],
  env: cargo_env,
  console: true,
  install: false,
)

if get_option('app')
  cargo_bin = join_paths(cargo_target_dir, 'release')

  gnome.post_install(
    glib_compile_schemas: true,
    gtk_update_icon_cache: true,
  )

  subdir('data')

  # Install the binaries cargo produced.
  foreach program : ['roseus-calculator', 'gcalccmd']
    install_data(
      join_paths(cargo_bin, program),
      install_dir: get_option('bindir'),
      install_mode: 'rwxr-xr-x',
    )
  endforeach

  install_data(
    join_paths(cargo_bin, 'roseus-calculator-search-provider'),
    install_dir: libexec_dir,
    install_mode: 'rwxr-xr-x',
  )

  subdir('search-provider')
  subdir('help')
endif

subdir('po')

# The Rust test suite is the project's test suite. It is run through cargo, not
# meson, so `meson test` shells out to it.
test('rust-test',
  find_program('run-rust-tests.sh'),
  args: [rust_manifest, cargo_target_dir],
  env: cargo_env,
  timeout: 900,
)
