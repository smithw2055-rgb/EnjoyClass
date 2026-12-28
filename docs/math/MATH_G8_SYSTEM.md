# EnjoyClass 江苏初中数学（初二全学年）课程与「题—理」AI 教练体系 · 设计规格 v1

2026-12-27 ｜ 2024 新课标修订版苏科版八年级上下册（八上第 1–5 章 19 节同步课 + 9 项江苏压轴模型专题封板；八下 6 章 23 节蓝图规划）｜ 对齐物理 [G8B_SYSTEM.md](../G8B_SYSTEM.md) 与化学 [CHEM_G9_SYSTEM.md](../chem/CHEM_G9_SYSTEM.md)

> 本文档为数学学科 Phase 1（课程/题树 JSON 数据层 + C++17 确定性数学验真核 + 单元测试）与 Phase 2（`Aero.Math.Kit` RealScript「题—理」智能解题教练台 + 首页 0 号入口点亮 + 无头验收）的唯一设计基线，审阅通过后启动编码。

---

## 1. 核心决策基线

1. **全学年统筹 + 八上一期封板**：
   - 统筹规划初二上下两册知识图谱、跨学科锚点与 C++ 引擎接口；一期将**八年级上册（G8A，第 1–5 章，19 节同步课 + 9 项江苏高频拉分模型/跨学科专题）**细化至可编码封板级。
   - **八年级下册（G8B，续编 6 章，23 节）**保留完整章目、C++ 求解器接口与 16 项迷思规划，预留顶栏「**八上 | 切八下**」无缝学期切换与全六册知识树扩展能力。
2. **教材基准与江苏 13 市全覆盖**：
   - 主线采用 **2024 新课标修订版苏科版（江苏凤凰科学技术出版社，2025 秋八上启用）**：适配南京、苏州、无锡、常州、徐州、扬州、镇江、泰州、盐城、淮安、连云港、宿迁 **12 个地市**。鉴于新版苏科版已将《图形的变换（平移/轴对称/旋转）》与《定义、命题、证明》前移至七下，八上重编为 **5 章**（原轴对称中的中垂线、角平分线、等腰三角形并入第 1 章《三角形》），课程在第 1 章与第 4 章无缝融入**轴对称最短路径（将军饮马）**以衔接七下并兼容 2013 经典苏科版检索习惯。
   - 同步维护 **2024 新课标修订版人教版映射** `editions/renjiao_2024_math_g8a.json` / `g8b.json`（适配**南通市**），通过统一 `conceptId` 有向无环图（DAG）实现江苏全省 13 市全覆盖。
3. **学科解耦、底座复用**：
   - 新建独立静态库 `src/math_core/`（`enjoyclass_math_core`，C++17 `/GR-` / `-fno-rtti`，零外部依赖）与独立 UI 扩展包 `packages/Aero.Math.Kit/`（`.aeropkg`），严守物理 14 组 + 化学 10 组既有 `ctest` 零回归与单包裁剪后 `<Window>` `.rsb < 6.5 MB` 红线。
   - 激活首页 [SubjectPortalCanvas.rs](../../packages/Aero.Physics.Kit/src/SubjectPortalCanvas.rs) 已预留的 **`idx == 0`「数学（苏科版）」**（皇家蓝 `#FF438BFF` 抛物线徽章与悬浮双学期进度气泡）。独立存档键为 `enjoyclass-math-g8a-v1` 与 `enjoyclass-math-g8b-v1`，与物理、化学存档完全隔离。
4. **「题—理」智能解题教练台核心交互范式**：
   - 区别于理化虚拟仪器实验台，初二数学聚焦学生“懂概念却不会审题、想不到辅助线、证明跳步漏条件、分类讨论漏解”的真实痛点，采用**以江苏典型母题/压轴题分步拆解为中心、动态矢量图形为配图演示**的教练台架构。
   - 采用**「结构化四阶拆解链 + 自由追问侧栏」混合交互**：
     - **① 审题译码**：点选题干关键条件词，匹配隐含几何/代数性质，动态配图同步高亮对应边、角、特征点或函数区间；
     - **② 破题与辅助线/分类策略决策**：从候选构造或分类切入点中抉择，误选时配图即时渲染**“死胡同/反例证伪帧”**（直观暴露为何缺条件或产生矛盾），而非直接给答案；
     - **③ 核心推理链/多解关键步补全**：通过结构化推理槽与表达式/多解集填空，由 C++ 确定性内核核验定理合法性、全等顶点顺序与分类完备性；
     - **④ AI 教练复盘与自然语言追问**：侧栏支持自由输入追问思路，触发 L1/L2 苏格拉底启发与同构变式过关。
