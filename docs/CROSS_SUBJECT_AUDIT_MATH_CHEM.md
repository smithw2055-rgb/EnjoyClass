# EnjoyClass 数学 & 化学初中生视角四维深度审查报告

> 审查日期：2027-01-01  
> 审查角色：`mc-auditor`（初中生视角四维审查员 / 跨科迁移样板作者）  
> 目标画像：中等生（65–85 分）→ 冲刺高分/重高（90+）  
> 教材与命题口径：数学 **2024/2026 苏科版**八上 Ch1–5（19 节）+ 八下 Ch6–11（23 节）+ 23 个模型/中考专题（`MODEL-M01~M14`、`PRJ-M01`、`ZK-M01~M08`）；化学 **2024/2025 沪教版**九上 Ch1–5（16 节）+ 九下 Ch6–9（13 节）+ 15 个进阶/实践任务 + 中考专题 `ZK-C01~C08`；兼顾人教版映射完整性。  
> 审查方式：全量静态审查 + 只读 JSON/脚本统计 + 既有 4 条校验基线复跑（零修改现有代码/JSON）。

---

## 一、基线校验结果（只读）

| 校验脚本 | 退出码 | 核心输出摘要 |
|---|---:|---|
| `tests/validate_math_curriculum_g8a.py` | 0 | 19 concepts (DAG), 24 G8A / 40 total tags, 2 editions (SuKe + RenJiao), 28 coach highlight allowlists, 72 transfer items |
| `tests/validate_math_curriculum_g8b.py` | 0 | 23 concepts (DAG), 16 G8B tags (40 total), 2 editions (SuKe + RenJiao), 29 coach highlights, 48 transfer items |
| `tests/validate_chem_curriculum_g9a.py` | 0 | 16 concepts (DAG), 21 tags, 2 editions (HuJiao + RenJiao), 14 interactive labs, 63 transfer items |
| `tests/validate_chem_curriculum_g9b.py` | 0 | 13 concepts (DAG), 16 G9B tags (37 total), 2 editions (HuJiao + RenJiao), 9 interactive labs, 48 transfer items |

> **关键发现**：既有基线脚本仅校验数量、DAG、键名和界面存在性，**完全未覆盖**“缺解析 / 选项偏置 / 3 选项低区分度 / 超纲单位 `mol/L` / 题干无配图 / 跨学期回跳错位 / 死代码 / 硬门禁绕过”等教学与运行时真问题。

---

## 二、全局量化体检总表

### 2.1 题库与选项结构对比

| 资产 | 题量 | 选项数 | 缺解析 | 逐选项诊断 | 难度分层 | `diagramSpec` | 答案分布（A / B / C） |
|---|---:|---:|---:|---:|---:|---:|---|
| 数学 `transfer/math_ch*.json`（10 文件） | 120 | **全 3 选 1** | **120/120 (100%)** | **0/360** | 0/120 | 0/120 | 46 (38.3%) / **70 (58.3%)** / **4 (3.3%)** |
| 数学 `MathTransferCatalog.rs` | 80 | 全 3 选 1 | 0/80 | 0/240 | 0/80 | 无 | 24 (30.0%) / **54 (67.5%)** / **2 (2.5%)** |
| 数学 `MathCapstoneCatalog.rs`（23 模型） | 23 | 全 3 选 1 | 0/23 | 0/69 | 无 | 画布耦合 | 8 (34.8%) / **14 (60.9%)** / **1 (4.3%)** |
| 数学 `MathFallLesson.rs`（19 节 Check+Transfer） | 38 | 全 3 选 1 | 0/38 | 0/114 | 无 | 无 | 12 (31.6%) / 20 (52.6%) / 6 (15.8%) |
| 数学 `MathSpringLesson.rs`（23 节 Check+Transfer） | 46 | 全 3 选 1 | 0/46 | 0/138 | 无 | 无 | 18 (39.1%) / **27 (58.7%)** / **1 (2.2%)** |
| 化学 `transfer/chem_ch*.json`（9 文件） | 111 | **全 3 选 1** | 0/111 | **0/333** | 0/111 | 0/111 | 35 (31.5%) / **62 (55.9%)** / 14 (12.6%) |
| 化学 `ChemFallLesson.rs`（16 节 Check+Transfer） | 32 | 全 3 选 1 | 0/32 | 0/96 | 无 | 无 | 3 (9.4%) / **23 (71.9%)** / 6 (18.8%) |
| 化学 `ChemSpringLesson.rs`（13 节 Check+Transfer） | 26 | 全 3 选 1 | 0/26 | 0/78 | 无 | 无 | 7 (26.9%) / **16 (61.5%)** / 3 (11.5%) |
| 化学 `ChemZhongkaoCatalog.rs`（`ZK-C01~C08`） | 8 | 全 3 选 1 | 0/8 | 0/24 | 无 | 画布耦合 | **0 (0.0%)** / **7 (87.5%)** / 1 (12.5%) |
| 化学 `ChemTransferCatalog`（`ChemMisconceptionBook.rs`） | 37 | 全 3 选 1 | 0/37 | 0/111 | 无 | 无 | **死代码（0 调用方）** |

