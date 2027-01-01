# EnjoyClass 物理初中生视角四维深度审查报告（2027 基线）

- **审查范围**：物理全量（八上 Ch1–5 共 22 节、八下 Ch6–10 共 21 节、江苏中考压轴 `ZK-P01~P08`、配套 JSON 题库与图谱、Studio 控制器及 C++ `src/physics_core/` 核查）
- **目标画像**：中等生（65–85 分）→ 冲刺高分/重高（90+）
- **命题口径**：2024 新课标 + 苏科版（江苏中考命题风格），兼顾人教版映射无断链；计算题须显式标注 `g` 值、`ρ_水` 与单位/条件规范
- **审查方式**：只读静态全审 + Release 基线脚本复跑（临时档案，未改动任何代码、JSON、测试或已有文档）

---

## 一、核心结论与只读基线结果

### 1.1 基线脚本运行结果

| 检查脚本 | 退出码 | 结果摘要 |
|---|---:|---|
| `python tests/validate_curriculum.py` | 0 | PASS：23 concepts / 15 tags / 2 editions / 15 tutor rules / 32 transfer items / 22 lessons |
| `python tests/validate_curriculum_g8b.py` | 0 | PASS：21 concepts / 18 tags / 2 editions / 18 tutor rules / 54 transfer items / 21 SpringLessons |
| `python tests/studio_ui_review_regression.py` | 0 | PASS：1428×758 与 1280×720 四场景（median / hinge / reagents / seal） |
| `python tests/studio_science_zhongkao_verify.py` | 0 | PASS：`ZK-P01..P08` & `ZK-C01..C08`（max `.rsb` = 0.00 MB < 6.5 MB） |

> **关键发现**：四个基线脚本全部通过，但静态全审揭示了 **6 个 P0 级教学/闭环/数据断层缺陷**（注：均非 C++ 物理方程错误）。既有校验脚本未能拦截「3 选项低区分度」「G8B 题库 19 题运行时不可达」「中考进度与迷思本不落盘」「`ZK-P04~P08` 错位跳实验」「中考压轴电路图关键元件缺失」「人教版映射缺口与空 `targetTags`」。

### 1.2 C++ `src/physics_core/` 专项 P0 排查结论

**结论：未发现 C++ `src/physics_core/` 存在严重 P0 物理规律/算法计算错误。** 抽核的核心模型均正确：
- `Ch9FluidSolvers.hpp:16-145`：固体斜面/按压/压墙压力 `EvalSolidPressN`、液体压强 `p = ρgh`、U 形管漏气归零、托里拆利管混入空气压降、伯努利升力 `0.5ρ(v_top²−v_bot²)`、船石抛水 `(V_石−V_排船)/S`、冰块纯水/盐水融化 `EvalFloatingIceMeltDeltaMm`、密度计浸入深度 `m/(ρS)` 均符合经典物理公式。
- `MechanicsEngine.cpp:255-307`：静/动摩擦分段、固定测力计拉木板改进台、伽利略轨道减速度 `−μg` 与刹车距离 `mv₀²/(2F)` 正确。
- `ThermalPhaseEngine.cpp:150-198`：晶体熔化恒温平台（拆解晶格势能）与非晶体石蜡单调升温分离正确。
- `FreeBench.rs:455-465`（`Id == 108` 折射）：空气↔介质折射定律及全反射临界判断正确。

但 C++ **护栏与回退芯片**存在 **P1 级漏洞**（见下文 C-04、C-05）。

### 1.3 缺陷评级汇总

| 评级 | 数量 | 主要分布 |
|---|---:|---|
| **P0** | 6 | G8B 题库 19/54 死数据、全库 180 题全为 3 选项、中考压轴与八下迷思本不持久化、`ZK-P04~P08` 实验回跳错位断层、中考压轴电路图/控制电路缺失 |
| **P1** | 12 | `FallLesson` 选项偏置、16/43 节空 `targetTags`、人教版映射缺口/复用、护栏正则绕过与 G8B 数值校验缺口、计算题条件遗漏、错题弹窗直出答案且不可原地重试/轮换、题干用语瑕疵、教材与实验台隐藏前提、存档导入校验缺失、压轴题采分槽过粗、回跳闭环缺横幅 |
| **P2** | 5 | `ch1_sound.json` 漏 `mathGapId`、短模板/短解析、`ZK-P04` 回跳忽略 `SubMode`、`suke_2024_g8a` 节级概念映射遗漏 `phy_phase_boiling`、八上 5.2 中点停留缺耗时分解式（及三科统一 chrome 复核） |