5. **双轨制课程与难度天花板**：
   - **双轨结构**：`19 节教材同步课`（概念定理提炼 + 标准母题四阶教练 + 易错迷思诊断 + 同构变式过关）+ `9 项章末江苏高频模型/跨学科压轴专题`（覆盖倍长中线/截长补短、手拉手/一线三垂直全等求坐标、将军饮马、实数非负性、勾股折叠与展开、坐标系面积割补、双车分段行程 `s-t` 图、「两圆一线」等腰存在性、温度计/弹簧一次函数建模）。
   - **难度上限**：锚定**江苏 13 市期中/期末统考与中考压轴满分线**（课内中档保底 + 名校高频压轴模型通性通法），不引入偏离课标的纯奥赛偏怪题。
6. **混合双层 C++17 确定性数学内核（`enjoyclass_math_core`）**：
   - **底层通用验真层**：`ProblemStepStateMachine`（四阶拆解状态流转、错误分支路由与提示计级）+ `GeometryProofValidator`（全等判定公理 `SSS/SAS/ASA/AAS/HL` 校验、全等符号 `≌` 顶点字母严格一一对应核对、三角形三边不等式检验、分类讨论分支完备性校验）+ `AlgebraicEquivChecker`（有理数/分数、最简二次根式、一次函数解析式规范化等价判定与无序多解集合匹配）。
   - **上层分章专题求解器**：八上落地 5 大求解器——`TriangleProofEngine`（Ch1）、`RealNumberEngine`（Ch2）、`PythagorasFoldEngine`（Ch3）、`CoordTransformEngine`（Ch4）、`LinearFunctionEngine`（Ch5）；八下预留 `StatsProbEngine`、`ParallelogramEngine`、`FractionEqEngine`、`InverseFuncEngine`、`RadicalEngine`。统一输出结构化 `MathSnapshot` v1.0。
7. **5 节高频失分「反例/多解硬门禁（★）」**：
   - 在八上最易反复失分的 **5 节核心课**（`1.3 ★` 全等判定与 `SSA` 伪证反例、`1.5 ★` 等腰三角形多解与三边关系检验、`2.1 ★` 平方根与算术平方根双层陷阱、`3.1 ★` 勾股定理未定斜边双解与弦图面积验证、`5.5 ★` 一次函数与方程/不等式交点区间判读）启用硬门禁：**直觉预判 → 触发反例证伪或补齐全部多解分支 → 归纳防错判据 → 解锁变式迁移题**。
8. **章节认知进度锁（`unlockStage`）与江苏中考书写规范**：
   - 设 `unlockStage = 1..5` 对应八上第 1–5 章已解锁定理工具箱（如第 1 章 `Stage 1` 严禁调用第 3 章勾股定理或第 4–5 章建系解析法）。
   - 强制对齐江苏中考阅卷扣分标准：全等书写必须满足对应顶点字母位置严格对齐（`△ABC ≌ △DEF` 中 `A↔D, B↔E, C↔F`）；未指明腰/底或直角边/斜边必须显式分情况讨论并检验三边关系；近似值保留有效位数与末位 `0` 不可随意抹除（如 `2.30` 精确到百分位）。
9. **四重数学 AI 教练护栏（`MathTutorGuardrail`）**：
   - 沿用 L1 本地规则快轨优先 + L2 WinHTTP SSE 流式慢轨自动降级，单轮启发控制在 **`≤ 150` 字**，配 `diagramHighlights` 配图白名单高亮与 `quickChips` 追问胶囊。
   - 四重护栏校验：① **防抄答案与索要终值拦截**（识别“直接给我答案/把证明全写出来”并转向当前卡点步骤追问）；② **严格章节与学段防超纲锁**（严禁在八上输出九年级**相似三角形 `∽`、锐角三角函数 `sin/cos/tan`、圆幂/四点共圆、一元二次方程求根公式**及高中**斜率垂直公式 $k_1 k_2 = -1$、余弦定理、向量叉积**，并按 `unlockStage` 拦截跨章提前剧透）；③ **`MathSnapshot` 真值与多解完备性核验**（核对回复中出现的坐标、角度、边长、斜率、根式值与全部分类解集）；④ **数学严谨性校验**（拦截将 `SSA/AAA` 当成全等判定、混淆“平方根”与“算术平方根”、全等对应顶点错位等伪推理）。
   - **三阶渐进提示**：`Tier 1` 条件特征联想（提示该条件常关联的性质）→ `Tier 2` 破题方向与配图局部高亮 → `Tier 3` 明确辅助线构造起止点或分类讨论分界点（仍保留最终推理由学生填入）。
