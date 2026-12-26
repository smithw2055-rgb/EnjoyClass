# EnjoyClass 八下课程与实验体系 · 设计规格 v1

2026-12-26 ｜ 2025 春新版苏科版八下（第 6–10 章，21 节 + 跨学科实践）｜ 对齐八上 [G8A_SYSTEM.md](G8A_SYSTEM.md) 体系

> 本文档为 Phase 1（数据层 + C++17 仿真核 + 单元测试）与 Phase 2（UI 课程 + 实验台 + AMOB 器具 + 无头验收）的唯一设计基线，审阅通过后启动编码。

---

## 1. 核心决策基线

1. **交付范围**：按八上完整标准分阶段全栈交付（先定设计规格与课程数据 + C++ 仿真核，再接 UI 课程 / 实验台 / AMOB 器具 / 验收测试）。
2. **教材基准与跨版本映射**：主线采用 **2025 春新版苏科版八年级下册**（6 物质的物理属性 / 7 力 / 8 力与运动 / 9 压强和浮力 / 10 从粒子到宇宙，共 **21 节** + 跨学科实践）；同步补齐 `renjiao_2024_g8b.json`（覆盖人教版八上第 6 章《质量与密度》与八下第 7–10 章共有子集，不包含属于苏科版九上第 11 章的《功和机械能》《简单机械》）。
3. **与八上共存方案**：在现有 `EnjoyClass_Studio` 顶栏新增「八上 / 八下」学期切换；`enjoyclass_physics_core` 的 `MisconceptionTag` 枚举统一扩展至 1–10 章（八上 15 + 八下 18 = **33 项**）；课程资源按学期拆分为 `core_graph_g8b.json`、`tutor_rules_g8b.json`、`editions/suke_2024_g8b.json`、`editions/renjiao_2024_g8b.json`、`transfer/ch6_property.json`–`ch10_cosmic.json`；持久化保留 `enjoyclass-g8a-v1`，新增独立存档格式键 `enjoyclass-g8b-v1`。
4. **物理常数约定**：仿真引擎与迁移题默认取 **`g = 10 N/kg`**（贴合苏科版/江苏中考计算习惯），并在力学、压强、浮力实验台提供 **`g = 9.8 / 10 N/kg` 切换开关**；标准大气压取 `p₀ = 1.013 × 10⁵ Pa`（760 mmHg），纯水密度取 `ρ_水 = 1.0 × 10³ kg/m³`。
5. **离线优先导学护栏**：标准交互走 L1 `LocalRuleTutorProvider` + `tutor_rules_g8b.json`（三阶苏格拉底模板 + 禁答短语 + `labHighlights` 白名单）；自由文本走 L2 并保留超时/离线自动降级与 `TutorOutputGuardrail` 带单位数值真值校验。

---

## 2. 21 节课程结构与迷思/实验路由

每节在 `SpringLesson.rs` 中包含 3 组对照观察、核心结论、1 道概念判断题、1 道变式迁移题、3 条探究提示。`★` 标记为启用严格**证据硬门禁**（预测 → 实验取证 → 解释 → 放行迁移题）的 4 个核心探究节。

