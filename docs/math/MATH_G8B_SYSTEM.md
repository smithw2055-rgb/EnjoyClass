# EnjoyClass 八年级下册初中数学（G8B，第 6–11 章 · 23 节）设计规格 v1

2026-12-28 ｜ 2024/2026 春新版苏科版八下（6 章 · 23 节 + 4 节硬门禁 `★` + 16 项迷思 + 48 道迁移题 + 6 项压轴专题）｜ 同步附 2024 新版人教版映射

> 本文档承接 [MATH_G8_SYSTEM.md](MATH_G8_SYSTEM.md) 与 [MATH_MISCONCEPTION_CATALOG.md](MATH_MISCONCEPTION_CATALOG.md)，作为八年级下册（G8B）C++17 确定性数学内核（5 大求解器）、`Aero.Math.Kit` 前端渲染器及顶栏「**八上 | 切八下**」全栈合龙的唯一设计基线。

---

## 1. 核心架构约定

1. **全学年共存与存档隔离**：与八上共享 `enjoyclass_math_core` 与 `Aero.Math.Kit`；在数学同步课左侧顶栏提供「**八上 | 切八下**」一键切换；八下独立存档键 `enjoyclass-math-g8b-v1`（`math-g8b-study-v1.txt` / `ENJOYCLASS_STUDY_FILE_MATH_G8B`），首页 [SubjectPortalCanvas.rs](../../packages/Aero.Physics.Kit/src/SubjectPortalCanvas.rs) 实时展示「八上 X/19 节」与「八下 Y/23 节」双实心进度条及初二全学年合计百分比（共 **42 节**）。
2. **全学年 40 项迷思闭环**：`MathMisconceptionTag` 保持八上 24 项顺序不变，激活八下 16 项（索引 `24..39`，`Count = 40`），完整接入五态机、`tutor_rules_math_g8b.json` 与 `transfer/math_ch6..11*.json`（**48 道**同构变式迁移题，初二全学年共 **120 道**迁移题）。
3. **五大八下确定性 C++17 求解器（扩展 `enjoyclass_math_core` 至 51 个 `coachId`）**：
   - `StatsProbEngine`（Ch6 统计 4 节 + Ch7 概率 3 节：样本 vs 样本容量纯数字校验、直方图上限不在内与扇形/频数联动、大数定律频率收敛 vs 赌徒谬误）
   - `ParallelogramEngine`（Ch8 中心对称与平行四边形 5 节，含 `★ 8.4` 硬门禁：旋转中心射线角核验、等腰梯形反例证伪伪平行四边形判定、普通筝形/等腰梯形证伪缺前提的矩形/菱形误判、中位线双中点半长平行构造）
   - `FractionEqEngine`（Ch9 分式 5 节，含 `★ 9.5` 硬门禁：分式值为 0 检验分母 $\neq 0$、通分保值 vs 解方程去分母隔离墙、去分母整式项漏乘拦截、增根代入分母 $\div 0$ 警报、**含参分式方程无解双分支 = 整式方程无解或产生增根**）
   - `InverseFuncEngine`（Ch10 反比例函数 3 节，含 `★ 10.2` 硬门禁：$k<0$ 跨象限直接比大小反例、矩形面积 $|k|$ vs 三角形面积 $\frac{1}{2}|k|$ 象限符号锁、**一次函数与反比例函数交点含 $y$ 轴 $x=0$ 四区间不等式判读**）
   - `RadicalEngine`（Ch11 二次根式 3 节，含 `★ 11.1` 硬门禁：隐含定义域符号探测 $a\sqrt{-1/a}=-\sqrt{-a}$、最简二次根式分母有理化、非同类二次根式 $\sqrt{2}+\sqrt{3}\neq\sqrt{5}$ 长度反证）

---

## 2. 八年级下册 6 章 23 节课程结构与 4 节硬门禁（★）