10. **「数—理—化」跨学科双向软联动**：
    - 在 `core_graph_math_g8a.json` 中通过 `physicsLinks` / `chemLinks` 反向锚定物理 G8A/G8B 与化学 G9A 已预埋的 `mathGapId`，并在第 1、3、5 章融入平面镜反射最短光路、声呐勾股测距、温度计标度、弹簧伸长及双车 `s-t` 追及等新中考跨学科题型；三科学习进度独立解锁、互不阻塞。

---

## 2. 八年级上册（G8A，第 1–5 章 · 19 节同步课）封板课程结构

每节同步课在 `MathFallLesson.rs` 中包含：核心概念与定理速览、1 道结构化四阶拆解母题（配多图层矢量演示）、靶向迷思反例诊断、1 道概念辨析快检、同构变式迁移题组及三阶防剧透提示。`★` 标记为启用严格**反例/多解硬门禁**的 5 个核心节。

| 节 | 教材标题（2024 苏科版） | `conceptId`（主节点） | 教练台路由 (`coachId`) | `Stage` | 靶向迷思标签（24 项） | 母题拆解重点与反例/迁移要点 |
| :--- | :--- | :--- | :--- | :---: | :--- | :--- |
| **1.1** | 三角形中的线段和角 | `math_tri_seg_angle` | `math_ch01_tri_seg_angle` | 1 | `M_MATH_TRI_INEQ_IGNORE`, `M_MATH_TRI_ALTITUDE_OUT` | 三边关系区间求第三边/周长；中线等分面积；**钝角三角形高落在形外延长线**配图切换与外角性质转化 |
| **1.2** | 全等三角形 | `math_tri_congruent_prop` | `math_ch01_cong_corresp` | 1 | `M_MATH_CONG_VERTEX_ORDER` | 平移/翻折/旋转全等变换识别对应边角；严格区分“记作 `△ABC ≌ △DEF`（字母顺序锁死）”与“△ABC 与 △DEF 全等（需分类）” |
| **1.3 ★** | 全等三角形的判定 | `math_tri_congruent_crit` | `math_ch01_cong_criteria` | 1 | `M_MATH_CONG_SSA_AAA`, `M_MATH_CONG_HL_NON_RIGHT` | **硬门禁**：`SSS/SAS/ASA/AAS/HL` 五大判定选型；**圆规摆臂动态构造 `SSA` 双解反例**证伪“边边角”；隐含公共边/公共角/对顶角译码 |
| **1.4** | 线段垂直平分线与角平分线 | `math_tri_bisectors` | `math_ch01_bisectors` | 1 | `M_MATH_BISECTOR_NO_PERP`, `M_MATH_SHORTEST_PATH_SAME` | 性质定理与逆定理双向辨析（角平分线到两边**垂线段**相等 vs 斜线段反例）；融合**轴对称将军饮马最短路径**（直连平面镜光路） |
| **1.5 ★** | 等腰三角形 | `math_tri_isosceles` | `math_ch01_isosceles` | 1 | `M_MATH_ISO_CASE_OMIT`, `M_MATH_ISO_3LINES_NON_APEX` | **硬门禁**：知两边求周长（分类 + **三边关系淘汰废解**如 `3,3,7`）、知一角求其余角（顶角钝角防漏判）；“三线合一”仅限**顶角/底边**反例；等边三角形 `60°` 构造 |
| **2.1 ★** | 平方根 | `math_real_sqrt` | `math_ch02_sqrt` | 2 | `M_MATH_SQRT_ARITH_CONFUSE`, `M_MATH_SQRT_SQUARE_ABS` | **硬门禁**：“`√16` 的平方根”双层审题陷阱（先化简 `√16 = 4` 再求 `±2`）；算术平方根双重非负性与 $\sqrt{a^2} = |a|$ 符号脱帽 |
| **2.2** | 立方根 | `math_real_cbrt` | `math_ch02_cbrt` | 2 | `M_MATH_CBRT_SIGN_CONFUSE` | 负数有唯一负立方根 vs 负数无实数平方根对比；$\sqrt[3]{-a} = -\sqrt[3]{a}$ 移号化简与立方根小数点移位规律 |
| **2.3** | 实数 | `math_real_set` | `math_ch02_real_number_line` | 2 | `M_MATH_IRRATIONAL_FRAC_PI` | 无理数三大形态辨析（含 $\pi/2$ 伪分数、构造型无限不循环小数 `0.1010010001…`、开方开不尽）；数轴圆规落点 $\sqrt{2}$ 与无理数夹逼估算 |
| **2.4** | 近似值 | `math_real_approx` | `math_ch02_approx_precision` | 2 | `M_MATH_APPROX_TRAILING_ZERO` | 四舍五入精确度反推真值取值范围 $[a-0.05, a+0.05)$；`2.40` 与 `2.4` 及科学记数法 `3.20×10⁴`（还原原数定“百位”）精确度辨析 |
| **3.1 ★** | 勾股定理的探究 | `math_pyth_theorem` | `math_ch03_pyth_explore` | 3 | `M_MATH_PYTH_HYPOT_ASSUME` | **硬门禁**：赵爽弦图/方格割补面积法证勾股；**未指明斜边与直角边时的双解分类**（如直角三角形两边为 `3, 4`，第三边为 `5` 或 $\sqrt{7}$） |
| **3.2** | 勾股定理的逆定理 | `math_pyth_converse` | `math_ch03_pyth_converse` | 3 | `M_MATH_PYTH_MAX_SIDE_CHECK` | 先找最大边再验 $a^2+b^2=c^2$；网格中“连接格点得直角/求夹角”先算三边平方再证垂直；常见勾股数倍比速算 |
| **3.3** | 勾股定理的简单应用 | `math_pyth_application` | `math_ch03_pyth_fold_app` | 3 | `M_MATH_PYTH_FOLD_EQ_MISS` | **折叠问题设未知数建勾股方程** $x^2 + a^2 = (b-x)^2$；圆柱/长方体表面蚂蚁爬行立体展开最短路径；芦苇/航海/声呐测距建模 |
| **4.1** | 点的位置与坐标表示 | `math_coord_point` | `math_ch04_coord_quadrant` | 4 | `M_MATH_COORD_AXIS_DIST_SWAP` | 象限符号、**坐标轴上点的零坐标特征**；**点 $P(x,y)$ 到 $x$ 轴距离为 $|y|$、到 $y$ 轴距离为 $|x|$** 易反陷阱；平行于坐标轴直线上点的坐标特征 |
| **4.2** | 图形的平移与坐标变化 | `math_coord_transform` | `math_ch04_coord_transform` | 4 | `M_MATH_COORD_SYM_SHIFT_SIGN` | 点平移“左减右加、上加下减”与关于 $x$ 轴/$y$ 轴/原点及直线 $x=m$ 对称坐标公式；坐标系中格点割补求三角形面积 |
| **5.1** | 变量与函数 | `math_func_concept` | `math_ch05_func_domain` | 5 | `M_MATH_FUNC_MULTI_Y_DOMAIN` | 函数“单值对应（一个 $x$ 唯一对应一个 $y$）”垂线检验法；自变量取值范围（分母 $\neq 0$、偶次根式 $\ge 0$、几何边长实际意义区间） |
| **5.2** | 一次函数的概念 | `math_func_linear_def` | `math_ch05_linear_param` | 5 | `M_MATH_LINEAR_K_ZERO_MISS` | 含参形式 $y=(m-2)x^{|m|-1}+b$ 求参数：**指数 $=1$ 且系数 $k \neq 0$** 双约束防漏检；正比例函数（$b=0, k\neq 0$）从属关系与待定系数法 |
| **5.3** | 一次函数的图象与性质 | `math_func_linear_graph` | `math_ch05_linear_kb_graph` | 5 | `M_MATH_LINEAR_KB_SHIFT_RULE` | $k, b$ 符号与所经象限、增减性（$k<0$ 时 $y$ 随 $x$ 增大而减小比較大小）；直线上下平移 vs **左右平移 $y=k(x-h)+b$“左加右减”**括号陷阱 |
| **5.4** | 用一次函数解决问题 | `math_func_linear_model` | `math_ch05_linear_piecewise` | 5 | `M_MATH_PIECEWISE_SLOPE_ORIGIN` | 阶梯水电费/方案优选分段一次函数（注意第 2 段不从原点起算，须代两端点求 $k,b$）；物理弹簧/温度计/双车追及实际情境建模 |
| **5.5 ★** | 一次函数与二元一次方程 | `math_func_eq_ineq` | `math_ch05_linear_eq_ineq` | 5 | `M_MATH_INEQ_GRAPH_ABOVE_X` | **硬门禁**：双直线交点坐标 $\Leftrightarrow$ 二元一次方程组解；**数形结合解 $k_1 x+b_1 > k_2 x+b_2$**（以交点横坐标 $x_0$ 为界看“哪条线在上方”，无需硬求解析式） |

