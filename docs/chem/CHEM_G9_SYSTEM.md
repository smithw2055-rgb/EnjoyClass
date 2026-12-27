# EnjoyClass 江苏初中化学课程与实验体系 · 设计规格 v1

2026-12-27 ｜ 2024–2025 新课标沪教版九年级上下册（全 9 章 29 节，优先封板九上第 1–5 章 16 节 + 9 项进阶与实践）｜ 对齐物理 [G8B_SYSTEM.md](../G8B_SYSTEM.md) 体系

> 本文档为化学学科 Phase 1（数据层 + C++17 确定性化学仿真核 + 单元测试）与 Phase 2（`Aero.Chemistry.Kit` RealScript 研学台 + AMOB 器具 + 无头验收）的唯一设计基线，审阅通过后启动编码。

---

## 1. 核心决策基线

1. **全册蓝图 + 分期封板**：统筹规划九年级上下册全 9 章（上册第 1–5 章 + 下册第 6–9 章），本阶段将**九年级上册（G9A，第 1–5 章，16 节 + 4 项基础实验 + 9 项进阶与跨学科实践）**细化至可编码封板级；**九年级下册（G9B，第 6–9 章，13 节）**保留完整章目、仿真接口与迷思规划，供二期平滑接续。
2. **教材基准与全省跨版本映射**：主线采用 **2024–2025 新课标修订版沪教版（上海教育出版社）九年级化学上下册**（适配苏锡常通扬泰镇盐淮宿等全省多数地市，与首页 [SubjectPortalCanvas.rs](../../packages/Aero.Physics.Kit/src/SubjectPortalCanvas.rs) 入口一致）；同步维护 **2024–2025 新课标修订版人教版** `editions/renjiao_2024_chem_g9a.json` / `g9b.json` 映射（适配南京、徐州、连云港等市），通过统一 `conceptId` DAG 覆盖江苏全省 13 地市。
3. **学科解耦、底座复用**：
   - 新建独立静态库 `src/chemistry_core/`（`enjoyclass_chemistry_core`，C++17 `/GR-` / `-fno-rtti`，零外部依赖）与独立 UI 扩展包 `packages/Aero.Chemistry.Kit/`（`.aeropkg`），严守现有物理 14 组 `ctest` 零回归与单包裁剪后 `<Window>` `.rsb < 6.5 MB` 红线。
   - 复用 EnjoyClass 通用研学契约（五态机迷思诊断、L1/L2 混合导学路由、SQLite/文件学情持久化、统一 `SubjectPortalCanvas` 首页无感进入）。独立存档格式键为 `enjoyclass-chem-g9a-v1` 与 `enjoyclass-chem-g9b-v1`，与物理 `enjoyclass-g8a/g8b-v1` 完全隔离。
4. **混合双层确定性仿真核**：
   - **底层（共享化学真值层）**：`SubstanceRegistry`（内置初中核心 ~60 种物质/离子、相对原子质量、状态/颜色/密度、常见酸碱盐溶解性表与金属活动性顺序）+ `ReactionMatcher & StoichiometrySolver`（~45 个核心反应，确定性求解限量反应物、产物质量、气体体积、热效应、离子剩余与 pH）。
   - **上层（分章专题求解器）**：九上落地 5 大专题求解器——`ChemIntroBenchEngine`（变化性质与基础操作误差）、`AirWaterEngine`（红磷测氧密闭气压与电解水）、`GasPrepEngine`（制氧/制 $\text{CO}_2$ 装置气密性、液封与防倒吸）、`ParticleFormulaEngine`（微粒构建、化合价与化学式校验）、`ReactionStoichEngine`（燃烧条件、敞口/密闭质量守恒与配平）；九下预留 `MetalReactivityEngine`、`SolutionSolubilityEngine`、`AcidBaseSaltEngine`。
5. **“宏观—微观—符号”三重表征 + 进度渐进解锁**：
   - 主画布呈现宏观实验台与数字化传感器曲线（气压 `kPa`、温度 `℃`、`O₂`/`CO₂` 体积分数 `%`、天平示数 `g`、pH）；支持一键开启**“微观透视镜”**（分子拆分重排 / 离子碰撞实时动画）；底部常驻**“符号与守恒校验条”**。
   - 严格遵循初三认知进度：**第 1–2 章**以宏观现象 + 文字表达式为主（隐藏未学化学式/方程式）；**第 3 章起**解锁微观透视镜、元素符号、化合价与化学式拼装；**第 4–5 章起**解锁完整化学方程式配平、反应条件、`↑`/`↓` 标注与原子/质量守恒核对。
