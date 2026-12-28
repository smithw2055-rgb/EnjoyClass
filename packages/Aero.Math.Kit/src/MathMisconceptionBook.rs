module Aero.Math.Kit;

// Mathematics misconception record with cross-subject links (PhysicsLinkId + ChemLinkId).
public class MathMisconceptionEntry
{
    public string TagId;
    public int Chapter;
    public string CoachId;
    public string ShortTitle;
    public string Status; // UNSEEN | ACTIVE | COUNTER_EVIDENCE_OBSERVED | CLEARED | RELAPSED
    public int SocraticTier;
    public int RelapseCount;
    public int TransferStreak;
    public bool VisualCheckAchieved;
    public string PhysicsLinkId;
    public string ChemLinkId;
    public string CrossLinkCue;

    public MathMisconceptionEntry(string tagId, int chapter, string coachId, string shortTitle, string physicsLinkId, string chemLinkId, string crossLinkCue)
    {
        TagId = tagId;
        Chapter = chapter;
        CoachId = coachId;
        ShortTitle = shortTitle;
        Status = "UNSEEN";
        SocraticTier = 1;
        RelapseCount = 0;
        TransferStreak = 0;
        VisualCheckAchieved = false;
        PhysicsLinkId = physicsLinkId;
        ChemLinkId = chemLinkId;
        CrossLinkCue = crossLinkCue;
    }

    public int PriorityScore()
    {
        if (Status == "RELAPSED") { return 400 + RelapseCount * 10; }
        if (Status == "ACTIVE") { return 300; }
        if (Status == "COUNTER_EVIDENCE_OBSERVED") { return 200; }
        if (Status == "CLEARED") { return 100; }
        return 0;
    }
}

public class MathTransferItem
{
    public string Id;
    public string TargetTag;
    public string Prompt;
    public string OptA;
    public string OptB;
    public string OptC;
    public int PassIndex;
    public string Explanation;
    public string CrossCue;

    public MathTransferItem(string id, string targetTag, string prompt, string optA, string optB, string optC, int passIdx, string explanation, string crossCue)
    {
        Id = id;
        TargetTag = targetTag;
        Prompt = prompt;
        OptA = optA;
        OptB = optB;
        OptC = optC;
        PassIndex = passIdx;
        Explanation = explanation;
        CrossCue = crossCue;
    }
}

// 24-tag G8A Math Misconception Book aligned 1:1 with C++ MathMisconceptionEngine & MATH_MISCONCEPTION_CATALOG.md.
public class MathMisconceptionBook
{
    public MathMisconceptionEntry[] Entries { get; private set; }

