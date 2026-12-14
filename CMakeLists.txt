cmake_minimum_required(VERSION 3.20)
project(EnjoyClass VERSION 0.1.0 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

option(ENJOYCLASS_ENABLE_TESTS "Build EnjoyClass unit tests" ON)
option(ENJOYCLASS_LINK_AEROGUI2 "Attempt to locate and link AeroGUI2 SDK" ON)

# Enforce zero-RTTI across all EnjoyClass C++17 targets to match AeroGUI2 (/GR- / -fno-rtti).
function(enjoyclass_apply_no_rtti target_name)
    if(MSVC)
        target_compile_options(${target_name} PRIVATE /GR- /W4)
    else()
        target_compile_options(${target_name} PRIVATE -fno-rtti -Wall -Wextra)
    endif()
endfunction()

# Optional AeroGUI2 engine integration
set(ENJOYCLASS_HAS_AEROGUI2 OFF)
if(ENJOYCLASS_LINK_AEROGUI2)
    find_package(AeroGUI2 CONFIG QUIET)
    if(AeroGUI2_FOUND)
        set(ENJOYCLASS_HAS_AEROGUI2 ON)
        message(STATUS "EnjoyClass: Found AeroGUI2 ${AeroGUI2_VERSION}")
    else()
        message(STATUS "EnjoyClass: AeroGUI2 not found; building standalone physics_core library only.")
    endif()
endif()

# Deterministic physics core & misconception state machine (zero-dependency, /GR- safe)
add_library(enjoyclass_physics_core STATIC
    src/physics_core/src/PhysicsSnapshot.cpp
    src/physics_core/src/MisconceptionEngine.cpp
    src/physics_core/src/KinematicsEngine.cpp
    src/physics_core/src/AcousticsEngine.cpp
    src/physics_core/src/OpticsEngine.cpp
    src/physics_core/src/TutorOutputGuardrail.cpp
    src/physics_core/src/LocalRuleTutorProvider.cpp
    src/physics_core/src/CloudLlmTutorProvider.cpp
    src/physics_core/src/HybridTutorRouter.cpp
)
target_include_directories(enjoyclass_physics_core
    PUBLIC
        $<BUILD_INTERFACE:${CMAKE_CURRENT_SOURCE_DIR}/src/physics_core/include>
)
enjoyclass_apply_no_rtti(enjoyclass_physics_core)

if(ENJOYCLASS_HAS_AEROGUI2 AND TARGET AeroGUI::Foundation)
    target_link_libraries(enjoyclass_physics_core PUBLIC AeroGUI::Foundation)
    target_compile_definitions(enjoyclass_physics_core PUBLIC ENJOYCLASS_WITH_AEROGUI2=1)
endif()

# Interactive AeroGUI2 Apps: Unified Studio Shell + Standalone Chapter Samples
if(ENJOYCLASS_HAS_AEROGUI2 AND COMMAND aero_add_sample_app)
    aero_add_sample_app(enjoyclass_studio
        SAMPLE_DIR "${CMAKE_CURRENT_SOURCE_DIR}/apps/EnjoyClass_Studio"
        TITLE "EnjoyClass - 初中物理 AI 探究学习系统 (八年级上册)"
        WIDTH 1360
        HEIGHT 800
        PACKAGE_DIRS "${CMAKE_CURRENT_SOURCE_DIR}/packages/Aero.Physics.Kit"
    )
    aero_add_sample_app(enjoyclass_ch5_dual_graph
        SAMPLE_DIR "${CMAKE_CURRENT_SOURCE_DIR}/apps/Ch5_Motion_DualGraph"
        TITLE "EnjoyClass - 八上第五章：小车运动双图联动槽"
        WIDTH 1280
        HEIGHT 760
        PACKAGE_DIRS "${CMAKE_CURRENT_SOURCE_DIR}/packages/Aero.Physics.Kit"
    )
    aero_add_sample_app(enjoyclass_ch3_optics
        SAMPLE_DIR "${CMAKE_CURRENT_SOURCE_DIR}/apps/Ch3_Optics_ConvexLens"
        TITLE "EnjoyClass - 八上第三章：凸透镜成像动态光路追踪实验室"
        WIDTH 1280
        HEIGHT 760
        PACKAGE_DIRS "${CMAKE_CURRENT_SOURCE_DIR}/packages/Aero.Physics.Kit"
    )
    aero_add_sample_app(enjoyclass_ch1_sound
        SAMPLE_DIR "${CMAKE_CURRENT_SOURCE_DIR}/apps/Ch1_Sound_Oscilloscope"
        TITLE "EnjoyClass - 八上第一章：声现象实时波形示波器"
        WIDTH 1280
        HEIGHT 760
        PACKAGE_DIRS "${CMAKE_CURRENT_SOURCE_DIR}/packages/Aero.Physics.Kit"
    )
endif()

if(ENJOYCLASS_ENABLE_TESTS)
    enable_testing()

    add_executable(enjoyclass_physics_core_tests
        tests/physics_core_tests.cpp
    )
    target_link_libraries(enjoyclass_physics_core_tests PRIVATE enjoyclass_physics_core)
    enjoyclass_apply_no_rtti(enjoyclass_physics_core_tests)
    add_test(NAME enjoyclass_physics_core_tests COMMAND enjoyclass_physics_core_tests)

    add_executable(enjoyclass_kinematics_tests
        tests/kinematics_engine_tests.cpp
    )
    target_link_libraries(enjoyclass_kinematics_tests PRIVATE enjoyclass_physics_core)
    enjoyclass_apply_no_rtti(enjoyclass_kinematics_tests)
    add_test(NAME enjoyclass_kinematics_tests COMMAND enjoyclass_kinematics_tests)

    add_executable(enjoyclass_acoustics_optics_tests
        tests/acoustics_optics_tests.cpp
    )
    target_link_libraries(enjoyclass_acoustics_optics_tests PRIVATE enjoyclass_physics_core)
    enjoyclass_apply_no_rtti(enjoyclass_acoustics_optics_tests)
    add_test(NAME enjoyclass_acoustics_optics_tests COMMAND enjoyclass_acoustics_optics_tests)

    add_executable(enjoyclass_hybrid_tutor_tests
        tests/hybrid_tutor_tests.cpp
    )
    target_link_libraries(enjoyclass_hybrid_tutor_tests PRIVATE enjoyclass_physics_core)
    enjoyclass_apply_no_rtti(enjoyclass_hybrid_tutor_tests)
    add_test(NAME enjoyclass_hybrid_tutor_tests COMMAND enjoyclass_hybrid_tutor_tests)
endif()