6. **精选硬门禁 + 安全可逆的错误/事故反证**：九上设 **5 节硬门禁**（预测 → 实验取证 → 解释 → 放行迁移题），允许学生在仿真台中触发可逆的错误/故障态（红磷不足/漏气、先熄灯致水倒吸、敞口气体逸出天平失衡、稀硫酸制 $\text{CO}_2$ 钝化、长颈漏斗未液封漏气），直观取证气压与现象后再修正。
7. **化学常量与江苏中考计算约定**：相对原子质量默认取江苏中考标准值（`H-1, C-12, N-14, O-16, Na-23, Mg-24, Al-27, S-32, Cl-35.5, K-39, Ca-40, Mn-55, Fe-56, Cu-64, Zn-65, Ag-108, Ba-137`）；室温基准 `25 ℃`、标准大气压 `p₀ = 101.3 kPa`、`ρ_水 = 1.0 g/cm³`。
8. **四重化学 AI 导学护栏（`ChemistryTutorGuardrail`）**：
   - 在沿用物理 L1 离线优先 + L2 降级 + 120 字精炼 + `labHighlights` 白名单的基础上，新增：① **实验安全前置拦截**（严禁危险/家庭违规混配，如氯气、易爆物、浓硫酸误操作）；② **带单位数值真值校验**（核对 `g`、`mL`、`kPa`、`%`、`℃`、`pH`、`g/100g` 与 `ChemistrySnapshot` 一致性）；③ **化学式/方程式与中考术语校验**（校验原子守恒/条件/`↑`/`↓` 及禁止“烟/雾”混淆、禁止把“生成二氧化碳”等结论当成实验现象）；④ **章节认知进度锁**（Ch1–2 禁提前剧透未学化学方程式）。

---

## 2. 九年级上册（G9A，第 1–5 章 · 16 节）封板课程结构

每节在 `ChemFallLesson.rs` 中包含 3 组对照观察、核心结论、1 道概念判断题、1 道变式迁移题、3 条探究提示。`★` 标记为启用严格**证据硬门禁**的 5 个核心探究节。

