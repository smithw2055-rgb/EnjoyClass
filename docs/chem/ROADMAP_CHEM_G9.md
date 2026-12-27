# EnjoyClass 江苏初中化学（G9A + G9B）研发路线图

2026-12-27 ｜ 教材基准：2024–2025 新课标沪教版九年级上下册（同步附 2024 人教版映射）  
**引擎基线**：C++17 零外部依赖确定性化学核（`src/chemistry_core/`，`/GR-` / `-fno-rtti`）+ AeroGUI2 3.0 + 独立包 `packages/Aero.Chemistry.Kit/`  
**当前状态**：**Phase 0–3 九年级化学全两册（第 1–9 章 · 29 节 · 37 项迷思 · 111 道迁移题）已正式封板验收（24/24 ctest、4 套课程校验与 G9A/G9B 双无头 Studio 验收全绿）**

---

## 1. 九年级上册（G9A，第 1–5 章）交付矩阵

| 章节 | C++17 求解器 (`IChemLabEngine`) | 实验路由 (`lab_id`) | 核心迷思数 | 迁移题库 (`transfer/*.json`) | UI 画布 (`Aero.Chemistry.Kit`) | 单测目标 (`ctest`) |
| :--- | :--- | :--- | :---: | :--- | :--- | :--- |
| **共享底座** | `SubstanceRegistry` + `ReactionMatcher` + `ChemTutorGuardrail` | 全局真值与四重护栏 | — | — | `MicroLensOverlay.rs` + `SymbolicBar.rs` | `enjoyclass_chem_registry_tests`<br>`enjoyclass_chem_guardrail_tests` |
| **第 1 章 开启化学之门** | `ReactionStoichEngine`（变化/量筒子模块） | `chem_bench_101`<br>`chem_ch01_change_prop`<br>`chem_ch01_lab_ops` | 3 项 | `chem_ch1_intro.json`（≥9 题） | `ChemCh1IntroCanvas.rs` | `enjoyclass_chem_stoich_tests` |
| **第 2 章 空气与水资源** | `AirWaterEngine`<br>`GasPrepEngine`（制氧分支） | `chem_ch02_air_o2` ★<br>`chem_ch02_o2_burn`<br>`chem_ch02_o2_prep` ★<br>`chem_ch02_water_elec` ★ | 7 项 | `chem_ch2_air_water.json`（≥21 题） | `ChemCh2AirWaterCanvas.rs` | `enjoyclass_chem_air_water_tests`<br>`enjoyclass_chem_gas_prep_tests` |
| **第 3 章 物质构成的奥秘** | `ParticleFormulaEngine` | `chem_ch03_particle_zoom`<br>`chem_ch03_element_table`<br>`chem_ch03_valence_builder` | 4 项 | `chem_ch3_micro.json`（≥12 题） | `ChemCh3MicroCanvas.rs` | `enjoyclass_chem_particle_tests` |
| **第 4 章 认识化学反应** | `ReactionStoichEngine`（燃烧/守恒/配平） | `chem_ch04_burn_cond`<br>`chem_ch04_mass_balance` ★<br>`chem_ch04_eq_balancer` | 4 项 | `chem_ch4_reaction.json`（≥12 题） | `ChemCh4ReactionCanvas.rs` | `enjoyclass_chem_stoich_tests` |
| **第 5 章 奇妙的二氧化碳** | `GasPrepEngine`（$\text{CO}_2$ 性质与制法分支） | `chem_ch05_co2_prop`<br>`chem_ch05_co2_prep` ★<br>`chem_bench_503` | 3 项 | `chem_ch5_co2.json`（≥9 题） | `ChemCh5CarbonCanvas.rs` | `enjoyclass_chem_gas_prep_tests` |

*(注：G9A 总计 16 节、5 节硬门禁、21 项细分迷思（可在 Phase 1 评审决定维持 21 项或合并为 18 项）、≥63 道同构变式题、9 项 Capstone。)*

---

## 2. 分阶段实施计划

### Phase 0：设计规格审阅（当前阶段）
- [x] `docs/chem/CHEM_G9_SYSTEM.md`（全册架构、九上 16 节封板、双层仿真核、四重护栏、人教版映射）
- [x] `docs/chem/CHEM_MISCONCEPTION_CATALOG.md`（全 9 章 34 项迷思标签与反证设计）
- [x] `docs/chem/CHEM_G9A_INSTRUMENTS.md`（器具标定、俯仰视/发生收集/传感器规范与 AMOB 规划）
- [x] `docs/chem/CHEM_G9A_LESSON_BENCH_PROTOCOLS.md`（九上全 16 节宏-微-符台面协议与故障态）
- [x] `docs/chem/CHEM_G9A_CAPSTONE_CONTENT.md`（9 项引言/进阶/跨学科实践内容与量表）
- [x] `docs/chem/ROADMAP_CHEM_G9.md`（本文档）