> **八上路由统计**：19 节同步课对应 **19 个专属四阶解题教练路由**（`math_ch01..05_*`，含 5 节 `★` 硬门禁），另配 **9 项章末江苏高频拉分模型与跨学科压轴专题**（`MODEL-M01..M08` + `PRJ-M01`，详见 [MATH_G8A_CAPSTONE_MODELS.md](MATH_G8A_CAPSTONE_MODELS.md)），覆盖全部 **24 项八上核心迷思标签**。

---

## 3. 八年级下册（G8B，6 章 · 23 节）全册蓝图规划

八下预留完整章目、C++ 求解器接口与迷思标签枚举位，待 G8A 封板验收后按同标准进入 Phase 3 全栈开发：

| 八下模块（2024/2026 春新版苏科版体系） | 规划节次（23 节） | 对应 C++ 求解器与硬门禁（★）候选 | 规划迷思数 |
| :--- | :--- | :--- | :---: |
| **统计模块：数据的收集、整理、描述** | 普查与抽样调查；统计表与统计图的选用；频数与频率；频数分布表和频数分布直方图（4 节） | `StatsProbEngine`（样本容量 vs 总体区分；扇形图圆心角与条形/直方图补全联动；组距与边界“上限不在内”） | 2 项 |
| **概率模块：认识概率** | 确定事件与随机事件；可能性的大小；频率与概率（3 节） | `StatsProbEngine`（大数定律频率稳定值估计概率 vs 少量试验波动迷思） | 1 项 |
| **几何模块：中心对称图形——平行四边形** | 图形的旋转；中心对称与中心对称图形；平行四边形；★ 矩形、菱形、正方形；三角形的中位线（5 节） | `ParallelogramEngine`（★ 特殊平行四边形判定条件错配如“对角线垂直即菱形”忽略平行四边形前提；旋转全等手拉手进阶；中位线构造辅助线） | 4 项 |
| **代数模块一：分式** | 分式；分式的基本性质；分式的加减；分式的乘除；★ 分式方程（5 节） | `FractionEqEngine`（分式值为 0 忽略分母 $\neq 0$；通分去分母混淆导致丢分母；★ 分式方程去分母漏乘整式项、**增根检验与“含参分式方程无解=整式方程无解或有增根”双分支**） | 4 项 |
| **函数模块：反比例函数** | 反比例函数；★ 反比例函数的图象与性质；用反比例函数解决问题（3 节） | `InverseFuncEngine`（★ $k<0$ 时**必须强调“在每个象限内”** $y$ 随 $x$ 增大而增大——跨象限直接比大小反例；$|k|$ 面积不变量模型；一次函数与反比例函数交点不等式四区间判读） | 3 项 |
| **代数模块二：二次根式** | ★ 二次根式；二次根式的乘除；二次根式的加减（3 节） | `RadicalEngine`（★ 被开方数隐含符号与 $\sqrt{a^2}=|a|$ 含参化简如 $a\sqrt{-1/a}$；最简二次根式分母有理化与同类二次根式合并） | 2 项 |