> **说明**：重复题干检测结果：数学 `transfer/*.json` 0 重复题干 / 0 重复选项；化学 `transfer/*.json` 0 重复题干 / 0 重复选项。标签覆盖方面：数学 40 个 `misconceptionTags` 在 JSON 全覆盖（但在 `MathTransferCatalog.rs` 中 `M_MATH_RAD_ADD_UNDER_ROOT` 依赖默认 `return` 兜底）；化学 37 个标签在 JSON 和 `ChemMisconceptionBook` 全覆盖（但 `M_CHEM_ORGANIC_CO2` 在 `ChemTransferCatalog` 中依赖默认 `return` 兜底）。

### 2.2 Schema 字段跨科撕裂

| 维度 | 数学 `transfer/math_ch*.json` | 化学 `transfer/chem_ch*.json` | 问题 |
|---|---|---|---|
| 章节键 | `"chapter": "math_ch01"` | `"chapterId": 8` | 类型与键名不一致 |
| 题干键 | `"stem"` | `"prompt"` | 前端/校验无法共用解析器 |
| 选项键 | `"options[].id"` | `"options[].key"` | 无法共用渲染组件 |
| 错因结局 | `"outcome": "fail"` | `"outcome": "retrigger_tag"` | 状态机语义不统一 |
| 章节文件 | 10 文件（**缺 `math_ch07` 独立文件**，Ch6/Ch7 合并为 `math_ch6_stats_prob.json`） | 9 文件（`chem_ch9_society.json` **仅 3 题**） | 按章索引与教学进度不对齐 |

---

## 三、四维度详细缺陷清单

> 评级标准：**P0**（阻塞提分、功能错乱、内容硬伤/超纲或严重误导）/ **P1**（显著影响区分度、交互闭环或跨科体验）/ **P2**（细节打磨、注释漂移与可读性优化）。

### 维度一：操作体验（UX / 交互反馈 / 布局与跨科一致性）

