cmake_minimum_required(VERSION 3.16)
project(hello_cmake NONE)
find_program(CC prospero-clang REQUIRED)
foreach(app hello_cmake hello_cmake_cpp)
  set(lib "${ARCHIVES}/lib${app}.a")
  add_custom_command(OUTPUT "${OUTPUT}/${app}.elf"
    COMMAND "${CC}" -Wl,-u,main "${lib}" -o "${OUTPUT}/${app}.elf"
    DEPENDS "${lib}" VERBATIM)
  add_custom_target(${app}_elf ALL DEPENDS "${OUTPUT}/${app}.elf")
endforeach()
