# 三科统一四层知识图谱与题型分析库 Schema v2.0 规范

> **状态**：Wave 1 已冻结（单一事实源 SSOT）
> **适用范围**：物理（`physics`，全量八上 Ch1–5 / 八下 Ch6–10 / 中考 `ZK-P01..P08`）、数学（`math`）、化学（`chem`）
> **配套工具**：
> - 构建期代码生成器：[`tools/generate_problem_bank_rs.py`](../tools/generate_problem_bank_rs.py)
> - 零漂移与闭环校验器：[`tests/validate_problem_patterns.py`](../tests/validate_problem_patterns.py)

---

## 1. 设计原则与 100% 向后兼容策略

1. **单一事实源（SSOT）**：所有知识图谱、考点、母题模型、变式题、中考多步引导压轴题均以 JSON 形式存于各科资源目录：
   - 物理：`packages/Aero.Physics.Kit/Resources/curriculum/`
   - 数学：`packages/Aero.Math.Kit/Resources/curriculum/`
   - 化学：`packages/Aero.Chemistry.Kit/Resources/curriculum/`
2. **构建期静态生成，零运行时 JSON 解析负担**：通过 Python 代码生成器把 JSON 转为紧凑的 RealScript（`.rs`）静态目录类，确保：
   - 遵循 AeroGUI2 RealScript 类 C# 子集语法（禁止 LINQ、Lambda、`foreach`、复杂泛型、字符串插值 `$"..."`、raw string `@"..."` 及 `new T[] { ... }` 初始化器）。
   - 编译产物 **`.rsb < 6.5 MB`** 硬红线。
3. **100% 向后兼容矩阵**：

| 现有资产 / 消费方 | 兼容性保障 |
| --- | --- |
| `src/physics_core/src/CurriculumAssetLoader.cpp` | `FindTopLevelField` 安全忽略未知增量键；`transfer/*.json` 物理/化学继续保留 `chapterId`, `id`, `targetTag`, `prompt`, `explanation`, `options[].key/text/outcome/mathGapId`；`outcome` 继续允许 `"retrigger_tag"`（`isPass = outcome == "pass"`）。 |
| `tests/validate_curriculum*.py`（物理/数学/化学） | 均未锁死 `schemaVersion == "1.0"` 或 `len(options) == 3`，仅校验 DAG 无环、标签集合、唯一 `pass` 与教材映射；Schema v2.0 为严格超集。 |
| `DynamicMisconceptionBook.rs` / `LabPresetsCatalog.rs` / `SpringTransferCatalog.rs` | 既有 `M_*` 错因枚举与 ID 100% 保持不变；v2.0 增量挂载 `examPoints[]`、`synthesisNodes[]`、`patternIds[]` 与逐选项 `diagnostic`。 |
| `StudyStateStore.rs` / `SpringStudyStateStore.rs` | 四态错题本复用 `0..3` 状态语义，与现有 `Phase[i]`（`3 = 已过/已攻克`）完全对齐，兼容 `enjoyclass-g8a-v1` 与 `enjoyclass-g8b-v1`。 |

---

## 2. 目录与文件命名规范

```text
packages/Aero.<Subject>.Kit/Resources/curriculum/
├── core_graph_<tag>.json                   # 四层知识图谱 v2.0（向后兼容扩展）
│   ├── 物理: core_graph_g8a.json, core_graph_g8b.json
│   ├── 数学: core_graph_math_g8a.json, core_graph_math_g8b.json
│   └── 化学: core_graph_chem_g9a.json, core_graph_chem_g9b.json
├── editions/*.json                         # 教材版本章节映射（保持不变，参与闭环校验）
├── tutor_rules_*.json                      # L1 导学守卫规则（保持不变）
├── transfer/                               # 兼容升级的 4 选项同源变式题库
│   ├── ch01..ch10_*.json (物理)
│   ├── math_ch*.json (数学)
│   └── chem_ch*.json (化学)
└── patterns/                               # [v2.0 新增] 统一题型分析库
    ├── phy_ch01_sound_patterns.json        # 物理八上 Ch1–5
    ├── ...
    ├── phy_ch10_cosmic_patterns.json       # 物理八下 Ch6–10
    ├── phy_zhongkao_models.json            # 物理中考压轴 ZK-P01..P08（4 步引导选填）
    ├── math_ch<NN>_*_patterns.json         # 数学迁移样板及后续章节
    └── chem_ch<NN>_*_patterns.json         # 化学迁移样板及后续章节
```