---

## 二、四维深度审查明细

### 维度一：操作体验（UX / 交互摩擦 / 布局 / 持久化）

| 编号 | 级别 | 位置（`文件:行号`） | 缺陷与复现条件 | 对中等生提分的影响 | 修复建议 |
|---|---|---|---|---|---|
| UX-01 | **P0** | `apps/EnjoyClass_Studio/Data/Study/ScienceZhongkaoController.rs:17-18,285-332` | **中考压轴进度、核验结果、自测成绩与复盘笔记全为内存态，无持久化**。学生在 `ZK-P01~P08` 填写核验槽、做变式自测、写下复盘笔记后重启程序，全部清零。 | 中等生冲刺重高需多次复盘压轴题与笔记，重启丢记录严重打击持续学习动力与错题复测闭环。 | 接入独立存档格式（如 `enjoyclass-zk-v1`）持久化 `PhysicsNotes[8]`、各专题 `SlotPassed`、`QuizBest`、`WrongCount` 与最近作答时间戳。 |
| UX-02 | **P0** | `apps/EnjoyClass_Studio/Data/Study/G8BWorkbenchController.rs:1132-1160`、`packages/Aero.Physics.Kit/src/SpringStudyStateStore.rs:163-228` | **八下迷思本状态不落盘**。`SubmitTransferChoice` 更新 `Book.Find(...).State = "RESOLVED" / "RELAPSED"`，但 `SpringStudyStateStore.ExportState()` 仅导出课节 `Observed/Phase/Record/Reason` 与 `CapstoneEvidence`，未序列化迷思本状态。 | 重启后八下 18 项迷思全部回到“待诊断/未攻克”，无法形成跨天错题追踪。 | 在 `SpringStudyStateStore`（或独立 `book-v1` 文件）序列化 18 项迷思 `State/TriggerCount/RelapseCount`，并同步检查八上 `PerTagBook` 持久化。 |
| UX-03 | **P1** | `apps/EnjoyClass_Studio/Data/Study/G8BWorkbenchController.rs:1132-1160` | **八下变式验收答错即禁按钮并直出完整解析**。在 `PanelTransferModal` 中选错任意项后，立即输出 `mathProbeCue + _activeQuiz.Explanation`，并把 A/B/C 全部禁用；想再练一道同源题必须关弹窗再重新点开。 | 中等生容易“看一眼解析以为懂了”，缺乏二次作答与原地换题复测；且 `M_ATOM_ATTRACT_OPPOSITE` 在 `.rs` 中仅 1 题，重开仍是原题。 | 答错时先给分步提示与实验线索，保留“再试一次”与“换一道同源题”按钮，仅在答对或主动点击“查看解析”时展示完整解析。 |
| UX-04 | **P1** | `apps/EnjoyClass_Studio/Data/Study/ScienceZhongkaoController.rs:310-324` | **中考压轴变式自测答错同样直接泄露完整解析 `_quizExplain`**，无分步提示或二刷锁定。 | 压轴变式只有 1 道/专题，一旦答错直接剧透，无法检验学生是否真正修正建模错误。 | 答错先高亮 `④ 高频避坑` 对应红线并引导重试，二次错误或点击查看时才展开完整解析。 |
| UX-05 | **P1** | `packages/Aero.Physics.Kit/src/SpringStudyStateStore.rs:195-228` | **八下存档导入缺少不变量校验**。对比八上 `StudyStateStore.rs:124-129`（导入时若 `Phase > 1` 但 `Observed != 7` 或缺证据则回退为 `0`），八下 `ImportState` 直接信任文件中的 `Phase`。 | 存档异常或版本迁移时可能出现“未看观察/未交证据却显示已通关”，破坏硬门禁可信度。 | 在 `SpringStudyStateStore.ImportState` 补齐对 `6.3(2)/7.3(6)/8.2(9)/9.4(14)` 的 `Observed == 7` 及 `Predictions/RecordA/RecordB/Reason` 完整性校验。 |
| UX-06 | **P2** | `apps/EnjoyClass_Studio/Data/Study/ScienceZhongkaoController.rs:365-372` | **从 `ZK-P04` 回跳八上第 5 章时忽略 `RelatedSubMode`**。`OpenRelatedLab()` 仅对 Ch1/Ch2/Ch4 调用 `SetSubMode`，Ch3/Ch5 未传子模式。 | 若后续修复 `ZK-P01~P08` 的前置实验链接指向 Ch3/Ch5 特定子模式，会出现跳错子实验页。 | 在 `OpenRelatedLab()` 补齐 Ch3/Ch5 的 `SubMode` 分发（并支持显式 `labId` 精确路由）。 |