### Phase 1：G9A 数据层 + C++17 确定性化学核 + 单元测试（已完成）
1. [x] 在 `CMakeLists.txt` 中新增独立静态库 `enjoyclass_chemistry_core`（保持 `/GR-` / `-fno-rtti` 零依赖，严禁改动现有 `enjoyclass_physics_core` 公开 ABI 与测试）。
2. [x] 实现底层 `SubstanceRegistry`、`ReactionMatcher`、`ChemistrySnapshot`、`ChemMisconceptionEngine`、`ChemTutorGuardrail`（含四重化学护栏）与独立 `EnjoyClassChemCApi`。
3. [x] 实现 G9A 4 大专题引擎：`AirWaterEngine`、`GasPrepEngine`、`ParticleFormulaEngine`、`ReactionStoichEngine`（覆盖 16 节台面及全部可逆故障态）。
4. [x] 在 `packages/Aero.Chemistry.Kit/Resources/curriculum/` 落地：`core_graph_chem_g9a.json`、`tutor_rules_chem_g9a.json`、`editions/hujiao_2024_chem_g9a.json`、`editions/renjiao_2024_chem_g9a.json`、`transfer/chem_ch1..5*.json`（63 道迁移题）。
5. [x] 落地 7 组 C++ 单元测试及 `tests/validate_chem_curriculum_g9a.py`；验收结果：现有物理 14 组 + 新增化学 7 组 `ctest` 21/21 全绿，3 套课程校验脚本全绿。

### Phase 2：独立 UI 包 `Aero.Chemistry.Kit` + 首页接入 + 舞台资产 + 无头验收（已完成）
1. [x] 创建独立包 `packages/Aero.Chemistry.Kit/`（`aero-package.json`）并接入 `CMakeLists.txt` `aero_add_package(aero_chemistry_kit)`，编译产出 `Aero.Chemistry.Kit.aeropkg` 且核验 `.rsb < 6.5 MB` 红线。
2. [x] 落地 `ChemCoreClient.rs`、`ChemFallLesson.rs`（16 节 + 9 项 Capstone）、`ChemFallLessonDiagram.rs`（16 节动画矢量图解）、`ChemMisconceptionBook.rs`（21 项迷思本与变式题目录，含 `physicsLinkId` 跨学科回溯）、`ChemStudyStateStore.rs`（`enjoyclass-chem-g9a-v1`）与 `StudyPersistence.hpp`（`chem-g9a-study-v1.txt`）。
3. [x] 落地分章画布 `ChemCh1IntroCanvas.rs`–`ChemCh5CarbonCanvas.rs`、`ChemLabCanvas.rs` 及共享 `MicroLensOverlay.rs`（微观透视镜）与 `SymbolicBar.rs`（渐进符号与守恒条）。
4. [x] 接入 [SubjectPortalCanvas.rs](../../packages/Aero.Physics.Kit/src/SubjectPortalCanvas.rs) 索引 `2`（化学）实时进度环、未攻克迷思提示与一键进入入口，并落地 `ChemG9AWorkbenchController.rs` 与三栏 XAML 研学台。
5. [x] 绘制 5 章带 `data-pivot` 锚点的 `stage_chem_ch1..5.svg` 舞台资产并升级 `tests/validate_chem_curriculum_g9a.py` Phase 2 UI 一致性校验。
6. [x] 落地并跑通无头端到端验收 `tests/studio_chem_g9a_verify.py`（实机编译 `enjoyclass_studio.exe`、验证 5 章实验台/硬门禁/重启续学与 21/21 `ctest` 全绿）。

### Phase 3：G9A 审查封板 + 教研手册 + G9B（第 6–9 章）全栈合龙（已完成）
1. [x] 补齐 `docs/chem/CHEM_G9A_TEACHING_GUIDE.md`（16 节教师实操手册与数字化传感课堂实录指引）与 `docs/chem/CHEM_G9B_SYSTEM.md`（九下第 6–9 章 13 节封板规格）。
2. [x] 扩展 `ChemMisconceptionEngine` 至全册 37 项（G9A 21 + G9B 16），落地 `MetalReactivityEngine`、`SolutionSolubilityEngine`、`AcidBaseSaltEngine`（覆盖全部 29 个化学 `labId`）与 3 组新单测（`ctest` 24/24 全绿）。
3. [x] 落地九下课程资源 JSON（`core_graph_chem_g9b.json`、沪教/人教双版本、`tutor_rules_chem_g9b.json`、`transfer/chem_ch6..9*.json` 48 题，全册共 111 题）与 `tests/validate_chem_curriculum_g9b.py`。
4. [x] 落地 `ChemSpringLesson.rs`、`ChemSpringStudyStateStore.rs`（`enjoyclass-chem-g9b-v1`）、`ChemCh6MetalCanvas.rs`–`ChemCh9SocietyCanvas.rs`、`stage_chem_ch6..9.svg`、化学顶栏「九上 | 切九下」、首页九上/九下双进度条与 `tests/studio_chem_g9b_verify.py` 无头端到端验收。

---

## 3. 风险与防回归红线

1. **物理零回归红线**：物理现有 `enjoyclass_physics_core` 14 组单测、`validate_curriculum.py` / `validate_curriculum_g8b.py` 与 Studio 八上/八下无头验收必须全程全绿。
2. **包体红线**：`Aero.Chemistry.Kit` 与 `Aero.Physics.Kit` 独立打包，严禁侵入 `Aero.UI.Core`，单窗口 `.rsb` 保持 `< 6.5 MB`。
3. **化学科学准确与未成年人安全红线**：所有化学方程式配平、限量反应物质量、压强/温度/气体体积分数由 C++ 确定性引擎算出，严禁大模型自算；危险家庭混配请求在 L1 入口层硬拦截。
4. **进度认知隔离**：Ch1–2 严禁在画布与导学文本中超前泄露未学的化学方程式，由 `unlockStage` 字段在内核与护栏双端强制约束。