| 节 | 教材标题（2024 沪教版） | `conceptId`（主节点） | 实验路由 (`labId`) | 靶向迷思标签（18 项） | 可观察反证证据 / 迁移要点 |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **1.1** | 认识化学科学 | `chem_intro_science` | `chem_bench_101` | — | 化学与材料/医药/能源/环境对照卡片与日常物品成分透视 |
| **1.2** | 化学研究什么 | `chem_intro_change` | `chem_ch01_change_prop` | `M_CHEM_CHANGE_PHENOM`, `M_CHEM_PROP_VS_CHANGE` | 发光放热/变色/产气对照（灯泡发光、水沸腾 vs 蜡烛燃烧、碱式碳酸铜加热），区分“有无新物质生成”与“性质 vs 变化” |
| **1.3** | 怎样学习化学 | `chem_intro_method` | `chem_ch01_lab_ops` | `M_CHEM_CYLINDER_READ` | 量筒俯视/仰视/平视凹液面误差反推、酒精灯三禁、固体/液体取用规范演练 |
| **2.1 ★** | 空气的组成 | `chem_air_comp` | `chem_ch02_air_o2` | `M_CHEM_AIR_MASS_VOL`, `M_CHEM_AIR_O2_ERR` | **硬门禁**：红磷燃烧测氧密闭压强传感器曲线；对照红磷不足、装置漏气、未冷却开止水夹与木炭替代误差；区分体积分数 `21%` 与质量分数 |
| **2.2** | 性质活泼的氧气 | `chem_o2_prop` | `chem_ch02_o2_burn` | `M_CHEM_SMOKE_MIST_CONCL`, `M_CHEM_O2_FUEL` | 木炭/硫/铁丝/红磷在空气与纯氧中燃烧对照；辨析“白烟 vs 白雾”及“结论不能写进现象”；区分助燃性与可燃性 |
| **2.3 ★** | 氧气的制备 | `chem_o2_prep` | `chem_ch02_o2_prep` | `M_CHEM_CATALYST_YIELD`, `M_CHEM_SUCKBACK_ORDER` | **硬门禁**：$\text{H}_2\text{O}_2/\text{MnO}_2$ 速率-总产量双曲线证明催化剂不增产；$\text{KMnO}_4$ 加热制氧触发先熄灯后撤导管可逆倒吸红警与液封检查 |
| **2.4 ★** | 水的组成和净化 | `chem_water_electro` | `chem_ch02_water_elec` | `M_CHEM_WATER_CONTAINS_GAS` | **硬门禁**：霍夫曼电解器正负两极 `1:2` 体积比、带火星木条/燃着木条验气 + 净水过滤/活性炭吸附/蒸馏对比，区分“水由氢氧元素组成”与“水中含氢气氧气” |
| **3.1** | 构成物质的微观粒子 | `chem_micro_particle` | `chem_ch03_particle_zoom` | `M_CHEM_ATOM_DIVIDE_STATE`, `M_CHEM_MACRO_MICRO_MIX` | 解锁微观透视镜：水蒸发（分子间隔变）vs 水电解（分子拆为原子重排）；酒精+水混合与氨水酚酞扩散；原子/离子得失电子模型 |
| **3.2** | 组成物质的化学元素 | `chem_micro_element` | `chem_ch03_element_table` | `M_CHEM_ELEM_COUNT_ATOM` | 核电荷数（质子数）决定元素种类沙箱；区分宏观“元素（只讲种类）”与微观“原子/分子（既讲种类又讲个数）” |
| **3.3** | 物质组成的表示和分析 | `chem_micro_formula` | `chem_ch03_valence_builder` | `M_CHEM_VALENCE_SUBSCRIPT` | 化合价积木配对（交叉法 + 正负化合价代数和为 0）、区分化学式前系数与右下角下标含义、相对分子质量与元素质量比计算 |
| **4.1** | 化学反应发生的条件 | `chem_rxn_combustion` | `chem_ch04_burn_cond` | `M_CHEM_IGNITION_POINT_LOWER` | 铜片白磷/红磷 + 水下白磷通氧三元对照台；模拟吹灭蜡烛与水浇灭木材，证明降温是降至着火点以下而非“降低着火点” |
| **4.2 ★** | 化学反应中的质量关系 | `chem_rxn_conservation` | `chem_ch04_mass_balance` | `M_CHEM_MASS_OPEN_LOST`, `M_CHEM_MASS_PHYS_APPLY` | **硬门禁**：敞口烧杯（$\text{Na}_2\text{CO}_3 + \text{HCl}$）vs 密闭锥形瓶（含气球浮力对比）vs 镁条燃烧对照；微观原子种类/数目/质量三不变计数账本；澄清质量守恒仅适用化学变化 |
| **4.3** | 化学方程式的书写及应用 | `chem_rxn_equation` | `chem_ch04_eq_balancer` | `M_CHEM_EQ_UNBALANCED_ARROWS` | 互动配平工作台（最小公倍数/奇数配偶法 + 微观分子天平实时验平）、条件与 `↑`/`↓` 规则判定（反应物已有气体不标 `↑`）、限量反应物定量比例计算 |
| **5.1** | 二氧化碳的性质与用途 | `chem_co2_prop` | `chem_ch05_co2_prop` | `M_CHEM_CO2_ACID_DIRECT` | 阶梯蜡烛熄灭、软塑料瓶变瘪对照、**干燥 vs 湿润石蕊纸花四朵对照实验**（证明是 $\text{H}_2\text{CO}_3$ 变红而非 $\text{CO}_2$）、澄清石灰水变浑浊 |
| **5.2 ★** | 二氧化碳的实验室制法 | `chem_co2_prep` | `chem_ch05_co2_prep` | `M_CHEM_CO2_H2SO4_PASSIV`, `M_CHEM_CO2_COLLECT_METHOD` | **硬门禁**：大理石分别加稀盐酸/稀硫酸/碳酸钠粉末速率对比（高亮 $\text{CaSO}_4$ 微溶钝化层）；发生装置选型（长颈漏斗液封/多孔隔板随开随停）与向上排空气验满（木条放瓶口而非伸入） |
| **5.3** | 自然界中的碳循环 | `chem_co2_cycle` | `chem_bench_503` | — | 光合作用/呼吸/化石燃料燃烧/海洋吸收动态碳通量面板，联动 `PRJ-C03` 碳中和低碳方案 |

> **九上路由统计**：核心交互实验台 **14 个**（覆盖全部 18 项迷思标签），轻量观察/系统面板 **2 个**（`chem_bench_101`、`chem_bench_503`），合计 **16 节**全部可直达对应实验台。

---

## 3. 九年级下册（G9B，第 6–9 章 · 13 节）蓝图规划

九下保留完整章目与引擎接口规划，待 G9A 封板验收后按同规范进入细化：