    public MathMisconceptionBook()
    {
        Entries = new MathMisconceptionEntry[0];
        // Chapter 1: 三角形 (9)
        Entries.Push(new MathMisconceptionEntry("M_MATH_TRI_INEQ_IGNORE", 1, "math_ch01_tri_seg_angle", "漏三边不等式两界", "", "", "审题安检：严格满足 |a-b| < c < a+b 两端边界"));
        Entries.Push(new MathMisconceptionEntry("M_MATH_TRI_ALTITUDE_OUT", 1, "math_ch01_tri_seg_angle", "忽略钝角形外高", "", "", "作高分类：钝角三角形两条高落在对边反向延长线形外"));
        Entries.Push(new MathMisconceptionEntry("M_MATH_CONG_VERTEX_ORDER", 1, "math_ch01_cong_corresp", "全等顶点字母错位", "", "", "中考书写规范：符号 ≌ 对应顶点字母必须严格一一对齐"));
        Entries.Push(new MathMisconceptionEntry("M_MATH_CONG_SSA_AAA", 1, "math_ch01_cong_criteria", "SSA/AAA 伪证全等", "", "", "圆规摆臂证伪：非夹角 SSA 交出锐钝两解，仅用 SSS/SAS/ASA/AAS/HL"));
        Entries.Push(new MathMisconceptionEntry("M_MATH_CONG_HL_NON_RIGHT", 1, "math_ch01_cong_criteria", "HL 漏证直角前提", "", "", "前置条件锁：套用 HL 前必先写明 90° 并冠以 Rt△"));
        Entries.Push(new MathMisconceptionEntry("M_MATH_BISECTOR_NO_PERP", 1, "math_ch01_bisectors", "角平分线斜线当距离", "phy_opt_reflection", "", "跨学科关联(物理八上 2.4)：到角两边距离专指垂线段，斜线段更长"));
        Entries.Push(new MathMisconceptionEntry("M_MATH_SHORTEST_PATH_SAME", 1, "math_ch01_bisectors", "将军饮马同侧直连", "phy_opt_plane_mirror", "", "跨学科关联(物理八上 2.3)：对定点作对称点 A' 拉直折线即平面镜最短光路"));
        Entries.Push(new MathMisconceptionEntry("M_MATH_ISO_CASE_OMIT", 1, "math_ch01_isosceles", "等腰漏分类或留废解", "", "", "双安检门：未定腰底必分类，算完必验三边关系与底角 < 90°"));
        Entries.Push(new MathMisconceptionEntry("M_MATH_ISO_3LINES_NON_APEX", 1, "math_ch01_isosceles", "腰上乱套三线合一", "", "", "适用范围：非等边等腰三角形三线合一仅对顶角与底边成立"));

        // Chapter 2: 实数的初步认识 (5)
        Entries.Push(new MathMisconceptionEntry("M_MATH_SQRT_ARITH_CONFUSE", 2, "math_ch02_sqrt", "√16的平方根双层陷阱", "", "", "拆盒两步走：先化简 √16=4，再求 4 的平方根得 ±2"));
        Entries.Push(new MathMisconceptionEntry("M_MATH_SQRT_SQUARE_ABS", 2, "math_ch02_sqrt", "√(a²) 脱帽漏绝对值", "", "", "算术根非负门禁：√(a²)=|a|，a<0 时结果等于 -a > 0"));
        Entries.Push(new MathMisconceptionEntry("M_MATH_CBRT_SIGN_CONFUSE", 2, "math_ch02_cbrt", "立方根乱加 ± 或禁负", "", "", "奇次单调：任何实数都有唯一同号立方根，负数可开立方"));
        Entries.Push(new MathMisconceptionEntry("M_MATH_IRRATIONAL_FRAC_PI", 2, "math_ch02_real_number_line", "π/3 伪分数当有理数", "", "", "实数分类：有理分数要求分子分母均为整数，π/3 是无理数"));
        Entries.Push(new MathMisconceptionEntry("M_MATH_APPROX_TRAILING_ZERO", 2, "math_ch02_approx_precision", "近似数末位0与数位误判", "", "chem_intro_method", "跨学科关联(化学九上 1.3)：3.20×10⁴ 还原为 32000 精确到百位，真值左闭右开"));

        // Chapter 3: 勾股定理 (3)
        Entries.Push(new MathMisconceptionEntry("M_MATH_PYTH_HYPOT_ASSUME", 3, "math_ch03_pyth_explore", "未定斜边默认第三边最大", "", "", "双构型分类：3 和 4 作两直角边得 5，4 作斜边得 √7"));
        Entries.Push(new MathMisconceptionEntry("M_MATH_PYTH_MAX_SIDE_CHECK", 3, "math_ch03_pyth_converse", "逆定理漏找最大边", "", "", "逆定理步骤：先锁定最大边验平方和，最大边正对 90° 顶点"));
        Entries.Push(new MathMisconceptionEntry("M_MATH_PYTH_FOLD_EQ_MISS", 3, "math_ch03_pyth_fold_app", "折叠不会建勾股方程", "phy_sound_propagation", "", "跨学科关联(物理八上 1.4)：对称搬运设元 x，在角落小 Rt△ 列 x²+a²=(L-x)²"));

        // Chapter 4: 平面直角坐标系 (2)
        Entries.Push(new MathMisconceptionEntry("M_MATH_COORD_AXIS_DIST_SWAP", 4, "math_ch04_coord_quadrant", "到x/y轴距离横纵颠倒", "", "", "垂线反指律：到 x 轴距离看 |y|，到 y 轴距离看 |x|"));
        Entries.Push(new MathMisconceptionEntry("M_MATH_COORD_SYM_SHIFT_SIGN", 4, "math_ch04_coord_transform", "对称变号与平移记反", "phy_opt_plane_mirror", "", "跨学科关联(物理八上 2.3)：关于哪轴对称哪轴不变，平移左减右加上加下减"));

        // Chapter 5: 一次函数 (5)
        Entries.Push(new MathMisconceptionEntry("M_MATH_FUNC_MULTI_Y_DOMAIN", 5, "math_ch05_func_domain", "一对多误判与定义域漏挖洞", "", "", "单值与交集：竖直线至多 1 交点，复合定义域根号≥0 且分母≠0"));
        Entries.Push(new MathMisconceptionEntry("M_MATH_LINEAR_K_ZERO_MISS", 5, "math_ch05_linear_param", "含参一次函数漏检 k≠0", "", "", "双约束防退化：次数=1 且一次项系数 k≠0，防止退化为常值水平线"));
        Entries.Push(new MathMisconceptionEntry("M_MATH_LINEAR_KB_SHIFT_RULE", 5, "math_ch05_linear_kb_graph", "左右平移误加在 b 上", "phy_motion_st_vt_graph", "", "跨学科关联(物理八上 5.3)：左右平移写进 k(x±h)+b 括号内，不经第四象限含 b=0"));
        Entries.Push(new MathMisconceptionEntry("M_MATH_PIECEWISE_SLOPE_ORIGIN", 5, "math_ch05_linear_piecewise", "分段第二段误设正比例", "phy_phase_melting", "", "跨学科关联(物理八上 4.3/5.3)：不过原点的区段须设 y=kx+b 代两端点，水平平台斜率=0"));
        Entries.Push(new MathMisconceptionEntry("M_MATH_INEQ_GRAPH_ABOVE_X", 5, "math_ch05_linear_eq_ineq", "看图解不等式方向或变量错", "", "", "竖直分界投影：过交点画竖线看上方直线，读 x 轴区间而非 y"));
    }

