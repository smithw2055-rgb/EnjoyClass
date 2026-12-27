# EnjoyClass — 基于 AeroGUI2 的初中物理 AI 研学课平台

- **八上设计归档（第 1–5 章 · 22 节）**：[课程与评价体系](docs/G8A_SYSTEM.md) · [器具库与标定规格](docs/G8A_INSTRUMENTS.md) · [教师使用手册](docs/G8A_TEACHING_GUIDE.md) · [实验台协议](docs/LESSON_BENCH_PROTOCOLS.md) · [进阶与实践](docs/G8A_CAPSTONE_CONTENT.md)
- **八下设计归档（第 6–10 章 · 21 节 · v2.1 正式封板）**：[课程与评价体系](docs/G8B_SYSTEM.md) · [器具库与标定规格](docs/G8B_INSTRUMENTS.md) · [教师使用手册](docs/G8B_TEACHING_GUIDE.md) · [实验台协议与审查清单](docs/G8B_LESSON_BENCH_PROTOCOLS.md) · [进阶与实践](docs/G8B_CAPSTONE_CONTENT.md) · [研发路线图](docs/ROADMAP_G8_SPRING.md)
- **九年级初中化学全册归档（2024–2025 沪教版主线 + 人教版映射 · 第 1–9 章 29 节 · Phase 0–3 正式封板）**：[全册与九上规格](docs/chem/CHEM_G9_SYSTEM.md) · [九下规格](docs/chem/CHEM_G9B_SYSTEM.md) · [全 9 章迷思清单（37 项）](docs/chem/CHEM_MISCONCEPTION_CATALOG.md) · [器具与标定](docs/chem/CHEM_G9A_INSTRUMENTS.md) · [实验台协议](docs/chem/CHEM_G9A_LESSON_BENCH_PROTOCOLS.md) · [进阶与跨学科实践](docs/chem/CHEM_G9A_CAPSTONE_CONTENT.md) · [九上教师手册](docs/chem/CHEM_G9A_TEACHING_GUIDE.md) · [研发路线图](docs/chem/ROADMAP_CHEM_G9.md)