| 章节（2025 春新版沪教版） | 规划节次（13 节） | 对应求解器与核心硬门禁候选 | 规划迷思数 |
| :--- | :--- | :--- | :---: |
| **第 6 章 金属资源综合利用** | 6.1 金属矿物及铁的冶炼；6.2 金属的性质和应用；6.3 金属防护和废金属回收 | `MetalReactivityEngine`（★ 6.2 金属活动性顺序与滤渣/滤液优先置换；CO 还原 $\text{Fe}_2\text{O}_3$ 先通后停防爆/防氧化；铁生锈三管控制变量） | 4 项 |
| **第 7 章 溶液** | 7.1 物质在水中的溶解；7.2 溶液组成的表示；7.3 物质的溶解性 | `SolutionSolubilityEngine`（★ 7.3 溶解度曲线交点/升降温析晶与溶质质量分数变化；★ 配制 NaCl 溶液俯仰视误差；粗盐提纯蒸发时机） | 5 项 |
| **第 8 章 常见的酸、碱、盐** | 8.1 溶液的酸碱性；8.2 常见的酸和碱；8.3 几种重要的盐 | `AcidBaseSaltEngine`（★ 8.2 酸碱中和微观离子消失与无明显现象反应数字化 pH/温度取证；★ 8.3 复分解条件与离子共存/除杂流程） | 6 项 |
| **第 9 章 化学与社会发展** | 9.1 能源的综合利用；9.2 化学与材料研制；9.3 化学与人体健康；9.4 化学与环境保护 | `ChemSocietyBench`（合成材料燃烧鉴别、能源转化与酸雨/水体富营养化模拟） | 1 项 |

---

## 4. 混合双层确定性仿真核与 `ChemistrySnapshot` v1.0

### 4.1 目录与接口边界（`src/chemistry_core/`）

```text
src/chemistry_core/
├── include/enjoyclass/chem/
│   ├── ChemistrySnapshot.hpp        # 统一快照契约（宏/微/符三层真值 + 传感器序列 + 故障态）
│   ├── IChemLabEngine.hpp           # 零 RTTI 仿真接口（Reset / DispatchAction / Snapshot）
│   ├── SubstanceRegistry.hpp        # 初中 ~60 种物质/离子、相对原子质量、溶解性表、活动性顺序
│   ├── ReactionMatcher.hpp          # ~45 个核心反应匹配、限量反应物与守恒计量求解器
│   ├── ChemMisconceptionEngine.hpp  # 34 项化学迷思五态机（对齐物理状态枚举）
│   ├── ChemTutorGuardrail.hpp       # 四重化学护栏（安全/数值/方程式与术语/认知进度锁）
│   ├── AirWaterEngine.hpp           # G9A Ch2: 测氧密闭气压、燃烧现象、霍夫曼电解水
│   ├── GasPrepEngine.hpp            # G9A Ch2/Ch5: 制氧与制 CO₂ 装置拼装、气密性、倒吸、钝化
│   ├── ParticleFormulaEngine.hpp    # G9A Ch3: 微粒缩放、扩散、原子/离子、化合价积木
│   ├── ReactionStoichEngine.hpp     # G9A Ch1/Ch4: 变化辨析、量筒读数、燃烧条件、质量守恒、配平
│   └── EnjoyClassChemCApi.h         # 独立 C ABI（供 RealScript ChemCoreClient 绑定）
└── src/
```

### 4.2 `ChemistrySnapshot` v1.0 核心字段

- **宏观真值 (`macroState`)**：各容器内物质清单及质量/体积、`pressureKpa`、`temperatureC`、`o2Pct`、`co2Pct`、`balanceMassG`、`liquidLevelCm`、`pH`、`phenomenaFlags`（`bubbles` / `precipitateColor` / `flameColor` / `whiteSmoke` / `whiteMist` / `limewaterTurbid`）、`faultState`（`none` / `leak` / `suckback` / `unsealedFunnel` / `passivated` / `overheated`）。
- **微观真值 (`microState`)**：当前视窗粒子列表（分子/原子/离子种类、坐标趋势、键断裂/生成阶段、反应前后各元素原子计数账本），仅在 `unlockStage >= 2`（第 3 章起）向 UI 开放透视镜渲染。
- **符号真值 (`symbolicState`)**：`unlockStage`（`1 = 文字表达式`, `2 = 化学式与微粒`, `3 = 化学方程式与守恒`）、当前标准表达式、用户当前系数与条件/`↑`/`↓` 校验诊断码。
- **数字化采样序列 (`sensorTrace`)**：供 `InteractiveChartElement` 绘制 `p–t`、`T–t`、`O₂%–t`、`m–t`（九下扩展 `pH–V`、`S–T`）实时曲线。

---

## 5. 知识图谱（`core_graph_chem_g9a.json`）与数/理双跨学科关联