| 节 | 教材标题 | `conceptId`（主节点） | 实验路由 (`labId`) | 靶向迷思标签（18 项） | 可观察反证证据 / 迁移要点 |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **6.1** | 质量及其测量 | `phy_prop_mass` | `ch06_balance_measure` | `M_PROP_MASS_INVARIANT` | 泥团捏扁、冰化水、地球→月球天平/电子秤对照；左物右码与游码左端读数 |
| **6.2** | 密度 | `phy_prop_density` | `ch06_density_cut` | `M_PROP_DENSITY_FORMULA` | 铜块/木块反复切半称量，`m–V` 点阵同斜率过原点 |
| **6.3 ★** | 密度知识的应用 | `phy_prop_density_app` | `ch06_density_error` | `M_PROP_DENSITY_ERROR` | 硬门禁：预测先排水后称重偏差 → 显微水膜取证 → 记录 `m/V` → 解释偏大原因 |
| **6.4** | 物质的物理属性 | `phy_prop_attributes` | `bench_204` | — | 导热/导电/弹性/硬度/磁性/透光性分类对照台 |
| **7.1** | 力 弹力 | `phy_force_elastic` | `bench_205` | — | 弹簧伸长量与拉力线性表（弹性限度内），弹簧测力计调零与读数 |
| **7.2** | 重力 力的示意图 | `phy_force_gravity` | `ch07_gravity_slope` | `M_FORCE_GRAVITY_PERP` | 可调倾角斜面 + 铅垂线对照：重力始终竖直向下，与斜面法向夹角为 `θ` |
| **7.3 ★** | 摩擦力 | `phy_force_friction` | `ch07_friction_bench` | `M_FORCE_FRIC_RESIST`, `M_FORCE_FRIC_SPEED` | 硬门禁：先预测拉快是否磨擦变大 → 改压力/粗糙度/速度取证 → 区分静摩擦动力（蹬地）与滑动摩擦恒定 |
| **7.4** | 力的作用是相互的 | `phy_force_interaction` | `bench_208` | — | 双测力计对拉与滑板互推，等大反向异体同步增减 |
| **8.1** | 二力平衡 | `phy_dyn_balance` | `ch08_balance_pair` | `M_FORCE_BALANCE_PAIR` | 受力对象分离高亮：平衡力同体（撤桌重力仍在）；相互作用力异体同步消失 |
| **8.2 ★** | 牛顿第一定律 | `phy_dyn_newton1` | `ch08_galileo_track` | `M_MOTION_FORCE_KEEP` | 硬门禁：先预测撤推力结果 → 三档粗糙度渐进至 `μ=0` 取证 → 解释摩擦是停下原因 |
| **8.3** | 力与运动的关系 | `phy_dyn_inertia` | `ch08_inertia_brake` | `M_MOTION_INERTIA_FORCE` | 同质量快慢车 vs 不同质量同速车等制动力对照，证明惯性仅由质量决定且不是力 |
| **9.1** | 压强 | `phy_pres_solid` | `ch09_solid_pressure` | `M_PRES_FORCE_EQUALS_G` | 海绵凹陷 + 斜面/手压对照台：`F_压 = G cosθ` 或 `G ± F_外`，区别 `F` 与 `G` |
| **9.2** | 液体的压强 | `phy_pres_liquid` | `ch09_liquid_vessels` | `M_PRES_SHAPE_WEIGHT` | 异形连通器 + U 形管微压计阵列：等深等密度读数相同，验证 `p = ρgh` |
| **9.3** | 气体的压强 | `phy_pres_gas` | `ch09_atmos_pressure` | `M_PRES_ATMOS_SUCK` | 托里拆利管/抽气吸盘/吸管内外气压差对照：标注“外部大气压压入”而非“吸力” |
| **9.4 ★** | 浮力 | `phy_buoy_archimedes` | `ch09_buoyancy_depth` | `M_BUOY_DEPTH_INCREASE` | 硬门禁：先预测浸没后再下沉浮力变化 → 绞车记录 `F_浮–h` 拐点 + 溢水杯核对 `G_排` |
| **9.5** | 物体的浮与沉 | `phy_buoy_sink_float` | `ch09_float_boat` | `M_BUOY_FLOAT_BIGGER`, `M_BUOY_STONE_BOAT` | 铁块沉底 vs 木塞漂浮 `V_排` 柱图对照；船载石块入水前后液面高度差对比 |
| **10.1** | 走进分子世界 | `phy_atom_molecule` | `ch10_molecule_zoom` | `M_ATOM_DUST_MOLECULE` | `10⁻⁵ m` 灰尘→`10⁻¹⁰ m` 分子六级尺规缩放；关闭气流对比重力沉降与扩散 |
| **10.2** | 静电现象 | `phy_atom_electrostatic` | `ch10_electrostatic` | `M_ATOM_FRIC_CREATE`, `M_ATOM_ATTRACT_OPPOSITE` | 电子转移计数守恒台 + 静电感应纸屑极化透视（近端异种电荷集聚） |
| **10.3** | 探索更小的微粒 | `phy_atom_structure` | `bench_219` | — | 原子→原子核（质子/中子）+ 电子→夸克层级与尺度对照 |
| **10.4** | 日心说与太阳系 | `phy_cosmic_solar` | `bench_220` | — | 地心说/日心说轨迹对照与太阳系八大行星尺度概览 |
| **10.5** | 宇宙探秘 | `phy_cosmic_universe` | `bench_221` | — | 太阳系→银河系→星系群层级尺规与谱线红移示意 |

