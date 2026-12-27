# EnjoyClass 江苏初中化学课程与实验体系 · 设计规格 v1.1

2026-12-27 ｜ 2024–2025 新课标沪教版九年级上下册（全 9 章 29 节 · 37 项迷思 · 111 道迁移题）｜ 对齐物理 [G8B_SYSTEM.md](../G8B_SYSTEM.md) 体系

> 本文档为化学学科 C++17 确定性化学仿真核与 `Aero.Chemistry.Kit` RealScript 研学台的设计基线。

---

## 1. 核心决策基线

1. **全册封板**：统筹落地九年级上下册全 9 章——**九年级上册（G9A，第 1–5 章，16 节 + 21 项迷思 + 63 道迁移题 + 9 项进阶与实践）**与**九年级下册（G9B，第 6–9 章，13 节 + 16 项迷思 + 48 道迁移题 + 6 项进阶与实践）**。
2. **教材基准与全省跨版本映射**：主线采用 **2024–2025 新课标修订版沪教版（上海教育出版社）九年级化学上下册**（适配苏锡常通扬泰镇盐淮宿等全省多数地市）；同步维护 **2024–2025 新课标修订版人教版** `editions/renjiao_2024_chem_g9a.json` / `g9b.json` 映射（适配南京、徐州、连云港等市），通过统一 `conceptId` DAG 覆盖江苏全省 13 地市。
3. **学科解耦、底座复用**：
   - 独立静态库 `src/chemistry_core/`（`enjoyclass_chemistry_core`，C++17 `/GR-` / `-fno-rtti`，零外部依赖）与独立 UI 扩展包 `packages/Aero.Chemistry.Kit/`（`.aeropkg`），严守物理单测零回归与单包裁剪后 `<Window>` `.rsb < 6.5 MB` 红线。
   - 复用 EnjoyClass 通用研学契约（五态机迷思诊断、L1/L2 混合导学路由、独立存档键 `enjoyclass-chem-g9a-v1` 与 `enjoyclass-chem-g9b-v1`，与物理 `enjoyclass-g8a/g8b-v1` 完全隔离）。
4. **混合双层确定性仿真核**：
   - **底层（共享化学真值层）**：`SubstanceRegistry`（内置初中核心 ~60 种物质/离子、相对原子质量、状态/颜色/密度、常见酸碱盐溶解性表与金属活动性顺序）+ `ReactionMatcher & StoichiometrySolver`（32 个核心验证反应，确定性求解限量反应物、产物质量、气体体积、热效应、离子剩余与 pH）。
   - **上层（7 大专题求解器）**：九上 `AirWaterEngine`、`GasPrepEngine`、`ParticleFormulaEngine`、`ReactionStoichEngine`；九下 `MetalReactivityEngine`、`SolutionSolubilityEngine`、`AcidBaseSaltEngine`。
5. **“宏观—微观—符号”三重表征 + 进度渐进解锁**：
   - 主画布呈现 2.5D 写实宏观实验台与数字化传感器曲线（气压 `kPa`、温度 `℃`、`O₂`/`CO₂` 体积分数 `%`、天平示数 `g`、pH）；支持一键开启**“微观透视镜”**（随实验参数实时联动的分子拆分重排 / 离子碰撞动画）；底部常驻**“符号与守恒校验条”**。
   - 严格遵循初三认知进度：**第 1–2 章（Stage 1）**以宏观现象 + 文字表达式为主（画布与导学均禁止出现未学化学式/方程式）；**第 3 章（Stage 2）**解锁微观透视镜、元素符号、化合价与化学式拼装；**第 4–9 章（Stage 3）**解锁完整化学方程式配平、条件/`↑`/`↓` 标注与原子/离子守恒核对。
6. **精选硬门禁 + 安全可逆的错误/事故反证**：全册设 **9 节硬门禁**（九上 5 节 + 九下 4 节：预测 → 实验取证 → 解释 → 放行迁移题），允许学生在仿真台中触发可逆故障态后修正。
7. **化学常量与江苏中考计算约定**：相对原子质量默认取江苏中考标准值（`H-1, C-12, N-14, O-16, Na-23, Mg-24, Al-27, S-32, Cl-35.5, K-39, Ca-40, Mn-55, Fe-56, Cu-64, Zn-65, Ag-108, Ba-137`）；室温基准 `25 ℃`、标准大气压 `p₀ = 101.3 kPa`、`ρ_水 = 1.0 g/cm³`。
8. **四重化学 AI 导学护栏（`ChemistryTutorGuardrail`）**：① 实验安全前置拦截；② 带单位数值真值校验；③ 化学式/方程式与中考术语校验；④ 章节认知进度锁（Ch1–2 禁提前剧透未学化学方程式）。