    public static MathMisconceptionBook CreateGrade8SpringCatalog()
    {
        MathMisconceptionBook b = new MathMisconceptionBook();
        b.Entries = new MathMisconceptionEntry[0];
        // Chapter 6-7: 统计与概率 (3)
        b.Entries.Push(new MathMisconceptionEntry("M_MATH_STAT_SAMPLE_SIZE", 6, "math_ch06_stat_survey", "样本容量带单位混淆", "", "", "样本容量是纯数字（如 200），绝不能带“名/人/个”单位"));
        b.Entries.Push(new MathMisconceptionEntry("M_MATH_STAT_HIST_BOUND", 6, "math_ch06_stat_hist", "直方图边界上限不在内", "", "", "连续分组区间含左不含右 [a, b)，80 分归入 [80, 90) 组"));
        b.Entries.Push(new MathMisconceptionEntry("M_MATH_PROB_SMALL_TRIAL", 7, "math_ch07_prob_freq", "少量试验赌徒谬误", "", "", "硬币无记忆，大量重复试验频率趋稳于概率，小样本允许波动"));
        // Chapter 8: 平行四边形 (4)
        b.Entries.Push(new MathMisconceptionEntry("M_MATH_PARA_DIAG_CRIT", 8, "math_ch08_parallelogram", "平行四边形等腰梯形反例", "", "", "一组对边平行另一组对边相等可能是等腰梯形，须同一组平行且相等"));
        b.Entries.Push(new MathMisconceptionEntry("M_MATH_RECT_RHOMB_PREM", 8, "math_ch08_special_quad", "矩形菱形漏平行四边形前提", "", "", "普通筝形/等腰梯形反例：对角线判定前必先证平行四边形"));
        b.Entries.Push(new MathMisconceptionEntry("M_MATH_ROT_ANGLE_MISIDENT", 8, "math_ch08_rotation", "旋转角误读图形缝隙角", "", "", "旋转角 = 对应点与旋转中心连线夹角 ∠AOA'，非两图缝隙角"));
        b.Entries.Push(new MathMisconceptionEntry("M_MATH_MIDLINE_AUX_MISS", 8, "math_ch08_midline", "多中点漏构三角形中位线", "", "", "见双中点连中位线：位置平行第三边且长度等于第三边一半"));
        // Chapter 9: 分式 (4)
        b.Entries.Push(new MathMisconceptionEntry("M_MATH_FRAC_ZERO_DENOM", 9, "math_ch09_frac_zero", "分式为0漏验分母≠0", "phy_prop_density_app", "chem_sol_solubility", "分式值为 0 须分子=0且分母≠0；联动饱和质量分数与密度误差"));
        b.Entries.Push(new MathMisconceptionEntry("M_MATH_FRAC_DROP_DENOM", 9, "math_ch09_frac_add_sub", "分式加减化简误去分母", "", "", "化简不是解方程！加减必须通分保值保留最简公分母"));
        b.Entries.Push(new MathMisconceptionEntry("M_MATH_FRAC_EQ_EXTRANEOUS", 9, "math_ch09_frac_eq", "分式方程漏乘整式项与忘验增根", "phy_motion_avg_speed", "", "去分母逐项乘公分母，解毕必代入公分母验非零"));
        b.Entries.Push(new MathMisconceptionEntry("M_MATH_FRAC_EQ_NO_SOL_2CASE", 9, "math_ch09_frac_eq", "含参分式方程无解漏整式无解支", "", "", "无解双分支 = 整式方程系数为 0 无解 ∪ 整式有解但为增根"));
        // Chapter 10: 反比例函数 (3)
        b.Entries.Push(new MathMisconceptionEntry("M_MATH_INV_CROSS_QUAD_MONO", 10, "math_ch10_inv_graph", "反比例跨象限直接比大小", "", "", "反比例单调性必加“在每个象限内”，跨原点直接比正负号"));
        b.Entries.Push(new MathMisconceptionEntry("M_MATH_INV_K_AREA_HALF", 10, "math_ch10_inv_graph", "|k|矩形与半矩形面积混淆", "phy_pres_solid", "", "矩形面积=|k|，三角形面积=|k|/2，定 k 必锁象限正负号；联动 p=F/S"));
        b.Entries.Push(new MathMisconceptionEntry("M_MATH_INV_LIN_4INTERVALS", 10, "math_ch10_inv_graph", "反比例不等式漏 y 轴 x=0 分界", "", "", "双交点加 y 轴 x=0 切出四区间，解集写成不连续两段"));
        // Chapter 11: 二次根式 (2)
        b.Entries.Push(new MathMisconceptionEntry("M_MATH_RAD_HIDDEN_SIGN", 11, "math_ch11_rad_def", "含参根式漏隐含负号", "", "", "由 -1/a>0 锁 a<0，负因式移入根号必须留负号在外得 -√(-a)"));
        b.Entries.Push(new MathMisconceptionEntry("M_MATH_RAD_ADD_UNDER_ROOT", 11, "math_ch11_rad_add_sub", "二次根式被开方数直接相加", "", "", "√2+√3 ≠ √5！先化最简二次根式再合并同类项"));
        return b;
    }

