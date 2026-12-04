# The search provider binary is built by cargo (see the top-level meson.build);
# this file only installs its desktop integration.

# The search-provider file for GNOME Shell
install_data('org.roseus.Calculator-search-provider.ini',
  install_dir: join_paths(get_option('datadir'), 'gnome-shell', 'search-providers'),
)

# The D-Bus service file
dbusconf = configuration_data()
dbusconf.set('libexecdir', libexec_dir)

configuration_file = configure_file(
  input: 'org.roseus.Calculator.SearchProvider.service.in',
  output: 'org.roseus.Calculator.SearchProvider.service',
  configuration: dbusconf,
)

install_data(configuration_file,
  install_dir: join_paths(get_option('datadir'), 'dbus-1', 'services'),
)