代码生成目标路径：
- 物理：`packages/Aero.Physics.Kit/src/GeneratedPhysicsPatternBank.rs`（`module Aero.Physics.Kit;`）
- 数学：`packages/Aero.Math.Kit/src/GeneratedMathPatternBank.rs`（`module Aero.Math.Kit;`）
- 化学：`packages/Aero.Chemistry.Kit/src/GeneratedChemPatternBank.rs`（`module Aero.Chemistry.Kit;`）

---

## 3. 四层知识图谱 Schema v2.0（`core_graph_*.json`）

在保留全部既有顶层字段（`schemaVersion`, `subject?`, `grade`, `semester`, `concepts[]`, `edges[]`）的基础上，将 `schemaVersion` 升至 `"2.0"`，并**增量新增** `examPoints[]`（第 2 层：考点）与 `synthesisNodes[]`（第 4 层：跨章综合/中考压轴枢纽）。

四层结构关系：

```text
Layer 1: concepts[] (核心概念, DAG edges[])
   ↓ examPoints[].conceptId
Layer 2: examPoints[] (中考/期中考点, 权重/频次/分值占比/题型/实验绑定)
   ↔ examPoint.patternIds[] ⇄ pattern.examPointIds[]
Layer 3: patterns[] (统一题型分析库中的母题模型 + 三阶 4 选项变式)
   ↓ synthesisNodes[].patternIds[] / conceptIds[] / examPointIds[] / zhongkaoModelIds[]
Layer 4: synthesisNodes[] (跨章综合枢纽与年级边界标注)
```

### 3.1 `concepts[]` 与 `edges[]`（Layer 1，完全兼容 v1.0）
- 必填既有键：`id`, `name`, `domain`, `stdCodes[]`, `misconceptionTags[]`（及其他既有学科字段 `mathLinks[]`, `physicsLinks[]`, `chemLinks[]`, `unlockStage`, `coachId`, `hardGate`）。
- `edges[]`：每条边 `{ "from": "<conceptId>", "to": "<conceptId>", "strength"?: "hard"|"soft" }`，**必须构成无环有向图（DAG）**。

### 3.2 `examPoints[]`（Layer 2，新增）

| 字段 | 类型 | 必填 | 约束说明 |
| --- | --- | --- | --- |
| `id` | `string` | 是 | 唯一 ID，建议 `<subj>_ep_<ch>_<slug>`，如 `phy_ep_09_liquid_pressure` |
| `conceptId` | `string` | 是 | 必须存在于本文件或同科 `concepts[].id` |
| `name` | `string` | 是 | 考点简短名称 |
| `examWeight` | `int` | 是 | `1`–`5`（5 为核心必考） |
| `frequency` | `string` | 是 | `"高频"` \| `"中频"` \| `"压轴"` |
| `scoreShare` | `string` | 是 | 考卷分值占比描述，如 `"4–6分"`、`"约8%"` |
| `testTypes` | `string[]` | 是 | 非空，如 `["选择", "填空", "实验探究", "计算"]` |
| `misconceptionTags` | `string[]` | 是 | 可为空数组；非空时必须属于同科 `concepts[].misconceptionTags` 集合 |
| `labBindings` | `object[]` | 是 | 可为空数组；每项含 `{ "labId": string, "subMode": int\|string, "sceneLabel": string }` |
| `patternIds` | `string[]` | 是 | 关联的母题模型 ID 列表；对应题型文件存在时强制双向闭环 |

### 3.3 `synthesisNodes[]`（Layer 4，新增）

