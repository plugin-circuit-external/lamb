# lamb as a WCLAP, see docs/nih-plug.md in circuit-forge
cmake_minimum_required(VERSION 3.25)
project(lamb VERSION 2.1.0 LANGUAGES C CXX ASM)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_EXPORT_COMPILE_COMMANDS ON)
set(CIRCUIT_FORGE "${CMAKE_CURRENT_LIST_DIR}/../../circuit-forge" CACHE PATH "circuit-forge checkout")
include("${CIRCUIT_FORGE}/cmake/circuit-forge-nih.cmake")

set(BUNDLE "${CMAKE_BINARY_DIR}/lamb.wclap")
set(RUST LIBRARY lamb PLUGIN "${CMAKE_CURRENT_LIST_DIR}/..")
add_executable(lamb-wclap)
if(EMSCRIPTEN)
    circuit_forge_nih_editor(lamb-wclap BUNDLE "${BUNDLE}" ${RUST})
else()
    circuit_forge_nih_module(lamb-wclap BUNDLE "${BUNDLE}" ${RUST})
endif()

# Rust 1.94 stops at a few lines of this NIH-plug (dangerous_implicit_autorefs), which later versions wrote differently
set(nih_plug "${CMAKE_BINARY_DIR}/rust/crates/nih_plug/src/lib.rs")
file(READ "${nih_plug}" text)
string(REPLACE "#![cfg_attr(feature = \"docs\"" "#![allow(dangerous_implicit_autorefs)]\n#![cfg_attr(feature = \"docs\"" changed "${text}")
if(changed STREQUAL text)
    message(FATAL_ERROR "${nih_plug} has changed")
endif()
file(WRITE "${nih_plug}" "${changed}")