---

### 维度二：内容正确性（物理规律 / 数值 / 单位 / JSON↔RS 一致性 / 护栏漏洞）

| 编号 | 级别 | 位置（`文件:行号`） | 缺陷与复现条件 | 对中等生提分的影响 | 修复建议 |
|---|---|---|---|---|---|
| C-01 | **P0** | `packages/Aero.Physics.Kit/src/SpringTransferCatalog.rs:1-252` vs `packages/Aero.Physics.Kit/Resources/curriculum/transfer/ch6..ch10*.json` | **JSON 与 `.rs` 严重脱节，19/54 题（35.2%）在运行时完全不可达（死数据）**。Studio UI 仅调用 `SpringTransferCatalog.NextSpringTransferItem()`，从未调用 C++ `ec_get_next_transfer_item_json`。缺失清单：`tr_ch6_mass_inv_03`, `tr_ch6_density_cut_02`, `tr_ch6_density_err_03`, `tr_ch7_grav_perp_02`, `tr_ch7_fric_resist_03`, `tr_ch7_fric_speed_03`, `tr_ch8_balance_pair_02`, `tr_ch8_force_keep_03`, `tr_ch8_inertia_03`, `tr_ch9_pres_fg_03`, `tr_ch9_pres_shape_02`, `tr_ch9_atmos_suck_02`, `tr_ch9_buoy_depth_02`, `tr_ch9_buoy_float_02`, `tr_ch9_buoy_boat_02`, `tr_ch10_dust_mol_02`, `tr_ch10_fric_create_03`, `tr_ch10_attract_opp_02`, `tr_ch10_attract_opp_03`。其中 **`M_ATOM_ATTRACT_OPPOSITE` 仅剩 1 题**（重测永远重复）。 | 题库扩充投入被绕过，学生复测时很快背题，无法真正检测概念迁移。 | 短期同步补全 `SpringTransferCatalog.rs` 至 54/54；中期统一改为由 C++ `ec_get_next_transfer_item_json` 单一真源读取 JSON，杜绝双份维护漂移。 |
| C-02 | **P1** | `packages/Aero.Physics.Kit/Resources/curriculum/transfer/ch9_pressure_buoyancy.json:6-7`、`SpringTransferCatalog.rs:133` | **物理术语不严谨**：`tr_ch9_pres_fg_01` 写“图钉帽对墙面的压力大小是多少？”——手指按的是**图钉帽**，压在墙面上的是**图钉尖**。 | 易在压强“受力面积 S 辨析”中误导中等生混淆图钉帽面积与图钉尖面积。 | 改为“图钉尖对墙面的压力大小是多少？”（JSON 与 `.rs` 同步修改）。 |
| C-03 | **P1** | `packages/Aero.Physics.Kit/src/PhysicsZhongkaoCatalog.rs:101,131,191,201`、`SpringLesson.rs:125,142,154`、`transfer/ch9_pressure_buoyancy.json:193` | **计算题显式条件遗漏（不符合江苏中考严谨规范）**：<br>• `ZK-P08`（`:201`）：未写“在标准大气压下”（但解析与避坑强调 100 °C 沸点），且第 (2) 问未写汽油“完全燃烧”；<br>• `ZK-P01/P03/P07`：均使用 `ρ_水 = 1.0×10³ kg/m³`，但题干未显式给出；<br>• `SpringLesson.rs:125,142`：未显式给出 `ρ_水 = 1.0×10³ kg/m³`；<br>• `SpringLesson.rs:154`：写“液面下降 6 mm！”，但未交代水池截面积 `S = 0.20 m²`（隐藏在 `Ch9FluidCanvas.rs:330`）与石块密度 `2.5×10³ kg/m³`；<br>• `tr_ch9_buoy_boat_03`：未显式标注 `g = 10 N/kg`（虽可消去，但口径不统一）。 | 中等生读题时容易习惯性默认常数，考场遇非常规条件（如高原低压、不同液体密度、题面未说明完全燃烧）易丢步分。 | 全量计算题统一显式标注 `[g = 10 N/kg, ρ_水 = 1.0×10³ kg/m³]`、“标准大气压下”、“完全燃烧”以及几何截面积 `S`。 |
| C-04 | **P1** | `src/physics_core/src/TutorOutputGuardrail.cpp:472-490,498-580` | **AI 导学防剧透护栏存在正则/同义改写漏洞**：<br>1. `kGlobalBanned` 仅匹配 `答案是A/B/C/D`、`直接选A/B/C/D`、`所以选A/B/C/D`、`标准答案`、`正确答案是`，**未拦截** `选 A`、`A项`、`答案：A`、`选项A`、`正确项是`、`第1个选项` 及英文 `answer is A` / `choose B`；<br>2. 33 条 tag 禁止语均为刚性整句字面匹配（`Contains`），任意改写即可绕过（如“温度锁在 0°C 不变，吸热用于破坏晶格”）。 | 若后续接入云端 LLM，存在被诱导直接给答案或泄露核心结论的风险。 | 引入正则模式拦截选项泄漏（含空白变体与序号指代），并为每个 tag 增加关键词组合语义规则而非单一整句。 |
| C-05 | **P1** | `src/physics_core/src/TutorOutputGuardrail.cpp:800-845,912-955` | **护栏数值真值校验与回退芯片缺失 G8B 覆盖**：<br>1. `FluidBuoyancyState`（`:800-833`）未校验 `waterLevelDeltaMm`（液面升降 mm）与 `deltaPKpa` 换算 Pa，幻觉出“液面上升 5 mm”会直接放行；<br>2. `MicroCosmicState`（`:834-840`）仅校验 `cm`，未校验电子/质子计数与尺度数量级（`10⁻⁵ m / 10⁻¹⁰ m`）；<br>3. `DefaultFallbackChips`（`:912-955`）仅覆盖 11 个 G8A 标签，**缺失 4 个 G8A 标签**（`M_SOUND_SPEED_LOUDNESS`, `M_SOUND_STOP_VIBRATION`, `M_OPT_COLOR_DISPERSION`, `M_OPT_REFRACT_ALWAYS_NORMAL`）与**全部 18 个 G8B 标签**，触发回退时只显示通用占位芯片。 | 八下导学在护栏兜底时失去针对性引导操作按钮，且液面升降数值幻觉无法拦截。 | 补齐 `mm` / 电荷计数 / 数量级数值真值校验，并将 `DefaultFallbackChips` 扩展至全部 33 个标签（与 `tutor_rules_g8a/g8b.json` 对齐）。 |
| C-06 | **P2** | `packages/Aero.Physics.Kit/Resources/curriculum/transfer/ch1_sound.json:45-68` | **2 题错误选项缺失 `mathGapId`**：`tr_ch1_stop_vibration_01`（A/B 项）与 `tr_ch1_vacuum_bell_02`（A/C 项）。 | 错题归因到数学前置知识时出现空链接（虽属纯概念推理题，但应保持 schema 字段一致）。 | 允许显式标记 `mathGapId: "none"` 或补充对应科学推理前置 id。 |
| C-07 | **P2** | `packages/Aero.Physics.Kit/Resources/curriculum/editions/suke_2024_g8a.json:89-111` | **节级 `conceptId` 映射漏掉 `phy_phase_boiling`**：该概念仅挂在 Ch4 `experiments[1].conceptIds`，未挂在任何 `sections[].conceptId`（4.2 节只挂了 `phy_phase_vapor_condense`）。 | 若统计口径按节计算概念覆盖率，会误报“沸腾”未覆盖。 | 支持 `sections[].conceptIds` 数组映射，或补充对应节次关联。 |