    public int OpenCount()
    {
        int n = 0;
        int i = 0;
        while (i < Entries.Length)
        {
            string st = Entries[i].Status;
            if (st == "ACTIVE" || st == "RELAPSED" || st == "COUNTER_EVIDENCE_OBSERVED") { n = n + 1; }
            i = i + 1;
        }
        return n;
    }

    public MathMisconceptionEntry Find(string tagId)
    {
        int i = 0;
        while (i < Entries.Length)
        {
            if (Entries[i].TagId == tagId) { return Entries[i]; }
            i = i + 1;
        }
        return null;
    }

    public void Trigger(string tagId)
    {
        MathMisconceptionEntry e = Find(tagId);
        if (e == null) { return; }
        e.TransferStreak = 0;
        if (e.Status == "CLEARED")
        {
            e.Status = "RELAPSED";
            e.RelapseCount = e.RelapseCount + 1;
            e.VisualCheckAchieved = false;
            e.SocraticTier = 2;
        }
        else if (e.Status == "UNSEEN" || e.Status == "COUNTER_EVIDENCE_OBSERVED")
        {
            e.Status = "ACTIVE";
        }
    }

    public void MarkVisualObserved(string tagId)
    {
        MathMisconceptionEntry e = Find(tagId);
        if (e == null) { return; }
        e.VisualCheckAchieved = true;
        if (e.Status == "ACTIVE" || e.Status == "RELAPSED")
        {
            e.Status = "COUNTER_EVIDENCE_OBSERVED";
        }
    }

    public bool TryResolve(string tagId, bool passed)
    {
        MathMisconceptionEntry e = Find(tagId);
        if (e == null) { return false; }
        if (!passed)
        {
            Trigger(tagId);
            return false;
        }
        if (!e.VisualCheckAchieved) { return false; }
        e.TransferStreak = e.TransferStreak + 1;
        if (e.TransferStreak >= 2)
        {
            e.Status = "CLEARED";
            return true;
        }
        return false;
    }