> 路由统计：核心交互实验台 **15 个**（覆盖全部 18 项迷思标签），轻量观察/对照台 **6 个**（`bench_204`、`bench_205`、`bench_208`、`bench_219`、`bench_220`、`bench_221`），合计 **21 节**全部可从课程入口直达对应实验台。

---

## 3. 新增 4 项迷思标签规格（共 18 项）

既有 14 项沿用 [MISCONCEPTION_CATALOG_SUKE_18CH.md](MISCONCEPTION_CATALOG_SUKE_18CH.md)，本次新增 4 项已同步写入总表：

| 章节 | `tag_id` | 迷思直觉 | `requiredVisualCheckId` | 触发条件与反证动作 |
| :--- | :--- | :--- | :--- | :--- |
| 第 6 章 | `M_PROP_MASS_INVARIANT` | 质量随形状、状态或位置改变 | `mass_invariant_state_and_moon` | 切换泥团形状/冰化水/地月重力后对比天平读数不变而测力计示数变 |
| 第 7 章 | `M_FORCE_GRAVITY_PERP` | 重力方向总是垂直于斜面/接触面 | `slope_gravity_plumbline_check` | 调节斜面倾角 `θ ∈ [0°, 45°]` 并对比铅垂线与斜面法向虚线夹角 |
| 第 9 章 | `M_PRES_FORCE_EQUALS_G` | 压力大小恒等于重力 `F = G` | `solid_pressure_normal_vs_weight` | 对比水平自由放置、斜面放置及竖直压墙/手按木块时 `F_压` 与 `G` 读数 |
| 第 9 章 | `M_PRES_ATMOS_SUCK` | 吸管/吸盘是靠“吸力”把水或墙拉住 | `atmos_suction_pressure_diff` | 调节密封腔内外气压，观测仅当 `p_外 > p_内` 时产生净压力推动液柱/吸盘 |

---

## 4. 四节硬门禁探究协议（6.3 / 7.3 / 8.2 / 9.4）

1. **6.3 测密度误差（`ch06_density_error`）**：预测“先测体积再称质量时密度偏大/偏小/不变” → 操作切换“标准顺序 vs 先排后称”并打开水膜放大镜，记录两组 `m`、`V`、`ρ` → 解释表面附着水对分子 `m` 的影响 → 解锁迁移题。
2. **7.3 摩擦力（`ch07_friction_bench`）**：预测“拉木块加速时滑动摩擦力是否变大” → 分别固定压力改速度、固定速度改压力、改粗糙度并记录至少 3 组传感器读数 → 区分测力计示数与接触面摩擦力 → 解锁迁移题。
3. **8.2 牛顿第一定律（`ch08_galileo_track`）**：预测“理想无摩擦轨道撤推力后小车运动” → 依次完成毛巾/棉布/光滑轨道（及 `μ = 0` 外推）三次释放滑行取证 → 解释停下来的原因是阻力 → 解锁迁移题。
4. **9.4 浮力深度与阿基米德（`ch09_buoyancy_depth`）**：预测“物体完全浸没后继续下沉时浮力变化” → 绞车记录“未接触→部分浸入→刚浸没→深处”4 个采样点并核对溢水杯 `G_排` → 解释浸没后 `V_排` 与上下表面压强差不变 → 解锁迁移题。

---

## 5. 知识图谱（`core_graph_g8b.json`）与数学关联（`mathLinks`）

