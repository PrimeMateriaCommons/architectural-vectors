cmake_minimum_required(VERSION 3.20)
project(PrismCPlus VERSION 1.0.0 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

add_library(prism_cplus STATIC
    src/prism_cplus.cpp
)

target_include_directories(prism_cplus PUBLIC
    $<BUILD_INTERFACE:${CMAKE_CURRENT_SOURCE_DIR}/include>
    $<INSTALL_INTERFACE:include>
)

target_compile_options(prism_cplus PRIVATE
    -Wall -Wextra -Werror -Wpedantic -Wshadow -Wconversion -O3
)

enable_testing()
add_executable(test_prism_cplus
    tests/test_prism_cplus.cpp
)

target_link_libraries(test_prism_cplus PRIVATE prism_cplus)

add_test(NAME PrismCPlusUnitTests COMMAND test_prism_cplus)
