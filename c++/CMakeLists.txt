cmake_minimum_required(VERSION 3.16)
project(DataStructuresOOP CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_EXPORT_COMPILE_COMMANDS ON)

option(ENABLE_CLANG_TIDY "Run clang-tidy during compilation" OFF)
if(ENABLE_CLANG_TIDY)
    find_program(CLANG_TIDY_EXE NAMES "clang-tidy")
    if(CLANG_TIDY_EXE)
        set(CMAKE_CXX_CLANG_TIDY "${CLANG_TIDY_EXE}")
    else()
        message(WARNING "clang-tidy не найден")
    endif()
endif()

option(ENABLE_COVERAGE "Enable gcov coverage flags" ON)

if(ENABLE_COVERAGE)
    add_compile_options(--coverage -O0 -g)
    add_link_options(--coverage)
endif()

add_library(structures
    src/stack.cpp
    src/queue.cpp
    src/array.cpp
    src/single_list.cpp
    src/list.cpp
    src/AVL.cpp
    src/hash_chaining.cpp
)
target_include_directories(structures PUBLIC include)

find_package(GTest REQUIRED)
add_executable(run_tests tests/test_structures.cpp)
target_link_libraries(run_tests PRIVATE structures GTest::gtest_main)

find_package(benchmark REQUIRED)
add_executable(run_benchmarks benchmarks/bench_structures.cpp)
target_link_libraries(run_benchmarks PRIVATE structures benchmark::benchmark)