---

## 4. 混合双层确定性数学核与 `MathSnapshot` v1.0

### 4.1 目录与接口边界（`src/math_core/`）

```text
src/math_core/
├── include/enjoyclass/math/
│   ├── MathSnapshot.hpp             # 统一快照契约（题目四阶状态 + 几何/代数真值 + 配图图层 + 诊断码）
│   ├── IMathCoachEngine.hpp         # 零 RTTI 教练台接口（Reset / DispatchAction / Snapshot）
│   ├── ProblemStepStateMachine.hpp  # 四阶拆解状态机（Decode -> Strategy -> StepSolve -> Transfer）
│   ├── GeometryProofValidator.hpp   # 全等公理校验、顶点字母严格对应核验、三边不等式与分类完备性检查
│   ├── AlgebraicEquivChecker.hpp    # 分数/根式/一次函数解析式规范化等价与无序多解集匹配（零外部 CAS 依赖）
│   ├── MathMisconceptionEngine.hpp  # 初二 40 项数学迷思五态机（G8A 24 项 + G8B 16 项）
│   ├── MathTutorGuardrail.hpp       # 四重数学护栏（防抄答案/严锁进度防超纲/真值多解核验/数学严谨性拦截）
│   ├── TriangleProofEngine.hpp      # G8A Ch1: 三角形三边与高、全等判定/SSA反例、中垂线角平分线、等腰分类
│   ├── RealNumberEngine.hpp         # G8A Ch2: 平方根/算术平方根、立方根、无理数夹逼、近似值精确度区间
│   ├── PythagorasFoldEngine.hpp     # G8A Ch3: 弦图割补、未定斜边双解、逆定理、折叠方程与立体展开最值
│   ├── CoordTransformEngine.hpp     # G8A Ch4: 象限与轴距离、对称/平移坐标变换、格点割补与铅锤面积
│   ├── LinearFunctionEngine.hpp     # G8A Ch5: 定义域、k≠0含参、图像平移、分段函数建模、交点与不等式区间
│   ├── MathCoachSessionManager.hpp  # 会话路由、学情持久化桥接与 L1/L2 导学协同
│   └── EnjoyClassMathCApi.h         # 独立 C ABI（供 RealScript MathCoreClient 绑定）
└── src/
```