| 字段 | 类型 | 必填 | 约束说明 |
| --- | --- | --- | --- |
| `id` | `string` | 是 | 唯一 ID，建议 `<subj>_syn_<slug>` |
| `title` | `string` | 是 | 综合枢纽标题 |
| `chapterIds` | `int[]` | 是 | 涉及章节号列表，非空 |
| `conceptIds` | `string[]` | 是 | 涉及概念 ID 列表，全部须存在于同科 `concepts[]` |
| `examPointIds` | `string[]` | 是 | 涉及考点 ID 列表，全部须存在于同科 `examPoints[]` |
| `patternIds` | `string[]` | 是 | 涉及母题 ID 列表，对应题型文件存在时全部须存在 |
| `zhongkaoModelIds` | `string[]` | 是 | 关联中考压轴模型 ID（如 `["ZK-P01"]`，非压轴节点可为 `[]`） |
| `gradeBoundary` | `string` | 是 | `"G8_SYNC"`（八年级同步可解）\| `"G9_SPECIAL"`（含九年级前置/中考专题） |

---

## 4. 统一题型分析库 Schema v2.0（`patterns/<subj>_ch<NN>_*_patterns.json`）

### 4.1 顶层结构

| 字段 | 类型 | 必填 | 约束说明 |
| --- | --- | --- | --- |
| `schemaVersion` | `string` | 是 | 固定 `"2.0"` |
| `subject` | `string` | 是 | `"physics"` \| `"math"` \| `"chem"` |
| `grade` | `int` | 是 | 如 `8`、`9` |
| `semester` | `string` | 是 | `"Fall"` \| `"Spring"` |
| `chapterId` | `int` | 是 | 章节号（如物理 `1..10`） |
| `chapterName` | `string` | 是 | 章节中文名 |
| `patterns` | `Pattern[]` | 是 | 每章 **3–5 个**母题模型（数学/化学迁移样板至少 **≥ 4 个**） |

### 4.2 `Pattern` 对象

| 字段 | 类型 | 必填 | 约束说明 |
| --- | --- | --- | --- |
| `id` | `string` | 是 | 全局唯一，建议 `<subj>_pat_ch<NN>_<nn>_<slug>` |
| `subject` | `string` | 是 | 须与顶层 `subject` 一致 |
| `chapterId` | `int` | 是 | 须与顶层 `chapterId` 一致 |
| `title` | `string` | 是 | 母题模型标题（简洁可检索） |
| `examTag` | `string` | 是 | 考情标签，如 `"八上期中高频 · 选择/实验"` |
| `frequency` | `string` | 是 | `"高频"` \| `"中频"` \| `"压轴"` |
| `scoreRange` | `string` | 是 | 分值区间，如 `"2–4分"`、`"6–8分"` |
| `conceptIds` | `string[]` | 是 | 非空，须存在于同科 `concepts[]` |
| `examPointIds` | `string[]` | 是 | 非空，同科图谱含 `examPoints[]` 时须全部存在且双向闭环 |
| `misconceptionTags` | `string[]` | 是 | 可为空或合法 `M_*` 错因标签集合 |
| `triggerKeywords` | `string[]` | 是 | 非空，审题触发词列表（供 AI 导学/题眼高亮使用） |
| `modelStrategy` | `string` | 是 | 核心解题模型与通法步骤摘要 |
| `commonTraps` | `string[]` | 是 | 非空，常见失分陷阱 |
| `scoringPoints` | `string[]` | 是 | 非空，阅卷得分点 |
| `labLink` | `object` | 是 | `{ "term": int, "chapterId": int, "subMode": int, "labId": string, "label": string, "gradeBoundary": "G8_SYNC"|"G9_SPECIAL" }` |
| `variants` | `Variant[]` | 是 | **必须覆盖** `basic` / `medium` / `challenge` 全部三阶 |

### 4.3 `Variant` 对象（全自动客观 4 选 1）

