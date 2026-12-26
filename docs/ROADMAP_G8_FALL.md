# EnjoyClass 八年级上册初中物理 AI 研学课研发规划与交付总览（Sprint 1–3 已合龙）

**教材基准**：2024–2026 修订版苏科版初中物理（八年级上册 第 1–5 章）  
**引擎基线**：C++17 零外部依赖确定性内核（`/GR-` / `-fno-rtti`）+ AeroGUI2 3.0 微内核架构（`0% CPU Idle Sleep`、WASM 兼容）

---

## 1. 核心架构原则

- **确定性仿真引擎算事实，AI 大模型管启发**：所有物理方程、曲线采样、几何光路求交、热力学相变与气压沸点、声学谐波与频谱计算均在 `src/physics_core/` 的 `ILabEngine` 实现层完成，并以 `PhysicsSnapshot` v2.0 JSON（与 `<= 512B` `UiDataBus` 紧凑槽位）输出，严禁大模型心算或虚构物理数值。
- **独立 `.aeropkg` 扩展与纯 C ABI 边界**：所有研学 UI 控件（`InteractiveChartElement`、`InquiryLabShell`、`InquiryStageStepperElement`）归口于 `packages/Aero.Physics.Kit/`，跨端统一通过 `EnjoyClassCApi.h` 调度 `LabSessionManager`。
- **L1/L2 双轨混合与离线兜底**：标准事件与常规交互走 `LocalRuleTutorProvider`（`< 20 ms`、零成本）；自由文本、语音与反向纠错走 `CloudLlmTutorProvider`（L2 流式网关），断网/超时（`> 3.5 s`）/畸形 JSON 自动无感降级 L1，并全程强制经过 `TutorOutputGuardrail`（禁止直给结论 + 带物理单位数值真值一致性校验 + 未成年人安全/防越狱输入护栏）。

---

## 2. 八年级上册全 5 章交付矩阵（100% 闭环）

| 章节 | 核心确定性引擎 (`ILabEngine`) | 支持实验路由 (`lab_id`) | 靶向核心迷思标签（15 项全覆盖） | 迁移题库 (`transfer/*.json`) | `EnjoyClass_Studio` 前端画布 | 单元测试套件 (`ctest`) |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **第 1 章《声现象》** | `AcousticsEngine` + `StudioAudioHost`（`winmm` 实声合成/麦克风采集） | `ch01_oscilloscope`<br>`ch01_echo_vacuum` | `M_SOUND_PITCH_LOUDNESS`<br>`M_SOUND_SPEED_LOUDNESS`<br>`M_SOUND_STOP_VIBRATION` | `ch1_sound.json`（6 题） | 2.5D 声学台 + 三态波形对比卡（仿真双轨 / 人声 vs 同频音叉 / 人声 A vs B）+ 24 频段 FFT | `enjoyclass_acoustics_optics_tests`<br>`enjoyclass_studio_bridge_tests` |
| **第 2 章《光现象》** | `OpticsEngine`（Ch2 子模式） | `ch02_plane_mirror`<br>`ch02_reflection_protractor`<br>`ch02_pinhole_shadow`<br>`ch02_dispersion_color` | `M_OPT_MIRROR_SIZE`<br>`M_OPT_REFLECT_ANGLE`<br>`M_OPT_SHADOW_IMAGE`<br>`M_OPT_COLOR_DISPERSION` | `ch2_light.json`（8 题） | `StudioLightPhenomenaCanvas`（平面镜/量角器/小孔/色散） | `enjoyclass_ch02_light_tests` |
| **第 3 章《光的折射 透镜》** | `OpticsEngine`（Ch3 凸透镜） | `ch03_convex_lens` | `M_LENS_HALF_BLOCK`<br>`M_LENS_VIRTUAL_UNSEEN`<br>`M_OPT_REFRACT_ALWAYS_NORMAL` | `ch3_optics.json`（6 题） | `StudioOpticalBenchCanvas` + `StudioScreenPreviewCanvas` | `enjoyclass_acoustics_optics_tests` |
| **第 4 章《物态变化》** | `ThermalPhaseEngine` | `ch04_crystal_melt`<br>`ch04_double_cup`<br>`ch04_white_gas` | `M_PHASE_WHITE_GAS`<br>`M_PHASE_TEMP_RISE`<br>`M_PHASE_BOIL_AT_100` | `ch4_phase.json`（6 题） | `StudioThermalPhaseCanvas` + `InteractiveChartElement` ($T\text{–}t$) | `enjoyclass_thermal_phase_tests` |
| **第 5 章《物体的运动》** | `KinematicsEngine` | `ch05_dual_graph`<br>`ch05_avg_speed_race` | `M_MOTION_AVG_SPEED`<br>`M_MOTION_GRAPH_CONFUSE` | `ch5_motion.json`（已上线） | `StudioMotionTrackCanvas` + 双 `InteractiveChartElement` | `enjoyclass_kinematics_tests` |

---

## 3. 中台、AI 与持久化基础能力（Sprint 1–3 已验证）

- **状态机与护栏**：`enjoyclass_physics_core_tests`、`enjoyclass_hybrid_tutor_tests`（含 Ch1–Ch5 数值/角度/气压防幻觉对抗、越狱拦截与延迟异步回调安全）。
- **学情存储与迷思本**：`IStudentProfileStore`（`InMemoryStudentProfileStore` + 可选 `ENJOYCLASS_ENABLE_SQLITE=ON` SQLite3 后端）通过 `enjoyclass_student_profile_store_tests` 双会话重启恢复验证。
- **跨端 C ABI / FFI**：`EnjoyClassCApi.h/.cpp` + `LabSessionManager` 通过 `enjoyclass_c_api_ffi_tests` 全 5 章切换、双门禁消解与迷思本聚合测试。

---

## 4. 下一阶段衔接（八年级下册力学 Ch6–Ch10 扩展接口）

- 新增引擎直接继承 `ILabEngine` 并在 `PhysicsSnapshot::DomainStateVariant` 中追加对应力学结构体（`DensityState`、`ForceState`、`BuoyancyPressureState`），复用现有 `MisconceptionEngine`、`HybridTutorRouter`、`IStudentProfileStore` 与 `EnjoyClass_Studio` 三区工作台与迷思本框架即可零改造横向扩展。
