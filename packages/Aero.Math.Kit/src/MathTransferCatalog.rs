module Aero.Math.Kit;

// Rotating isomorphic transfer quiz bank aligned with transfer/math_ch1..11*.json
// covering all 40 Grade-8 Math misconception tags (24 G8A + 16 G8B, 2 distinct items per tag = 80 items).
// Feeds PanelTransferModal to drive dual-gate misconception resolution (visual check + 2 consecutive passes).
public class MathTransferCatalog
{
    public static MathTransferItem NextItem(string tagId, string excludeId)
    {
        MathTransferItem a = PairA(tagId);
        MathTransferItem b = PairB(tagId);
        if (excludeId != "" && a.Id == excludeId) { return b; }
        return a;
    }

    private static MathTransferItem PairA(string tag)
    {
        // G8A Ch1 (9 tags)
        if (tag == "M_MATH_TRI_INEQ_IGNORE") { return new MathTransferItem("M1_INEQ_A", tag, "下列各组三根木棒中，能首尾顺次相接围成三角形的是？", "A. 4 cm、6 cm、10 cm", "B. 5 cm、8 cm、12 cm", "C. 2 cm、3 cm、6 cm", 1, "5+8=13 > 12 严格满足两短边之和大于最长边；4+6=10 摊平不闭合。", ""); }
        if (tag == "M_MATH_TRI_ALTITUDE_OUT") { return new MathTransferItem("M1_ALT_A", tag, "等腰三角形一腰上的高与另一腰的夹角为 30°，则该等腰三角形顶角度数为？", "A. 60°", "B. 60° 或 120°", "C. 30° 或 150°", 1, "锐角等腰高在形内得顶角 60°；钝角等腰高在形外延长线得顶角 120°！", ""); }
        if (tag == "M_MATH_CONG_VERTEX_ORDER") { return new MathTransferItem("M1_VTX_A", tag, "已知 △ABC 与 △DEF 全等（未用 ≌ 锁顺序），AB=4, BC=6, AC=5，若 DE=4，则 EF 长可能为？", "A. 只能是 6", "B. 6 或 5", "C. 4 或 6", 1, "未用 ≌ 符号时，D、E 可对应 A、B 或 B、A，故 EF 可对应 BC=6 或 AC=5。", ""); }
        if (tag == "M_MATH_CONG_SSA_AAA") { return new MathTransferItem("M1_SSA_A", tag, "固定 ∠B=35° 与 AB=6，以 A 为圆心画弧交射线 BC 于 C1、C2 两点，此图最直接反驳哪种伪判定？", "A. SSA（边边角）", "B. SAS（边角边）", "C. AAS（角角边）", 0, "△ABC1 与 △ABC2 满足两边及非夹角相等（SSA）却一钝一锐不全等。", ""); }
        if (tag == "M_MATH_CONG_HL_NON_RIGHT") { return new MathTransferItem("M1_HL_A", tag, "使用 HL 定理判定两个三角形全等之前，必须先在证明步骤中写明什么前提？", "A. 两三角形均为等腰三角形", "B. 两三角形均为直角三角形（明确 90° 并写 Rt△）", "C. 两三角形周长相等", 1, "HL 仅对直角三角形成立，缺 90° 声明在江苏考场必扣步骤分。", ""); }
        if (tag == "M_MATH_BISECTOR_NO_PERP") { return new MathTransferItem("M1_BISP_A", tag, "点 P 在 ∠AOB 平分线上，PD ⊥ OA 且 PD = 5，E 为 OB 上任意一点，则 PE 满足？", "A. PE = 5", "B. PE ≥ 5（仅垂足处取等）", "C. PE ≤ 5", 1, "角平分线上点到两边“垂线段距离”相等，其余斜线段均严格长于垂线段。", "phy_opt_reflection"); }
        if (tag == "M_MATH_SHORTEST_PATH_SAME") { return new MathTransferItem("M1_PATH_A", tag, "∠MON=30° 内有定点 P（OP=6），在 OM、ON 上取动点 A、B 使 △PAB 周长最小，最小周长为？", "A. 6", "B. 12", "C. 6√3", 0, "作 P 关于 OM、ON 对称点 P1、P2，∠P1OP2=60° 且 OP1=OP2=6 构等边三角形得 P1P2=6。", "phy_opt_plane_mirror"); }
        if (tag == "M_MATH_ISO_CASE_OMIT") { return new MathTransferItem("M1_ISO_A", tag, "等腰三角形两边长分别为 4 和 9，则该等腰三角形的周长是？", "A. 17 或 22", "B. 22", "C. 17", 1, "若 4 为腰则 4+4=8 < 9 不闭合须舍去；仅 9 为腰（9,9,4）合法，周长 22。", ""); }
        if (tag == "M_MATH_ISO_3LINES_NON_APEX") { return new MathTransferItem("M1_3L_A", tag, "在非等边等腰 △ABC（AB=AC）中，“三线合一”适用于哪条边上的线段？", "A. 仅底边 BC 上的高、中线与顶角 A 的平分线", "B. 三条边上全都重合", "C. 仅腰 AB 上成立", 0, "非等边等腰三角形腰上的高、中线、角平分线互不重合。", ""); }

        // G8A Ch2 (5 tags)
        if (tag == "M_MATH_SQRT_ARITH_CONFUSE") { return new MathTransferItem("M2_SQRT_A", tag, "√81 的平方根是？", "A. ±9", "B. ±3", "C. 3", 1, "双层拆盒：第一步 √81 = 9；第二步 9 的平方根是 ±3！", ""); }
        if (tag == "M_MATH_SQRT_SQUARE_ABS") { return new MathTransferItem("M2_ABS_A", tag, "当 x < 2 时，化简 √((x - 2)²) 的结果是？", "A. x - 2", "B. 2 - x", "C. ±(x - 2)", 1, "√(a²)=|a| 恒非负，因 x < 2 故 x-2 < 0，脱绝对值得 -(x-2) = 2 - x。", ""); }
        if (tag == "M_MATH_CBRT_SIGN_CONFUSE") { return new MathTransferItem("M2_CBRT_A", tag, "计算 ∛(-64) + √((-4)²) 的结果为？", "A. 0", "B. -8", "C. ±8", 0, "∛(-64) = -4（唯一保号），√((-4)²) = |-4| = 4，相加得 0。", ""); }
        if (tag == "M_MATH_IRRATIONAL_FRAC_PI") { return new MathTransferItem("M2_IRR_A", tag, "在 -22/7、π/2、√16、0.1010010001… 中，无理数有几个？", "A. 1 个", "B. 2 个（π/2 与构造无限不循环小数）", "C. 3 个", 1, "-22/7 是真分数，√16=4 是整数，均为有理数。", ""); }
        if (tag == "M_MATH_APPROX_TRAILING_ZERO") { return new MathTransferItem("M2_APP_A", tag, "近似数 2.40 万精确到哪一位？", "A. 百分位", "B. 百位", "C. 千位", 1, "2.40 万 = 24000，末位有效数字 0 落在原数的百位格。", "chem_intro_method"); }

        // G8A Ch3 (3 tags)
        if (tag == "M_MATH_PYTH_HYPOT_ASSUME") { return new MathTransferItem("M3_HYP_A", tag, "直角三角形两边长为 5 和 12，则第三边长的精确值是？", "A. 13", "B. 13 或 √119", "C. √119", 1, "未指明斜边：12 作直角边得 13；12 作斜边得 √(12²-5²) = √119。", ""); }
        if (tag == "M_MATH_PYTH_MAX_SIDE_CHECK") { return new MathTransferItem("M3_MAX_A", tag, "△ABC 三边满足 BC=8, AC=15, AB=17，则哪个角是 90° 直角？", "A. ∠A", "B. ∠B", "C. ∠C", 2, "先定最大边 AB=17，验 8²+15²=289=17²，最大边正对顶点 C。", ""); }
        if (tag == "M_MATH_PYTH_FOLD_EQ_MISS") { return new MathTransferItem("M3_FLD_A", tag, "矩形 ABCD（AB=4, BC=8）沿 EF 折叠使 C 与 A 重合，设 BE=x，则在 Rt△ABE 中方程为？", "A. 4² + x² = (8 - x)²", "B. 4² + 8² = x²", "C. x² + (8-x)² = 4²", 0, "折叠搬运得 AE = CE = 8 - x，在 Rt△ABE 列 4² + x² = (8 - x)² 解得 x=3。", "phy_sound_propagation"); }

        // G8A Ch4 (2 tags)
        if (tag == "M_MATH_COORD_AXIS_DIST_SWAP") { return new MathTransferItem("M4_DST_A", tag, "点 P 在第二象限，到 x 轴距离为 3、到 y 轴距离为 5，则点 P 坐标为？", "A. (-3, 5)", "B. (-5, 3)", "C. (5, -3)", 1, "第二象限横负纵正，到 x 轴距离=|y|=3，到 y 轴距离=|x|=5 ⇒ (-5, 3)。", ""); }
        if (tag == "M_MATH_COORD_SYM_SHIFT_SIGN") { return new MathTransferItem("M4_SYM_A", tag, "点 M(-2, 5) 关于 y 轴对称的点 M' 坐标为？", "A. (2, 5)", "B. (-2, -5)", "C. (2, -5)", 0, "关于哪轴对称哪轴坐标不变：关于 y 轴对称纵不变横相反得 (2, 5)。", "phy_opt_plane_mirror"); }

        // G8A Ch5 (5 tags)
        if (tag == "M_MATH_FUNC_MULTI_Y_DOMAIN") { return new MathTransferItem("M5_DOM_A", tag, "函数 y = √(x - 1) / (x - 3) 的自变量 x 取值范围是？", "A. x ≥ 1", "B. x ≥ 1 且 x ≠ 3", "C. x > 1 且 x ≠ 3", 1, "偶次根式 x-1 ≥ 0（含等号），分母 x-3 ≠ 0（挖空 3）。", ""); }
        if (tag == "M_MATH_LINEAR_K_ZERO_MISS") { return new MathTransferItem("M5_KZ_A", tag, "若 y = (k - 1)x^(k²) + 2 是关于 x 的一次函数，则 k = ？", "A. ±1", "B. -1", "C. 1", 1, "k²=1 得 ±1，且一次项系数 k-1 ≠ 0 淘汰 1，唯一解 k=-1。", ""); }
        if (tag == "M_MATH_LINEAR_KB_SHIFT_RULE") { return new MathTransferItem("M5_SH_A", tag, "直线 y = 3x - 1 向左平移 2 个单位后解析式为？", "A. y = 3x + 1", "B. y = 3x + 5", "C. y = 3x - 7", 1, "左右平移写进括号内左加右减：y = 3(x + 2) - 1 = 3x + 5。", "phy_motion_st_vt_graph"); }
        if (tag == "M_MATH_PIECEWISE_SLOPE_ORIGIN") { return new MathTransferItem("M5_PW_A", tag, "失准温度计冰水(0℃)示数 4℃，沸水(100℃)示数 94℃，示数与真实温度相等的不动点为？", "A. 40℃", "B. 50℃", "C. 36℃", 0, "建 T_真=(10/9)T_示-40/9，令 T_真=T_示 解得 40℃。", "phy_phase_melting"); }
        if (tag == "M_MATH_INEQ_GRAPH_ABOVE_X") { return new MathTransferItem("M5_INQ_A", tag, "直线 y=-3/4x+3 交两轴于 A(4,0), B(0,3)，在 x 轴用“两圆一线”找等腰 △PAB 顶点 P 共有几个？", "A. 2 个", "B. 4 个", "C. 3 个", 1, "圆 A 得 (-1,0),(9,0)，圆 B 得 (-4,0) 舍重合 A，中垂线得 (7/8,0)，共 4 解！", ""); }

        // G8B Ch6-11 (16 tags)
        if (tag == "M_MATH_STAT_SAMPLE_SIZE") { return new MathTransferItem("M6_CAP_A", tag, "抽查 500 户家庭年用电量以估计全市情况，样本容量是？", "A. 500 户家庭", "B. 500", "C. 全市家庭", 1, "样本容量是纯数字 500，绝不能带任何单位。", ""); }
        if (tag == "M_MATH_STAT_HIST_BOUND") { return new MathTransferItem("M6_HIS_A", tag, "频数直方图按 50~60, 60~70, 70~80 分组（上限不在内），数据 70 应计入？", "A. 60~70 组", "B. 70~80 组", "C. 两组皆计", 1, "连续分组含左不含右 [70, 80)，70 严格计入 70~80 组。", ""); }
        if (tag == "M_MATH_PROB_SMALL_TRIAL") { return new MathTransferItem("M7_PRB_A", tag, "某奖券中奖率为 10%，小明一口气买了 10 张，则他？", "A. 必然恰好中奖 1 次", "B. 可能中奖也可能 1 次都不中", "C. 绝不可能中奖", 1, "概率反映大量重复试验的规律，小样本（10 张）不保证必然发生。", ""); }
        if (tag == "M_MATH_ROT_ANGLE_MISIDENT") { return new MathTransferItem("M8_ROT_A", tag, "△ABC（∠BAC=40°）绕 A 顺时针转至 △ADE，缝隙 ∠CAD=15°，旋转角为？", "A. 15°", "B. 55°", "C. 40°", 1, "旋转角是对应边 AB 到 AD 的夹角 ∠BAD = 40°+15° = 55°。", ""); }
        if (tag == "M_MATH_PARA_DIAG_CRIT") { return new MathTransferItem("M8_PAR_A", tag, "下列条件中不能判定四边形 ABCD 为平行四边形的是？", "A. AB∥CD 且 AD∥BC", "B. AB∥CD 且 AD=BC", "C. AB=CD 且 AD=BC", 1, "一组对边平行、另一组对边相等可能是等腰梯形反例！", ""); }
        if (tag == "M_MATH_RECT_RHOMB_PREM") { return new MathTransferItem("M8_REC_A", tag, "反驳“对角线相等的四边形是矩形”最经典的反例是？", "A. 等腰梯形", "B. 菱形", "C. 正方形", 0, "等腰梯形对角线严格相等但非平行四边形，不是矩形。", ""); }
        if (tag == "M_MATH_MIDLINE_AUX_MISS") { return new MathTransferItem("M8_MID_A", tag, "任意四边形对角线长分别为 6 和 8，顺次连接其四边中点所得四边形周长是？", "A. 7", "B. 14", "C. 28", 1, "由四次中位线定理得中点四边形周长恒等于 AC + BD = 6 + 8 = 14。", ""); }
        if (tag == "M_MATH_FRAC_ZERO_DENOM") { return new MathTransferItem("M9_ZER_A", tag, "分式 (x² - 9) / (x + 3) 的值为 0，则 x = ？", "A. ±3", "B. 3", "C. -3", 1, "分子归零得 ±3，分母 x+3 ≠ 0 剔除 -3，唯一解 x = 3。", "chem_sol_solubility"); }
        if (tag == "M_MATH_FRAC_DROP_DENOM") { return new MathTransferItem("M9_DRP_A", tag, "化简 1/(x-2) - 1/(x+2) 时，学生直接乘 (x-2)(x+2) 消去分母得 4，错在？", "A. 计算减法符号错", "B. 代数式化简无等号严禁去分母，正确应保留分母为 4/(x²-4)", "C. 没错", 1, "化简必须通分保值保留最简公分母，不能与解方程去分母混淆！", ""); }
        if (tag == "M_MATH_FRAC_EQ_EXTRANEOUS") { return new MathTransferItem("M9_EXT_A", tag, "解分式方程 x/(x-2) + 2 = 2/(x-2) 去分母同乘 (x-2) 正确结果是？", "A. x + 2 = 2", "B. x + 2(x - 2) = 2", "C. x + 2x - 2 = 2", 1, "常数项 2 必须同乘最简公分母 (x-2)，且解出 x=2 为增根原方程无解！", "phy_motion_avg_speed"); }
        if (tag == "M_MATH_FRAC_EQ_NO_SOL_2CASE") { return new MathTransferItem("M9_NSL_A", tag, "含参分式方程化为 (m-2)x = 3（公分母 x-1）无解，参数 m 的所有值为？", "A. 5", "B. 2 或 5", "C. 2", 1, "双分支：① 整式系数 m-2=0 ⇒ m=2；② 产生增根 x=1 ⇒ m-2=3 ⇒ m=5！", ""); }
        if (tag == "M_MATH_INV_CROSS_QUAD_MONO") { return new MathTransferItem("M10_MON_A", tag, "A(-3, y1), B(2, y2) 在反比例 y = -8/x 上，则 y1 与 y2 大小关系？", "A. y1 < y2", "B. y1 > y2", "C. 无法比较", 1, "二象限 y1 = 8/3 > 0，四象限 y2 = -4 < 0，跨象限直接比正负得 y1 > y2。", ""); }
        if (tag == "M_MATH_INV_K_AREA_HALF") { return new MathTransferItem("M10_KAR_A", tag, "双曲线 y=k/x 在第四象限，点 P 向两轴作垂线围成矩形面积 10，则 k = ？", "A. 10", "B. -10", "C. -5", 1, "矩形面积 = |k| = 10（三角形才是 |k|/2），第四象限 k < 0 故 k = -10。", "phy_pres_solid"); }
        if (tag == "M_MATH_INV_LIN_4INTERVALS") { return new MathTransferItem("M10_4IN_A", tag, "一次函数 y1=-x+1 与反比例 y2=-6/x 交于 (-2,3),(3,-2)，使 y1>y2 的 x 范围是？", "A. x < 3", "B. x < -2 或 0 < x < 3", "C. -2 < x < 3", 1, "被 x=-2, x=0, x=3 切出四区间，代点验真得 x < -2 或 0 < x < 3。", ""); }
        if (tag == "M_MATH_RAD_HIDDEN_SIGN") { return new MathTransferItem("M11_HSG_A", tag, "当 m < 0 时，将 m·√(-2/m) 根号外因式移入根号内化简得？", "A. √(-2m)", "B. -√(-2m)", "C. √(2m)", 1, "m < 0 必把负号留在根号外：-√((-m)²·(-2/m)) = -√(-2m)。", ""); }
        return new MathTransferItem("M11_ADD_A", tag, "下列二次根式加减运算正确的是？", "A. √3 + √5 = √8", "B. √12 + √27 = 5√3", "C. 4√2 - √2 = 4", 1, "一化最简 √12=2√3, √27=3√3，二合并同类系数得 5√3。", "");
    }