---

## 2. 九年级上册（G9A，第 1–5 章 · 16 节）封板课程结构

每节在 `ChemFallLesson.rs` 中包含 3 组对照观察、核心结论、1 道概念判断题、1 道变式迁移题、3 条探究提示。`★` 标记为启用严格**证据硬门禁**的 5 个核心探究节。

| 节 | 教材标题（2024 沪教版） | `conceptId`（主节点） | 实验路由 (`labId`) | 靶向迷思标签（21 项） | 可观察反证证据 / 迁移要点 |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **1.1** | 认识化学科学 | `chem_intro_science` | `chem_bench_101` | — | 化学与材料/医药/能源/环境对照卡片与日常物品成分透视 |
| **1.2** | 化学研究什么 | `chem_intro_change` | `chem_ch01_change_prop` | `M_CHEM_CHANGE_PHENOM`, `M_CHEM_PROP_VS_CHANGE` | 发光放热/变色/产气对照（水沸腾 vs 碱式碳酸铜加热），区分“有无新物质生成”与“性质 vs 变化” |
| **1.3** | 怎样学习化学 | `chem_intro_method` | `chem_ch01_lab_ops` | `M_CHEM_CYLINDER_READ` | 量筒俯视/仰视/平视凹液面误差反推、酒精灯三禁、固体/液体取用规范演练 |
| **2.1 ★** | 空气的组成 | `chem_air_comp` | `chem_ch02_air_o2` | `M_CHEM_AIR_MASS_VOL`, `M_CHEM_AIR_O2_ERR` | **硬门禁**：红磷燃烧测氧密闭压强传感器曲线；对照红磷不足、装置漏气与木炭替代误差；区分体积分数 `21%` 与质量分数 |
| **2.2** | 性质活泼的氧气 | `chem_o2_prop` | `chem_ch02_o2_burn` | `M_CHEM_SMOKE_MIST_CONCL`, `M_CHEM_O2_FUEL` | 铁丝/硫/木炭/红磷四组样本在空气与纯氧中燃烧对照；辨析“白烟 vs 白雾”及“结论不能写进现象”；区分助燃性与可燃性 |
| **2.3 ★** | 氧气的制备 | `chem_o2_prep` | `chem_ch02_o2_prep` | `M_CHEM_CATALYST_YIELD`, `M_CHEM_SUCKBACK_ORDER` | **硬门禁**：过氧化氢/二氧化锰速率-总产量双曲线证明催化剂不增产；高锰酸钾加热排水法触发先熄灯后撤导管可逆倒吸红警 |
| **2.4 ★** | 水的组成和净化 | `chem_water_electro` | `chem_ch02_water_elec` | `M_CHEM_WATER_CONTAINS_GAS` | **硬门禁**：霍夫曼电解器正负两极 `1:2` 体积比、带火星木条/燃着木条验气 + 净水过滤/活性炭吸附/蒸馏对比 |
| **3.1** | 构成物质的微观粒子 | `chem_micro_particle` | `chem_ch03_particle_zoom` | `M_CHEM_ATOM_DIVIDE_STATE`, `M_CHEM_MACRO_MICRO_MIX` | 解锁微观透视镜：水蒸发、水电解、氨水酚酞扩散与 `50+50` 酒精水混合四态对照 |
| **3.2** | 组成物质的化学元素 | `chem_micro_element` | `chem_ch03_element_table` | `M_CHEM_ELEM_COUNT_ATOM` | 核电荷数（质子数）决定元素种类沙箱；区分宏观“元素（只讲种类）”与微观“原子/分子（既讲种类又讲个数）” |
| **3.3** | 物质组成的表示和分析 | `chem_micro_formula` | `chem_ch03_valence_builder` | `M_CHEM_VALENCE_SUBSCRIPT` | 化合价积木配对（支持 `Al₂O₃ / MgCl₂ / Ca(OH)₂ / Fe₂O₃`）、系数与下标含义、相对分子质量计算 |
| **4.1** | 化学反应发生的条件 | `chem_rxn_combustion` | `chem_ch04_burn_cond` | `M_CHEM_IGNITION_POINT_LOWER` | 铜片白磷/红磷 + 水下白磷通氧三元对照台；浇水降温至着火点红线以下而非“降低着火点” |
| **4.2 ★** | 化学反应中的质量关系 | `chem_rxn_conservation` | `chem_ch04_mass_balance` | `M_CHEM_MASS_OPEN_LOST`, `M_CHEM_MASS_PHYS_APPLY` | **硬门禁**：`Na₂CO₃+HCl` / `铁钉+CuSO₄` / `镁条燃烧` × 敞口/刚性密闭/气球浮力对照 + 微观原子账本 |
| **4.3** | 化学方程式的书写及应用 | `chem_rxn_equation` | `chem_ch04_eq_balancer` | `M_CHEM_EQ_UNBALANCED_ARROWS` | 4 组经典反应分元素配平天平工作台（初始未配平 + 下标防篡改红警） |
| **5.1** | 二氧化碳的性质与用途 | `chem_co2_prop` | `chem_ch05_co2_prop` | `M_CHEM_CO2_ACID_DIRECT` | 阶梯蜡烛熄灭、软塑料瓶变瘪对照、四朵石蕊纸花对照与吹风复紫 |
| **5.2 ★** | 二氧化碳的实验室制法 | `chem_co2_prep` | `chem_ch05_co2_prep` | `M_CHEM_CO2_H2SO4_PASSIV`, `M_CHEM_CO2_COLLECT_METHOD` | **硬门禁**：大理石+稀盐酸 / 稀硫酸钝化（`×4000` 显微视窗）/ 碳酸钠粉末喷涌三组对照 + 液封/多孔隔板控停 + 瓶口验满 |
| **5.3** | 自然界中的碳循环 | `chem_co2_cycle` | `chem_bench_503` | — | 光合作用/呼吸/化石燃料燃烧/海洋吸收动态碳通量面板，联动 `PRJ-C03` 碳中和低碳方案 |