| 章 / 节 | 教材标题（新版苏科版） | `conceptId` | 教练台路由 (`coachId`) | `Stage` | 靶向迷思标签（16 项） | 跨学科联动与反例核心 |
| :--- | :--- | :--- | :--- | :---: | :--- | :--- |
| **6.1** | 普查与抽样调查 | `math_stat_survey` | `math_ch06_stat_survey` | 6 | `M_MATH_STAT_SAMPLE_SIZE` | 总体/个体/样本/样本容量（纯数字无单位）四卡解构 |
| **6.2** | 统计表、统计图的选用 | `math_stat_charts` | `math_ch06_stat_charts` | 6 | — | 扇形百分比、条形频数、折线趋势三图选型 |
| **6.3** | 频数和频率 | `math_stat_freq` | `math_ch06_stat_freq` | 6 | — | 各组频率之和 $= 1$ 与总数 $n = \text{频数}/\text{频率}$ |
| **6.4** | 频数分布表和频数分布直方图 | `math_stat_hist` | `math_ch06_stat_hist` | 6 | `M_MATH_STAT_HIST_BOUND` | 组距分组“含左不含右（上限不在内）”与双图联动补全 |
| **7.1** | 确定事件与随机事件 | `math_prob_events` | `math_ch07_prob_events` | 7 | — | 必然事件($1$)/不可能事件($0$)/随机事件($0<P<1$)分类 |
| **7.2** | 可能性的大小 | `math_prob_chance` | `math_ch07_prob_chance` | 7 | — | 几何面积型与等可能抽球可能性排序 |
| **7.3** | 频率与概率 | `math_prob_freq` | `math_ch07_prob_freq` | 7 | `M_MATH_PROB_SMALL_TRIAL` | 大数定律 $5000$ 次收敛 vs 少量试验波动（破赌徒谬误） |
| **8.1** | 图形的旋转 | `math_para_rotation` | `math_ch08_rotation` | 8 | `M_MATH_ROT_ANGLE_MISIDENT` | 旋转角 = 对应点与旋转中心连线夹角（非缝隙角） |
| **8.2** | 中心对称与中心对称图形 | `math_para_central_sym` | `math_ch08_central_sym` | 8 | — | 轴对称 vs 中心对称辨析与对称中心中点坐标 |
| **8.3** | 平行四边形 | `math_para_parallelogram` | `math_ch08_parallelogram` | 8 | `M_MATH_PARA_DIAG_CRIT` | 等腰梯形摆臂证伪“一组对边平行另一组对边相等” |
| **8.4 ★** | 矩形、菱形、正方形 | `math_para_special` | `math_ch08_special_quad` | 8 | `M_MATH_RECT_RHOMB_PREM` | **硬门禁**：普通筝形/等腰梯形证伪缺“平行四边形”前提的对角线误判 |
| **8.5** | 三角形的中位线 | `math_para_midline` | `math_ch08_midline` | 8 | `M_MATH_MIDLINE_AUX_MISS` | 双中点连中位线（位置平行+数量一半）与中点四边形 |
| **9.1** | 分式 | `math_frac_concept` | `math_ch09_frac_zero` | 9 | `M_MATH_FRAC_ZERO_DENOM` | 分式有意义($B\neq 0$)与分式值为 $0$（$A=0$ 且 $B\neq 0$） |
| **9.2** | 分式的基本性质 | `math_frac_prop` | `math_ch09_frac_prop` | 9 | — | 约分最简分式、通分最简公分母与符号法则 |
| **9.3** | 分式的加减 | `math_frac_add_sub` | `math_ch09_frac_add_sub` | 9 | `M_MATH_FRAC_DROP_DENOM` | 通分保值 vs 方程去分母红墙隔离（禁丢分母） |
| **9.4** | 分式的乘除 | `math_frac_mul_div` | `math_ch09_frac_mul_div` | 9 | — | 先因式分解再约分化简求值（避开使原分母为 $0$ 的代值） |
| **9.5 ★** | 分式方程 | `math_frac_equation` | `math_ch09_frac_eq` | 9 | `M_MATH_FRAC_EQ_EXTRANEOUS`, `M_MATH_FRAC_EQ_NO_SOL_2CASE` | **硬门禁**：漏乘整式项拦截、增根 $\div 0$ 检验、**含参无解双分支**；联动 `phy_prop_density_app` / `chem_sol_solubility` |
| **10.1** | 反比例函数 | `math_inv_concept` | `math_ch10_inv_def` | 10 | — | $y=k/x$ ($k\neq 0$)、$xy=k$、$y=kx^{-1}$ 三形态与物理 $p=F/S$ (`phy_pres_solid`) |
| **10.2 ★** | 反比例函数的图象与性质 | `math_inv_graph` | `math_ch10_inv_graph` | 10 | `M_MATH_INV_CROSS_QUAD_MONO`, `M_MATH_INV_K_AREA_HALF`, `M_MATH_INV_LIN_4INTERVALS` | **硬门禁**：$k<0$ 跨象限比大小反例；$|k|$ 矩形 vs $\frac{1}{2}|k|$ 三角形；一次与反比例**四区间不等式含 $x=0$ 分界** |
| **10.3** | 用反比例函数解决问题 | `math_inv_model` | `math_ch10_inv_model` | 10 | — | 压强 $p=F/S$、杠杆与电学反比例实际建模 |
| **11.1 ★** | 二次根式 | `math_rad_concept` | `math_ch11_rad_def` | 11 | `M_MATH_RAD_HIDDEN_SIGN` | **硬门禁**：$\sqrt{a}\ge 0$ 双非负与隐含符号化简 $a\sqrt{-1/a} = -\sqrt{-a}$ |
| **11.2** | 二次根式的乘除 | `math_rad_mul_div` | `math_ch11_rad_mul_div` | 11 | — | $\sqrt{ab}=\sqrt{a}\sqrt{b}$ 非负条件与分母有理化最简根式 |
| **11.3** | 二次根式的加减 | `math_rad_add_sub` | `math_ch11_rad_add_sub` | 11 | `M_MATH_RAD_ADD_UNDER_ROOT` | 尺规线段长度证伪 $\sqrt{2}+\sqrt{3}=\sqrt{5}$；先化最简再合并同类二次根式 |

