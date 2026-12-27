# OctaSine as a WCLAP, see docs/rust-clap.md in circuit-forge
cmake_minimum_required(VERSION 3.25)
project(octasine VERSION 0.9.1 LANGUAGES C CXX ASM)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_EXPORT_COMPILE_COMMANDS ON)
set(CIRCUIT_FORGE "${CMAKE_CURRENT_LIST_DIR}/../../circuit-forge" CACHE PATH "circuit-forge checkout")
include("${CIRCUIT_FORGE}/cmake/circuit-forge-rust.cmake")

set(BUNDLE "${CMAKE_BINARY_DIR}/octasine.wclap")
set(RUST LIBRARY octasine PLUGIN "${CMAKE_CURRENT_LIST_DIR}/../octasine")
add_executable(octasine)
if(EMSCRIPTEN)
    circuit_forge_rust_editor(octasine BUNDLE "${BUNDLE}" ${RUST} FEATURES clap glow)
else()
    circuit_forge_rust_module(octasine BUNDLE "${BUNDLE}" ${RUST} FEATURES clap)
endif()