### 4.2 `MathSnapshot` v1.0 核心字段契约

- **会话与认知锁 (`sessionMeta`)**：`coachId`、`conceptId`、`chapter`（`1..5`）、`unlockStage`（`1..5`，决定当前允许引用的定理白名单）、`isHardGate`（布尔）、`hardGateCleared`（布尔）。
- **四阶解题进度 (`stepProgress`)**：
  - `currentStage`：`1 = ConditionDecode`（审题译码）、`2 = StrategySelect`（破题/辅助线/分类策略）、`3 = StepReasoning`（核心推理步/多解补全）、`4 = CompletedReview`（复盘与变式放行）；
  - `decodedClues`：已解锁的题干条件→隐含性质映射对列表；
  - `selectedStrategyId` 与 `counterExampleState`（`none` / `ssa_ambiguous_swing` / `triangle_ineq_fail` / `obtuse_altitude_outside` / `oblique_not_perp` / `missing_case_branch` / `k_zero_degenerate` / `wrong_ineq_side`）；
  - `filledSlots` 与 `missingCases`：记录学生已提交的推理槽/答案集及尚未覆盖的分类分支数（只提示“尚缺 1 种分类情况”，不直接泄露缺值）。
- **确定性数学真值 (`mathTruth`)**：
  - `geometryTruth`：标准全等对应序列（如 `ABC->DEF`，同时兼容同构循环置换 `BCA->EFD` 但拦截错位 `ABC->EDF`）、有效辅助线 ID、关键线段长度/角度精确值（有理数 `p/q` 或最简根式 `a + b*sqrt(c)` 精确结构 + 浮点近似值）；
  - `algebraTruth`：标准解析式系数 `(k, b)`、分段定义域区间、精确多解集合 `expectedSolutions`、被淘汰废解及淘汰原因（如 `3,3,7 -> violates 3+3>7`）。