| 编号 | 级别 | 位置 | 缺陷与复现条件 | 对中等生的影响 | 修复建议 |
|---|---|---|---|---|---|
| UX-01 | **P0** | `apps/EnjoyClass_Studio/Data/Study/ScienceZhongkaoController.rs:380-384` + `ChemG9AWorkbenchController.rs:572-578` | **化学中考回跳实验跨学期彻底错位**。`ZK-C01, C04, C05, C06, C07`（5/8 模型，62.5%）均为 `RelatedTerm == 1`、章节 6–8，但 `OpenRelatedLab()` 统一调用 `OpenLab(m.RelatedChapter, m.RelatedSubMode)`；而 `OpenLab()` 首行强制重写 `ChemTermMode = 0` 并把 `Chapter` clamp 到 `5`，导致点击“进入九下 Ch8 中和滴定/Ch7 溶解度/Ch6 金属置换”全部误跳到**九上 Ch5 二氧化碳实验**。 | 中等生在中考复习最需要“错题回实验取证”时被传送到错误学期的 CO₂ 装置，完全破坏信任与学习动线。 | 在 `OpenRelatedLab()` 按 `m.RelatedTerm == 1` 分支调用 `_win.ChemG9A.OpenSpringLab(m.RelatedChapter, m.RelatedSubMode)`；并在 `OpenLab` 增加防护或统一路由入口。 |
| UX-02 | **P0** | `apps/EnjoyClass_Studio/Data/Study/MathG8AWorkbenchController.rs:1365-1396` + `apps/EnjoyClass_Studio/Data/MainWindow.xaml:1874-1891` | **共享变式弹窗答完立刻覆写题干且无“下一题”闸门**。学生点击 `BtnTransferOptA/B/C` 后，无论答对第 1/2 题还是答错，`SubmitTransferChoice` 都在同一帧将 `TransferPromptText` 与选项替换为**下一题**，却在底部反馈框显示**上一题**的解析，极易图文错配、误双击直接提交下一题。且 `PanelTransferModal` 仅有 3 个选项按钮，无法承载 Schema v2.0 4 选 1、题干配图与难度徽章。 | 复测时看错解析归属，导致“刚错的题没看懂，下一题又被误判错”。 | 为 `PanelTransferModal` 增加 `BtnTransferOptD`、配图槽、`difficulty` 徽章与显式「下一题 →」按钮；提交后冻结当前选项并高亮对错项与逐项错因诊断。 |
| UX-03 | **P1** | `apps/EnjoyClass_Studio/Data/Study/ChemG9AWorkbenchController.rs`（全文无调用）+ `packages/Aero.Chemistry.Kit/src/ChemMisconceptionBook.rs:206-249` | **化学无同源变式弹窗闭环（`ChemTransferCatalog` 成死代码）**。搜索全仓显示 `ChemTransferCatalog` 仅在定义文件自身出现，没有任何控制器调用它；化学工作台也未接入 `PanelTransferModal`。 | 化学错题无法像数学一样进行“弹窗同源变式轮换 + 连续答对 2 题消解”。 | 按 Schema v2.0 将化学变式题库接入共享 `PanelTransferModal`，实现与物理/数学统一的错题复测闭环。 |
| UX-04 | **P1** | `apps/EnjoyClass_Studio/Data/Study/MathG8AWorkbenchController.rs:1335-1340` | **数学九年级中考模式下点变式验收跳回总览页**。`MathTermMode == 2` 时 `OpenTransferModal()` 直接调用 `OpenGrade9Capstone(_capIdx)`，未打开变式弹窗。 | 九年级专题练完想巩固易错点时被静默弹回，交互预期断裂。 | 为 `ZK-M01..M08` 接通同源 4 选 1 变式弹窗（含配图）。 |
| UX-05 | **P1** | `apps/EnjoyClass_Studio/Data/Study/MathG8AWorkbenchController.rs:1786-1834` vs `ChemG9AWorkbenchController.rs:1276-1357` | **跨科迷思本功能不对等**：① 数学 `RefreshMisconceptionBookView` **未执行优先级排序**（化学按 `RELAPSED > ACTIVE > VERIFYING > RESOLVED > UNSEEN` 排）；② 数学未填充 `be.MathProbeCue` 与 `_win.BookCourseEvidence`；③ `MathTermMode == 2` 时迷思本静默回落显示八上 24 项，未提示切换学期。 | 学生跨科切换时认知负担增大，复发迷思不能置顶警示。 | 抽取统一迷思本视图适配器，对齐四态排序、进度证据摘要与跨科关联提示。 |
| UX-06 | **P1** | `apps/EnjoyClass_Studio/Data/Study/MathG8AWorkbenchController.rs:1407-1417` | **数学跨科跳物理存在漏设学期与错路由**：① `phy_pres_solid` 调 `_win.G8B.OpenLab(9, 0)` 前**未调用 `_win.SetSemesterSilent(1)`**（化学 `ChemG9AWorkbenchController.rs:1224` 有调用）；② `MathTransferCatalog.rs:84` 引用的 `phy_force_elastic` 未在分支中处理，落入 `else { SwitchRoute(5); }` 错跳八上运动学；③ 光学链接未调用 `Ch2.SetSubMode(...)`。 | 跨科链接点过去却打开错误年级或错误实验子模式。 | 补齐 `SetSemesterSilent`、`phy_force_elastic → G8B.OpenLab(7, 0)` 与各章 `SetSubMode`。 |
| UX-07 | **P1** | `apps/EnjoyClass_Studio/Data/MainWindow.xaml:1366-1367` vs `1628-1629` vs `1792-1793` | **三科进阶/压轴面板布局严重不对称**：数学 `PanelMathG8ACapstone`（3 列 `248 + * + 346`）与理科中考 `PanelScienceZhongkao`（3 列 `268 + * + 344`）均配备矢量画布+四阶拆解+自测；而化学 `PanelChemG9ACapstone` 仅为 **2 列 `244 + *`**，**缺交互装置画布、缺四阶拆解 tabs、缺内嵌变式题**。另外抽屉宽度不一致：`ChemAiDrawerPanel`（`MainWindow.xaml:1406`）宽 `346 px` vs `MathAiDrawerPanel`（`1706`）宽 `372 px`；课图 `MinHeight` 不一致（化学 `1229` 为 `280`，数学 `1488` 为 `300`）。 | 化学学生在进阶模块明显感觉“不如数学/物理精致”，跨科肌肉记忆不一致。 | 统一三科进阶面板 3 列结构、AI 抽屉宽度与画布最小高度。 |
| UX-08 | **P1** | `apps/EnjoyClass_Studio/Data/MainWindow.xaml:1792-1793, 1628-1629` | **1280×720 分辨率下中栏画布受挤压**：`PanelScienceZhongkao` 固定左右栏 `268 + 344 = 612 px`（加外边距与列间距共 `664 px`），1280 px 宽屏中栏仅剩 **`616 px`**（内衬后约 `586 px`）；`PanelMathG8ACapstone` 中栏仅剩 `634 px`。 | 装置图、坐标轴标注和长题干在主流笔记本小屏上易折行拥挤。 | 将 1280 宽屏下的左右栏收窄至 `220/300` 或改为可折叠侧栏，保障主图区 ≥ `720 px`。 |
| UX-09 | **P2** | `apps/EnjoyClass_Studio/Data/Study/ChemG9AWorkbenchController.rs:854, 868` | **化学末节完成后点击“下一节”无任何反馈**。`secB == 12` 或 `sec == 15` 时静默 return。 | 完成整册学习后缺少正向结业反馈与下一步（中考专题）引导。 | 末节完成时弹出“本册通关 ✓ → 前往中考压轴专题 `ZK-C01~C08`”提示。 |
| UX-10 | **P2** | `docs/UI_INTERACTION_REVIEW_2026-12-31.md:14` | **历史遗留待桌面复测**：12-31 最终版 Release 虽通过无界面回归，但因计算机操作工具报错未完成最终桌面窗口级鼠标复测；同时化学长标题与模式切换按钮、数学工作台右卡留白问题仍需按 1280×720 持续盯防。 | 局部视觉留白/拥挤可能在真实 DPI 缩放下复发。 | 在本轮 Schema v2.0 UI 升级后补做一次 1280×720 & 1428×758 双分辨率桌面核验。 |

