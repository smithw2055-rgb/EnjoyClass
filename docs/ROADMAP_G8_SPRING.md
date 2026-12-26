# EnjoyClass 八年级下册初中物理研发路线图（Phase 0 → Phase 3 正式封板）

**教材基准**：2025 春新版苏科版初中物理（八年级下册 第 6–10 章，21 节 + 9 项进阶与跨学科实践）  
**引擎基线**：C++17 零外部依赖确定性内核（`/GR-` / `-fno-rtti`）+ AeroGUI2 3.0 微内核 + `Aero.Physics.Kit` `.aeropkg`  
**当前状态**：**v2.1 已正式封板**（全部 5 章内核、分章画布、21 节矢量图解、6 份规范文档与自动化验收脚本均已合入 `main`）

---

## 1. 八年级下册 5 章最终交付矩阵

| 章节 | C++17 引擎 (`ILabEngine`) | 实验路由 (`lab_id`) | 迷思标签（18 项） | 迁移题库 (`transfer/*.json`) | UI 画布 (`Aero.Physics.Kit`) | 单测目标 (`ctest`) |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **第 6 章 物质的物理属性** | `DensityEngine` | `ch06_balance_measure`<br>`ch06_density_cut`<br>`ch06_density_error`<br>`bench_204` | `M_PROP_MASS_INVARIANT`<br>`M_PROP_DENSITY_FORMULA`<br>`M_PROP_DENSITY_ERROR` | `ch6_property.json`（9 题） | `Ch6DensityCanvas.rs` | `enjoyclass_density_tests` |
| **第 7 章 力** | `MechanicsEngine`（静力/摩擦） | `bench_205`<br>`ch07_gravity_slope`<br>`ch07_friction_bench`<br>`bench_208` | `M_FORCE_GRAVITY_PERP`<br>`M_FORCE_FRIC_RESIST`<br>`M_FORCE_FRIC_SPEED` | `ch7_force.json`（9 题） | `Ch7ForceCanvas.rs` | `enjoyclass_mechanics_tests` |
| **第 8 章 力与运动** | `MechanicsEngine`（平衡/惯性/牛一） | `ch08_balance_pair`<br>`ch08_galileo_track`<br>`ch08_inertia_brake` | `M_FORCE_BALANCE_PAIR`<br>`M_MOTION_FORCE_KEEP`<br>`M_MOTION_INERTIA_FORCE` | `ch8_dynamics.json`（9 题） | `Ch8DynamicsCanvas.rs` | `enjoyclass_mechanics_tests` |
| **第 9 章 压强和浮力** | `FluidBuoyancyEngine`<br>（解耦 `Ch9FluidSolvers.hpp`） | `ch09_solid_pressure`<br>`ch09_liquid_vessels`<br>`ch09_atmos_pressure`<br>`ch09_buoyancy_depth`<br>`ch09_float_boat` | `M_PRES_FORCE_EQUALS_G`<br>`M_PRES_SHAPE_WEIGHT`<br>`M_PRES_ATMOS_SUCK`<br>`M_BUOY_DEPTH_INCREASE`<br>`M_BUOY_FLOAT_BIGGER`<br>`M_BUOY_STONE_BOAT` | `ch9_pressure_buoyancy.json`（18 题） | `Ch9FluidCanvas.rs` | `enjoyclass_fluid_buoyancy_tests` |
| **第 10 章 从粒子到宇宙** | `MicroCosmicEngine` | `ch10_molecule_zoom`<br>`ch10_electrostatic`<br>`bench_219..221` | `M_ATOM_DUST_MOLECULE`<br>`M_ATOM_FRIC_CREATE`<br>`M_ATOM_ATTRACT_OPPOSITE` | `ch10_cosmic.json`（9 题） | `Ch10CosmicCanvas.rs` | `enjoyclass_micro_cosmic_tests` |

---

## 2. 分阶段交付记录

### Phase 0：设计规格审阅（已完成）
- [x] `docs/G8B_SYSTEM.md`（21 节、4 硬门禁、18 标签、跨版本与共存契约）
- [x] `docs/G8B_CAPSTONE_CONTENT.md`（9 项进阶与跨学科实践）
- [x] `docs/G8B_INSTRUMENTS.md`（器具与标定规格）
- [x] 更新 `docs/MISCONCEPTION_CATALOG_SUKE_18CH.md`（总计 52 项）

