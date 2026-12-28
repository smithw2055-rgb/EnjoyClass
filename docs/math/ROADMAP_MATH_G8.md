# EnjoyClass 江苏初中数学（G8A + G8B）研发路线图与交付矩阵

2026-12-27 ｜ **教材基准**：2024 新课标修订版苏科版八年级上下册（覆盖江苏 12 市，同步附 2024 人教版映射覆盖南通市）  
**引擎基线**：C++17 零外部依赖确定性数学验真核（`src/math_core/`，`/GR-` / `-fno-rtti`）+ AeroGUI2 3.0 + 独立包 `packages/Aero.Math.Kit/`  
**当前状态**：**Phase 1、Phase 2 与 Phase 3 全学年（G8A + G8B）全栈合龙完成并验收全绿**

---

## 1. 八年级上册（G8A，第 1–5 章）全栈交付矩阵

| 章节 / 模块 | C++17 求解器 (`IMathCoachEngine`) | 教练台路由 (`coachId`) | 核心迷思数 | 同构变式题库 (`transfer/*.json`) | UI 画布与组件 (`Aero.Math.Kit`) | 单测目标 (`ctest`) |
| :--- | :--- | :--- | :---: | :--- | :--- | :--- |
| **共享底座** | `ProblemStepStateMachine` + `GeometryProofValidator` + `AlgebraicEquivChecker` + `MathTutorGuardrail` | 四阶状态机、几何字母对应、代数多解等价与四重防超纲护栏 | — | — | `MathCoachWorkbench.rs`<br>`StepReasoningPanel.rs`<br>`MathDiagramStage.rs` | `enjoyclass_math_validator_tests`<br>`enjoyclass_math_guardrail_tests`<br>`enjoyclass_math_c_api_tests` |
| **第 1 章 三角形** | `TriangleProofEngine` | `math_ch01_tri_seg_angle`<br>`math_ch01_cong_corresp`<br>`math_ch01_cong_criteria` ★<br>`math_ch01_bisectors`<br>`math_ch01_isosceles` ★<br>+ `MODEL-M01..M03` | 9 项 | `math_ch1_triangle.json`<br>（≥ 27 题） | `MathCh1TriangleCanvas.rs` | `enjoyclass_math_triangle_tests` |
| **第 2 章 实数的初步认识** | `RealNumberEngine` | `math_ch02_sqrt` ★<br>`math_ch02_cbrt`<br>`math_ch02_real_number_line`<br>`math_ch02_approx_precision`<br>+ `MODEL-M04` | 5 项 | `math_ch2_real.json`<br>（≥ 15 题） | `MathCh2RealCanvas.rs` | `enjoyclass_math_real_tests` |
| **第 3 章 勾股定理** | `PythagorasFoldEngine` | `math_ch03_pyth_explore` ★<br>`math_ch03_pyth_converse`<br>`math_ch03_pyth_fold_app`<br>+ `MODEL-M05` | 3 项 | `math_ch3_pythagoras.json`<br>（≥ 9 题） | `MathCh3PythagorasCanvas.rs` | `enjoyclass_math_pythagoras_tests` |
| **第 4 章 平面直角坐标系** | `CoordTransformEngine` | `math_ch04_coord_quadrant`<br>`math_ch04_coord_transform`<br>+ `MODEL-M06` | 2 项 | `math_ch4_coord.json`<br>（≥ 6 题） | `MathCh4CoordCanvas.rs` | `enjoyclass_math_coord_linear_tests` |
| **第 5 章 一次函数** | `LinearFunctionEngine` | `math_ch05_func_domain`<br>`math_ch05_linear_param`<br>`math_ch05_linear_kb_graph`<br>`math_ch05_linear_piecewise`<br>`math_ch05_linear_eq_ineq` ★<br>+ `MODEL-M07..M08`, `PRJ-M01` | 5 项 | `math_ch5_linear_func.json`<br>（≥ 15 题） | `MathCh5LinearFuncCanvas.rs` | `enjoyclass_math_coord_linear_tests` |

> **G8A 规模汇总**：**19 节教材同步课**（含 **5 节 `★` 硬门禁**）+ **9 项江苏高频拉分模型/跨学科压轴专题** = **28 个完整四阶解题教练单元**；覆盖 **24 项八上核心迷思标签**（全学年共 40 项）与 **≥ 72 道同构变式迁移题**（每项迷思 ≥ 3 题）。

---

## 2. 分阶段实施计划

### Phase 0：设计规格封板审阅（已完成）
- [x] `docs/math/MATH_G8_SYSTEM.md`（初二全学年架构、八上 19 节封板、双层确定性数学核、四重防超纲护栏、理化双向联动与南通人教版映射）
- [x] `docs/math/MATH_MISCONCEPTION_CATALOG.md`（初二全学年 40 项迷思清单：八上 24 项精确捕获规则与反例配图 + 八下 16 项规划）
- [x] `docs/math/MATH_G8A_PROBLEM_COACH_PROTOCOLS.md`（桌面三栏「题—理」教练台规范、四图层动态配图协议、C++ 几何/代数校验算法与 5 节硬门禁闭环）
- [x] `docs/math/MATH_G8A_CAPSTONE_MODELS.md`（9 项江苏统考/中考满分线压轴模型与跨学科综合实践专题）
- [x] `docs/math/ROADMAP_MATH_G8.md`（本文档）