---

### 维度二：内容正确性（课标边界 / 缺失解析 / 图文一致 / 护栏漏洞）

| 编号 | 级别 | 位置 | 缺陷与复现条件 | 对中等生的影响 | 修复建议 |
|---|---|---|---|---|---|
| COR-01 | **P0** | `packages/Aero.Math.Kit/Resources/curriculum/transfer/math_ch1_triangle.json` ~ `math_ch11_radical.json`（全部 10 个文件） | **数学 transfer JSON 全部 120 题缺失解析字段**（`keys` 仅有 `id,targetTag,stem,options`，无 `explanation`、无 `diagnostic`、无 `hint`）。 | 学生只知对错不知为何错，刷题沦为盲猜，违背“错因诊断”核心价值。 | 迁移至 Schema v2.0 `patterns/*.json` 及升级版 `transfer/*.json`，补齐 `solutionSummary`、`scoringPoints` 与逐选项 `diagnostic`。 |
| COR-02 | **P0** | `packages/Aero.Chemistry.Kit/src/ChemSpringLesson.rs:43,47,89,92,138`、`ChemZhongkaoCatalog.rs:194`、`transfer/chem_ch8_acid_base_salt.json:86` | **高中化学超纲单位 `mol` / `mol/L` 渗入九年级课标内容**。共命中 7 处（如 `20 mL 1.0 mol/L NaOH`、`向 0.2 mol AgNO3 + 0.2 mol Cu(NO3)2 加铁粉`、`4.4 g（0.1 mol）`）。2024/2025 义务教育化学课标**不要求物质的量（`mol`）和物质的量浓度（`mol/L`）**。 | 初中中等生看到 `mol/L` 会直接懵圈产生畏难情绪，且在江苏中考作答时严禁使用超纲推导。 | 全面改写为初中标准口径：**质量（g）与溶质质量分数（%）**（例如“等质量、等溶质质量分数的稀盐酸和 NaOH 溶液”、“向一定质量的混合溶液中加铁粉，按质量比计算”）。 |
| COR-03 | **P0** | `packages/Aero.Math.Kit/Resources/curriculum/transfer/math_ch1_triangle.json`（`M1_SSA_03`）、`MathTransferCatalog.rs:22` | **题干明写“如图/此图”却无任何结构化配图字段**。`M1_SSA_03` 写“如图，固定 ∠B=35° 与 AB=6，以 A 为圆心、4 为半径画弧交射线 BC 于 C1、C2 两点”，但 JSON 无 `diagramSpec`；`MathTransferCatalog.rs:22` 写“此图最直接反驳哪种伪判定”但弹窗无画布！此外 `M3_HYPOT_03`（赵爽弦图）、`M5_PIECE_01/02`（折线图）同样强烈依赖配图。 | 几何/图像题脱离图形逼迫学生纯脑补，丧失中考读图训练意义。 | 为所有几何、函数、统计与化学装置/曲线题绑定标准 `diagramSpec` 并在弹窗/练习区通过 `ProblemDiagramCanvas` 参数化渲染。 |
| COR-04 | **P1** | `apps/EnjoyClass_Studio/Data/Study/ChemG9AWorkbenchController.rs:1164-1196` | **化学实验证据记录硬门禁绕过**：`RecordEvidence()` 中若 `Store.Predictions[sec] == 0`（学生未做预测），代码静默强制赋值 `Predictions[sec] = 2`。 | 削弱“先预测后取证”的认知冲突设计，学生不思考也能点出完成状态。 | 未锁预测时拦截记录并高亮提示“请先完成你的预测（A/B），再记录实验证据”。 |
| COR-05 | **P1** | `apps/EnjoyClass_Studio/Data/Study/ChemG9AWorkbenchController.rs:781-839` | **化学课内迁移题答对 1 题即跳过双门禁直接 `RESOLVED`**：`AnswerLesson()` 对单道 3 选 1 迁移题答对后立即同时调用 `Book.MarkVisualObserved(tag)` 与 `Book.TryResolve(tag, true)`。 | 中等生靠蒙 3 选 1（33% 概率）一次即可把迷思标为“已消解”，虚假掌握严重。 | 严格对齐四态闭环：`0=待补学 → 1=已回实验/反例（真实观测后置位） → 2=待同源变式复测 → 3=已攻克（须 4 选 1 同源变式连续通过）`。 |
| COR-06 | **P1** | `packages/Aero.Math.Kit/src/MathTransferCatalog.rs:95` + `ChemMisconceptionBook.rs:247` | **默认 `return` 兜底掩盖未知标签**：`M_MATH_RAD_ADD_UNDER_ROOT` 与 `M_CHEM_ORGANIC_CO2` 未写显式 `if (tag == ...)` 分支；任意拼写错误的标签传入都会静默返回“二次根式加减”或“CO₂ 属无机物”。 | 数据扩充时若标签拼写漂移，学生将收到完全错位的补测题而无法察觉。 | 为上述两个标签补齐显式分支，未知标签返回明确空值或日志告警。 |
| COR-07 | **P2** | `packages/Aero.Math.Kit/src/MathGrade9DiagramRenderer.rs:258` | **注释与代码/题干不一致（仅注释漂移，绘制正确）**：258 行注释写 `y=-x²+2x+3 与直线 y=-x+3`，而 276–285 行实际绘制正确对齐 `MathCapstoneCatalog.rs:295` 的 `y=-x²+3x+4` 与 `y=-x+4`。 | 易误导后续维护者改错题目数值。 | 更新该注释与 `MathCapstoneCatalog.rs` 保持一致。 |
| COR-08 | **P2** | `packages/Aero.Math.Kit/Resources/curriculum/transfer/math_ch6_stats_prob.json` | **章节文件粒度缺失**：苏科版八下第 6 章（统计）与第 7 章（概率）共用 `math_ch6_stats_prob.json`（共 9 题），无独立 `math_ch07` 文件。 | 按章生成代码/按章练习时第 7 章容易漏显或题量过薄。 | 迁移 Schema v2.0 时拆分为独立 `math_ch06_stats_patterns.json` 与 `math_ch07_prob_patterns.json`。 |