| 字段 | 类型 | 必填 | 约束说明 |
| --- | --- | --- | --- |
| `id` | `string` | 是 | 全局唯一，如 `phy_pat_ch09_01_v1` |
| `tier` | `string` | 是 | `"basic"` \| `"medium"` \| `"challenge"` |
| `stem` | `string` | 是 | 题干文本（纯文本或规范公式记号） |
| `explicitG` | `string?` | 条件必填 | **物理 Ch6–Ch9 定量计算题必填**（如 `"g = 10 N/kg"` 或 `"g = 9.8 N/kg"`） |
| `diagramSpec` | `DiagramSpec \| null` | 是 | 若题干含 `"如图"|"下图"|"所示"|"图像"|"曲线"|"电路图"|"光路图"|"装置图"|"示意图"`，**严禁为 `null`** |
| `options` | `Option[4]` | 是 | **严格 4 项**，键序严格 `["A", "B", "C", "D"]` |
| `solutionSummary` | `string` | 是 | 完整规范解析摘要 |
| `scoringPoints` | `string[]` | 是 | 非空，分步得分要点 |

### 4.4 `Option` 对象

| 字段 | 类型 | 必填 | 约束说明 |
| --- | --- | --- | --- |
| `key` | `string` | 是 | `"A"` \| `"B"` \| `"C"` \| `"D"` |
| `text` | `string` | 是 | 选项内容 |
| `outcome` | `string` | 是 | `"pass"` \| `"fail"`（每题严格 **1 个** `"pass"`） |
| `misconceptionTag` | `string` | 是 | `"pass"` 可为空字符串 `""`；`"fail"` **必须非空**（填图谱 `M_*` 标签或下方标准通用干扰项标签） |
| `diagnostic` | `string` | 是 | **必填**，逐选项精准解析（正确项说明依据，错误项直指错因与纠偏方向） |

**标准通用干扰项标签**（仅用于纯计算/读图失误等非核心概念错因，核心概念题优先使用 `M_*`）：
- `CALC_SLIP`（数值计算/代入错误）
- `UNIT_ERROR`（单位换算错误，如 `cm` 未化 `m`、`g/cm³` 未化 `kg/m³`）
- `READING_TRAP`（审题漏词/看反坐标轴或比较对象）
- `LOGIC_REVERSE`（因果/正反比方向颠倒）

---

## 5. 标准 `diagramSpec.kind` 枚举清单（供 `ProblemDiagramCanvas.rs` MTSDF 参数化渲染）

`diagramSpec` 结构：

```json
{
  "kind": "liquid_vessel",
  "params": { "shapes": ["wide_top", "cylinder", "narrow_top"], "depthCm": 20, "liquid": "water" },
  "caption": "底面积相同、装有等深水的三种容器"
}
```