### Phase 1：G8A 课程/题树 JSON 数据层 + C++17 `enjoyclass_math_core` + 单元测试
1. [x] 在 `CMakeLists.txt` 中注册独立零依赖静态库 `enjoyclass_math_core`（`/GR-` / `-fno-rtti`，不侵入 `enjoyclass_physics_core` 与 `enjoyclass_chemistry_core`）。
2. [x] 实现底层 `MathSnapshot`、`ProblemStepStateMachine`、`GeometryProofValidator`（含全等顶点排列校验与三边/内角过滤器）、`AlgebraicEquivChecker`（分数/最简二次根式/一次函数解析式/无序多解集等价）、`MathMisconceptionEngine`（40 项枚举预留，激活 G8A 24 项）、`MathTutorGuardrail`（四重防超纲与多解真值护栏）与 `EnjoyClassMathCApi`。
3. [x] 实现八上 5 大专题求解器：`TriangleProofEngine`、`RealNumberEngine`、`PythagorasFoldEngine`、`CoordTransformEngine`、`LinearFunctionEngine`（覆盖 19 节同步母题 + 9 项专题母题及全部死胡同反例状态）。
4. [x] 在 `packages/Aero.Math.Kit/Resources/curriculum/` 落地：`core_graph_math_g8a.json`（含 `physicsLinks` / `chemLinks`）、`tutor_rules_math_g8a.json`、`editions/suke_2024_math_g8a.json`、`editions/renjiao_2024_math_g8a.json`（南通适配）、`transfer/math_ch1..5*.json`（72 道变式迁移题）。
5. [x] 落地 7 组 C++ 单元测试与 `tests/validate_math_curriculum_g8a.py`，确保物理 14 组 + 化学 10 组 + 新增数学 7 组 `ctest` **31/31 全绿**。

### Phase 2：独立包 `Aero.Math.Kit` + 首页 0 号入口点亮 + 无头 Studio 验收
1. [x] 创建独立包 `packages/Aero.Math.Kit/`（`aero-package.json`）并接入 `CMakeLists.txt` `aero_add_package(aero_math_kit)`，严控裁剪后 `<Window>` `.rsb < 6.5 MB`。
2. [x] 落地 `MathCoreClient.rs`、`MathFallLesson.rs`（19 节同步课 + 9 项压轴专题）、`MathDiagramStage.rs` 与分章动态配图画布 `MathCh1TriangleCanvas.rs`–`MathCh5LinearFuncCanvas.rs`（纯 MTSDF 矢量渲染四图层配图）、`StepReasoningPanel.rs`、`MathMisconceptionBook.rs` 及 `MathStudyStateStore.rs`（`enjoyclass-math-g8a-v1`）。
3. [x] 升级首页 [SubjectPortalCanvas.rs](../../packages/Aero.Physics.Kit/src/SubjectPortalCanvas.rs) 第 `0` 号徽章「**数学（苏科版）**」：点亮实时进度圆环、八上/八下进度条、待攻克数学迷思数徽标与「点击进入初中数学教练台」一键入口。
4. [x] 接入 `StudyPersistence.hpp`（`math-g8a-study-v1.txt`），跑通 `tests/studio_math_g8a_lessons.py`、`studio_math_g8a_coach.py`、`studio_math_g8a_evidence.py` 三套无头验收。

### Phase 3：G8A 教研手册封板 + G8B（八年级下册 6 章 23 节）全栈合龙
1. [x] 编写 `docs/math/MATH_G8A_TEACHING_GUIDE.md`（19 节 + 9 项压轴专题教师讲评与常见错因干预手册）及 `docs/math/MATH_G8B_SYSTEM.md`（八下 23 节细化封板规格）。
2. [x] 在 `enjoyclass_math_core` 落地八下 5 大求解器：`StatsProbEngine`、`ParallelogramEngine`、`FractionEqEngine`（含分式方程增根与含参无解双分支）、`InverseFuncEngine`（含跨象限单调性反例与四区间不等式）、`RadicalEngine`（总计 51 条教练台路由，33/33 `ctest` 全绿）。
3. [x] 落地八下 JSON 资源（`core_graph_math_g8b.json`、苏科/南通人教双版本映射、48 道八下变式题）、`MathSpringLesson.rs`、`MathSpringStudyStateStore.rs`、5 套八下纯 MTSDF 动态配图画布、顶栏「**八上 | 切八下**」无缝学期切换、`enjoyclass-math-g8b-v1` 独立存档及八下无头端到端验收（`studio_math_g8b_verify.py` + 理化/数学全量零回归通过）。

---

## 3. 质量与防回归红线

1. **既有理化零回归红线**：物理（G8A+G8B）与化学（G9A+G9B）全部 24 组既有 `ctest`、4 套 Python 课纲校验脚本及无头 Studio 验收必须保持 100% 全绿。
2. **包体与渲染性能红线**：`Aero.Math.Kit.aeropkg` 独立编译打包，零侵入 `Aero.UI.Core`，主窗口 `.rsb < 6.5 MB`；配图全部采用零每帧分配 MTSDF 矢量路径与预创建画刷绘制。
3. **确定性数学验真零幻觉红线**：全等对应顶点顺序、三角形三边存在性、算术平方根符号、代数等价与分类讨论完备性必须 100% 由 C++17 `enjoyclass_math_core` 判定，绝不允许交由大模型模糊打分。
4. **江苏初二进度防超纲红线**：`MathTutorGuardrail` 必须在本地后处理层硬拦截九年级（相似三角形、锐角三角函数、四点共圆、求根公式）与高中（$k_1 k_2 = -1$、余弦定理、向量/导数）超纲术语及跨 `unlockStage` 提前剧透，确保每条启发均符合江苏初二考场满分赋分规范。