> **题干“如图”核查**：静态扫描全部 86 道 transfer JSON、86 道课节随堂题、`ZK-P01~P08` 共 180 题，仅 `PhysicsZhongkaoCatalog.rs:131`（`ZK-P03`）出现“如图滑轮组”，且 `PhysicsZhongkaoCanvas.rs:235-288` 确实绘制了 `n=3` 动滑轮组图（无“题干写如图却完全无图”缺陷，但电路类压轴存在关键元件缺失，见 D-02）。

---

### 维度三：内容深度（难度梯度 / 江苏中考贴合度 / 区分度 / 覆盖盲区）

| 编号 | 级别 | 位置（`文件:行号`） | 缺陷与复现条件 | 对中等生提分的影响 | 修复建议 |
|---|---|---|---|---|---|
| DP-01 | **P0** | `transfer/ch1..ch10*.json`（86 题）、`FallLesson.rs`（44 题）、`SpringLesson.rs`（42 题）、`PhysicsZhongkaoCatalog.rs`（8 题） | **全量 180 道选择题 100% 只有 3 个选项（A/B/C），无 4 选 1（A/B/C/D）**，且 `transfer/*.json` 无难度分层字段（`tier` / `difficulty`），无“基础→中档→压轴”三阶题组。 | 江苏中考选择题均为 4 选 1，3 选项显著降低干扰项密度和区分度（蒙对率从 25% 升至 33.3%），中等生无法训练排除法与易错干扰识别。 | 全面升级为 4 选 1 标准江苏中考题型，并按“基础 / 中档 / 压轴”三阶补齐干扰项与**逐选项解析**（迁移至知识模型/母题 Schema）。 |
| DP-02 | **P1** | `packages/Aero.Physics.Kit/src/FallLesson.rs:34-226` | **八上课节随堂题答案分布严重偏置**：44 题中答案索引为 `{A(0): 17, B(1): 7, C(2): 20}`，**B 选项仅占 15.9%**（A+C 高达 84.1%）。（对比：`SpringLesson.rs` 为 `{0: 12, 1: 18, 2: 12}`，相对均衡。） | 学生刷几节即可形成“避开 B 猜 A/C”的投机策略，削弱快检效度。 | 升级 4 选 1 时同步重排选项，确保各章节与全册 A/B/C/D 分布落在 22%–28% 区间。 |
| DP-03 | **P1** | `editions/suke_2024_g8a.json`、`editions/suke_2024_g8b.json` | **16/43 节（37.2%）`targetTags` 为空**，且依赖 `bench_*` 通用台，无迷思追踪、无定向苏格拉底规则、无变式迁移题：<br>• 八上 10 节：`1.3, 1.4, 3.2, 3.4, 3.5, 4.1, 4.4, 4.5, 5.1, 5.4`（如**透镜应用近远视矫正、温度计/体温计缩口、升华凝华、机械停表读数**均为江苏中考高频考点！）；<br>• 八下 6 节：`6.4, 7.1, 7.4, 10.3, 10.4, 10.5`（如**弹簧测力计双端对拉、相互作用力辨析**均为高频考点）。 | 中等生在“近远视矫正、体温计未甩、停表 30s 误读、弹力/相互作用力”等高频送分/易丢分节完全得不到迷思诊断与同源复测。 | 优先为高频考点节（`3.4, 4.1, 4.4, 5.1, 7.1, 7.4`）补充 `targetTags`、迷思条目与 3 阶变式题组。 |
| DP-04 | **P1** | `editions/renjiao_2024_g8b.json:37-105`、`editions/renjiao_2024_g8a.json` | **人教版映射存在实验错配与概念遗漏**：<br>• `renjiao_2024_g8b` 中 `9.5 流体压强与流速的关系`、`9.4 活塞式抽水机` 与 `9.3 大气压强` 全部复用 `ch09_atmos_pressure`，且 `9.5` 的 `targetTags` 为空；<br>• `renjiao_2024_g8b` 未映射 `phy_dyn_inertia`（但人教版八下 8.1 牛顿第一定律必讲惯性！）；<br>• `renjiao_2024_g8a` 复用 `bench_111` 3 次（透镜应用/眼睛眼镜/望远镜）、`bench_102` 2 次。 | 使用人教版口径的学生在学习“惯性”或“流体压强与流速”时会遇到实验/标签错位。 | 在 `renjiao_2024_g8b` 的 `8.1` 关联 `M_MOTION_INERTIA_FORCE` / `phy_dyn_inertia`；为流体压强与伯努利机翼拆出独立 `labId` 子入口（`ch09_atmos_pressure#bernoulli`）并补齐 `targetTags`。 |
| DP-05 | **P2** | `transfer/ch8_dynamics.json`（`tr_ch8_balance_pair_02`）、`tutor_rules_g8a/g8b.json` | **部分解析与第 3 阶提示过短**：`tr_ch8_balance_pair_02` 解析仅 23 字（未举例区分）；`tutor_rules_g8a` 有 3 条、`tutor_rules_g8b` 有 8 条 `tier3Template` 仅一句反问（<30 字），缺少脚手架步骤与关键公式提示。 | 中等生在连错两次进入 Tier 3 时仍卡壳，难以独立破题。 | 扩写为“审题抓手 + 判据/公式 + 1 个最小对比案例”，确保 Tier 3 有明确脚手架而不直接泄露答案。 |