> **化学方程式与符号抽检结果**：对 `chem_ch*.json` 全部 111 题扫描显示，CO₂/沉淀箭头（`↓`/`↑`）规范性总体良好（`tr_chem_ch8_meta_03` 的 `Cu(OH)2↓` 标注正确；未发现 `CO2` 漏标箭头或化学式拼错的明显硬伤），但迁移到 Schema v2.0 `chem_ch08_acid_base_patterns.json` 时仍需由校验脚本强制核验全部配平与条件标注（例如 `==` 与反应条件 `△`/`高温`、沉淀 `↓`、气体 `↑`）。

---

### 维度三：内容深度（选项区分度 / 答案偏置 / 梯度覆盖 / 江苏中考贴合度）

| 编号 | 级别 | 位置 | 缺陷描述 | 对中等生的影响 | 修复建议 |
|---|---|---|---|---|---|
| DEP-01 | **P0** | 数学全部 307 道客观题 + 化学全部 214 道客观题（含 `ZK-C01~C08`） | **全线 3 选 1 + 极端答案位置偏置**：① 100% 题目为 3 选项，缺少第 4 个高质量强干扰项（中考主流为 4 选 1）；② **答案压倒性集中在 B**：数学 `MathTransferCatalog.rs` B 占 **67.5%**（C 仅 2.5%）、`MathCapstoneCatalog.rs` B 占 **60.9%**（C 仅 4.3%）、`MathSpringLesson.rs` B 占 **58.7%**（C 仅 2.2%）、`transfer/*.json` B 占 **58.3%**（C 仅 3.3%，且 7 个章节 **0 个 C**）；化学 `ChemZhongkaoCatalog.rs` **8 题中有 7 题选 B（87.5%，A 为 0！）**、`ChemFallLesson.rs` B 占 **71.9%**、`chem_ch8_acid_base_salt.json` **18 题 0 个 C**。 | 中等生很快会形成“不会就蒙 B”的应试投机心理，测试信度严重失真，掩盖真实知识漏洞。 | 全面升级 4 选 1（A/B/C/D），每个干扰项绑定真实 `misconceptionTag` + 错因 `diagnostic`，并强制校验 script 检查答案分布均衡（每字母占比 15%–35%）。 |
| DEP-02 | **P0** | 数学 `transfer/*.json` (120 题) & 化学 `transfer/*.json` (111 题) | **完全缺失难度分层（基础 / 中档 / 压轴）与母题模型归类**。所有题目扁平堆放，无 `tier` / `difficulty`、无 `patternId`、无 `scoreRange`、无 `triggerKeywords`。 | 中等生无法按“基础稳拿 → 中档突破 → 压轴冲刺”逐级爬坡，容易在难易跳跃中挫败。 | 按 Schema v2.0 建章级 `patterns/*.json`，每章 4–5 个高频母题模型 × `basic` / `medium` / `challenge` 三阶全覆盖。 |
| DEP-03 | **P1** | `packages/Aero.Chemistry.Kit/Resources/curriculum/transfer/chem_ch9_society.json` | **九下第 9 章《化学与社会发展》仅 3 道转移题**。虽然难度较低，但江苏中考选择前 5 题必考能源/材料/健康/酸雨 pH 5.6。 | 考前冲刺复习覆盖面不足。 | 扩充至覆盖能源/材料/营养素/环保四个高频考点的 4 选 1 变式题。 |
| DEP-04 | **P1** | `packages/Aero.Math.Kit/src/MathFallLesson.rs` & `MathSpringLesson.rs` & `ChemFallLesson.rs` & `ChemSpringLesson.rs` | **无逐选项错因诊断**：虽然课内题与 `MathTransferCatalog` 有整体 `explanation`，但未针对 A/B/C 各自错在哪里给出定向点拨。 | 选错 C 与选错 A 的学生看到同一段笼统解释，未能直击自身思维断点。 | Schema v2.0 强制要求 `options[].diagnostic` 非空且具针对性。 |