**教材基准**：2024–2026 修订版苏科版初中物理（同步附人教版映射；已完成**八年级全两册第 1–10 章、43 节、33 项迷思标签、86 道变式迁移题**）  
**核心架构**：“确定性仿真引擎算事实，AI 大模型管启发”双核分离架构，基于 [AeroGUI2](https://github.com/smithw2055-rgb/AeroGUI2) 3.0 微内核构建。

## 同步课程与学期切换

打开 `EnjoyClass_Studio` 后，可通过顶栏「**八上 | 切八下**」无缝切换两个学期，进度分别保存至 `enjoyclass-g8a-v1` 与 `enjoyclass-g8b-v1`，互不干扰：

- **八年级上册（第 1–5 章，22 节 + 9 项进阶实践）**：覆盖声现象、光现象、折射与透镜、物态变化、物体的运动；`2.3`、`4.2`、`5.1` 启用严格实验取证硬门禁。课程数据见 [`FallLesson.rs`](packages/Aero.Physics.Kit/src/FallLesson.rs)，矢量图示见 [`LessonDiagram.rs`](packages/Aero.Physics.Kit/src/LessonDiagram.rs)。
- **八年级下册（第 6–10 章，21 节 + 9 项进阶实践）**：覆盖物质的物理属性、力、力与运动、压强和浮力、从粒子到宇宙；默认 `g = 10.0 N/kg` 并支持 `g = 9.8 / 10.0 N/kg` 实时切换；`6.3`、`7.3`、`8.2`、`9.4` 启用严格实验取证硬门禁；支持 Ch9 $F_{\text{浮}}\text{–}h$ 曲线拖拽反向回放绞车、天平左码右物、盐水残液、拉木板测摩擦、轻纸片二力平衡、U 形管漏气自检、冰块融化、PRJ-06 密度计非均匀刻度与分子力共存双曲线。课程数据见 [`SpringLesson.rs`](packages/Aero.Physics.Kit/src/SpringLesson.rs)，矢量图示见 [`SpringLessonDiagram.rs`](packages/Aero.Physics.Kit/src/SpringLessonDiagram.rs)。

## 架构概览

1. **C++17 确定性仿真与外设层（`src/physics_core/`，`/GR-` 无 RTTI，零外部依赖）**
   - 9 大物理引擎覆盖八年级全 10 章：`AcousticsEngine`、`OpticsEngine`、`ThermalPhaseEngine`、`KinematicsEngine`、`DensityEngine`、`MechanicsEngine`、`FluidBuoyancyEngine`（解耦 `Ch9FluidSolvers.hpp`）、`MicroCosmicEngine`，统一输出结构化 `PhysicsSnapshot` v2.0。
   - `MisconceptionEngine`（33 项迷思五态机）、`CurriculumAssetLoader`（动态加载 86 道迁移题与 `tutor_rules_g8a/g8b.json`）、`HybridTutorRouter`（L1 本地快轨 + L2 WinHTTP SSE 流式慢轨）、`TutorOutputGuardrail`（带单位数值真值一致性护栏）与 `SqliteStudentProfileStore`（WAL 原子存储）。
2. **RealScript 研学 UI 套件（`packages/Aero.Physics.Kit/`）**
   - 独立 `.aeropkg` 扩展包，零侵入 `Aero.UI.Core`（严守裁剪后 `<Window>` `.rsb < 6.5 MB` 红线）。
   - 深色三栏工作台集成 `MotionView` AMOB 器具（`lab1..15`、`stage_ch1..10`）、模块化分章矢量画布（`Ch1..Ch5` + `Ch6..Ch10`）、动态可滚动迷思本与变式迁移验收弹窗。

## 里程碑进度

- [x] **M0–M4 八年级上册全 5 章合龙**：22 节同步课、15 项迷思标签、32 道迁移题、统一 Studio 主壳、实机音频/麦克风 FFT 对比与 2.5D 舞台资产
- [x] **G8B Phase 0–3 八年级下册全 5 章 v2.1 封板**：21 节同步课、18 项迷思标签、54 道迁移题、4 大确定性引擎 + `Ch9FluidSolvers.hpp`、分章画布拆解、`F_浮–h` 图景双向绑定、全 21 节矢量图解与 6 份完整教研/工程文档
- [x] **化学 G9A+G9B Phase 0–3 九年级全两册正式封板**：2024–2025 沪教版（附人教版映射）全 9 章 29 节、9 节硬门禁、37 项迷思标签、111 道迁移题、独立 `enjoyclass_chemistry_core`（7 大引擎 + 四重化学护栏）与 `Aero.Chemistry.Kit.aeropkg`、宏-微-符三重表征、首页双学科入口、「九上 | 切九下」与 `enjoyclass-chem-g9a/g9b-v1` 重启续学
- [ ] **下一阶段（物理 G9A 九年级上册）**：第 11–14 章《简单机械和功》《机械能和内能》《简单电路》《欧姆定律》（电势梯度与动态电路故障侦探）

## 快速构建与验收

### 1. C++17 物理核心与 14 组单元测试（Linux / Windows）

```bash
cmake -S . -B build -DENJOYCLASS_LINK_AEROGUI2=OFF -DENJOYCLASS_ENABLE_TESTS=ON
cmake --build build --config Release
ctest --test-dir build -C Release --output-on-failure
python tests/validate_curriculum.py
python tests/validate_curriculum_g8b.py
```

### 2. Studio 联编与无头验收（需本地 AeroGUI2 SDK 与 Pillow）

如需与本地 `AeroGUI2` 引擎联编，配置 `-DAeroGUI2_DIR=<path-to-aerogui2-build>` 后构建 Release，并在仓库根目录运行：

```bash
# 八上验收
python tests/studio_lessons.py
python tests/studio_instruments.py
python tests/studio_g8a_evidence.py

# 八下验收
python tests/studio_g8b_verify.py
python tests/studio_g8b_instruments.py
python tests/studio_g8b_evidence.py
```
