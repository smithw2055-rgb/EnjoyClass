# EnjoyClass 九年级下册初中化学（G9B，第 6–9 章）设计规格 v1

2026-12-27 ｜ 2025 春新版沪教版九下（第 6–9 章 · 13 节 + 4 节硬门禁 + 16 项迷思 + 48 道迁移题）｜ 同步附 2024 新版人教版第 8–11 单元映射

> 本文档承接 [CHEM_G9_SYSTEM.md](CHEM_G9_SYSTEM.md) 与 [CHEM_MISCONCEPTION_CATALOG.md](CHEM_MISCONCEPTION_CATALOG.md)，作为九年级下册（G9B）C++17 确定性引擎、`Aero.Chemistry.Kit` 前端画布与顶栏「九上 | 切九下」全栈落地的唯一设计基线。

---

## 1. 核心架构约定

1. **共存与存档隔离**：与九上共享 `enjoyclass_chemistry_core` 与 `Aero.Chemistry.Kit`；在化学研学台顶栏新增「**九上 | 切九下**」一键切换；独立存档键 `enjoyclass-chem-g9b-v1`（`chem-g9b-study-v1.txt` / `ENJOYCLASS_STUDY_FILE_CHEM_G9B`），首页 [SubjectPortalCanvas.rs](../../packages/Aero.Physics.Kit/src/SubjectPortalCanvas.rs) 实时展示「九上 X/16 节」与「九下 Y/13 节」双进度条及合计百分比（共 29 节）。
2. **全册迷思闭环**：`ChemMisconceptionTag` 保持九上 21 项顺序不变，追加九下 16 项（`Count = 37`），全部接入五态机、`tutor_rules_chem_g9b.json` 与 `transfer/chem_ch6..9*.json`（48 道同构变式题，全册共 111 题）。
3. **三大九下确定性 C++17 求解器**：
   - `MetalReactivityEngine`（Ch6：高炉炼铁与 CO 还原 $\text{Fe}_2\text{O}_3$ 先通后停、金属活动性优先置换滤渣/滤液计量求解、$\text{Fe}^{2+}$ 浅绿色反证、铁生锈三管控制变量）
   - `SolutionSolubilityEngine`（Ch7：溶液均一有色与溶解吸放热、配制 NaCl 溶液误差链、$\text{KNO}_3$/$\text{NaCl}$/$\text{Ca(OH)}_2$ 真实溶解度曲线与升降温析晶质量分数、粗盐蒸发防爆溅）
   - `AcidBaseSaltEngine`（Ch8 & Ch9：pH 0–14 与湿润试纸误差、浓硫酸稀释可逆飞溅警报、酸碱中和滴定 `pH–V` 曲线与 $\text{H}^++\text{OH}^-\to\text{H}_2\text{O}$ 微观离子账本、纯碱盐非碱透视、复分解 $\downarrow/\uparrow/\text{H}_2\text{O}$ 矩阵与除杂三红线质检台、有机/无机含碳化合物分拣台）

---

## 2. 九年级下册 13 节课程结构与 4 节硬门禁（★）

