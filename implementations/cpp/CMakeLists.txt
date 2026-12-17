cmake_minimum_required(VERSION 3.16)

project(misr_al_raqm_al_qawmi
  VERSION 0.1.1
  DESCRIPTION "Validate the National Number of Egypt"
  HOMEPAGE_URL "https://github.com/publicprojects-io/misr-al-raqm-al-qawmi/tree/main/implementations/cpp"
  LANGUAGES CXX)

include(GNUInstallDirs)

# The header-only library: link publicprojects::misr_al_raqm_al_qawmi to get the include path and C++17.
add_library(misr_al_raqm_al_qawmi INTERFACE)
add_library(publicprojects::misr_al_raqm_al_qawmi ALIAS misr_al_raqm_al_qawmi)
target_include_directories(misr_al_raqm_al_qawmi INTERFACE
  $<BUILD_INTERFACE:${CMAKE_CURRENT_SOURCE_DIR}/include>
  $<INSTALL_INTERFACE:${CMAKE_INSTALL_INCLUDEDIR}>)
target_compile_features(misr_al_raqm_al_qawmi INTERFACE cxx_std_17)

# cmake --install puts the header and a package configuration in place, so that
# find_package(misr_al_raqm_al_qawmi CONFIG REQUIRED) provides publicprojects::misr_al_raqm_al_qawmi.
install(TARGETS misr_al_raqm_al_qawmi EXPORT misr_al_raqm_al_qawmi-targets)
install(DIRECTORY include/ DESTINATION ${CMAKE_INSTALL_INCLUDEDIR})
install(EXPORT misr_al_raqm_al_qawmi-targets
  FILE misr_al_raqm_al_qawmiConfig.cmake
  NAMESPACE publicprojects::
  DESTINATION ${CMAKE_INSTALL_LIBDIR}/cmake/misr_al_raqm_al_qawmi)

# The tests build only when this is the top-level project, not when it is fetched by another.
if(CMAKE_SOURCE_DIR STREQUAL CMAKE_CURRENT_SOURCE_DIR)
  option(BUILD_TESTING "Build the tests" ON)
  if(BUILD_TESTING)
    enable_testing()
    add_executable(test_misr_al_raqm_al_qawmi tests/test_misr_al_raqm_al_qawmi.cpp tests/second_unit.cpp)
    target_link_libraries(test_misr_al_raqm_al_qawmi PRIVATE publicprojects::misr_al_raqm_al_qawmi)
    set_target_properties(test_misr_al_raqm_al_qawmi PROPERTIES CXX_EXTENSIONS OFF)
    if(MSVC)
      target_compile_options(test_misr_al_raqm_al_qawmi PRIVATE /W4 /WX /utf-8)
    else()
      target_compile_options(test_misr_al_raqm_al_qawmi PRIVATE -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow)
    endif()
    add_test(NAME test_misr_al_raqm_al_qawmi COMMAND test_misr_al_raqm_al_qawmi)
  endif()
endif()