---

### 维度四：综合解题能力（读题→建模→采分点→中考压轴衔接）

| 编号 | 级别 | 位置 | 缺陷描述 | 对中等生的影响 | 修复建议 |
|---|---|---|---|---|---|
| SYN-01 | **P0** | `packages/Aero.Chemistry.Kit/src/ChemZhongkaoCatalog.rs`（`ZK-C01~C08`）+ `ScienceZhongkaoController.rs` | **化学中考压轴仅有 1 个填空槽 + 1 道 3 选 1 变式，缺乏多步引导与采分点拆解**。相比之下中考化学综合探究（如 `ZK-C01` 粗盐提纯、`ZK-C06` NaOH 变质、`ZK-C08` 差量计算）是 4–5 问递进式失分重灾区。 | 中等生看得懂参考答案，但在考场独立按步骤书写“过量/足量”“先过滤再加酸”“扣除不溶杂质”等采分关键词时仍大量丢分。 | 对齐 Schema v2.0 多步引导架构：每道压轴配置 4 步交互 `interactiveCheck`（含 `choice4` 与 `fillin`）+ ≥2 道 4 选 1 同源变式 + 显式 `scoringPoints`。 |
| SYN-02 | **P1** | `packages/Aero.Math.Kit/src/MathCapstoneCatalog.rs`（`MODEL-M01~M14`, `ZK-M01~M08`） | **数学压轴模型缺乏审题触发词结构化清单与分步采分点清单**。`StepDecode/StepStrategy/StepSolution/StepPitfall` 是大段纯文本，缺少可勾选/可检验的“条件→辅助线触发器→步骤采分点”结构，且每模型仅附 1 道 3 选 1 变式。 | 面对变形新题时，中等生不知“哪句话触发倍长中线/手拉手/两圆一线”，容易看完会、做题懵。 | 在 `patterns/*.json` 中将触发词拆为 `triggerKeywords[]`，将解题过程拆为 `modelStrategy` + `commonTraps[]` + `scoringPoints[]`，配三阶变式。 |
| SYN-03 | **P1** | `apps/EnjoyClass_Studio/Data/Study/MathG8AWorkbenchController.rs:1836-1860` + `ChemG9AWorkbenchController.rs:1359-1374` | **错题回跳粒度粗糙 & 缺少同源复测自动排队**：① 数学 `NavigateToBookEntry` 若遇到 `CoachId` 未匹配课节（如源自压轴模型的标签），会静默跳回 `sec = 0`（1.1 节）；② 化学 `NavigateToBookEntry` 直接跳到实验台，未同步 `ChemTermMode` 是否导致顶部学期标题/目录错位需显式校验（当前靠 `OpenSpringLab`/`OpenLab` 内部切换）。 | 从迷思本点回去可能落到无关小节，破坏“精准回流补漏”。 | 统一用 `labLink{term, chapterId, subMode, labId}` 精确跳转，并在回流实验完成取证后自动置位状态 `2=待同源变式复测`。 |