### Phase 1：课程数据层 + C++17 仿真核 + 单元测试（已完成）
1. [x] 新增 `curriculum/` 八下 JSON：`core_graph_g8b.json`、`tutor_rules_g8b.json`、`editions/suke_2024_g8b.json`、`editions/renjiao_2024_g8b.json`、`transfer/ch6..10*.json`（54 题）。
2. [x] 扩展 `MisconceptionEngine`（`Count = 33`）、`PhysicsSnapshot::domainState`、`CurriculumAssetLoader`（合并加载 `g8a` + `g8b`）。
3. [x] 实现 `DensityEngine`、`MechanicsEngine`、`FluidBuoyancyEngine`、`MicroCosmicEngine` 并接入 `LabSessionManager` 与 `EnjoyClassCApi`（含 `g = 9.8 / 10 N/kg` 开关）。
4. [x] 新增 4 套 C++ 单元测试并新增 `tests/validate_curriculum_g8b.py`（`ctest` 14/14 通过）。

### Phase 2：RealScript UI 课程 + 实验台 + AMOB 器具 + 端到端验收（已完成）
1. [x] 扩展 `DynamicMisconceptionBook.rs`（`CreateGrade8SpringCatalog()` 18 项）、`SpringTransferCatalog.rs`、`SpringStudyStateStore.rs`（`enjoyclass-g8b-v1`）与 `StudyPersistence.hpp`（`g8b-study-v1.txt`）。
2. [x] 新增 `SpringLesson.rs`（21 节 + `G8BCapstone` 9 项）、`SpringLabCanvas.rs`、`SpringLessonDiagram.rs`、`G8BWorkbenchController.rs`，顶栏接入「八上 | 切八下」切换并打通 `PhysicsCoreClient`。
3. [x] 扩展 `tools/build_instruments.cpp` 生成 `lab11..15.amob`，新增 `stage_ch6..10.svg/.amob` 舞台资产。

### Phase 3：G8B v2 / v2.1 审查整改与正式封板（已完成）
1. [x] **教研与协议文档封口**：新增 `docs/G8B_TEACHING_GUIDE.md`（21 节教师实操与课堂必做实验补全）与 `docs/G8B_LESSON_BENCH_PROTOCOLS.md`（全 21 节协议与审查清单）。
2. [x] **P0 资产管线对齐（PR #52）**：补齐 `stage_ch6..10.amob.import` 元数据，将 `stage_ch6..10.svg` 重绘为带 `data-pivot` 锚点的高拟真 2.5D 舞台。
3. [x] **P1 内核解耦与必做实验扩容（PR #53）**：新增 `Ch9FluidSolvers.hpp` 拆分压强与浮力求解器；4 个引擎补齐天平左码右物、盐水残液、空心球、双向等力拉、拉木板测摩擦、轻纸片平衡、U 形管漏气、阿基米德四步误差、冰块融化、PRJ-06 密度计刻度、分子力双曲线与验电器张角并扩充全量单测。
4. [x] **P2 前端拆解与矢量图解（PR #54）**：将单体 `SpringLabCanvas.rs` 拆解为 `Ch6DensityCanvas.rs`–`Ch10CosmicCanvas.rs`；落地 Ch9 $F_{\text{浮}}\text{–}h$ 图景双向拖拽；升级 `SpringLessonDiagram.rs` 为 21 节矢量物理示意图。
5. [x] **P3 自动化 QA 验收（PR #55）**：新增 `tests/studio_g8b_instruments.py` 与 `tests/studio_g8b_evidence.py`，加固 `tests/validate_curriculum_g8b.py`。
6. [x] **v2.1 接线与封板**：`G8BWorkbenchController.rs` 与 `PhysicsCoreClient.rs` 全面接入精确 C++ `controlId`（含 `set_gravity`），画布底部上线语义控制提示条，补全左码右物/空心球/盐水残液/U 形管漏气/伯努利升力/冰块融化/PRJ-06 密度计/分子力双曲线交互视图并同步 `README.md`。

---

## 3. 风险与护栏

- **防回归红线**：`MisconceptionTag` 保持 33 项闭环，确保八上 `enjoyclass-g8a-v1` 与八下 `enjoyclass-g8b-v1` 存档互不干扰，`validate_curriculum.py` 与 `validate_curriculum_g8b.py` 全绿。
- **物理真值一致性**：所有含 `N`、`Pa`、`kg/m³`、`g/cm³`、`mL`、`cm`、`m/s` 的导学回复均经 `TutorOutputGuardrail` 校验，禁止大模型脱离 `PhysicsSnapshot` 自算。
- **跨平台零 RTTI**：全部 C++17 源码保持 `/GR-` / `-fno-rtti` 零外部依赖，兼容 Windows 与 Linux CI。
