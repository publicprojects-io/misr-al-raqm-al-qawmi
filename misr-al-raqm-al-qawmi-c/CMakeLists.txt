# An alternative to the Makefile:
#   cmake -S . -B build/cmake && cmake --build build/cmake && ctest --test-dir build/cmake
cmake_minimum_required(VERSION 3.16)
project(misr_al_raqm_al_qawmi LANGUAGES C)

set(CMAKE_C_STANDARD 11)
set(CMAKE_C_STANDARD_REQUIRED ON)
set(CMAKE_C_EXTENSIONS OFF)

add_library(misr_al_raqm_al_qawmi STATIC src/misr_al_raqm_al_qawmi.c)
target_include_directories(misr_al_raqm_al_qawmi PUBLIC ${CMAKE_CURRENT_SOURCE_DIR}/include)
if(NOT MSVC)
  target_compile_options(misr_al_raqm_al_qawmi PRIVATE -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion)
endif()

include(CTest)
if(BUILD_TESTING)
  add_executable(test_misr_al_raqm_al_qawmi tests/test_misr_al_raqm_al_qawmi.c)
  target_link_libraries(test_misr_al_raqm_al_qawmi PRIVATE misr_al_raqm_al_qawmi)
  if(NOT MSVC)
    target_compile_options(test_misr_al_raqm_al_qawmi PRIVATE -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion)
  endif()
  add_test(NAME test_misr_al_raqm_al_qawmi COMMAND test_misr_al_raqm_al_qawmi)
endif()