- **动态矢量配图状态 (`diagramState`)**：
  - `baseFigureId`、`activeLayerFlags`（`clueHighlight` / `auxLineReveal` / `deadEndCounterExample` / `multiCasePoseA` / `multiCasePoseB`）、`poseParam`（`0.0..1.0`，驱动圆规摆臂、翻折角度或动点滑块）、`highlightedElements`（供 UI 与 AI `diagramHighlights` 同步闪烁点/边/角/直线）。

---

## 5. 知识图谱（`core_graph_math_g8a.json`）与「数—理—化」双向软联动

八上 19 个核心概念节点构成无环有向图（DAG），通过 `physicsLinks` 与 `chemLinks` 精确反向锚定仓库中物理（`core_graph_g8a/g8b.json`）与化学（`core_graph_chem_g9a.json`）已落地的 `mathLinks` 节点：

| 八上数学章节与节点 (`conceptId`) | 双向对齐既有 `mathLinks` ID | 关联物理 / 化学节点 (`physicsLinkId` / `chemLinkId`) | 跨学科融合题型与教学落点 |
| :--- | :--- | :--- | :--- |
| **1.1 / 1.4** `math_tri_seg_angle`, `math_tri_bisectors` | `math_complementary_angle`<br>`math_symmetry_visual_angle` | `phy_opt_reflection`（八上 2.4 光的反射）<br>`phy_opt_plane_mirror`（八上 2.3 平面镜） | 法线垂直镜面互余角推导；**平面镜成像对称性与反射最短光路（将军饮马物理原型）** |
| **2.4** `math_real_approx` | `math_scientific_notation`<br>`math_fraction_error_dir` | `phy_prop_mass` / `phy_atom_molecule`（八下 6.1/10.1）<br>`chem_intro_method`（九上 1.3 量筒读数） | 较大数科学记数法精确度、测量估读有效位数与读数误差边界区间 |
| **3.1 / 3.3** `math_pyth_theorem`, `math_pyth_application` | `math_ratio_svt`<br>`math_vector_angle_decomp` | `phy_sound_propagation`（八上 1.1/1.4 超声回声）<br>`phy_force_gravity`（八下 7.2 斜面几何） | 声呐/雷达斜向测距勾股建模（$s = vt/2$ 作斜边）；斜面倾角与直角三角形高/斜边几何关系 |
| **4.1 / 5.3** `math_coord_point`, `math_func_linear_graph` | `math_coord_slope`<br>`math_linear_slope_density`<br>`math_hooke_linear` | `phy_motion_st_vt_graph`（八上 5.3 运动图像）<br>`phy_prop_density`（八下 6.2 密度 `m–V`）<br>`phy_force_elastic`（八下 7.1 弹簧弹力） | 过原点正比例图像斜率（`v = s/t`, `ρ = m/V`）与带初值一次函数（弹簧总长 $L = kF + L_0$）辨析 |
| **5.4** `math_func_linear_model` | `math_piecewise_plateau`<br>`math_piecewise_friction`<br>`math_buoyancy_piecewise`<br>`math_curve_slope_plateau` | `phy_phase_melting`（八上 4.3 熔化平台）<br>`phy_motion_avg_speed`（八上 5.2 双车行程）<br>`phy_force_friction` / `phy_buoy_archimedes`（八下 7.3/9.4）<br>`chem_o2_prep`（九上 2.3 催化产气平台） | **双车分段行程 `s-t` 折线图**（含中途停留水平平台段斜率 `= 0`）、摄氏-华氏温度计线性换算、分段平台拐点意义 |

*(注：八下 `FractionEqEngine` 与 `InverseFuncEngine` 将继续对齐 `phy_prop_density_app` 的 `math_fraction_error_dir`、`phy_pres_solid` 的 `math_pressure_ratio` $p=F/S$ 反比例模型及化学九下溶解度质量分数 $w = S/(100+S)$。)*

---

## 6. 江苏跨版本映射表（2024 人教版·南通适用 & 2013 苏科版兼容）

由于 2024 新版苏科版与 2024 新版人教版（南通市使用）在七下、八上、八下之间存在跨学期错位，`editions/renjiao_2024_math_g8a.json` 按统一 `conceptId` 进行精准映射：