---

### 维度四：综合解题能力（实验→读题→建模→列式→采分点断点）

| 编号 | 级别 | 位置（`文件:行号`） | 缺陷与复现条件 | 对中等生提分的影响 | 修复建议 |
|---|---|---|---|---|---|
| PS-01 | **P0** | `packages/Aero.Physics.Kit/src/PhysicsZhongkaoCatalog.rs:146-214` | **`ZK-P04~P08` 回跳实验存在严重跨年级错位断层**（因九年级电学/热机模块尚未上线）：<br>• `ZK-P04`（动态电路与欧姆定律）→ 跳八上 **Ch5 运动图像 s-t/v-t**（“前置实验 · 八上图像分析”）；<br>• `ZK-P05`（电功率多挡位）→ 跳八上 **Ch4 晶体熔化**（“前置实验 · 八上热学吸热”）；<br>• `ZK-P06`（安阻法/伏阻法测功率）→ 跳八下 **Ch6.3 测密度水膜误差**；<br>• `ZK-P07`（力电传感器报警）→ 仅跳八下 **Ch9.4 浮力**（缺电路与电磁继电器）；<br>• `ZK-P08`（混动汽车能量与热机效率）→ 仅跳八上 **Ch4.2 沸腾与吸热**（缺 `Q=cmΔt` 与热机）。 | 学生在做压轴题卡壳点“去关联实验巩固”时，被传送到毫不相关的八年级章节，直接打断建模理解并造成强认知割裂。 | 在九年级电学/内能实验台上线前：(1) UI 显式标注“九年级模块规划中 · 当前仅为思维方法类比”；(2) 在 `PhysicsZhongkaoCanvas` 内为 `ZK-P04~P08` 补足**可交互参数滑条**（如拖动 `R2`、`F`、开关档位）作为就地微型实验台，而非误导跳转无关章节。 |
| PS-02 | **P0** | `packages/Aero.Physics.Kit/src/PhysicsZhongkaoCanvas.rs:383-576` | **中考压轴电路图关键元件缺失，无法支撑“读图→建模”**：<br>• `ZK-P05`（`:383-442`）：标题写“开关 `S₁`、`S₂` 组合”，画面只有裸并联/裸串联两电阻，**无电源 220V、无 `S₁/S₂` 开关**；<br>• `ZK-P06`（`:444-517`）：安阻法/伏阻法均**无滑动变阻器、无电源、无开关**，但字幕反复说“滑片不动”；<br>• `ZK-P07`（`:519-575`）：只有水箱+浮子+压敏电阻方块+LED，**完全缺少控制电路原理图**（6V 电源、`R₀`、`R_F` 与电磁继电器线圈）。 | 中等生解电学压轴的第一大难点就是“画等效电路图与开关通断态”，缺少完整电路图会导致无法将题干文字转化为电路模型。 | 补全标准国标电路图绘制（电源、开关 `S₁/S₂`、滑动变阻器滑片、电表接法、继电器线圈），支持切换开关态/滑片位置联动示数高亮。 |
| PS-03 | **P1** | `packages/Aero.Physics.Kit/src/PhysicsZhongkaoCatalog.rs:95-214`、`ScienceZhongkaoController.rs:285-308` | **压轴题采分点校验粒度过粗**：每个 `ZK-P01~P08` 仅校验 **1 个最终数值槽**（如 `ZK-P01` 只填 `200 Pa`，`ZK-P07` 只填 `19 cm`），对中间关键建模步（如 `F_拉1 = G−F_浮`、`V_排1 vs V_排2`、安阻法“保持滑片不动”、效率公式 `Q_吸/W_电`）无分步输入/勾选核验与错因定位。 | 中等生往往“知道套公式但中间一步错导致整题崩”，只验终值难以暴露到底断在审题译码、受力分析还是单位换算。 | 每道压轴题拆为 2–3 个分步采分槽（建模表达式/条件锁 + 关键中间量 + 终值与单位），并给出江苏中考分步给分映射（如 2+3+3 分）。 |
| PS-04 | **P1** | `apps/EnjoyClass_Studio/Data/Study/BookAndMapCoordinator.rs:88-120`、`G8BWorkbenchController.rs:1066-1097` | **错题/迷思本 → 实验台回跳缺乏闭环复测引导**：点迷思卡片跳到实验台后，仅切 `SubMode` / 参数，未高亮展示“刚错的题眼”或提供“验证后一键重做同源变式”浮条。 | 从错题本回到实验台后学生容易漫无目的乱点，弱化“错题→实验反证→同源复测”的提分闭环。 | 回跳时携带 `returnTag` 与任务横幅（“正在反证：`M_...`，完成观测后点击立即复测”），完成后一键弹回 4 选 1 变式验收。 |