---

## 四、跨科（物理 / 数学 / 化学）架构差异速览

- **优势亮点（需保留）**：
  - 数学 23 个模型（含 `ZK-M01~M08`）与化学 `ZK-C01~C08` 均已有**专用的矢量 MTSDF 渲染器**（`MathCapstoneDiagramRenderer.rs`、`MathGrade9DiagramRenderer.rs`、`ChemZhongkaoCanvas.rs`），`MathDiagramStage.rs:922-923` 正确分派 1–15 与 16–23。
  - 数学/化学上下册双教材（苏科/沪教 + 人教）章节映射完整，四条基线校验全部 0 退出。
- **核心短板（需本轮治理）**：
  - **题库未 SSOT 化**：JSON 与 `.rs` 硬编码双轨并存，已出现 `transfer/*.json` 缺解析、`ChemTransferCatalog` 死代码、Schema 键名不统一。
  - **评估质量薄弱**：全线 3 选 1 + B 选项极度偏置（化学中考 B 达 87.5%）+ 缺难度分级 + 化学超纲 `mol/L`。
  - **闭环存在断层**：化学中考 5/8 回跳错学期、数学弹窗直接覆写下一题、化学未接弹窗与硬门禁可绕过。

---

## 五、P0 / P1 / P2 分级修复清单与归属建议

