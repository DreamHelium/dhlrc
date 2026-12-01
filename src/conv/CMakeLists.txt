cmake_minimum_required(VERSION 3.15)

project(dhlrc_conv LANGUAGES CXX)

set(LIBRARY_OUTPUT_PATH ${CMAKE_BINARY_DIR}/module)
option(DHLRC_CONV_BUILD_CLI "Build dhlrc conversion interactive interface" OFF)
if(${DHLRC_CONV_BUILD_CLI})
  message("Dhlrc's conversion interactive interface will be built.")
else()
  message("Dhlrc's conversion interactive interface will **not** be built.")
  add_definitions(-DDHLRC_CONV_CLI_NOT_BUILT)
endif()

set(SOURCES main_conv.cpp
        region_conv.cpp
        region_conv_c.cpp)
set(HEADERS main_conv.h)

add_library(dhlrc_conv SHARED ${SOURCES} ${HEADERS})
if(${DHLRC_CONV_BUILD_CLI})
  target_link_libraries(dhlrc_conv PUBLIC dhlrc dhutil_cli)
else()
  target_link_libraries(dhlrc_conv PUBLIC dhlrc)
endif()