    public static MathTransferItem SampleTransferForTag(string tag)
    {
        if (tag == "M_MATH_TRI_INEQ_IGNORE") { return new MathTransferItem("M1_TRI_INEQ_01", tag, "三角形两边 3 和 7，第三边为奇数，共有几种？", "2 种", "3 种（5,7,9）", "4 种", 1, "4 < x < 10 内奇数为 5、7、9。", ""); }
        if (tag == "M_MATH_TRI_ALTITUDE_OUT") { return new MathTransferItem("M1_ALT_OUT_01", tag, "高 AD 与 AB、AC 夹角 40° 和 20°，则 ∠BAC 为？", "60°", "60° 或 20°", "20°", 1, "分形内高(相加)与钝角形外高(相减)两类。", ""); }
        if (tag == "M_MATH_CONG_VERTEX_ORDER") { return new MathTransferItem("M1_VERTEX_03", tag, "△ABC 绕 A 旋转得 △ADE（B↔D, C↔E），规范写法是？", "△ABC ≌ △AED", "△ABC ≌ △ADE", "△ABC ≌ △DAE", 1, "对应顶点顺序必须严格对齐。", ""); }
        if (tag == "M_MATH_CONG_SSA_AAA") { return new MathTransferItem("M1_SSA_01", tag, "已知 AB=DE, AC=DF，补哪项仍不能证全等？", "∠A=∠D", "BC=EF", "∠B=∠E", 2, "∠B 不是夹角，构成 SSA 伪证。", ""); }
        if (tag == "M_MATH_CONG_HL_NON_RIGHT") { return new MathTransferItem("M1_HL_01", tag, "用 HL 证全等前必须先具备的前提条件是？", "先证两三角形是直角三角形（Rt△）", "任意等腰三角形即可", "两角相等即可", 0, "HL 仅适用于直角三角形。", ""); }
        if (tag == "M_MATH_BISECTOR_NO_PERP") { return new MathTransferItem("M1_BISEC_01", tag, "P 在 ∠AOB 平分线上，PD⊥OA=4，E 在 OB 上则 PE？", "恒等于 4", "PE ≥ 4（仅垂线段取等）", "PE ≤ 4", 1, "斜线段长度大于垂线段距离。", "phy_opt_reflection"); }
        if (tag == "M_MATH_SHORTEST_PATH_SAME") { return new MathTransferItem("M1_SHORT_01", tag, "河岸同侧两村 A、B 找泵站 P 使 PA+PB 最短应？", "对定点 A 作对称点 A' 连 A'B 交河岸", "直接连 AB 延长", "对动点 P 作对称", 0, "轴对称拉直折线，同平面镜最短光路。", "phy_opt_plane_mirror"); }
        if (tag == "M_MATH_ISO_CASE_OMIT") { return new MathTransferItem("M1_ISO_CASE_01", tag, "等腰三角形两边 3 和 7，其周长为？", "13 或 17", "17（3,3,7 舍去）", "13", 1, "3+3<7 违背三边不等式须舍去。", ""); }
        if (tag == "M_MATH_ISO_3LINES_NON_APEX") { return new MathTransferItem("M1_3LINES_02", tag, "等腰 △ABC（AB=AC）中哪条线满足三线合一？", "顶角 ∠BAC 平分线", "底角平分线", "腰 AB 上的高", 0, "非等边等腰三角形三线合一仅限顶角与底边。", ""); }
        if (tag == "M_MATH_SQRT_ARITH_CONFUSE") { return new MathTransferItem("M2_SQRT_01", tag, "√16 的平方根是？", "±4", "4", "±2", 2, "先算 √16=4，再求 4 的平方根得 ±2。", ""); }
        if (tag == "M_MATH_SQRT_SQUARE_ABS") { return new MathTransferItem("M2_ABS_02", tag, "当 x < 2 时，√((x-2)²) = ？", "x - 2", "2 - x", "±(x-2)", 1, "√(a²)=|a|，因 x-2<0 故等于 2-x。", ""); }
        if (tag == "M_MATH_CBRT_SIGN_CONFUSE") { return new MathTransferItem("M2_CBRT_01", tag, "-8 的立方根是？", "无意义", "±2", "-2", 2, "立方根唯一且与原数同号。", ""); }
        if (tag == "M_MATH_IRRATIONAL_FRAC_PI") { return new MathTransferItem("M2_IRRAT_01", tag, "-22/7, π/3, √9, -√5 中无理数个数是？", "1 个", "2 个（π/3 与 -√5）", "3 个", 1, "π/3 分子非整数仍是无理数。", ""); }
        if (tag == "M_MATH_APPROX_TRAILING_ZERO") { return new MathTransferItem("M2_APPROX_01", tag, "科学记数法 3.20×10⁴ 精确到哪一位？", "百分位", "百位", "千位", 1, "还原为 32000，末位 0 在百位。", "chem_intro_method"); }
        if (tag == "M_MATH_PYTH_HYPOT_ASSUME") { return new MathTransferItem("M3_HYPOT_01", tag, "直角三角形两边 3 和 4，第三边长是？", "只能是 5", "5 或 √7", "5 或 7", 1, "4 可作直角边也可作斜边。", ""); }
        if (tag == "M_MATH_PYTH_MAX_SIDE_CHECK") { return new MathTransferItem("M3_CONV_01", tag, "三边 AB=13, BC=5, AC=12 的直角顶点是？", "A", "C（正对最大边 13）", "B", 1, "最大边 AB 所对的角 ∠C=90°。", ""); }
        if (tag == "M_MATH_PYTH_FOLD_EQ_MISS") { return new MathTransferItem("M3_FOLD_01", tag, "矩形 6×8 沿 AE 折叠使 B 落 AC 上 F，设 BE=x，方程为？", "x²+4²=(8-x)²", "x²+6²=8²", "x²+8²=(10-x)²", 0, "Rt△EFC 三边为 4, x, 8-x。", "phy_sound_propagation"); }
        if (tag == "M_MATH_COORD_AXIS_DIST_SWAP") { return new MathTransferItem("M4_DIST_01", tag, "点 P(-3,4) 到 x 轴和 y 轴距离分别是？", "3 和 4", "4 和 3", "-3 和 4", 1, "到 x 轴看 |y|=4，到 y 轴看 |x|=3。", ""); }
        if (tag == "M_MATH_COORD_SYM_SHIFT_SIGN") { return new MathTransferItem("M4_SYM_01", tag, "A(3,4) 关于 x 轴和 y 轴对称点分别是？", "(-3,4), (3,-4)", "(3,-4), (-3,4)", "(-3,-4), (4,3)", 1, "关于哪轴对称哪轴坐标不变。", "phy_opt_plane_mirror"); }
        if (tag == "M_MATH_FUNC_MULTI_Y_DOMAIN") { return new MathTransferItem("M5_DOM_02", tag, "y = √(x+2)/(x-1) 自变量取值范围是？", "x ≥ -2", "x ≥ -2 且 x ≠ 1", "x > -2", 1, "根号非负且分母不为 0。", ""); }
        if (tag == "M_MATH_LINEAR_K_ZERO_MISS") { return new MathTransferItem("M5_KZERO_01", tag, "y=(m-3)x^(m²-8)+m+1 是一次函数，则 m=？", "±3", "-3", "3", 1, "m=3 使一次项系数为 0 必须舍去。", ""); }
        if (tag == "M_MATH_LINEAR_KB_SHIFT_RULE") { return new MathTransferItem("M5_SHIFT_01", tag, "y=-2x+3 右移 2 再下移 1，解析式为？", "y=-2x", "y=-2x+6", "y=-2x-2", 1, "y=-2(x-2)+3-1=-2x+6。", "phy_motion_st_vt_graph"); }
        if (tag == "M_MATH_PIECEWISE_SLOPE_ORIGIN") { return new MathTransferItem("M5_PIECE_01", tag, "阶梯水费第二段过 (15,45) 与 (20,65)，解析式为？", "y=4x", "y=4x-15", "y=3x+5", 1, "不过原点须设 y=kx+b 代两端点。", "phy_phase_melting"); }
        return new MathTransferItem("M5_INEQ_01", "M_MATH_INEQ_GRAPH_ABOVE_X", "l1 与 l2 交于 P(-1,2)，左侧 l1 在上方，y1>y2 解集？", "x < -1", "x > -1", "y > 2", 0, "看上方区域在 x 轴上的投影 x < -1。", "");
    }
}