---

## 三、对照 `docs/UI_INTERACTION_REVIEW_2026-12-31.md` 遗留项核查

| 2026-12-31 审查项 | 本次代码核查状态 | 说明与证据 |
|---|---|---|
| 物理八上 5.2 深色仪器台刻度不可见 | **已修复** | `FreeBench.rs:221` 已改用 `PhysicsThemeTokens.AxisInk()`。 |
| 物理八上 5.2 轨道中点停留标记与分段牌 | **部分修复（建议桌面复核）** | `FreeBench.rs:1141-1144` 已在中点 `x=400` 增加黄色竖线标记，显示 `ModeName()` 与前/后段耗时；但仍未直接标出 `25 + 10 + 5 = 40 s` 等式分解标签，中等生需心算串联。 |
| 三科工作台返回/重置/播放/当前任务位置统一 | **持续优化项（P2）** | 本轮仅审物理端，跨科统一 Chrome 将在后续 `studio-ui` 阶段协同数学/化学审计报告收敛。 |
| 最终版桌面窗口人工复测（因工具报错未完成） | **仍待复测** | 本次脚本在无头 Release 宿主运行通过，未覆盖真实 Windows DPI 缩放与人工鼠标拖拽全流程。 |

---

## 四、分级修复清单与建议归属

| 优先级 | 编号 | 缺陷摘要 | 建议归属 | 验收标准 |
|---|---|---|---|---|
| **P0** | C-01 | `SpringTransferCatalog.rs` 缺失 19/54 G8B JSON 题（死数据）；UI 未直连 C++ 题库接口 | `phy-g8b-bank` | 运行时 54/54 题全部可达；优先切至 C++ `ec_get_next_transfer_item_json` 单一真源 |
| **P0** | DP-01 | 全量 180 题均为 3 选项且无“基础/中档/压轴”三阶与逐选项解析 | `phy-g8a-bank` / `phy-g8b-bank` / `phy-zk-bank` | 统一升级为 4 选 1、三阶难度、逐选项解析与审题触发词 |
| **P0** | UX-01 | `ZK-P01~P08` 进度/核验/笔记纯内存无持久化 | `studio-ui` | 重启后 notes、核验通过态、自测结果完整恢复 |
| **P0** | UX-02 | 八下迷思本 18 项状态未随 `SpringStudyStateStore` 持久化 | `studio-ui` | 重启后 `RESOLVED/ACTIVE/RELAPSED` 及次数完整恢复 |
| **P0** | PS-01 | `ZK-P04~P08` 回跳八年级无关章节（Ch5/Ch4/Ch6）误导学生 | `phy-zk-bank` / `studio-ui` | 显式标注规划中模块；在画板补交互滑条就地演示，不误跳无关章节 |
| **P0** | PS-02 | `ZK-P05/P06/P07` 电路图缺少开关/滑变/电源/继电器原理图 | `phy-zk-bank` / `studio-ui` | 按国标补齐完整原理图并联动开关态/滑片演示 |
| **P1** | C-02 | `tr_ch9_pres_fg_01` “图钉帽对墙面压力”术语错误 | `phy-g8b-bank` | JSON 与 `.rs` 同步改为“图钉尖对墙面压力” |
| **P1** | C-03 | `ZK-P01/P03/P07/P08`、`SpringLesson 9.2/9.4/9.5`、`tr_ch9_buoy_boat_03` 缺显式条件（`g`/`ρ_水`/标准大气压/完全燃烧/`S`） | `phy-g8b-bank` / `phy-zk-bank` | 所有计算题显式标齐物理常数与前提条件 |
| **P1** | C-04 | `TutorOutputGuardrail.cpp` 防剧透规则易被选项变体/改写绕过 | `studio-ui`（C++ core） | 正则拦截 `选 A/A项/答案:A/choose B` 等变体并加关键词组合检查 |
| **P1** | C-05 | 护栏缺少 `mm`/电荷/数量级数值校验及 4 个 G8A + 18 个 G8B 回退芯片 | `studio-ui`（C++ core） | 33/33 标签具备专属回退芯片，补充 `Fluid/MicroCosmic` 校验 |
| **P1** | DP-02 | `FallLesson.rs` 44 题答案 B 仅占 15.9% | `phy-g8a-bank` | 重排后 A/B/C/D 各自占比 22%–28% |
| **P1** | DP-03 | 八上 10 节 + 八下 6 节（37.2%）`targetTags` 为空 | `phy-g8a-bank` / `phy-g8b-bank` | 优先补齐 `3.4, 4.1, 4.4, 5.1, 7.1, 7.4` 等高频考点节 |
| **P1** | DP-04 | `renjiao_2024_g8b` 漏 `phy_dyn_inertia`、9.5 伯努利复用大气压台且无 tag | `phy-g8b-bank` | 补齐 `8.1` 惯性关联与 `9.5` 伯努利子入口及标签 |
| **P1** | UX-03 | 八下变式弹窗答错即禁按钮并直出答案，不可原地重试/换题 | `studio-ui` | 提供“再试一次”与“换一道同源题”，答对后或主动展开才显示解析 |
| **P1** | UX-04 | 中考压轴变式自测答错直出完整解析 | `studio-ui` | 先高亮 `④ 高频避坑` 允许二次作答 |
| **P1** | UX-05 | `SpringStudyStateStore.ImportState` 缺硬门禁不变量校验 | `studio-ui` | 与八上 `StudyStateStore` 对齐导入校验 |
| **P1** | PS-03 | 压轴题仅 1 个终值核验槽，缺分步建模/采分点 | `phy-zk-bank` | 每题扩为 2–3 个分步采分槽并标分值 |
| **P1** | PS-04 | 迷思本→实验台缺少反证任务横幅与“一键回测” | `studio-ui` | 回跳携带 `returnTag` 并完成观测后直达复测 |
| **P2** | C-06 | `ch1_sound.json` 两题错项漏 `mathGapId` | `phy-g8a-bank` | 字段补齐 |
| **P2** | C-07 | `suke_2024_g8a.json` 节级映射漏 `phy_phase_boiling` | `phy-g8a-bank` | 补充 `sections[].conceptIds` 关联 |
| **P2** | DP-05 | `tr_ch8_balance_pair_02` 解析过短；11 条 `tier3Template` 仅单句反问 | `phy-g8a-bank` / `phy-g8b-bank` | 扩写分步提示与最小对照案例 |
| **P2** | UX-06 | `ScienceZhongkaoController.OpenRelatedLab` 忽略 Ch3/Ch5 `SubMode` | `studio-ui` | 补全全章节 `SubMode` 路由 |
| **P2** | UX-5.2 | 八上 5.2 中点停留缺少 `25 + 10 + 5 = 40 s` 分解标注 | `studio-ui` | 在 `FreeBench.rs` 中点牌补充总耗时分解式 |