    private static MathTransferItem PairB(string tag)
    {
        // Second distinct isomorphic item per tag for rotation on retry / 2-consecutive-pass mastery
        if (tag == "M_MATH_TRI_INEQ_IGNORE") { return new MathTransferItem("M1_INEQ_B", tag, "△ABC 中 AB=5, AC=9，AD 是中线，倍长中线 AD 至 E 得 △ABE 后，AD 取值范围是？", "A. 4 < AD < 14", "B. 2 < AD < 7", "C. 2 ≤ AD ≤ 7", 1, "9-5 < 2AD < 9+5 ⇒ 4 < 2AD < 14 ⇒ 同除以 2 得 2 < AD < 7。", ""); }
        if (tag == "M_MATH_TRI_ALTITUDE_OUT") { return new MathTransferItem("M1_ALT_B", tag, "关于钝角三角形的三条高，下列说法正确的是？", "A. 三条高都在内部", "B. 两条高落在外部延长线上，一条在内部", "C. 三条全在外部", 1, "钝角三角形两锐角顶点向对边作的高落在对边反向延长线上。", ""); }
        if (tag == "M_MATH_CONG_VERTEX_ORDER") { return new MathTransferItem("M1_VTX_B", tag, "已知 △ABC ≌ △DEF，AB=5, BC=7, ∠A=50°, ∠B=70°，则 EF 与 ∠F 为？", "A. EF=7, ∠F=60°", "B. EF=5, ∠F=70°", "C. EF=6, ∠F=50°", 0, "按位置对应 B↔E, C↔F，故 EF=BC=7，∠F=∠C=60°。", ""); }
        if (tag == "M_MATH_CONG_SSA_AAA") { return new MathTransferItem("M1_SSA_B", tag, "下列条件中，一定不能唯一判定两个一般三角形全等的是？", "A. 三边分别相等（SSS）", "B. 三个内角分别相等（AAA）", "C. 两角及一角对边相等（AAS）", 1, "AAA 只能保证形状相似（可放大缩小），不能判定大小全等。", ""); }
        if (tag == "M_MATH_CONG_HL_NON_RIGHT") { return new MathTransferItem("M1_HL_B", tag, "已知 AD⊥BC 于 D，AB=AC，欲用 HL 证 Rt△ABD ≌ Rt△ACD，所用边条件是？", "A. 斜边 AB=AC 与公共直角边 AD=AD", "B. BD=CD 与 ∠B=∠C", "C. AB=AC 与 ∠BAD=∠CAD", 0, "HL 即斜边（AB=AC）与一条直角边（公共边 AD=AD）对应相等。", ""); }
        if (tag == "M_MATH_BISECTOR_NO_PERP") { return new MathTransferItem("M1_BISP_B", tag, "△ABC 中 BD 平分 ∠ABC，DE⊥AB 于 E 且 DE=3，BC=10，则 △BCD 面积为？", "A. 15", "B. 30", "C. 13", 0, "过 D 作 DF⊥BC 于 F，由角平分线性质 DF=DE=3，故 S△BCD = ½×10×3 = 15。", "phy_opt_reflection"); }
        if (tag == "M_MATH_SHORTEST_PATH_SAME") { return new MathTransferItem("M1_PATH_B", tag, "平面镜 l 同侧有光源 A 与接收点 B，光从 A 射向镜面 P 反射至 B，P 点作法是？", "A. 直接连 AB", "B. 作 A 关于 l 的对称像点 A'，连 A'B 交 l 于 P", "C. 作 AB 垂直平分线", 1, "对定点作轴对称拉直折线，既满足光程最短又满足入射角等于反射角。", "phy_opt_plane_mirror"); }
        if (tag == "M_MATH_ISO_CASE_OMIT") { return new MathTransferItem("M1_ISO_B", tag, "等腰三角形一个内角为 70°，则它的顶角可能是？", "A. 只能是 70°", "B. 70° 或 40°", "C. 70° 或 110°", 1, "70° 为锐角：可作顶角（70°），也可作底角（顶角 180°-140°=40°），两解均合法！", ""); }
        if (tag == "M_MATH_ISO_3LINES_NON_APEX") { return new MathTransferItem("M1_3L_B", tag, "等腰 △ABC（AB=AC）中 AD 是底边 BC 的中线，由三线合一可直接得出？", "A. AD⊥BC 且 AD 平分 ∠BAC", "B. AB = BC", "C. ∠B = 60°", 0, "等腰三角形底边中线、底边高与顶角平分线三线重合。", ""); }
        if (tag == "M_MATH_SQRT_ARITH_CONFUSE") { return new MathTransferItem("M2_SQRT_B", tag, "已知正数的两个不同平方根为 3a-1 与 -a-5，则这个正数是？", "A. 3", "B. 64", "C. 8", 1, "(3a-1)+(-a-5)=0 ⇒ a=3 ⇒ 平方根 3(3)-1=8 ⇒ 平方还原原正数 = 64！", ""); }
        if (tag == "M_MATH_SQRT_SQUARE_ABS") { return new MathTransferItem("M2_ABS_B", tag, "计算 √((-7)²) - (√5)² 的结果是？", "A. -12", "B. 2", "C. -2", 1, "√((-7)²)=|-7|=7，(√5)²=5，7 - 5 = 2。", ""); }
        if (tag == "M_MATH_CBRT_SIGN_CONFUSE") { return new MathTransferItem("M2_CBRT_B", tag, "若 ∛(3x - 2) 与 ∛(x - 6) 互为相反数，则 x = ？", "A. 2", "B. -2", "C. ±2", 0, "被开方数之和为 0：(3x-2)+(x-6)=0 ⇒ 4x=8 ⇒ x=2。", ""); }
        if (tag == "M_MATH_IRRATIONAL_FRAC_PI") { return new MathTransferItem("M2_IRR_B", tag, "估计无理数 √19 的大小在哪两个相邻整数之间？", "A. 3 和 4", "B. 4 和 5", "C. 5 和 6", 1, "4²=16 < 19 < 25=5²，故 4 < √19 < 5，小数部分为 √19 - 4。", ""); }
        if (tag == "M_MATH_APPROX_TRAILING_ZERO") { return new MathTransferItem("M2_APP_B", tag, "长度近似值 1.60 m 与 1.6 m 相比，下列说法正确的是？", "A. 精确度完全相同", "B. 1.60 精确到百分位，1.6 精确到十分位，不可随意去 0", "C. 1.6 更精确", 1, "近似数末尾的 0 代表精确度等级，绝不可随意删去。", "chem_intro_method"); }
        if (tag == "M_MATH_PYTH_HYPOT_ASSUME") { return new MathTransferItem("M3_HYP_B", tag, "赵爽弦图大正方形面积 25，较短直角边为 3，中间小正方形面积为？", "A. 1", "B. 4", "C. 7", 0, "另一直角边 b = √(25-9) = 4，小正方形边长 4-3=1，面积 1。", ""); }
        if (tag == "M_MATH_PYTH_MAX_SIDE_CHECK") { return new MathTransferItem("M3_MAX_B", tag, "下列四组边长中不能构成直角三角形的是？", "A. 6, 8, 10", "B. 5, 12, 13", "C. 4, 5, 6", 2, "4²+5²=41 ≠ 36=6²。", ""); }
        if (tag == "M_MATH_PYTH_FOLD_EQ_MISS") { return new MathTransferItem("M3_FLD_B", tag, "底面周长 16 cm、高 6 cm 圆柱外壁绕半圈爬到上底正对面，最短路程是？", "A. 10 cm", "B. √292 cm", "C. 14 cm", 0, "绕半圈展开矩形宽 = 16/2 = 8 cm、高 6 cm，斜边 √(8²+6²) = 10 cm。", "phy_sound_propagation"); }
        if (tag == "M_MATH_COORD_AXIS_DIST_SWAP") { return new MathTransferItem("M4_DST_B", tag, "点 Q(m-2, 3m+6) 在 x 轴上，则点 Q 坐标为？", "A. (0, 12)", "B. (-4, 0)", "C. (-2, 0)", 1, "在 x 轴上纵坐标为 0 ⇒ 3m+6=0 ⇒ m=-2 ⇒ 横坐标 -4，故 (-4, 0)。", ""); }
        if (tag == "M_MATH_COORD_SYM_SHIFT_SIGN") { return new MathTransferItem("M4_SYM_B", tag, "将点 P(2, -3) 先向左平移 4 单位、再向上平移 5 单位得 P'，坐标为？", "A. (-2, 2)", "B. (6, -8)", "C. (-2, -8)", 0, "左减右加 2-4=-2，上加下减 -3+5=2 ⇒ (-2, 2)。", "phy_opt_plane_mirror"); }
        if (tag == "M_MATH_FUNC_MULTI_Y_DOMAIN") { return new MathTransferItem("M5_DOM_B", tag, "用竖直扫描线检验曲线是否为 y 关于 x 的函数，充要条件是？", "A. 任意竖直线与曲线至多 1 个交点", "B. 任意水平线至多 1 个交点", "C. 曲线必须过原点", 0, "单值对应要求每个 x 至多对应 1 个 y。", ""); }
        if (tag == "M_MATH_LINEAR_K_ZERO_MISS") { return new MathTransferItem("M5_KZ_B", tag, "关于正比例函数与一般一次函数的关系，正确的是？", "A. 正比例函数是 b=0 且 k≠0 的特殊一次函数", "B. 一次函数都过原点", "C. k=0 时仍是一次函数", 0, "正比例函数必过原点，是一次函数的特例。", ""); }
        if (tag == "M_MATH_LINEAR_KB_SHIFT_RULE") { return new MathTransferItem("M5_SH_B", tag, "一次函数 y=(k-2)x + b 图象不经过第三象限，则 k、b 需满足？", "A. k < 2 且 b > 0", "B. k < 2 且 b ≥ 0", "C. k > 2 且 b ≥ 0", 1, "不经第三象限含经一二四象限(b>0)及过原点经二四象限(b=0)，故 b ≥ 0。", "phy_motion_st_vt_graph"); }
        if (tag == "M_MATH_PIECEWISE_SLOPE_ORIGIN") { return new MathTransferItem("M5_PW_B", tag, "弹簧总长 L = kF + L0 改为研究伸长量 ΔL = L - L0 与 F 关系，图象相当于？", "A. 向下平移 L0 成为过原点的正比例函数", "B. 向右平移 L0", "C. 斜率变小", 0, "减去空载原长截距 L0 即向下平移 L0，过原点成正比例。", "phy_force_elastic"); }
        if (tag == "M_MATH_INEQ_GRAPH_ABOVE_X") { return new MathTransferItem("M5_INQ_B", tag, "一次函数 y=kx+b 过 (-2, 0) 且 y 随 x 增大而增大，则 kx+b < 0 的解集是？", "A. x < -2", "B. x > -2", "C. y < 0", 0, "增函数在 x 轴交点 (-2,0) 左侧落于 x 轴下方，故 x < -2。", ""); }
        if (tag == "M_MATH_STAT_SAMPLE_SIZE") { return new MathTransferItem("M6_CAP_B", tag, "要了解全国一批 10 万支电池的续航寿命，最合理的调查方式是？", "A. 普查", "B. 抽样调查", "C. 只测 1 支", 1, "电池寿命测试具破坏性且数量庞大，宜采用随机抽样调查。", ""); }
        if (tag == "M_MATH_STAT_HIST_BOUND") { return new MathTransferItem("M6_HIS_B", tag, "一组数据最大值 96、最小值 52，若取组距为 10 画直方图，应分几组？", "A. 4 组", "B. 5 组", "C. 6 组", 1, "(96-52)/10 = 4.4，进一取 5 组。", ""); }
        if (tag == "M_MATH_PROB_SMALL_TRIAL") { return new MathTransferItem("M7_PRB_B", tag, "大量摸球试验中红球频率稳定在 0.25，若袋中共有 40 个球，估计红球约？", "A. 10 个", "B. 4 个", "C. 30 个", 0, "40 × 0.25 = 10 个。", ""); }
        if (tag == "M_MATH_ROT_ANGLE_MISIDENT") { return new MathTransferItem("M8_ROT_B", tag, "图形旋转前后，连接任意一对对应点与旋转中心所构成的三角形一定是？", "A. 直角三角形", "B. 等腰三角形（顶角等于旋转角）", "C. 等边三角形", 1, "OA = OA' 且 ∠AOA' = 旋转角 α，天然构成等腰三角形。", ""); }
        if (tag == "M_MATH_PARA_DIAG_CRIT") { return new MathTransferItem("M8_PAR_B", tag, "平行四边形 ABCD 对角线 AC、BD 交于 O，则下列恒成立的是？", "A. AC = BD", "B. OA = OC 且 OB = OD", "C. AC ⊥ BD", 1, "一般平行四边形对角线互相平分，未必相等或垂直。", ""); }
        if (tag == "M_MATH_RECT_RHOMB_PREM") { return new MathTransferItem("M8_REC_B", tag, "在平行四边形 ABCD 中，补充下列哪项可直接判定它是正方形？", "A. AC = BD", "B. AC ⊥ BD 且 AC = BD", "C. AC ⊥ BD", 1, "平行四边形 + 对角线垂直（菱形）+ 对角线相等（矩形）= 正方形！", ""); }
        if (tag == "M_MATH_MIDLINE_AUX_MISS") { return new MathTransferItem("M8_MID_B", tag, "顺次连接矩形四边中点所得的中点四边形一定是？", "A. 矩形", "B. 菱形", "C. 正方形", 1, "矩形对角线相等但不垂直，故中点四边形四边相等为菱形！", ""); }
        if (tag == "M_MATH_FRAC_ZERO_DENOM") { return new MathTransferItem("M9_ZER_B", tag, "分式 (x + 1) / (x² - 4) 有意义的条件是？", "A. x ≠ 2", "B. x ≠ ±2", "C. x ≠ -1", 1, "分母 x²-4 ≠ 0 ⇒ x ≠ 2 且 x ≠ -2。", "chem_sol_solubility"); }
        if (tag == "M_MATH_FRAC_DROP_DENOM") { return new MathTransferItem("M9_DRP_B", tag, "计算 2/(x-1) - 1/(x-1) + 1 的正确通分结果是？", "A. x / (x - 1)", "B. x", "C. 2 / (x - 1)", 0, "1/(x-1) + (x-1)/(x-1) = x/(x-1)，必须保留分母。", ""); }
        if (tag == "M_MATH_FRAC_EQ_EXTRANEOUS") { return new MathTransferItem("M9_EXT_B", tag, "分式方程产生增根的根本代数原因是？", "A. 计算粗心", "B. 去分母同乘最简公分母时可能乘了 0，扩大了未知数取值范围", "C. 方程本来就是恒等式", 1, "同乘可能为 0 的整式不保证同解，故解完必须代入最简公分母检验！", "phy_motion_avg_speed"); }
        if (tag == "M_MATH_FRAC_EQ_NO_SOL_2CASE") { return new MathTransferItem("M9_NSL_B", tag, "若 (m-1)x = 2（公分母 x-1）的解为正数，则 m 取值范围是？", "A. m > 1", "B. m > 1 且 m ≠ 3", "C. m > 3", 1, "x = 2/(m-1) > 0 得 m > 1，同时须排增根 x ≠ 1 即 m ≠ 3！", ""); }
        if (tag == "M_MATH_INV_CROSS_QUAD_MONO") { return new MathTransferItem("M10_MON_B", tag, "反比例函数 y = 6/x（k > 0）中，若 x1 < x2 < 0（同在第三象限），则？", "A. y1 > y2", "B. y1 < y2", "C. y1 = y2", 0, "同在第三象限内 y 随 x 增大而减小，故 x1 < x2 ⇒ y1 > y2。", ""); }
        if (tag == "M_MATH_INV_K_AREA_HALF") { return new MathTransferItem("M10_KAR_B", tag, "点 A 在第二象限 y=-6/x 上，AB⊥x 轴，C 为 y 轴动点，则 S△ABC 恒等于？", "A. 6", "B. 3", "C. 随 C 移动变化", 1, "AB ∥ y 轴同底等高滑移：S△ABC = S△ABO = |k|/2 = 3。", "phy_pres_solid"); }
        if (tag == "M_MATH_INV_LIN_4INTERVALS") { return new MathTransferItem("M10_4IN_B", tag, "直线 y=-x+1 与双曲线 y=-6/x 交于 A(-2,3)、B(3,-2)，则 △AOB 面积为？", "A. 5", "B. 5/2", "C. 3", 1, "直线交 y 轴于 D(0,1)，拆轴得 S△AOB = ½×1×(|-2|+|3|) = 5/2。", ""); }
        if (tag == "M_MATH_RAD_HIDDEN_SIGN") { return new MathTransferItem("M11_HSG_B", tag, "当 x < 2 时，化简 (x - 2)√(1 / (2 - x)) 的结果为？", "A. √(2 - x)", "B. -√(2 - x)", "C. √(x - 2)", 1, "x-2 < 0 须留负号在外：-√((2-x)²·1/(2-x)) = -√(2 - x)。", ""); }
        return new MathTransferItem("M11_ADD_B", tag, "已知 x = 1/(√5 - 2)，则 x² - 4x + 7 的值为？", "A. 8", "B. 12", "C. 6", 0, "有理化 x=√5+2 ⇒ (x-2)²=5 ⇒ x²-4x=1 ⇒ 原式 = 1+7 = 8！", "");
    }
}