| 2024 新课标人教版章节（南通适用） | 所在册次 | 映射至本库 `conceptId` / 跨册衔接说明 |
| :--- | :---: | :--- |
| **第十三章《三角形》**（13.1–13.3 概念、线段、内外角） | 人教八上 | `math_tri_seg_angle`（完全同步对应苏科八上 1.1） |
| **第十四章《全等三角形》**（14.1–14.3 性质、判定、角平分线） | 人教八上 | `math_tri_congruent_prop`, `math_tri_congruent_crit`, `math_tri_bisectors`（角平分线部分） |
| **第十五章《轴对称》**（15.1–15.3 轴对称、等腰三角形、最短路径） | 人教八上 | `math_tri_bisectors`（中垂线与最短路径 `MODEL-M03`）, `math_tri_isosceles`, `math_coord_transform`（轴对称坐标） |
| *第八章《实数》、第九章《平面直角坐标系》* | *人教七下* | `math_real_sqrt`, `math_real_cbrt`, `math_real_set`, `math_real_approx`, `math_coord_point`, `math_coord_transform`（南通学生作八上建系前置复习与压轴巩固） |
| *勾股定理、一次函数* | *人教八下* | `math_pyth_theorem`, `math_pyth_converse`, `math_pyth_application`, `math_func_*`（南通模式自动挂载至八下视图，同时支持八上提前培优访问） |
| *第十六章《整式的乘法》、第十七章《因式分解》* | *人教八上* | *苏科版已于七下第 7–8 章完成；不纳入苏科 G8A，预留至 G7B 图谱节点* |
| *第十八章《分式》* | *人教八上* | *对应苏科版八下（G8B）《分式》`FractionEqEngine`，待 G8B 合龙后向南通八上视图双向开放* |

> **2013 经典苏科版兼容说明**：旧版八上独立的第 2 章《轴对称图形》中的核心考点（2.4 线段、角的轴对称性，2.5 等腰三角形的轴对称性，折纸与最短路径）均已 100% 收录于本基线的 `1.4`、`1.5`、`4.2` 及 `MODEL-M03`，教辅检索标签保持向下兼容。

---

## 7. 变式迁移题库、验证与发布门禁

- **八上迁移题库（5 个 JSON 文件）**：
  - `math_ch1_triangle.json`（≥ 27 题，覆盖 9 项几何迷思 × ≥ 3 题/项）
  - `math_ch2_real.json`（≥ 15 题，覆盖 5 项实数迷思 × ≥ 3 题/项）
  - `math_ch3_pythagoras.json`（≥ 9 题，覆盖 3 项勾股迷思 × ≥ 3 题/项）
  - `math_ch4_coord.json`（≥ 6 题，覆盖 2 项坐标迷思 × ≥ 3 题/项）
  - `math_ch5_linear_func.json`（≥ 15 题，覆盖 5 项函数迷思 × ≥ 3 题/项）
  - 全册合计 **≥ 72 道同构变式迁移题**（24 项迷思 × ≥ 3 题/项，每题唯一 `pass` 选项，干扰项精确绑定 `misconceptionTag` 及可选 `physicsLinkId` / `chemLinkId`）。
- **自动化校验与测试矩阵**：
  - `tests/validate_math_curriculum_g8a.py`：校验 19 节 DAG 无环、24 项 C++ 迷思枚举 ↔ `MathMisconceptionBook.rs` ↔ `tutor_rules_math_g8a.json` ↔ `transfer/math_ch1..5*.json` ↔ `MathFallLesson.rs` ↔ `editions/suke_2024_math_g8a.json` & `renjiao_2024_math_g8a.json` 100% 闭环一致。
  - C++ 单测（7 组）：`enjoyclass_math_validator_tests`（几何字母对应与代数等价核验）、`enjoyclass_math_triangle_tests`、`enjoyclass_math_real_tests`、`enjoyclass_math_pythagoras_tests`、`enjoyclass_math_coord_linear_tests`、`enjoyclass_math_guardrail_tests`（重点测试防超纲拦截与多解核验）、`enjoyclass_math_c_api_tests`。
  - Studio 无头验收：`tests/studio_math_g8a_lessons.py`、`tests/studio_math_g8a_coach.py`、`tests/studio_math_g8a_evidence.py`（验证四阶拆解链、配图死胡同反例图层、5 节硬门禁与 `enjoyclass-math-g8a-v1` 重启续学）。
- **状态统计口径**：发布前分别核对「已设计 / 已配置 / 可运行 / 已验收」。
