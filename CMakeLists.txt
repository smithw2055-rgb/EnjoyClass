cmake_minimum_required(VERSION 3.20)
project(EnjoyClass VERSION 0.1.0 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

option(ENJOYCLASS_ENABLE_TESTS "Build EnjoyClass unit tests" ON)
option(ENJOYCLASS_LINK_AEROGUI2 "Attempt to locate and link AeroGUI2 SDK" ON)
option(ENJOYCLASS_ENABLE_SQLITE "Enable SQLite3 persistence backend for StudentProfileStore" OFF)

# Enforce zero-RTTI across all EnjoyClass C++17 targets to match AeroGUI2 (/GR- / -fno-rtti).
function(enjoyclass_apply_no_rtti target_name)
    if(MSVC)
        target_compile_options(${target_name} PRIVATE /utf-8 /GR- /W4)
    else()
        target_compile_options(${target_name} PRIVATE -fno-rtti -Wall -Wextra)
    endif()
endfunction()

# Optional AeroGUI2 engine integration
set(ENJOYCLASS_HAS_AEROGUI2 OFF)
if(ENJOYCLASS_LINK_AEROGUI2)
    if(NOT RealScript_DIR AND EXISTS "${CMAKE_CURRENT_SOURCE_DIR}/../RealScript/build/RealScriptConfig.cmake")
        set(RealScript_DIR "${CMAKE_CURRENT_SOURCE_DIR}/../RealScript/build" CACHE PATH "Path to RealScript build/install CMake config" FORCE)
    endif()
    find_package(AeroGUI2 CONFIG QUIET
        HINTS "${CMAKE_CURRENT_SOURCE_DIR}/../AeroGUI2/build"
    )
    if(AeroGUI2_FOUND)
        set(ENJOYCLASS_HAS_AEROGUI2 ON)
        message(STATUS "EnjoyClass: Found AeroGUI2 ${AeroGUI2_VERSION}")

        # Exported AeroGUI2Targets.cmake defines AeroGUI::aerogui_* targets, whereas
        # AeroSampleApp.cmake and EnjoyClass expect the in-tree ALIAS target names.
        foreach(_aero_target IN ITEMS
            AeroGUI::aerogui_foundation
            AeroGUI::aerogui_app
            AeroGUI::aerogui_app_runtime
            AeroGUI::aerogui_motion
            AeroGUI::aerogui_stdlib
            AeroGUI::aero-compiler
        )
            if(TARGET ${_aero_target})
                set_target_properties(${_aero_target} PROPERTIES IMPORTED_GLOBAL TRUE)
            endif()
        endforeach()
        if(NOT TARGET AeroGUI::Foundation AND TARGET AeroGUI::aerogui_foundation)
            add_library(AeroGUI::Foundation ALIAS AeroGUI::aerogui_foundation)
        endif()
        if(NOT TARGET AeroGUI::App AND TARGET AeroGUI::aerogui_app)
            add_library(AeroGUI::App ALIAS AeroGUI::aerogui_app)
        endif()
        if(NOT TARGET AeroGUI::AppRuntime AND TARGET AeroGUI::aerogui_app_runtime)
            add_library(AeroGUI::AppRuntime ALIAS AeroGUI::aerogui_app_runtime)
        endif()
        if(NOT TARGET AeroGUI::Motion AND TARGET AeroGUI::aerogui_motion)
            add_library(AeroGUI::Motion ALIAS AeroGUI::aerogui_motion)
        endif()
        if(NOT TARGET AeroGUI::Stdlib AND TARGET AeroGUI::aerogui_stdlib)
            add_library(AeroGUI::Stdlib ALIAS AeroGUI::aerogui_stdlib)
        endif()
        if(NOT TARGET aero-compiler AND TARGET AeroGUI::aero-compiler)
            add_executable(aero-compiler ALIAS AeroGUI::aero-compiler)
        endif()
    else()
        message(STATUS "EnjoyClass: AeroGUI2 not found; building standalone physics_core library only.")
    endif()
endif()

# Optional SQLite3 persistence backend
set(ENJOYCLASS_HAS_SQLITE OFF)
if(ENJOYCLASS_ENABLE_SQLITE)
    find_package(SQLite3 QUIET)
    if(SQLite3_FOUND)
        set(ENJOYCLASS_HAS_SQLITE ON)
        message(STATUS "EnjoyClass: Found SQLite3 ${SQLite3_VERSION}")
    else()
        message(WARNING "EnjoyClass: ENJOYCLASS_ENABLE_SQLITE=ON but SQLite3 not found; falling back to InMemoryStudentProfileStore.")
    endif()
endif()

set(ENJOYCLASS_CORE_SOURCES
    src/physics_core/src/PhysicsSnapshot.cpp
    src/physics_core/src/MisconceptionEngine.cpp
    src/physics_core/src/CurriculumAssetLoader.cpp
    src/physics_core/src/KinematicsEngine.cpp
    src/physics_core/src/AcousticsEngine.cpp
    src/physics_core/src/OpticsEngine.cpp
    src/physics_core/src/ThermalPhaseEngine.cpp
    src/physics_core/src/DensityEngine.cpp
    src/physics_core/src/MechanicsEngine.cpp
    src/physics_core/src/FluidBuoyancyEngine.cpp
    src/physics_core/src/MicroCosmicEngine.cpp
    src/physics_core/src/TutorOutputGuardrail.cpp
    src/physics_core/src/LocalRuleTutorProvider.cpp
    src/physics_core/src/CloudLlmTutorProvider.cpp
    src/physics_core/src/WinHttpStreamClient.cpp
    src/physics_core/src/HybridTutorRouter.cpp
    src/physics_core/src/InMemoryStudentProfileStore.cpp
    src/physics_core/src/LabSessionManager.cpp
    src/physics_core/src/EnjoyClassCApi.cpp
)

if(ENJOYCLASS_HAS_SQLITE)
    list(APPEND ENJOYCLASS_CORE_SOURCES
        src/physics_core/src/SqliteStudentProfileStore.cpp
    )
endif()

# Deterministic physics core & misconception state machine (zero-dependency, /GR- safe)
add_library(enjoyclass_physics_core STATIC
    ${ENJOYCLASS_CORE_SOURCES}
)
target_include_directories(enjoyclass_physics_core
    PUBLIC
        $<BUILD_INTERFACE:${CMAKE_CURRENT_SOURCE_DIR}/src/physics_core/include>
)
enjoyclass_apply_no_rtti(enjoyclass_physics_core)

# Independent deterministic chemistry core (G9A/G9B, zero-dependency, /GR- safe)
set(ENJOYCLASS_CHEM_CORE_SOURCES
    src/chemistry_core/src/ChemMisconceptionEngine.cpp
    src/chemistry_core/src/ChemistrySnapshot.cpp
    src/chemistry_core/src/SubstanceRegistry.cpp
    src/chemistry_core/src/ReactionMatcher.cpp
    src/chemistry_core/src/ChemTutorGuardrail.cpp
    src/chemistry_core/src/AirWaterEngine.cpp
    src/chemistry_core/src/GasPrepEngine.cpp
    src/chemistry_core/src/ParticleFormulaEngine.cpp
    src/chemistry_core/src/ReactionStoichEngine.cpp
    src/chemistry_core/src/MetalReactivityEngine.cpp
    src/chemistry_core/src/SolutionSolubilityEngine.cpp
    src/chemistry_core/src/AcidBaseSaltEngine.cpp
    src/chemistry_core/src/ChemLabSessionManager.cpp
    src/chemistry_core/src/EnjoyClassChemCApi.cpp
)

add_library(enjoyclass_chemistry_core STATIC
    ${ENJOYCLASS_CHEM_CORE_SOURCES}
)
target_include_directories(enjoyclass_chemistry_core
    PUBLIC
        $<BUILD_INTERFACE:${CMAKE_CURRENT_SOURCE_DIR}/src/chemistry_core/include>
)
enjoyclass_apply_no_rtti(enjoyclass_chemistry_core)

# Independent deterministic math core (G8A/G8B, zero-dependency, /GR- safe)
set(ENJOYCLASS_MATH_CORE_SOURCES
    src/math_core/src/MathMisconceptionEngine.cpp
    src/math_core/src/MathSnapshot.cpp
    src/math_core/src/ProblemStepStateMachine.cpp
    src/math_core/src/GeometryProofValidator.cpp
    src/math_core/src/AlgebraicEquivChecker.cpp
    src/math_core/src/MathTutorGuardrail.cpp
    src/math_core/src/TriangleProofEngine.cpp
    src/math_core/src/RealNumberEngine.cpp
    src/math_core/src/PythagorasFoldEngine.cpp
    src/math_core/src/CoordTransformEngine.cpp
    src/math_core/src/LinearFunctionEngine.cpp
    src/math_core/src/StatsProbEngine.cpp
    src/math_core/src/ParallelogramEngine.cpp
    src/math_core/src/FractionEqEngine.cpp
    src/math_core/src/InverseFuncEngine.cpp
    src/math_core/src/RadicalEngine.cpp
    src/math_core/src/Grade9CapstoneEngine.cpp
    src/math_core/src/MathCoachSessionManager.cpp
    src/math_core/src/EnjoyClassMathCApi.cpp
)

add_library(enjoyclass_math_core STATIC
    ${ENJOYCLASS_MATH_CORE_SOURCES}
)
target_include_directories(enjoyclass_math_core
    PUBLIC
        $<BUILD_INTERFACE:${CMAKE_CURRENT_SOURCE_DIR}/src/math_core/include>
)
enjoyclass_apply_no_rtti(enjoyclass_math_core)

if(WIN32)
    target_link_libraries(enjoyclass_physics_core PUBLIC winhttp)
else()
    find_package(Threads REQUIRED)
    target_link_libraries(enjoyclass_physics_core PUBLIC Threads::Threads)
endif()

if(ENJOYCLASS_HAS_SQLITE)
    target_link_libraries(enjoyclass_physics_core PUBLIC SQLite::SQLite3)
    target_compile_definitions(enjoyclass_physics_core PUBLIC ENJOYCLASS_HAS_SQLITE=1)
endif()

if(ENJOYCLASS_HAS_AEROGUI2 AND TARGET AeroGUI::Foundation)
    target_link_libraries(enjoyclass_physics_core PUBLIC AeroGUI::Foundation)
    target_compile_definitions(enjoyclass_physics_core PUBLIC ENJOYCLASS_WITH_AEROGUI2=1)
endif()

# Studio native Single-Source-of-Truth bridge (links directly to enjoyclass_physics_core)
add_library(enjoyclass_studio_bridge STATIC
    src/studio/PhysicsCoreBridge.cpp
    src/studio/StudioAudioHost.cpp
)
target_include_directories(enjoyclass_studio_bridge
    PUBLIC
        $<BUILD_INTERFACE:${CMAKE_CURRENT_SOURCE_DIR}/src/studio>
)
target_link_libraries(enjoyclass_studio_bridge PUBLIC enjoyclass_physics_core enjoyclass_chemistry_core enjoyclass_math_core)
if(WIN32)
    target_link_libraries(enjoyclass_studio_bridge PUBLIC winmm)
endif()
enjoyclass_apply_no_rtti(enjoyclass_studio_bridge)

# Interactive AeroGUI2 App: Unified Studio Shell
if(ENJOYCLASS_HAS_AEROGUI2 AND COMMAND aero_add_sample_app)
    set(_aero_stdlib_dir "")
    if(EXISTS "${AeroGUI2_DIR}/../stdlib")
        set(_aero_stdlib_dir "${AeroGUI2_DIR}/../stdlib")
    elseif(EXISTS "${CMAKE_CURRENT_SOURCE_DIR}/../AeroGUI2/stdlib")
        set(_aero_stdlib_dir "${CMAKE_CURRENT_SOURCE_DIR}/../AeroGUI2/stdlib")
    endif()

    set(_aero_packages_dir "")
    if(EXISTS "${AeroGUI2_DIR}/packages")
        set(_aero_packages_dir "${AeroGUI2_DIR}/packages")
    elseif(EXISTS "${CMAKE_CURRENT_SOURCE_DIR}/../AeroGUI2/build/packages")
        set(_aero_packages_dir "${CMAKE_CURRENT_SOURCE_DIR}/../AeroGUI2/build/packages")
    endif()

    set(_enjoyclass_pkg_dirs "${CMAKE_CURRENT_SOURCE_DIR}/packages/Aero.Physics.Kit")
    set(_enjoyclass_pkg_targets)
    if(COMMAND aero_add_package)
        set(_kit_extra_pkg_args)
        if(_aero_packages_dir)
            list(APPEND _kit_extra_pkg_args PACKAGE_DIRS "${_aero_packages_dir}")
            if(EXISTS "${_aero_packages_dir}/Aero.UI.Motion.aeropkg")
                list(APPEND _kit_extra_pkg_args REFERENCES "${_aero_packages_dir}/Aero.UI.Motion.aeropkg")
            endif()
        endif()
        # Compile the same drawing primitives into the three independent kit namespaces.
        foreach(subject IN ITEMS Physics Chemistry Math)
            file(GLOB_RECURSE ${subject}_scripts CONFIGURE_DEPENDS
                "${CMAKE_CURRENT_SOURCE_DIR}/packages/Aero.${subject}.Kit/src/*.rs")
            configure_file(packages/shared/FormulaDraw.rs.in
                "${CMAKE_CURRENT_BINARY_DIR}/generated/${subject}FormulaDraw.rs" @ONLY)
            configure_file(packages/shared/Wireframe3DApparatus.rs.in
                "${CMAKE_CURRENT_BINARY_DIR}/generated/${subject}Wireframe3DApparatus.rs" @ONLY)
        endforeach()
        aero_add_package(aero_physics_kit
            PACKAGE_DIR "${CMAKE_CURRENT_SOURCE_DIR}/packages/Aero.Physics.Kit"
            ASSEMBLY_NAME "Aero.Physics.Kit"
            SOURCES ${Physics_scripts} "${CMAKE_CURRENT_BINARY_DIR}/generated/PhysicsFormulaDraw.rs" "${CMAKE_CURRENT_BINARY_DIR}/generated/PhysicsWireframe3DApparatus.rs"
            STDLIB_DIR "${_aero_stdlib_dir}"
            ${_kit_extra_pkg_args}
        )
        aero_add_package(aero_chemistry_kit
            PACKAGE_DIR "${CMAKE_CURRENT_SOURCE_DIR}/packages/Aero.Chemistry.Kit"
            ASSEMBLY_NAME "Aero.Chemistry.Kit"
            SOURCES ${Chemistry_scripts} "${CMAKE_CURRENT_BINARY_DIR}/generated/ChemistryFormulaDraw.rs" "${CMAKE_CURRENT_BINARY_DIR}/generated/ChemistryWireframe3DApparatus.rs"
            STDLIB_DIR "${_aero_stdlib_dir}"
            ${_kit_extra_pkg_args}
        )
        aero_add_package(aero_math_kit
            PACKAGE_DIR "${CMAKE_CURRENT_SOURCE_DIR}/packages/Aero.Math.Kit"
            ASSEMBLY_NAME "Aero.Math.Kit"
            SOURCES ${Math_scripts} "${CMAKE_CURRENT_BINARY_DIR}/generated/MathFormulaDraw.rs"
            STDLIB_DIR "${_aero_stdlib_dir}"
            ${_kit_extra_pkg_args}
        )
        set(_enjoyclass_pkg_dirs "${CMAKE_BINARY_DIR}/packages")
        if(_aero_packages_dir)
            list(APPEND _enjoyclass_pkg_dirs "${_aero_packages_dir}")
        endif()
        set(_enjoyclass_pkg_targets aero_physics_kit aero_chemistry_kit aero_math_kit)
    endif()

    set(_enjoyclass_cjk_font "")
    foreach(_font_candidate IN ITEMS
        "$ENV{WINDIR}/Fonts/simhei.ttf"
        "C:/Windows/Fonts/simhei.ttf"
        "$ENV{WINDIR}/Fonts/NotoSansSC-VF.ttf"
        "C:/Windows/Fonts/NotoSansSC-VF.ttf"
        "$ENV{WINDIR}/Fonts/simkai.ttf"
        "C:/Windows/Fonts/simkai.ttf"
        "/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf"
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc"
    )
        if(EXISTS "${_font_candidate}")
            set(_enjoyclass_cjk_font "${_font_candidate}")
            break()
        endif()
    endforeach()

    function(enjoyclass_stage_cjk_font target_name)
        if(_enjoyclass_cjk_font)
            get_filename_component(_font_name "${_enjoyclass_cjk_font}" NAME)
            add_custom_command(TARGET ${target_name} POST_BUILD
                COMMAND ${CMAKE_COMMAND} -E make_directory "$<TARGET_FILE_DIR:${target_name}>/Data"
                COMMAND ${CMAKE_COMMAND} -E copy_if_different
                    "${_enjoyclass_cjk_font}"
                    "$<TARGET_FILE_DIR:${target_name}>/Data/${_font_name}"
                COMMENT "Staging CJK fallback font (${_font_name}) for ${target_name}"
            )
        endif()
        foreach(_mono_candidate IN ITEMS
            "$ENV{WINDIR}/Fonts/consola.ttf"
            "C:/Windows/Fonts/consola.ttf"
            "$ENV{WINDIR}/Fonts/CascadiaMono.ttf"
            "C:/Windows/Fonts/CascadiaMono.ttf"
        )
            if(EXISTS "${_mono_candidate}")
                get_filename_component(_mono_name "${_mono_candidate}" NAME)
                add_custom_command(TARGET ${target_name} POST_BUILD
                    COMMAND ${CMAKE_COMMAND} -E copy_if_different
                        "${_mono_candidate}"
                        "$<TARGET_FILE_DIR:${target_name}>/Data/${_mono_name}"
                    COMMENT "Staging monospace telemetry font (${_mono_name}) for ${target_name}"
                )
                break()
            endif()
        endforeach()
    endfunction()

    aero_add_sample_app(enjoyclass_studio
        SAMPLE_DIR "${CMAKE_CURRENT_SOURCE_DIR}/apps/EnjoyClass_Studio"
        TITLE "EnjoyClass - 初中数理化研学套件"
        WIDTH 1520
        HEIGHT 900
        PACKAGE_DIRS "${_enjoyclass_pkg_dirs}"
        PACKAGE_TARGETS ${_enjoyclass_pkg_targets}
    )
    # Link Studio directly against enjoyclass_physics_core via enjoyclass_studio_bridge (Single Source of Truth).
    target_link_libraries(enjoyclass_studio PRIVATE enjoyclass_studio_bridge)

    if(_aero_packages_dir AND EXISTS "${_aero_packages_dir}/Aero.UI.Motion.aeropkg")
        add_custom_command(TARGET enjoyclass_studio POST_BUILD
            COMMAND ${CMAKE_COMMAND} -E make_directory "$<TARGET_FILE_DIR:enjoyclass_studio>/packages"
            COMMAND ${CMAKE_COMMAND} -E copy_if_different
                "${_aero_packages_dir}/Aero.UI.Motion.aeropkg"
                "$<TARGET_FILE_DIR:enjoyclass_studio>/packages/Aero.UI.Motion.aeropkg"
            COMMENT "Staging Aero.UI.Motion.aeropkg for enjoyclass_studio"
        )
    endif()

    # Stage runtime curriculum JSON assets (physics + chemistry G9A + math G8A) alongside Studio.
    add_custom_command(TARGET enjoyclass_studio POST_BUILD
        COMMAND ${CMAKE_COMMAND} -E copy_directory
            "${CMAKE_CURRENT_SOURCE_DIR}/packages/Aero.Physics.Kit/Resources/curriculum"
            "$<TARGET_FILE_DIR:enjoyclass_studio>/Data/curriculum"
        COMMAND ${CMAKE_COMMAND} -E copy_directory
            "${CMAKE_CURRENT_SOURCE_DIR}/packages/Aero.Chemistry.Kit/Resources/curriculum"
            "$<TARGET_FILE_DIR:enjoyclass_studio>/Data/curriculum_chem"
        COMMAND ${CMAKE_COMMAND} -E copy_directory
            "${CMAKE_CURRENT_SOURCE_DIR}/packages/Aero.Math.Kit/Resources/curriculum"
            "$<TARGET_FILE_DIR:enjoyclass_studio>/Data/curriculum_math"
        COMMENT "Staging EnjoyClass physics, chemistry & math curriculum JSON assets for enjoyclass_studio"
    )

    # The upstream sample launcher has no application-specific startup/exit hooks.
    # Register system math glyphs before rendering and install the study lifecycle guard.
    if(WIN32)
        get_target_property(_studio_launcher enjoyclass_studio SOURCES)
        set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS "${_studio_launcher}")
        file(READ "${_studio_launcher}" _studio_launcher_source)
        set(_studio_hook "    const float stepDt = (fixedDtSeconds > 0.0f) ? fixedDtSeconds : (1.0f / 60.0f);")
        string(FIND "${_studio_launcher_source}" "${_studio_hook}" _studio_hook_pos)
        if(_studio_hook_pos EQUAL -1)
            message(FATAL_ERROR "EnjoyClass Studio launcher hook not found in AeroGUI2")
        endif()
        string(REPLACE "${_studio_hook}" "    enjoyclass::LoadScienceSymbols(host);\n    enjoyclass::StudyPersistence studyPersistence(host, headless);\n${_studio_hook}"
            _studio_launcher_source "${_studio_launcher_source}")
        set(_studio_generated "${CMAKE_CURRENT_BINARY_DIR}/generated/enjoyclass_studio_launcher.cpp")
        file(CONFIGURE OUTPUT "${_studio_generated}"
            CONTENT "#include \"StudyPersistence.hpp\"\n#include \"ScienceSymbols.hpp\"\n${_studio_launcher_source}" @ONLY)
        set_property(TARGET enjoyclass_studio PROPERTY SOURCES "${_studio_generated}")
        target_include_directories(enjoyclass_studio PRIVATE "${CMAKE_CURRENT_SOURCE_DIR}/src/studio")
    endif()

    enjoyclass_stage_cjk_font(enjoyclass_studio)
    add_executable(enjoyclass_instruments tools/build_instruments.cpp)
    target_link_libraries(enjoyclass_instruments PRIVATE AeroGUI::aerogui_compiler)
    if(TARGET AeroGUI::Motion)
        target_link_libraries(enjoyclass_instruments PRIVATE AeroGUI::Motion)
    endif()
    target_compile_features(enjoyclass_instruments PRIVATE cxx_std_20)
    add_custom_target(enjoyclass_stage_instruments
        COMMAND ${CMAKE_COMMAND} -E make_directory "$<TARGET_FILE_DIR:enjoyclass_studio>/Data"
        COMMAND $<TARGET_FILE:enjoyclass_instruments> "$<TARGET_FILE_DIR:enjoyclass_studio>/Data"
        DEPENDS enjoyclass_instruments
        VERBATIM)
    add_dependencies(enjoyclass_studio enjoyclass_stage_instruments)

    # Compile AeroStudio rigged SVG stage assets (stage_ch1..5.svg -> .amob) when AeroStudio CLI is available,
    # otherwise copy pre-compiled .amob files into Studio runtime Data directory.
    find_program(AEROSTUDIO_CLI_EXE
        NAMES aero_studio aero_studio.exe
        HINTS "${CMAKE_CURRENT_SOURCE_DIR}/../AeroStudio/build/Release"
              "${CMAKE_CURRENT_SOURCE_DIR}/../AeroStudio/build"
    )
    set(_enjoyclass_stage_svgs
        stage_ch1 stage_ch2 stage_ch3 stage_ch4 stage_ch5
        stage_ch6 stage_ch7 stage_ch8 stage_ch9 stage_ch10
    )
    foreach(_stage_stem IN LISTS _enjoyclass_stage_svgs)
        set(_svg_in "${CMAKE_CURRENT_SOURCE_DIR}/apps/EnjoyClass_Studio/Data/Motion/${_stage_stem}.svg")
        set(_amob_src "${CMAKE_CURRENT_SOURCE_DIR}/apps/EnjoyClass_Studio/Data/Motion/${_stage_stem}.amob")
        if(AEROSTUDIO_CLI_EXE AND EXISTS "${_svg_in}")
            add_custom_command(TARGET enjoyclass_studio POST_BUILD
                COMMAND ${CMAKE_COMMAND} -E make_directory "$<TARGET_FILE_DIR:enjoyclass_studio>/Data"
                COMMAND "${AEROSTUDIO_CLI_EXE}" --compile-svg "${_svg_in}" "$<TARGET_FILE_DIR:enjoyclass_studio>/Data/${_stage_stem}.amob"
                COMMAND ${CMAKE_COMMAND} -E copy_if_different
                    "$<TARGET_FILE_DIR:enjoyclass_studio>/Data/${_stage_stem}.amob"
                    "${_amob_src}"
                COMMENT "AeroStudio compiling ${_stage_stem}.svg -> ${_stage_stem}.amob"
                VERBATIM
            )
        elseif(EXISTS "${_amob_src}")
            add_custom_command(TARGET enjoyclass_studio POST_BUILD
                COMMAND ${CMAKE_COMMAND} -E copy_if_different
                    "${_amob_src}"
                    "$<TARGET_FILE_DIR:enjoyclass_studio>/Data/${_stage_stem}.amob"
                COMMENT "Staging precompiled ${_stage_stem}.amob"
            )
        endif()
    endforeach()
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

    add_executable(enjoyclass_ch02_light_tests
        tests/ch02_light_engine_tests.cpp
    )
    target_link_libraries(enjoyclass_ch02_light_tests PRIVATE enjoyclass_physics_core)
    enjoyclass_apply_no_rtti(enjoyclass_ch02_light_tests)
    add_test(NAME enjoyclass_ch02_light_tests COMMAND enjoyclass_ch02_light_tests)

    add_executable(enjoyclass_thermal_phase_tests
        tests/thermal_phase_engine_tests.cpp
    )
    target_link_libraries(enjoyclass_thermal_phase_tests PRIVATE enjoyclass_physics_core)
    enjoyclass_apply_no_rtti(enjoyclass_thermal_phase_tests)
    add_test(NAME enjoyclass_thermal_phase_tests COMMAND enjoyclass_thermal_phase_tests)

    add_executable(enjoyclass_density_tests
        tests/density_engine_tests.cpp
    )
    target_link_libraries(enjoyclass_density_tests PRIVATE enjoyclass_physics_core)
    enjoyclass_apply_no_rtti(enjoyclass_density_tests)
    add_test(NAME enjoyclass_density_tests COMMAND enjoyclass_density_tests)

    add_executable(enjoyclass_mechanics_tests
        tests/mechanics_engine_tests.cpp
    )
    target_link_libraries(enjoyclass_mechanics_tests PRIVATE enjoyclass_physics_core)
    enjoyclass_apply_no_rtti(enjoyclass_mechanics_tests)
    add_test(NAME enjoyclass_mechanics_tests COMMAND enjoyclass_mechanics_tests)

    add_executable(enjoyclass_fluid_buoyancy_tests
        tests/fluid_buoyancy_engine_tests.cpp
    )
    target_link_libraries(enjoyclass_fluid_buoyancy_tests PRIVATE enjoyclass_physics_core)
    enjoyclass_apply_no_rtti(enjoyclass_fluid_buoyancy_tests)
    add_test(NAME enjoyclass_fluid_buoyancy_tests COMMAND enjoyclass_fluid_buoyancy_tests)

    add_executable(enjoyclass_micro_cosmic_tests
        tests/micro_cosmic_engine_tests.cpp
    )
    target_link_libraries(enjoyclass_micro_cosmic_tests PRIVATE enjoyclass_physics_core)
    enjoyclass_apply_no_rtti(enjoyclass_micro_cosmic_tests)
    add_test(NAME enjoyclass_micro_cosmic_tests COMMAND enjoyclass_micro_cosmic_tests)

    add_executable(enjoyclass_hybrid_tutor_tests
        tests/hybrid_tutor_tests.cpp
    )
    target_link_libraries(enjoyclass_hybrid_tutor_tests PRIVATE enjoyclass_physics_core)
    enjoyclass_apply_no_rtti(enjoyclass_hybrid_tutor_tests)
    add_test(NAME enjoyclass_hybrid_tutor_tests COMMAND enjoyclass_hybrid_tutor_tests)

    add_executable(enjoyclass_student_profile_store_tests
        tests/student_profile_store_tests.cpp
    )
    target_link_libraries(enjoyclass_student_profile_store_tests PRIVATE enjoyclass_physics_core)
    enjoyclass_apply_no_rtti(enjoyclass_student_profile_store_tests)
    add_test(NAME enjoyclass_student_profile_store_tests COMMAND enjoyclass_student_profile_store_tests)

    add_executable(enjoyclass_c_api_ffi_tests
        tests/c_api_ffi_tests.cpp
    )
    target_link_libraries(enjoyclass_c_api_ffi_tests PRIVATE enjoyclass_physics_core)
    enjoyclass_apply_no_rtti(enjoyclass_c_api_ffi_tests)
    add_test(NAME enjoyclass_c_api_ffi_tests COMMAND enjoyclass_c_api_ffi_tests)

    add_executable(enjoyclass_curriculum_loader_tests
        tests/curriculum_loader_tests.cpp
    )
    target_link_libraries(enjoyclass_curriculum_loader_tests PRIVATE enjoyclass_physics_core)
    target_compile_definitions(enjoyclass_curriculum_loader_tests
        PRIVATE
            ENJOYCLASS_CURRICULUM_ROOT="${CMAKE_CURRENT_SOURCE_DIR}/packages/Aero.Physics.Kit/Resources/curriculum"
    )
    enjoyclass_apply_no_rtti(enjoyclass_curriculum_loader_tests)
    add_test(NAME enjoyclass_curriculum_loader_tests COMMAND enjoyclass_curriculum_loader_tests)

    add_executable(enjoyclass_studio_bridge_tests
        tests/studio_bridge_tests.cpp
    )
    target_link_libraries(enjoyclass_studio_bridge_tests PRIVATE enjoyclass_studio_bridge)
    target_compile_definitions(enjoyclass_studio_bridge_tests
        PRIVATE
            ENJOYCLASS_CURRICULUM_ROOT="${CMAKE_CURRENT_SOURCE_DIR}/packages/Aero.Physics.Kit/Resources/curriculum"
    )
    enjoyclass_apply_no_rtti(enjoyclass_studio_bridge_tests)
    add_test(NAME enjoyclass_studio_bridge_tests COMMAND enjoyclass_studio_bridge_tests)

    # Chemistry Core Unit Tests (7 independent test suites, zero physics coupling)
    add_executable(enjoyclass_chem_registry_tests
        tests/chem_registry_tests.cpp
    )
    target_link_libraries(enjoyclass_chem_registry_tests PRIVATE enjoyclass_chemistry_core)
    enjoyclass_apply_no_rtti(enjoyclass_chem_registry_tests)
    add_test(NAME enjoyclass_chem_registry_tests COMMAND enjoyclass_chem_registry_tests)

    add_executable(enjoyclass_chem_air_water_tests
        tests/chem_air_water_tests.cpp
    )
    target_link_libraries(enjoyclass_chem_air_water_tests PRIVATE enjoyclass_chemistry_core)
    enjoyclass_apply_no_rtti(enjoyclass_chem_air_water_tests)
    add_test(NAME enjoyclass_chem_air_water_tests COMMAND enjoyclass_chem_air_water_tests)

    add_executable(enjoyclass_chem_gas_prep_tests
        tests/chem_gas_prep_tests.cpp
    )
    target_link_libraries(enjoyclass_chem_gas_prep_tests PRIVATE enjoyclass_chemistry_core)
    enjoyclass_apply_no_rtti(enjoyclass_chem_gas_prep_tests)
    add_test(NAME enjoyclass_chem_gas_prep_tests COMMAND enjoyclass_chem_gas_prep_tests)

    add_executable(enjoyclass_chem_particle_tests
        tests/chem_particle_tests.cpp
    )
    target_link_libraries(enjoyclass_chem_particle_tests PRIVATE enjoyclass_chemistry_core)
    enjoyclass_apply_no_rtti(enjoyclass_chem_particle_tests)
    add_test(NAME enjoyclass_chem_particle_tests COMMAND enjoyclass_chem_particle_tests)

    add_executable(enjoyclass_chem_stoich_tests
        tests/chem_stoich_tests.cpp
    )
    target_link_libraries(enjoyclass_chem_stoich_tests PRIVATE enjoyclass_chemistry_core)
    enjoyclass_apply_no_rtti(enjoyclass_chem_stoich_tests)
    add_test(NAME enjoyclass_chem_stoich_tests COMMAND enjoyclass_chem_stoich_tests)

    add_executable(enjoyclass_chem_guardrail_tests
        tests/chem_guardrail_tests.cpp
    )
    target_link_libraries(enjoyclass_chem_guardrail_tests PRIVATE enjoyclass_chemistry_core)
    enjoyclass_apply_no_rtti(enjoyclass_chem_guardrail_tests)
    add_test(NAME enjoyclass_chem_guardrail_tests COMMAND enjoyclass_chem_guardrail_tests)

    add_executable(enjoyclass_chem_c_api_tests
        tests/chem_c_api_tests.cpp
    )
    target_link_libraries(enjoyclass_chem_c_api_tests PRIVATE enjoyclass_chemistry_core)
    enjoyclass_apply_no_rtti(enjoyclass_chem_c_api_tests)
    add_test(NAME enjoyclass_chem_c_api_tests COMMAND enjoyclass_chem_c_api_tests)

    add_executable(enjoyclass_chem_metal_tests
        tests/chem_metal_tests.cpp
    )
    target_link_libraries(enjoyclass_chem_metal_tests PRIVATE enjoyclass_chemistry_core)
    enjoyclass_apply_no_rtti(enjoyclass_chem_metal_tests)
    add_test(NAME enjoyclass_chem_metal_tests COMMAND enjoyclass_chem_metal_tests)

    add_executable(enjoyclass_chem_solution_tests
        tests/chem_solution_tests.cpp
    )
    target_link_libraries(enjoyclass_chem_solution_tests PRIVATE enjoyclass_chemistry_core)
    enjoyclass_apply_no_rtti(enjoyclass_chem_solution_tests)
    add_test(NAME enjoyclass_chem_solution_tests COMMAND enjoyclass_chem_solution_tests)

    add_executable(enjoyclass_chem_acid_base_tests
        tests/chem_acid_base_tests.cpp
    )
    target_link_libraries(enjoyclass_chem_acid_base_tests PRIVATE enjoyclass_chemistry_core)
    enjoyclass_apply_no_rtti(enjoyclass_chem_acid_base_tests)
    add_test(NAME enjoyclass_chem_acid_base_tests COMMAND enjoyclass_chem_acid_base_tests)

    # Math Core Unit Tests (7 independent test suites, zero physics/chemistry coupling)
    add_executable(enjoyclass_math_validator_tests
        tests/math_validator_tests.cpp
    )
    target_link_libraries(enjoyclass_math_validator_tests PRIVATE enjoyclass_math_core)
    enjoyclass_apply_no_rtti(enjoyclass_math_validator_tests)
    add_test(NAME enjoyclass_math_validator_tests COMMAND enjoyclass_math_validator_tests)

    add_executable(enjoyclass_math_triangle_tests
        tests/math_triangle_tests.cpp
    )
    target_link_libraries(enjoyclass_math_triangle_tests PRIVATE enjoyclass_math_core)
    enjoyclass_apply_no_rtti(enjoyclass_math_triangle_tests)
    add_test(NAME enjoyclass_math_triangle_tests COMMAND enjoyclass_math_triangle_tests)

    add_executable(enjoyclass_math_real_tests
        tests/math_real_tests.cpp
    )
    target_link_libraries(enjoyclass_math_real_tests PRIVATE enjoyclass_math_core)
    enjoyclass_apply_no_rtti(enjoyclass_math_real_tests)
    add_test(NAME enjoyclass_math_real_tests COMMAND enjoyclass_math_real_tests)

    add_executable(enjoyclass_math_pythagoras_tests
        tests/math_pythagoras_tests.cpp
    )
    target_link_libraries(enjoyclass_math_pythagoras_tests PRIVATE enjoyclass_math_core)
    enjoyclass_apply_no_rtti(enjoyclass_math_pythagoras_tests)
    add_test(NAME enjoyclass_math_pythagoras_tests COMMAND enjoyclass_math_pythagoras_tests)

    add_executable(enjoyclass_math_coord_linear_tests
        tests/math_coord_linear_tests.cpp
    )
    target_link_libraries(enjoyclass_math_coord_linear_tests PRIVATE enjoyclass_math_core)
    enjoyclass_apply_no_rtti(enjoyclass_math_coord_linear_tests)
    add_test(NAME enjoyclass_math_coord_linear_tests COMMAND enjoyclass_math_coord_linear_tests)

    add_executable(enjoyclass_math_guardrail_tests
        tests/math_guardrail_tests.cpp
    )
    target_link_libraries(enjoyclass_math_guardrail_tests PRIVATE enjoyclass_math_core)
    enjoyclass_apply_no_rtti(enjoyclass_math_guardrail_tests)
    add_test(NAME enjoyclass_math_guardrail_tests COMMAND enjoyclass_math_guardrail_tests)

    add_executable(enjoyclass_math_c_api_tests
        tests/math_c_api_tests.cpp
    )
    target_link_libraries(enjoyclass_math_c_api_tests PRIVATE enjoyclass_math_core)
    enjoyclass_apply_no_rtti(enjoyclass_math_c_api_tests)
    add_test(NAME enjoyclass_math_c_api_tests COMMAND enjoyclass_math_c_api_tests)

    add_executable(enjoyclass_math_g8b_geom_stats_tests
        tests/math_g8b_geom_stats_tests.cpp
    )
    target_link_libraries(enjoyclass_math_g8b_geom_stats_tests PRIVATE enjoyclass_math_core)
    enjoyclass_apply_no_rtti(enjoyclass_math_g8b_geom_stats_tests)
    add_test(NAME enjoyclass_math_g8b_geom_stats_tests COMMAND enjoyclass_math_g8b_geom_stats_tests)

    add_executable(enjoyclass_math_g8b_frac_inv_rad_tests
        tests/math_g8b_frac_inv_rad_tests.cpp
    )
    target_link_libraries(enjoyclass_math_g8b_frac_inv_rad_tests PRIVATE enjoyclass_math_core)
    enjoyclass_apply_no_rtti(enjoyclass_math_g8b_frac_inv_rad_tests)
    add_test(NAME enjoyclass_math_g8b_frac_inv_rad_tests COMMAND enjoyclass_math_g8b_frac_inv_rad_tests)
endif()