| 分类 | `kind` | 用途 | 推荐核心 `params` 键 |
| --- | --- | --- | --- |
| 物理·声 | `wave_dual` | 双通道示波器波形（音调/响度/音色对比） | `freqA`, `ampA`, `freqB`, `ampB`, `windowMs`, `labelA`, `labelB` |
| 物理·光 | `reflection_ray` | 光的反射/法线/镜面旋转光路图 | `incidentDeg`, `mirrorTiltDeg`, `showNormal`, `showMirrorAngle` |
| 物理·光 | `plane_mirror` | 平面镜轴对称成像与人眼视角 | `uCm`, `objHeightCm`, `showVirtualRays`, `eyeDistCm` |
| 物理·光 | `pinhole_shadow` | 小孔成像 / 光直线传播阴影 | `uCm`, `vCm`, `objHeightCm`, `apertureShape` |
| 物理·光 | `refraction_ray` | 光的折射界面与法线偏折 | `mediumFrom`, `mediumTo`, `incidentDeg`, `refractDeg` |
| 物理·光 | `convex_lens` | 凸透镜成像光路、区间与遮挡 | `fCm`, `uCm`, `halfBlocked`, `showScreen` |
| 物理·热 | `tt_curve` | 物态变化温度-时间（T-t）曲线 | `phaseType` (`"melt"|"freeze"|"boil"`), `plateauC`, `segments[]`, `highlightSeg` |
| 物理·运动 | `st_vt_graph` | 运动 `s-t` / `v-t` 图像（单图或双图） | `axes` (`"s-t"|"v-t"|"dual"`), `tMax`, `yMax`, `series[]` |
| 物理·物质 | `mv_plot` | 质量-体积（`m-V`）图像与斜率对比 | `series[]` (`{name, slope, color}`), `vMax`, `mMax`, `dashedPoint?` |
| 物理·力学 | `force_body` | 水平/竖直物块受力分析示意图 | `forces[]` (`{dir, label, mag}`), `surface`, `massKg?` |
| 物理·力学 | `force_slope` | 斜面重力/法向/摩擦力示意图 | `slopeDeg`, `showGravity`, `showNormal`, `showFriction`, `showPlumb` |
| 物理·压强 | `liquid_vessel` | 异形/直壁容器与液体深度 `h` 标注 | `shapes[]`, `depthCm`, `baseAreaCm2?`, `highlightPoint?` |
| 物理·浮力 | `buoyancy_fh` | 物体浸入/浸没过程 `F浮-h` 分段曲线 | `hFullCm`, `fMaxN`, `hMaxCm`, `showTension?`, `points[]` |
| 物理·浮力 | `boat_stone` | 浮船石块/冰融/剪线液面升降对比 | `scenario` (`"boat_stone"|"ice_melt"|"cut_string"`), `beforeLabel`, `afterLabel`, `deltaHDir` |
| 物理·中考 | `pulley_system` | 滑轮组绳段数 `n` / 水中打捞示意图 | `ropesN`, `submerged`, `gLoadN`, `gMoveN`, `fBuoyN?` |
| 物理·中考 | `circuit_basic` | 串并联动态电路 / 电表 / 多挡位电热器 | `topology` (`"series"|"parallel"|"multi_switch"`), `uVolt`, `r1`, `r2`, `meterPos` |
| 物理·中考 | `sensor_curve` | 传感器 `R-F` / `R-h` / `I-U` 曲线 | `xLabel`, `yLabel`, `points[]`, `threshold?` |
| 物理·中考 | `energy_flow` | 跨模块能量转化流向与效率双账本图 | `inputLabel`, `usefulLabel`, `lossLabel`, `efficiencyPct` |
| 数学·几何 | `math_triangle` | 三角形/高/中线/角平分线/全等/等腰 | `vertices[]`, `auxLines[]`, `marks[]`, `angles[]`, `labels[]` |
| 数学·函数 | `math_function_graph` | 一次/反比例函数坐标图 | `fnType`, `series[]`, `xRange`, `yRange`, `points[]` |
| 数学·几何 | `math_quadrilateral` | 平行四边形/矩形/菱形/正方形与对角线 | `quadType`, `showDiagonals`, `marks[]`, `labels[]` |
| 化学·实验 | `chem_apparatus` | 实验装置简图（制气/测氧/电解水/蒸发） | `setup` (`"gas_gen"|"o2_red_p"|"electrolysis"|"evap"|"filtration"`), `labels[]` |
| 化学·曲线 | `chem_curve` | 产气速率-时间 / `pH-V` 滴定 / 放热曲线 | `curveType`, `xLabel`, `yLabel`, `series[]`, `keyPoints[]` |
| 化学·溶解度 | `chem_solubility_curve` | 溶解度-温度（`S-T`）曲线 | `substances[]`, `tRange`, `sRange`, `intersections[]` |

---

## 6. 中考压轴多步引导选填 Schema v2.0（`patterns/phy_zhongkao_models.json`）

顶层字段：`schemaVersion` (`"2.0"`), `subject` (`"physics"`), `models[8]`（完整覆盖 `ZK-P01` 至 `ZK-P08`）。