> **九上路由统计**：核心交互实验台 **14 个**（覆盖全部 21 项迷思标签），轻量观察/系统面板 **2 个**（`chem_bench_101`、`chem_bench_503`），合计 **16 节**全部可直达对应实验台。

---

## 3. 九年级下册（G9B，第 6–9 章 · 13 节）

详见 [CHEM_G9B_SYSTEM.md](CHEM_G9B_SYSTEM.md)（共 13 节、4 节硬门禁、16 项迷思、48 道迁移题）。

---

## 4. 混合双层确定性仿真核与 `ChemistrySnapshot` v1.0

### 4.1 目录与接口边界（`src/chemistry_core/`）

```text
src/chemistry_core/
├── include/enjoyclass/chem/
│   ├── ChemistrySnapshot.hpp        # 统一快照契约（宏/微/符三层真值 + 传感器序列 + 故障态）
│   ├── IChemLabEngine.hpp           # 零 RTTI 仿真接口（Reset / DispatchAction / Snapshot）
│   ├── SubstanceRegistry.hpp        # 初中 ~60 种物质/离子、相对原子质量、溶解性表、活动性顺序
│   ├── ReactionMatcher.hpp          # 32 个核心验证反应匹配、限量反应物与守恒计量求解器
│   ├── ChemMisconceptionEngine.hpp  # 37 项化学迷思五态机（21 G9A + 16 G9B）
│   ├── ChemTutorGuardrail.hpp       # 四重化学护栏（安全/数值/方程式与术语/认知进度锁）
│   ├── AirWaterEngine.hpp           # G9A Ch2: 测氧密闭气压、燃烧现象、霍夫曼电解水
│   ├── GasPrepEngine.hpp            # G9A Ch2/Ch5: 制氧与制 CO₂ 装置拼装、气密性、倒吸、钝化
│   ├── ParticleFormulaEngine.hpp    # G9A Ch3: 微粒缩放、扩散、原子/离子、化合价积木
│   ├── ReactionStoichEngine.hpp     # G9A Ch1/Ch4: 变化辨析、量筒读数、燃烧条件、质量守恒、配平
│   ├── MetalReactivityEngine.hpp    # G9B Ch6: 合金、炼铁、金属优先置换、铁生锈三管
│   ├── SolutionSolubilityEngine.hpp # G9B Ch7: 溶液形成与热效应、配液误差链、溶解度曲线
│   ├── AcidBaseSaltEngine.hpp       # G9B Ch8/Ch9: pH/浓硫酸稀释、中和滴定、复分解除杂、有机分拣
│   └── EnjoyClassChemCApi.h         # 独立 C ABI（供宿主与跨端绑定）
└── src/
```

---

## 5. 迁移题库、验证与发布门禁

- **九上迁移题库（5 个 JSON 文件）**：63 道同构变式题（21 项迷思 × 3 题/项）；**九下迁移题库（4 个 JSON 文件）**：48 道同构变式题（16 项迷思 × 3 题/项），全册共 **111 道**。
- **自动化校验脚本**：
  - `python tests/validate_chem_curriculum_g9a.py`
  - `python tests/validate_chem_curriculum_g9b.py`
  - `ctest --test-dir build -R enjoyclass_chem --output-on-failure`
  - `python tests/studio_chem_g9a_verify.py` & `python tests/studio_chem_g9b_verify.py`