- 21 个核心概念节点构成无环有向图（DAG），保留跨学期软依赖索引（如 `phy_motion_avg_speed` → `phy_dyn_newton1`、`phy_phase_melting` → `phy_prop_mass`、`phy_motion_measure` → `phy_prop_mass`）。
- 重点 `mathLinks` 技能 ID（供 `transfer/*.json` 的 `mathGapId` 引用）：
  - `math_linear_slope_density`（`m–V` 正比例斜率 `ρ = m/V`）
  - `math_fraction_error_dir`（分式分子/分母偏差对商的影响方向）
  - `math_vector_angle_decomp`（竖直方向与斜面法向夹角 `θ` 及 `cosθ`）
  - `math_piecewise_friction`（分段函数：静摩擦 `f = F` 与滑动摩擦平台 `f = μN`）
  - `math_pressure_ratio`（`p = F/S` 与 `p = ρgh` 单位换算 `cm² → m²`、`g/cm³ → kg/m³`）
  - `math_buoyancy_piecewise`（`F_浮–h` 分段递增与平台区间、面积/体积等效替代）
  - `math_scientific_notation`（`10⁻¹⁰ m` 到 `10²⁶ m` 数量级科学记数法与电子计数守恒）

---

## 6. 人教版映射表（`editions/renjiao_2024_g8b.json`）

| 人教版（2024–2025）章节 | 映射至本库 `conceptId` / 说明 |
| :--- | :--- |
| 八上 第 6 章《质量与密度》（6.1–6.4） | `phy_prop_mass`, `phy_prop_density`, `phy_prop_density_app` |
| 八下 第 7 章《力》（7.1–7.3） | `phy_force_elastic`, `phy_force_gravity`, `phy_force_interaction` |
| 八下 第 8 章《运动和力》（8.1–8.4） | `phy_dyn_newton1`, `phy_dyn_balance`, `phy_force_friction`, `phy_dyn_inertia` |
| 八下 第 9 章《压强》（9.1–9.5 + 活塞抽水机实践） | `phy_pres_solid`, `phy_pres_liquid`, `phy_pres_gas` |
| 八下 第 10 章《浮力》（10.1–10.3 + 微型密度计实践） | `phy_buoy_archimedes`, `phy_buoy_sink_float` |
| *人教八下 第 11–12 章（功、简单机械）* | *不纳入 G8B 子集；归入后续苏科版九上第 11 章* |

---

## 7. 迁移题库、验证与发布门禁

- **迁移题库（5 个 JSON 文件）**：`ch6_property.json`（≥9 题）、`ch7_force.json`（≥9 题）、`ch8_dynamics.json`（≥9 题）、`ch9_pressure_buoyancy.json`（≥18 题）、`ch10_cosmic.json`（≥9 题），共 **≥ 54 道同构变式题**（18 项迷思 × ≥3 题/项），每题仅 1 个 `pass` 选项且错误项附 `mathGapId`。
- **自动化校验**：
  - 扩展 `tests/validate_curriculum.py`（或新增 `tests/validate_curriculum_g8b.py` 并在 CI 并行执行），严守八上 22 节与八下 21 节双集合 DAG、C++ enum ↔ `DynamicMisconceptionBook` ↔ `tutor_rules_g8b.json` ↔ `transfer/ch6..10*.json` ↔ `SpringLesson.rs` 100% 闭环一致。
  - C++ 单测：`enjoyclass_density_tests`、`enjoyclass_mechanics_tests`、`enjoyclass_fluid_buoyancy_tests`、`enjoyclass_micro_cosmic_tests` 及扩展后的 `enjoyclass_curriculum_loader_tests`、`enjoyclass_hybrid_tutor_tests`、`enjoyclass_c_api_ffi_tests`、`enjoyclass_student_profile_store_tests`。
  - Studio 无头验收：`tests/studio_g8b_lessons.py`（21 节渲染与关联）、`tests/studio_g8b_instruments.py`（天平/测力计/U 形管/绞车游标对齐 ≤ 1 px）、`tests/studio_g8b_evidence.py`（4 节硬门禁、跨学科记录与 `enjoyclass-g8b-v1` 重启续学）。
- **状态统计口径**：发布前分别核对「已设计 / 已配置 / 可运行 / 已验收」。