| 字段 | 类型 | 必填 | 约束说明 |
| --- | --- | --- | --- |
| `id` | `string` | 是 | 与 `code` 一致，如 `"ZK-P01"` .. `"ZK-P08"` |
| `code` | `string` | 是 | `"ZK-P01"` .. `"ZK-P08"` |
| `title` | `string` | 是 | 压轴模型标题 |
| `examTag` | `string` | 是 | 考频与分值标签 |
| `gradeBoundary` | `string` | 是 | `"G8_SYNC"`（建议：`ZK-P01`, `ZK-P02`）\| `"G9_SPECIAL"`（建议：`ZK-P03..P08`） |
| `prereqGrade9Concepts` | `string[]` | 是 | 涉及的九年级前置概念名（`G8_SYNC` 可为 `[]`） |
| `problemStem` | `string` | 是 | 完整母题题干 |
| `explicitG` | `string` | 条件必填 | 力学/压强/浮力定量题必填，如 `"g = 10 N/kg"`；纯电学题可为 `""` |
| `diagramSpec` | `DiagramSpec \| null` | 是 | 题干含图引用词时必填且有效 |
| `steps` | `ZhongkaoStep[4]` | 是 | **严格 4 阶**（①审题译码 → ②模型构造 → ③规范步骤 → ④避坑极值） |
| `variantQuizzes` | `QuizItem[]` | 是 | **≥ 2 道** 4 选项同源变式题，含逐选项 `diagnostic` 与 `misconceptionTag` |
| `relatedLab` | `object` | 是 | `{ "term": 0\|1, "chapterId": int, "subMode": int, "label": string, "linkKind": "G8_DIRECT"\|"G8_PREREQ"\|"G9_TOPIC" }` |

`ZhongkaoStep` 结构：
```json
{
  "title": "① 审题译码",
  "body": "抓住三个题眼：漂浮、沉底、柱形容器水未溢出。",
  "interactiveCheck": {
    "mode": "choice4",
    "prompt": "石块在船上漂浮时，多排开水的重力与石块重力关系是？",
    "options": [
      { "key": "A", "text": "F_浮1 > G_石" },
      { "key": "B", "text": "F_浮1 = G_石" },
      { "key": "C", "text": "F_浮1 < G_石" },
      { "key": "D", "text": "与船自身质量有关" }
    ],
    "correctKey": "B",
    "accepted": "",
    "explanation": "整体漂浮时，新增石块产生的额外浮力等于石块自身重力。",
    "scoringPoint": "正确列出漂浮条件 F_浮1 = G_石（2分）"
  }
}
```
- `interactiveCheck.mode == "choice4"`：`options` 严格 4 项（`A`/`B`/`C`/`D`），`correctKey` 必为 `"A"|"B"|"C"|"D"`。
- `interactiveCheck.mode == "fillin"`：`accepted` 必填非空字符串（`|` 分隔等效答案，兼容 `PhysicsZhongkaoModel.CheckSlot`）或非空字符串数组。

---

## 7. 变式题库 `transfer/*.json` 兼容升级 Schema v2.0

保留既有学科字段以保障 100% 兼容：
- **物理/化学**：顶层 `chapterId`；每题保留 `id`, `targetTag`, `prompt`, `explanation`, `options[].key/text/outcome/mathGapId/(physicsLinkId)`（`outcome` 允许 `"pass"` 或 `"retrigger_tag"` / `"fail"`）。
- **数学**：顶层 `chapter`；每题保留 `id`, `targetTag`, `stem`, `options[].id`（可同步补 `key`）, `text`, `outcome`（`"pass"` \| `"fail"`）, `misconceptionTag`, `physicsLinkId?`, `chemLinkId?`。
- **v2.0 统一升级要求**：
  - `schemaVersion`: `"2.0"`
  - `options`: **统一升级为 4 项（`A`/`B`/`C`/`D`）**，严格 1 个 `"pass"`
  - 增量字段：`difficulty` (`"basic"|"medium"|"challenge"`), `patternId` (string), `examPointId` (string), `explicitG?` (string), `diagramSpec?` (`DiagramSpec | null`)
  - 逐选项错因解析：优先写在 `options[].diagnostic`，或兼容顶层 `optionDiagnostics: { "A": "...", "B": "...", "C": "...", "D": "..." }`。