- 九上 16 个核心概念节点构成无环有向图（DAG），通过 `mathLinks` 与 `physicsLinks` 双向关联薄弱点（供 `transfer/chem_ch1..5*.json` 引用）：
  - **数学关联（`mathGapId`）**：
    - `math_volume_ratio_pct`（空气体积分数 `1/5` / `21%` 与百分误差）
    - `math_stoich_proportion`（相对分子质量、元素质量比与化学方程式列比例求解）
    - `math_lcm_balancing`（最小公倍数与不定方程整数配平）
    - `math_curve_slope_plateau`（催化剂速率-产量双曲线斜率与平台拐点）
  - **物理关联（`physicsLinkId`，直连已有 G8A/G8B 节点）**：
    - `phy_pres_gas`（大气压强差 `p_外 > p_内` 解释测氧水倒流、制氧防倒吸、长颈漏斗液封检查与软塑料瓶变瘪）
    - `phy_buoy_archimedes`（空气浮力解释密闭气球验证质量守恒时天平读数偏小）
    - `phy_prop_mass`（托盘天平左物右码与游码读数规范）
    - `phy_atom_molecule`（分子热运动与间隔变化解释氨水扩散、酒精水混合与物理/化学变化区别）
    - `phy_phase_melting`（物态变化吸放热与“白雾”液化小液滴辨析）

---

## 6. 2024 新版人教版映射表（`editions/renjiao_2024_chem_g9a.json`）

| 2024 人教版九年级上册单元/课题 | 映射至本库 `conceptId` / 说明 |
| :--- | :--- |
| 绪言 & 第一单元《走进化学世界》（课题 1–2） | `chem_intro_science`, `chem_intro_change`, `chem_intro_method` |
| 第二单元《空气和氧气》（课题 1–3） | `chem_air_comp`, `chem_o2_prop`, `chem_o2_prep` |
| 第三单元《物质构成的奥秘》（课题 1–2） | `chem_micro_particle`, `chem_micro_element` |
| 第四单元《自然界的水》（课题 1–3） | `chem_water_electro`, `chem_micro_formula` |
| 第五单元《化学反应的定量关系》（课题 1–2） | `chem_rxn_conservation`, `chem_rxn_equation` |
| 第六单元《碳和碳的氧化物》（课题 1–3） | `chem_co2_prop`, `chem_co2_prep`, `chem_co2_cycle` |
| 第七单元《能源的合理利用与开发》（课题 1–2） | `chem_rxn_combustion`（燃烧条件与灭火；化石能源与新能源同步衔接九下 9.1） |

---

## 7. 迁移题库、验证与发布门禁

- **九上迁移题库（5 个 JSON 文件）**：`chem_ch1_intro.json`（≥9 题）、`chem_ch2_air_water.json`（≥18 题）、`chem_ch3_micro.json`（≥12 题）、`chem_ch4_reaction.json`（≥12 题）、`chem_ch5_co2.json`（≥9 题），共 **≥ 60 道同构变式题**（18 项迷思 × ≥3 题/项，每题唯一 `pass` 选项，错误项标注 `mathGapId` 或 `physicsLinkId`），专项覆盖江苏中考三大高频失分点：现象规范（烟/雾/结论辨析）、数字化传感曲线判读、装置误差与基础除杂逻辑。
- **自动化校验脚本**：
  - `tests/validate_chem_curriculum_g9a.py`：校验 16 节 DAG、18 项 C++ 迷思枚举 ↔ `ChemMisconceptionBook.rs` ↔ `tutor_rules_chem_g9a.json` ↔ `transfer/chem_ch1..5*.json` ↔ `ChemFallLesson.rs` ↔ `editions/hujiao_2024_chem_g9a.json` & `renjiao_2024_chem_g9a.json` 100% 闭环一致。
  - C++ 单测：`enjoyclass_chem_registry_tests`、`enjoyclass_chem_air_water_tests`、`enjoyclass_chem_gas_prep_tests`、`enjoyclass_chem_particle_tests`、`enjoyclass_chem_stoich_tests`、`enjoyclass_chem_guardrail_tests`、`enjoyclass_chem_c_api_tests`。
  - Studio 无头验收：`tests/studio_chem_g9a_lessons.py`、`tests/studio_chem_g9a_instruments.py`、`tests/studio_chem_g9a_evidence.py`（验证 5 节硬门禁、可逆故障演练与 `enjoyclass-chem-g9a-v1` 持久化恢复）。
- **状态统计口径**：发布前分别核对「已设计 / 已配置 / 可运行 / 已验收」。
