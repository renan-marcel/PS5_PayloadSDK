project('hello_meson')
custom_target('hello_meson', input: get_option('archive'), output: 'hello_meson.elf',
  command: [find_program('prospero-clang'), '-Wl,-u,main', '@INPUT@', '-o', '@OUTPUT@'],
  build_by_default: true)