---

## 3. 6 项八下江苏高频压轴专题（`MODEL-M09..M14`）

| 专题编号 | 专题名称 | 所属模块 | 江苏考场满分线核心通法 |
| :--- | :--- | :---: | :--- |
| **MODEL-M09** | 统计双图联动补全与频率估计概率综合 | Ch6–Ch7 | 扇形百分比 $\leftrightarrow$ 总人数 $n$ $\leftrightarrow$ 直方图频数补全 + 样本估总体 |
| **MODEL-M10** | 特殊平行四边形动点最值与中点四边形 | Ch8 | 菱形/正方形对称将军饮马 + 对角线决定中点四边形形状（垂直得矩形、相等得菱形） |
| **MODEL-M11** | 含参分式方程无解/正数解双分支压轴 | Ch9 | 分支 A：去分母整式方程系数为 $0$ 无解；分支 B：整式有解但命中分母零点（增根） |
| **MODEL-M12** | 反比例 $|k|$ 面积不变量与矩形双曲交点 | Ch10 | 过双曲线一点作两轴垂线围成矩形 $|k|$ 与直角三角形 $\frac{1}{2}|k|$；平行转化等积变形 |
| **MODEL-M13** | 一次函数与反比例函数交点四区间不等式 | Ch10 | 双交点 $x_A, x_B$ + $y$ 轴渐近线 $x=0$ 切出 4 个区间，精准输出两段不连续解集 |
| **MODEL-M14** | 含参二次根式隐含符号化简与配方法求值 | Ch11 | 先定隐含定义域符号再移因式入根号；分母有理化与整体代换 $x+\frac{1}{x}$ 求值 |

---

## 4. 2024 新版人教版映射（南通市适用 `editions/renjiao_2024_math_g8b.json`）

| 2024 人教版对应章节 | 映射至本库 G8B `conceptId` |
| :--- | :--- |
| 八下第十六章《二次根式》 | `math_rad_concept`, `math_rad_mul_div`, `math_rad_add_sub` |
| 八下第十八章《平行四边形》 | `math_para_parallelogram`, `math_para_special`, `math_para_midline` |
| 八下第二十章《数据的分析》/ 七下《数据的收集整理与描述》 | `math_stat_survey`, `math_stat_charts`, `math_stat_freq`, `math_stat_hist` |
| 八上第十八章《分式》（跨册双向开放） | `math_frac_concept`, `math_frac_prop`, `math_frac_add_sub`, `math_frac_mul_div`, `math_frac_equation` |
| 九上第二十三章《旋转》、第二十五章《概率初步》 | `math_para_rotation`, `math_para_central_sym`, `math_prob_events`, `math_prob_chance`, `math_prob_freq` |
| 九下第二十六章《反比例函数》 | `math_inv_concept`, `math_inv_graph`, `math_inv_model` |