| 节 | 教材标题（2025 沪教版） | `conceptId` | 实验路由 (`labId`) | 靶向迷思标签（16 项） | 可观察反证证据 / 迁移要点 |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **6.1** | 金属矿物及铁的冶炼 | `chem_metal_smelt` | `chem_ch06_iron_smelt` | `M_CHEM_ALLOY_PURE_HARD` | 合金异径原子阻滞滑移对比（硬度大、熔点低）；实验室 CO 还原 $\text{Fe}_2\text{O}_3$ 先通 CO 排空防爆、后停热冷透防氧化 |
| **6.2 ★** | 金属的性质和应用 | `chem_metal_prop` | `chem_ch06_metal_priority` | `M_CHEM_FE_HCL_FECL3`, `M_CHEM_METAL_PRIORITY` | **硬门禁**：Fe+HCl 呈浅绿色 $\text{Fe}^{2+}$（非黄色 $\text{Fe}^{3+}$）；向 $\text{Cu(NO}_3)_2+\text{AgNO}_3$ 混合液分步加 Fe/Zn 粉实时求解滤渣与滤液成分（最不活泼 $\text{Ag}^+$ 最先析出） |
| **6.3** | 金属防护和废金属回收 | `chem_metal_protect` | `chem_ch06_rust_protect` | `M_CHEM_RUST_WATER_ONLY` | 三支试管控制变量（仅水/仅干氧/水+氧）证明铁生锈需水与氧气共同作用；疏松铁锈 vs 铝致密氧化膜 |
| **7.1** | 物质在水中的溶解 | `chem_sol_formation` | `chem_ch07_solution_mix` | `M_CHEM_SOLUTION_COLORLESS` | $\text{CuSO}_4$ 蓝/$\text{FeSO}_4$ 浅绿均一稳定溶液 vs 泥水/油水乳化对比；$\text{NH}_4\text{NO}_3$ 吸热降温 vs $\text{NaOH}$ 放热升温 |
| **7.2** | 溶液组成的表示 | `chem_sol_fraction` | `chem_ch07_mass_fraction` | `M_CHEM_PREP_SOL_ERR` | 配制 50 g 6% NaCl 溶液误差链：左码右物、仰视/俯视量水、装瓶洒出（质量分数不变） |
| **7.3 ★** | 物质的溶解性 | `chem_sol_solubility` | `chem_ch07_solubility_curve` | `M_CHEM_SATURATED_CONC`, `M_CHEM_SOLUBILITY_UNITS`, `M_CHEM_EVAP_DRY_STOP` | **硬门禁**：$\text{KNO}_3$/$\text{NaCl}$/$\text{Ca(OH)}_2$ 溶解度曲线升降温析晶；$w = \frac{S}{100+S}$ 分母辨析；饱和稀溶液对照；粗盐提纯“出现较多固体停热余热蒸干”防爆溅 |
| **8.1** | 溶液的酸碱性 | `chem_acid_ph` | `chem_ch08_ph_indicator` | `M_CHEM_PH_ACID_STRENGTH`, `M_CHEM_CONC_H2SO4_DILUTE` | 0–14 pH 标尺与湿润试纸稀释误差仪（酸偏大、碱偏小、中性不变）；浓硫酸稀释“水入酸”可逆沸腾飞溅红警 |
| **8.2 ★** | 常见的酸和碱 | `chem_acid_base_neutral` | `chem_ch08_neutralization` | `M_CHEM_NEUTRAL_NO_SIGN` | **硬门禁**：向滴酚酞的 NaOH 滴加稀 HCl 实时 `pH–V` 滴定曲线 + 温度微升峰 + 微观 $\text{H}^+ + \text{OH}^- \to \text{H}_2\text{O}$ 离子账本 |
| **8.3 ★** | 几种重要的盐 | `chem_salt_metathesis` | `chem_ch08_metathesis_purify` | `M_CHEM_NA2CO3_ALKALI`, `M_CHEM_METATHESIS_COND`, `M_CHEM_PURIFY_NEW_IMPURITY` | **硬门禁**：纯碱 $\text{Na}_2\text{CO}_3$ 离子构成（盐非碱）；复分解 $\downarrow/\uparrow/\text{H}_2\text{O}$ 碰撞矩阵；除杂“不增、不减、易分”三红线质检台 |
| **9.1** | 能源的综合利用 | `chem_soc_energy` | `chem_bench_901` | — | 化石能源与氢能/电池化学能转化对照面板 |
| **9.2** | 化学与材料研制 | `chem_soc_material` | `chem_bench_902` | `M_CHEM_ORGANIC_CO2` | 有机小分子/合成高分子 vs 无机含碳例外（$\text{CO}$/$\text{CO}_2$/$\text{CaCO}_3$）分拣台与羊毛/涤纶灼烧鉴别 |
| **9.3** | 化学与人体健康 | `chem_soc_health` | `chem_bench_903` | — | 六大营养素与钙/铁/碘/锌元素缺乏症对照面板 |
| **9.4** | 化学与环境保护 | `chem_soc_env` | `chem_bench_904` | — | 酸雨 pH < 5.6、水体富营养化与垃圾分类回收模拟面板 |

---

## 3. 2024 新版人教版九下映射表（`editions/renjiao_2024_chem_g9b.json`）

| 2024 人教版九年级下册单元 | 映射至本库 `conceptId` |
| :--- | :--- |
| 第八单元《金属和金属材料》（课题 1–3） | `chem_metal_smelt`, `chem_metal_prop`, `chem_metal_protect` |
| 第九单元《溶液》（课题 1–3） | `chem_sol_formation`, `chem_sol_solubility`, `chem_sol_fraction` |
| 第十单元《常见的酸、碱、盐》（课题 1–3） | `chem_acid_ph`, `chem_acid_base_neutral`, `chem_salt_metathesis` |
| 第十一单元《化学与社会》（课题 1–2） | `chem_soc_energy`, `chem_soc_material`, `chem_soc_health`, `chem_soc_env` |