| 优先级 | 缺陷编号 | 核心修复任务 | 建议归属 |
|---|---|---|---|
| **P0** | UX-01 | 修复 `ScienceZhongkaoController.rs:380-384`：按 `RelatedTerm` 分派 `OpenSpringLab` / `OpenLab` | `studio-ui` |
| **P0** | UX-02 | 升级 `PanelTransferModal`（4 选项 + 配图槽 + 难度徽章 + 显式「下一题 →」按钮），修复覆写题干问题 | `studio-ui` |
| **P0** | COR-01 / DEP-01 / DEP-02 | 数学 & 化学全量迁移至 Schema v2.0（4 选 1 + 答案均衡 15–35% + 三阶难度 + 逐选项 `diagnostic` + 触发词 + 采分点）；Wave 1 先产出八上 Ch1、九下 Ch8 两份样板 | `mc-auditor`（样板）+ 后续数学/化学内容作者 |
| **P0** | COR-02 | 清除化学 `ChemSpringLesson.rs`、`ChemZhongkaoCatalog.rs`、`chem_ch8_acid_base_salt.json` 中全部 7 处 `mol` / `mol/L` 超纲表述 | 化学内容作者 |
| **P0** | COR-03 | 为 `M1_SSA_03`、`M3_HYPOT_03`、`M5_PIECE_01/02` 等所有依赖图形的题目补齐 `diagramSpec` | 数学内容作者 / `mc-auditor` |
| **P0** | SYN-01 | 将 `ZK-C01~C08` 升级为 4 步交互 `interactiveCheck` + ≥2 道 4 选 1 同源变式 | 化学中考作者 |
| **P1** | UX-03 / UX-04 | 化学接入 `PanelTransferModal`（激活/替代 `ChemTransferCatalog`）；数学 `MathTermMode == 2` 接通变式弹窗 | `studio-ui` |
| **P1** | UX-05 / UX-06 | 对齐数学/化学迷思本优先级排序与摘要；修复 `MathG8AWorkbenchController.JumpCrossPhysics` 漏设学期与 `phy_force_elastic` 路由 | `studio-ui` |
| **P1** | UX-07 / UX-08 | 统一三科进阶面板 3 列结构、抽屉宽度、画布最小高度，优化 1280×720 中栏宽度 | `studio-ui` |
| **P1** | COR-04 / COR-05 / COR-06 | 堵住化学 `RecordEvidence` 跳过预测漏洞与单题跳双门禁漏洞；补齐两处默认 `return` 标签显式分支 | `studio-ui` / 各自 Kit |
| **P1** | DEP-03 / DEP-04 / SYN-02 / SYN-03 | 扩充化学 Ch9 题量；拆出独立数学 Ch7；强化精确回流与自动排队复测 | 后续 Wave |
| **P2** | UX-09 / UX-10 / COR-07 / COR-08 | 末节结业提示、双分辨率桌面复测、更新 `MathGrade9DiagramRenderer.rs:258` 注释 | `studio-ui` / 数学 Kit |

---

## 六、Wave 1 样板对齐预告（待 `schema-arch` 冻结 Schema 后立即执行）

1. `packages/Aero.Math.Kit/Resources/curriculum/patterns/math_ch01_triangle_patterns.json`（苏科版八上第 1 章《三角形》：≥4 个高频母题模型 × 基础/中档/压轴 3 阶 4 选 1 + `diagramSpec` + 逐选项 `diagnostic` + `triggerKeywords` + `scoringPoints`，严格均衡 A/B/C/D 分布）。
2. `packages/Aero.Chemistry.Kit/Resources/curriculum/patterns/chem_ch08_acid_base_patterns.json`（沪教版九下第 8 章《酸、碱、盐》：≥4 个高频母题模型 × 基础/中档/压轴 3 阶 4 选 1 + `diagramSpec` + 逐选项 `diagnostic` + `triggerKeywords` + `scoringPoints`，**零 `mol/L` 超纲**，化学方程式配平与 `↓`/`↑` 100% 规范，严格均衡 A/B/C/D 分布）。