---

## 8. `StudyStateStore` 四态错题本枚举与状态机约定

与既有 `StudyStateStore.Phase[i]` / `SpringStudyStateStore.Phase[i]` 的 `0..3` 值域严格对齐：

| 状态值 | 枚举语义 | 触发/流转条件 | UI 标签建议 |
| --- | --- | --- | --- |
| `0` | **待补学** | 母题变式/迁移题/压轴选填答错后自动入本 | 待补学（红/琥珀） |
| `1` | **已回实验/反例** | 学生从错题条目跳转关联实验台或反例视图并完成观察 | 已回实验（蓝） |
| `2` | **待同源变式复测** | 完成纠偏要点确认，解锁 4 选项同源变式复测题 | 待复测（紫/青） |
| `3` | **已攻克** | 同源变式 4 选 1 首次通过；写入 `Phase[i] = 3` 语义一致状态 | 已攻克（绿） |

> 若在状态 `2` 复测再次答错，则回退至 `0`（待补学）并递增 `Misses` 计数，同时轮换到不同 `variant.id` 或 `transfer.id` 避免死记选项位置。

---

## 9. RealScript 代码生成与 `.rsb < 6.5 MB` 预算约定

- 生成文件采用静态工厂方法 + **按章拆方法**（`Ch01Patterns()`、`Ch02Patterns()` ...，`ZkModel01()` ... `ZkModel08()`），杜绝超大单一函数体。
- 严格 RealScript 子集：仅使用 `module`、`public class`、`while` 循环、`new T[n]` + 下标赋值、简单 `Split`、`""` 字符串字面量（转义 `\\`, `\"`, `\n`, `\r`, `\t`）。
- 列表字段紧凑打包（ASCII ID 列表用 `,`，中文短语/得分点用 `\n`），避免为每个字符串数组额外分配大量对象字节码。
- 体积红线监控：`generate_problem_bank_rs.py` 每次运行输出 `.rs` 源码字节数、估算字符串池大小与方法数；若物理生成源码接近或超过 `2.5 MB` 警戒线，打印 `[WARN]` 提醒评估 `.rsb < 6.5 MB` 余量。

---

## 10. 自动化校验规则总表（`tests/validate_problem_patterns.py`）

| 类别 | 校验规则 |
| --- | --- |
| 图谱 DAG | `core_graph_*.json` 中 `edges[]` 端点合法且 Kahn 拓扑排序无环 |
| 四层闭环 | `concepts` ↔ `examPoints` ↔ `patterns` ↔ `synthesisNodes` 双向 ID 引用闭环；`zhongkaoModelIds` 有效 |
| 教材映射 | `editions/*.json` 的 `conceptId` / `conceptIds` / `targetTags` 无断链 |
| 母题配额 | 每章 `3–5` 个母题模型（`--pilot-math` / `--pilot-chem` 样板强制 `≥ 4` 个） |
| 三阶变式 | 每母题必须同时覆盖 `basic` / `medium` / `challenge` |
| 4 选 1 铁律 | 严格 `A/B/C/D` 四项、唯一 `pass`、`fail` 必带 `misconceptionTag`、每项必带 `diagnostic` |
| 图文一致 | 题干含“如图/下图/所示/图像/曲线/电路图/光路图/装置图/示意图”时必有合法 `diagramSpec` |
| 显式 `g` 值 | 物理 Ch6–Ch9 力学/压强/浮力定量计算题必须显式标注 `g` 值（如 `"g = 10 N/kg"`） |
| 中考 8 模型 | `ZK-P01..P08` 齐备；每模型严格 4 步 `interactiveCheck`；`≥ 2` 道 4 选项同源变式；`relatedLab.linkKind` 合法 |
| 零漂移校验 | `--check-codegen` 调用 `tools/generate_problem_bank_rs.py --check` 确保 `.rs` 与 JSON 严格一致 |
