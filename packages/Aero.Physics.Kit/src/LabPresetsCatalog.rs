module Aero.Physics.Kit;

import RealScript.Math;

// Factory, shared deterministic math helpers (matching C++ physics_core),
// and multi-item isomorphic transfer bank rotation for Grade-8 Fall labs.
public class LabPresetsCatalog
{
    public static string Fmt1(float v)
    {
        bool neg = v < 0.0f;
        float av = neg ? -v : v;
        int scaled = (int)(av * 10.0f + 0.5f);
        if (scaled == 0) { neg = false; }
        int whole = scaled / 10;
        int frac = scaled - whole * 10;
        string s = ("" + whole) + "." + ("" + frac);
        return neg ? ("-" + s) : s;
    }

    public static string Fmt2(float v)
    {
        bool neg = v < 0.0f;
        float av = neg ? -v : v;
        int scaled = (int)(av * 100.0f + 0.5f);
        if (scaled == 0) { neg = false; }
        int whole = scaled / 100;
        int frac = scaled - whole * 100;
        string fStr = frac < 10 ? ("0" + frac) : ("" + frac);
        string s = ("" + whole) + "." + fStr;
        return neg ? ("-" + s) : s;
    }

    // Exact inverse tangent in degrees for x >= 0 via binary search (zero extra Math deps).
    // Matches C++ OpticsEngine::EvaluatePlaneMirror visualAngleDeg = 2 * atan(h / (2*(u+v))).
    public static float AtanDeg(float x)
    {
        if (x <= 0.0f) { return 0.0f; }
        float lo = 0.0f;
        float hi = 89.9f;
        int i = 0;
        while (i < 24)
        {
            float mid = (lo + hi) * 0.5f;
            float rad = mid * 0.01745329252f;
            if (Math.Sinf(rad) < x * Math.Cosf(rad)) { lo = mid; } else { hi = mid; }
            i = i + 1;
        }
        return (lo + hi) * 0.5f;
    }

    public static float PlaneMirrorVisualAngleDeg(float objectHeightCm, float uCm)
    {
        float safeU = Math.Clampf(uCm, 20.0f, 400.0f);
        float totalDist = 2.0f * safeU;
        return 2.0f * AtanDeg(objectHeightCm / (2.0f * totalDist));
    }

    // Natural logarithm via range reduction + odd Taylor series (zero extra Math deps).
    public static float Ln(float x)
    {
        if (x <= 0.0f) { return 0.0f; }
        float v = x;
        float acc = 0.0f;
        while (v >= 2.0f) { v = v * 0.5f; acc = acc + 0.69314718f; }
        while (v < 0.5f) { v = v * 2.0f; acc = acc - 0.69314718f; }
        float z = (v - 1.0f) / (v + 1.0f);
        float z2 = z * z;
        float term = z;
        int n = 1;
        while (n <= 13)
        {
            acc = acc + 2.0f * term / (float)n;
            term = term * z2;
            n = n + 2;
        }
        return acc;
    }

    // Natural exponential via range reduction + Taylor series (zero extra Math deps).
    public static float Exp(float x)
    {
        float cx = Math.Clampf(x, -20.0f, 20.0f);
        int k = (int)(cx / 0.69314718f);
        float r = cx - (float)k * 0.69314718f;
        float sum = 1.0f;
        float term = 1.0f;
        int n = 1;
        while (n <= 10)
        {
            term = term * r / (float)n;
            sum = sum + term;
            n = n + 1;
        }
        while (k > 0) { sum = sum * 2.0f; k = k - 1; }
        while (k < 0) { sum = sum * 0.5f; k = k + 1; }
        return sum;
    }

    // Matches C++ AcousticsEngine::ComputeBellJarAudibleDb (logarithmic: baseDb + 10*log10(P/P0)).
    public static float ComputeBellJarDb(float pressureKpa, float baseDb)
    {
        float p = Math.Clampf(pressureKpa, 0.0f, 101.325f);
        if (p <= 0.001f || baseDb <= 0.0f) { return 0.0f; }
        float ratio = p / 101.325f;
        float db = baseDb + 4.3429448f * Ln(ratio);
        return db > 0.0f ? db : 0.0f;
    }

    // Matches C++ ThermalPhaseEngine::ComputeBoilingPointC (Clausius-Clapeyron curve, 50..150 kPa).
    public static float ComputeBoilingPointC(float pressureKpa)
    {
        float p = Math.Clampf(pressureKpa, 50.0f, 150.0f);
        float invT = (1.0f / 373.15f) - 0.000204476f * Ln(p / 101.325f);
        if (invT <= 0.000001f) { return 120.0f; }
        return (1.0f / invT) - 273.15f;
    }

    public static TransferQuizItem MakeTransferItem(
        string id,
        string tag,
        string prompt,
        string optA,
        string optB,
        string optC,
        int correctIdx,
        string mathGapId,
        string mathCue,
        string explanation)
    {
        TransferQuizItem q = new TransferQuizItem();
        q.ItemId = id;
        q.TargetTag = tag;
        q.Prompt = prompt;
        q.OptionA = optA;
        q.OptionB = optB;
        q.OptionC = optC;
        q.CorrectIndex = correctIdx;
        q.MathGapId = mathGapId;
        q.MathProbeCue = mathCue;
        q.Explanation = explanation;
        return q;
    }

    public static TransferQuizItem TransferItemFromVariant(PatternBankEntry pat, PatternBankVariant v, string targetTag)
    {
        TransferQuizItem q = new TransferQuizItem();
        q.ItemId = v.Id;
        q.TargetTag = targetTag != "" ? targetTag : "";
        q.PatternId = pat != null ? pat.Id : "";
        if (pat != null && pat.ConceptIdsCsv != "")
        {
            string[] cs = GeneratedPhysicsPatternBank.SplitPacked(pat.ConceptIdsCsv, ",");
            if (cs.Length > 0) { q.ConceptId = cs[0]; }
        }
        q.Tier = v.Tier;
        q.ExplicitG = v.ExplicitG;
        q.Prompt = v.ExplicitG != "" && !v.Stem.Contains(v.ExplicitG) ? (v.Stem + "（" + v.ExplicitG + "）") : v.Stem;
        q.DiagramKind = v.DiagramKind;
        q.DiagramParamsJson = v.DiagramParamsJson;
        q.DiagramCaption = v.DiagramCaption;
        q.Explanation = v.SolutionSummary;
        q.MathProbeCue = pat != null ? pat.ModelStrategy : "";
        if (v.Options != null)
        {
            int i = 0;
            while (i < v.Options.Length && i < 4)
            {
                PatternBankOption o = v.Options[i];
                string labeled = o.Key + ". " + o.Text;
                if (i == 0) { q.OptionA = labeled; q.DiagA = o.Diagnostic; q.FailTagA = o.MisconceptionTag; }
                else if (i == 1) { q.OptionB = labeled; q.DiagB = o.Diagnostic; q.FailTagB = o.MisconceptionTag; }
                else if (i == 2) { q.OptionC = labeled; q.DiagC = o.Diagnostic; q.FailTagC = o.MisconceptionTag; }
                else if (i == 3) { q.OptionD = labeled; q.DiagD = o.Diagnostic; q.FailTagD = o.MisconceptionTag; }
                if (o.IsPass) { q.CorrectIndex = i; }
                if (q.TargetTag == "" && !o.IsPass && o.MisconceptionTag != "" && o.MisconceptionTag.StartsWith("M_"))
                {
                    q.TargetTag = o.MisconceptionTag;
                }
                i = i + 1;
            }
        }
        return q;
    }

    // SSOT lookup from GeneratedPhysicsPatternBank by misconception tag (rotates away from excludeItemId).
    public static TransferQuizItem NextTransferItemFromBank(string tag, string excludeItemId, int termFilter)
    {
        if (!GeneratedPhysicsPatternBank.HasContent() || tag == null || tag == "") { return null; }
        int[] chs = GeneratedPhysicsPatternBank.GetChapterIds();
        TransferQuizItem fallback = null;
        int ci = 0;
        while (ci < chs.Length)
        {
            int ch = chs[ci];
            bool matchTerm = (termFilter < 0) || (termFilter == 0 && ch <= 5) || (termFilter == 1 && ch >= 6);
            if (matchTerm)
            {
                PatternBankEntry[] pats = GeneratedPhysicsPatternBank.GetPatternsForChapter(ch);
                int pi = 0;
                while (pi < pats.Length)
                {
                    PatternBankEntry pat = pats[pi];
                    bool patMatchesTag = pat.MisconceptionTagsCsv != "" && pat.MisconceptionTagsCsv.Contains(tag);
                    if (pat.Variants != null)
                    {
                        int vi = 0;
                        while (vi < pat.Variants.Length)
                        {
                            PatternBankVariant v = pat.Variants[vi];
                            bool vMatches = patMatchesTag;
                            if (!vMatches && v.Options != null)
                            {
                                int oi = 0;
                                while (oi < v.Options.Length)
                                {
                                    if (v.Options[oi].MisconceptionTag == tag) { vMatches = true; break; }
                                    oi = oi + 1;
                                }
                            }
                            if (vMatches)
                            {
                                TransferQuizItem cand = TransferItemFromVariant(pat, v, tag);
                                if (cand.ItemId != excludeItemId) { return cand; }
                                if (fallback == null) { fallback = cand; }
                            }
                            vi = vi + 1;
                        }
                    }
                    pi = pi + 1;
                }
            }
            ci = ci + 1;
        }
        return fallback;
    }

    // Rotates to an alternate isomorphic question (SSOT 4-option bank first, legacy fallback).
    public static TransferQuizItem NextTransferItem(string tag, string excludeItemId)
    {
        TransferQuizItem bankItem = NextTransferItemFromBank(tag, excludeItemId, 0);
        if (bankItem != null) { return bankItem; }
        if (tag == "M_SOUND_PITCH_LOUDNESS")
        {
            string cue = "横轴表示时间，纵轴表示瞬时信号。比较等时窗内的周期数和偏离平衡位置的最大值。";
            if (excludeItemId == "tr_ch1_pitch_loudness_01")
            {
                return MakeTransferItem(
                    "tr_ch1_pitch_bottle_02", tag,
                    "两个相同的玻璃瓶装有不同高度的水（甲瓶水多、乙瓶水少）。对着瓶口吹气和用筷子敲击瓶身，音调更高的分别是哪一瓶？",
                    "A. 吹气时甲瓶音调高，敲击时乙瓶音调高",
                    "B. 吹气和敲击都是甲瓶音调更高",
                    "C. 吹气时乙瓶音调高，敲击时甲瓶音调高",
                    0, "math_wave_axes", cue,
                    "吹气发声体是空气柱（甲瓶空气柱短、频率高）；敲击发声体是瓶和水（乙瓶水少质量小、频率高）。");
            }
            return MakeTransferItem(
                "tr_ch1_pitch_loudness_01", tag,
                "相同 10 ms 窗口内，波形 A 上下很高但只有 2 个波峰，波形 B 较矮但有 6 个波峰。哪一段声音更尖细（音调更高）？",
                "A. 波形 A，因为波峰上下更高",
                "B. 一样尖细，因为都在 10 ms 窗口内",
                "C. 波形 B，因为单位时间内波峰更密集（频率更高）",
                2, "math_wave_axes", cue,
                "音调看横轴时间窗口内的波峰疏密(频率)，响度看纵轴高度(振幅)。");
        }
        if (tag == "M_SOUND_SPEED_LOUDNESS")
        {
            string cue = "用 v = s/t 检查：两列波走过相同 340 m 用时相等，说明声速只与介质与温度有关，与振幅无关。";
            if (excludeItemId == "tr_ch1_speed_loudness_01")
            {
                return MakeTransferItem(
                    "tr_ch1_speed_pipe_02", tag,
                    "在一根足够长且灌满水的钢管（铁管）一端重敲一下，另一端耳朵贴近管壁的同学最多能听到几声敲击声？最先到达的是通过哪种介质传播的？",
                    "A. 3 声，最先到达的是通过钢管管壁传播的声音",
                    "B. 1 声，因为三种介质声速相同",
                    "C. 3 声，最先到达的是通过空气传播的声音",
                    0, "math_ratio_svt", cue,
                    "一般情况下 v_固体 > v_液体 > v_气体（钢铁约 5200 m/s > 水 1500 m/s > 空气 340 m/s），铁管传来的声音最先到达。");
            }
            return MakeTransferItem(
                "tr_ch1_speed_loudness_01", tag,
                "在 15°C 的安静操场上，小华用力重敲一面大鼓，小明同时在同一位置轻轻敲击另一面同款大鼓。340 m 外的终点裁判员听到的情况是？",
                "A. 先听到重敲的鼓声，因为响度大传得更快",
                "B. 同时听到两声（都在 1.0 s 后到达），只是重敲的听起来更响",
                "C. 轻敲的鼓声先到达，因为振幅小阻力小",
                1, "math_ratio_svt", cue,
                "声速只与传播介质种类和温度有关，与响度无关；15°C 空气中声速均为 340 m/s，走完 340 m 均需 1.0 s。");
        }
        if (tag == "M_SOUND_STOP_VIBRATION")
        {
            string cue = "区分“发声体停止产生新声波”与“已离开声源的声波继续在介质中传播”。";
            if (excludeItemId == "tr_ch1_stop_vibration_01")
            {
                return MakeTransferItem(
                    "tr_ch1_vacuum_bell_02", tag,
                    "把正在响铃的闹钟放入玻璃罩并持续抽气，听到的铃声越来越小直至几乎听不见。由此科学推理得出的核心结论是？",
                    "A. 抽气导致闹钟电池没电、停止了振动",
                    "B. 声音的传播需要介质，真空不能传声",
                    "C. 气压越低，声音的传播速度越快",
                    1, "math_ratio_svt", cue,
                    "随着罩内空气越来越稀薄，响度趋近 0 dB，实验事实加科学推理得出“真空不能传声”。");
            }
            return MakeTransferItem(
                "tr_ch1_stop_vibration_01", tag,
                "敲响音叉后迅速用手捏住叉股使其立即停止振动，下列说法正确的是？",
                "A. 音叉停止振动，已经传到远处空气中的声波也会瞬间消失",
                "B. 捏住音叉后，音叉本身仍能继续发出微弱的新声音",
                "C. 音叉不再产生新的声波，但此前已进入空气的声波仍会继续向前传播",
                2, "", cue,
                "发声体振动停止意味着发声停止，但已经离开发声体的空气疏密波仍继续以声速传播。");
        }
        if (tag == "M_OPT_MIRROR_SIZE")
        {
            string cue = "区分轴对称成像的几何高度(像高=物高、像距=物距)与人眼视角夹角(近大远小)。";
            if (excludeItemId == "tr_ch2_mirror_size_01")
            {
                return MakeTransferItem(
                    "tr_ch2_mirror_dist_02", tag,
                    "一只小鸟距离平静湖面 4 m 水平飞过，湖水深 2 m，此时小鸟在湖中的倒影距离小鸟本身多远？",
                    "A. 4 m",
                    "B. 6 m",
                    "C. 8 m",
                    2, "math_symmetry_visual_angle", cue,
                    "平静湖面相当于平面镜，像与物对称（与水深无关），像距水面 4 m，故像与小鸟相距 4 m + 4 m = 8 m。");
            }
            return MakeTransferItem(
                "tr_ch2_mirror_size_01", tag,
                "身高 1.65 m 的同学站在竖直平面镜前 1 m 处，向后退到距镜面 3 m 处时，镜中像的高度是多少？",
                "A. 仍然等于 1.65 m，只是人眼视角张角变小",
                "B. 小于 1.65 m，因为离镜子越远像越小",
                "C. 等于 0.55 m，缩小为原来的三分之一",
                0, "math_symmetry_visual_angle", cue,
                "平面镜成像始终与物体等大，离远觉得变小是因为人眼视角夹角减小。");
        }
        if (tag == "M_OPT_REFLECT_ANGLE")
        {
            string cue = "法线垂直于镜面，入射角与光线-镜面夹角互余(之和为 90 度)；镜面转过 Δθ 时法线同步转 Δθ。";
            if (excludeItemId == "tr_ch2_reflect_angle_01")
            {
                return MakeTransferItem(
                    "tr_ch2_reflect_angle_02", tag,
                    "入射光线保持方向不变，当平面镜绕入射点逆时针转动 10° 时，法线和反射光线分别转过多少度？",
                    "A. 法线转 10°，反射光线转 10°",
                    "B. 法线转 10°，反射光线转 20°",
                    "C. 法线不动，反射光线转 10°",
                    1, "math_complementary_angle", cue,
                    "镜面转 10° 时法线同步转 10°，入射角与反射角各变 10°，反射光线共转过 20°。");
            }
            return MakeTransferItem(
                "tr_ch2_reflect_angle_01", tag,
                "激光斜射向平面镜，入射光线与镜面夹角为 35°。保持入射光不变，转动镜面使其与镜面夹角变为 25°，此时反射角是多少？",
                "A. 25°",
                "B. 55°",
                "C. 65°",
                2, "math_complementary_angle", cue,
                "法线垂直于镜面，新入射角为 90° - 25° = 65°，由反射定律可知反射角等于入射角，也为 65°。");
        }
        if (tag == "M_OPT_SHADOW_IMAGE")
        {
            string cue = "小孔成像中物距与像距构成相似三角形，像的形状只与发光体有关，大小与像距/物距成正比。";
            if (excludeItemId == "tr_ch2_pinhole_01")
            {
                return MakeTransferItem(
                    "tr_ch2_pinhole_02", tag,
                    "在小孔成像实验中，保持蜡烛和光屏不动，只把带小孔的挡板向蜡烛方向移动，屏上的倒立烛焰像会怎样变化？",
                    "A. 保持原来大小不变",
                    "B. 变小且变为正立的像",
                    "C. 变大（像距与物距之比增大）",
                    2, "math_similar_triangle", cue,
                    "小孔板移近蜡烛时物距减小、像距增大，由相似三角形比例关系可知倒立实像变大。");
            }
            return MakeTransferItem(
                "tr_ch2_pinhole_01", tag,
                "晴朗夏日树荫下地面有许多圆形亮斑。把树叶间缝隙换成更小的三角形孔，地面上亮斑的形状及成因是什么？",
                "A. 圆形亮斑，是太阳通过小孔成的倒立实像",
                "B. 三角形亮斑，是树叶缝隙的影子",
                "C. 三角形亮斑，是太阳经过小孔成的虚像",
                0, "math_similar_triangle", cue,
                "小孔成像由光的直线传播形成，孔够小时成太阳的倒立实像，与小孔形状无关。");
        }
        if (tag == "M_OPT_COLOR_DISPERSION")
        {
            string cue = "不透明物体只反射匹配色光；透明滤光片只透同色光，串联滤光取交集为空。";
            if (excludeItemId == "tr_ch2_dispersion_color_01")
            {
                return MakeTransferItem(
                    "tr_ch2_dispersion_color_02", tag,
                    "将白光依次串联通过理想红色滤光片和只透蓝光的理想蓝色滤光片，最后在白色光屏上会观察到什么？",
                    "A. 呈现紫色亮斑（红光与蓝光混合）",
                    "B. 几乎没有光透过，光屏呈暗黑色",
                    "C. 呈现白色亮斑",
                    1, "math_rgb_set_filter", cue,
                    "第一片红滤片只留红光，第二片蓝滤片挡住红光，串联滤光不是色光叠加。");
            }
            return MakeTransferItem(
                "tr_ch2_dispersion_color_01", tag,
                "演员穿白色上衣和红色长裙。当舞台追光灯只发纯绿光照射她时，观众看到上衣和长裙分别是什么颜色？",
                "A. 上衣绿色，长裙黑色",
                "B. 上衣白色，长裙红色",
                "C. 上衣绿色，长裙黄色",
                0, "math_rgb_set_filter", cue,
                "白衣反射绿光呈绿色；红裙只反射红光、吸收绿光，无光反射进人眼故呈黑色。");
        }
        if (tag == "M_LENS_HALF_BLOCK")
        {
            string cue = "物体每一点发出的无数条光线构成光束，遮挡上半部仅减少进光量(亮度减半)，会聚像点不变。";
            if (excludeItemId == "tr_ch3_lens_half_block_01")
            {
                return MakeTransferItem(
                    "tr_ch3_lens_bug_center_02", tag,
                    "用焦距 f = 10 cm 的照相机拍远处风景时，一只小飞虫停在镜头正中央的镜片表面上。拍出来的照片会出现什么现象？",
                    "A. 照片正中央出现清晰的大飞虫黑影",
                    "B. 照片上半部分彻底消失",
                    "C. 风景画面依然完整，不会出现飞虫清晰像，只是整体略微变暗",
                    2, "math_ray_bundle", cue,
                    "飞虫贴在镜片表面仅遮挡一小块通光面积，周围镜片仍会聚完整风景像，只是进光量略减。");
            }
            return MakeTransferItem(
                "tr_ch3_lens_half_block_01", tag,
                "蜡烛通过凸透镜在光屏上成清晰倒立实像。用黑纸挡住凸透镜上半部分后，光屏上烛焰的像会怎么变化？",
                "A. 像依然完整，只是整体亮度变暗",
                "B. 像缺掉上半部分，只剩下半截",
                "C. 像缺掉下半部分，因为成的是倒立的像",
                0, "math_ray_bundle", cue,
                "下半块透镜仍把来自烛焰每一点的光线会聚到同一像点，故像完整仅变暗。");
        }
        if (tag == "M_LENS_VIRTUAL_UNSEEN")
        {
            string cue = "关注 u < f 区间条件及两条发散射线的反向延长线交点。";
            if (excludeItemId == "tr_ch3_lens_virtual_01")
            {
                return MakeTransferItem(
                    "tr_ch3_lens_2f_02", tag,
                    "用凸透镜观察书本小字，想让看到的正立放大虚像更大一些（仍保持正立），应当如何移动凸透镜？",
                    "A. 在不超过一倍焦距 f 的前提下，适当远离书本（增大 u 靠近 f）",
                    "B. 把凸透镜紧贴书本（让 u 趋近于 0）",
                    "C. 把凸透镜拉到大于二倍焦距 2f 的位置",
                    0, "math_interval_reverse_ray", cue,
                    "成虚像区间 u < f 内物远像远像变大，u 越接近 f 放大倍数越大；超过 f 则翻转为倒立实像。");
            }
            return MakeTransferItem(
                "tr_ch3_lens_virtual_01", tag,
                "焦距 f = 10 cm 的凸透镜，蜡烛放在 u = 6 cm 处，透镜另一侧来回移动光屏都找不到清晰的像，正确原因是？",
                "A. 光具座太短，实像成在更远处",
                "B. u < f 时折射光线发散不能在光屏会聚，成正立放大虚像，需透过透镜观察",
                "C. 凸透镜在焦距以内不成像，眼睛也看不到",
                1, "math_interval_reverse_ray", cue,
                "当 u < f 时折射光线发散，光屏接不到实像，但人眼迎着发散光透过透镜可看到正立放大虚像。");
        }
        if (tag == "M_OPT_REFRACT_ALWAYS_NORMAL")
        {
            string cue = "比较法线两侧角的大小关系：空气中的角度始终大于水或玻璃中的角度。";
            if (excludeItemId == "tr_ch3_refract_reversible_01")
            {
                return MakeTransferItem(
                    "tr_ch3_refract_fish_02", tag,
                    "岸边看池塘里的鱼觉得比实际浅；潜水员潜入水底向上看岸边路灯，他看到的路灯位置与实际相比会怎样？",
                    "A. 比实际位置偏低",
                    "B. 比实际位置偏高",
                    "C. 与实际位置完全重合",
                    1, "math_angle_inequality", cue,
                    "路灯的光从空气斜射入水中时向法线偏折，潜水员沿折射光线反向延长看去，会觉得路灯偏高。");
            }
            return MakeTransferItem(
                "tr_ch3_refract_reversible_01", tag,
                "一束激光从水底斜射向空气水面时，关于折射光线偏折方向与角度大小，下列说法正确的是？",
                "A. 只要发生折射，光线就一定向法线靠拢",
                "B. 折射光线沿直线射出，不发生偏折",
                "C. 折射光线远离法线，空气中的折射角大于水中的入射角",
                2, "math_angle_inequality", cue,
                "光路可逆：光从空气入水靠近法线，从水入空气远离法线（能够射出水面时），始终是空气中的角更大。");
        }
        if (tag == "M_PHASE_TEMP_RISE")
        {
            string cue = "读取 T-t 分段函数图像：水平平台段表示随时间 t 推进，温度 T 保持恒定，吸热用于拆散晶格。";
            if (excludeItemId == "tr_ch4_temp_rise_melt_01")
            {
                return MakeTransferItem(
                    "tr_ch4_crystal_paraffin_02", tag,
                    "同时给海波和石蜡持续加热绘制 T-t 熔化曲线，哪一项是区分晶体（海波）与非晶体（石蜡）的关键图像特征？",
                    "A. 海波曲线有一段吸热但温度不变的水平平台，石蜡全程升温没有水平平台",
                    "B. 石蜡有固定熔点平台，海波没有固定熔点",
                    "C. 两者都有水平平台，只是石蜡熔化更快",
                    0, "math_piecewise_plateau", cue,
                    "晶体有固定熔点，熔化时在 T-t 图上呈现水平平台段；非晶体无固定熔点，温度持续上升。");
            }
            return MakeTransferItem(
                "tr_ch4_temp_rise_melt_01", tag,
                "对 0 C 的冰水混合物持续缓慢加热，在冰块全部熔化之前，温度计示数和吸收热量的去向如何？",
                "A. 只要持续吸热，温度就一定会不断升高",
                "B. 温度保持 0 C 不变（水平平台），热量用于拆散晶体规则晶格",
                "C. 温度不变说明这段时间没有吸收热量",
                1, "math_piecewise_plateau", cue,
                "晶体熔化持续吸热但温度锁在熔点不变，热量转化为晶格拆解势能。");
        }
        if (tag == "M_PHASE_BOIL_AT_100")
        {
            string cue = "判断热传递判据 ΔT = T外 - T内 = 0，温差为零时净热流归零。";
            if (excludeItemId == "tr_ch4_boil_double_cup_01")
            {
                return MakeTransferItem(
                    "tr_ch4_boil_pressure_02", tag,
                    "不把小试管从 100°C 大烧杯沸水中拿出，下面哪种办法能让小试管里的纯水真的沸腾起来？",
                    "A. 调大酒精灯火焰把大烧杯纯水烧到 110°C",
                    "B. 给小试管口密封接上针筒向外抽气降压，降低试管内水的沸点",
                    "C. 往小试管里加更多冷水",
                    1, "math_temp_diff_zero", cue,
                    "常压加大火力不能升高外杯纯水沸点；给小试管抽气降压可降低管内沸点，形成 ΔT > 0 持续吸热复沸。");
            }
            return MakeTransferItem(
                "tr_ch4_boil_double_cup_01", tag,
                "标准大气压下，大烧杯中盛有 100°C 沸水，把盛冷水的小试管浸入其中（不触底）。最终小试管里的水会怎样？",
                "A. 升到 100°C 后与大烧杯里的水一起沸腾",
                "B. 温度永远达不到 100°C",
                "C. 达到 100°C 但因内外温差 ΔT = 0 无法继续吸热，所以不会沸腾",
                2, "math_temp_diff_zero", cue,
                "沸腾需要达到沸点且继续吸热；套杯同温时 ΔT = 0，净热流归零故不能沸腾。");
        }
        if (tag == "M_PHASE_WHITE_GAS")
        {
            string cue = "水蒸气无色透明看不见，遇冷放热液化成液态小水滴才呈现白气。";
            if (excludeItemId == "tr_ch4_white_gas_kettle_01")
            {
                return MakeTransferItem(
                    "tr_ch4_white_gas_popsicle_02", tag,
                    "炎热夏天剥开冰棍，周围冒出向下沉的“白气”。这些“白气”的水蒸气原本来自哪里？",
                    "A. 来自周围较热的空气中，遇冷冰棍放热液化成小水滴",
                    "B. 来自冰棍内部熔化喷出的水蒸气",
                    "C. 来自冰棍升华直接变成的白色气体",
                    0, "", cue,
                    "周围空气中的水蒸气遇到低温冰棍放热液化成小水滴形成“白气”，冷空气密度大故下沉。");
            }
            return MakeTransferItem(
                "tr_ch4_white_gas_kettle_01", tag,
                "烧水时水壶嘴上方几厘米处冒出浓浓白气，但紧贴壶嘴口处反而透明看不见。关于白气本质正确的是？",
                "A. 白气是汽化产生的白色水蒸气",
                "B. 紧贴壶嘴口处没有水蒸气",
                "C. 白气是高温水蒸气遇冷空气液化形成的大量小水滴",
                2, "math_control_variable_rate", cue,
                "水蒸气是无色透明气体，飘出壶嘴遇冷液化成微小液滴散射光线形成白气。");
        }
        if (tag == "M_MOTION_AVG_SPEED")
        {
            string cue = "两段路程相等但用时不相等时，平均速度是总路程除以总时间（含停留），不能算术平均。";
            if (excludeItemId == "tr_ch5_avg_speed_01")
            {
                return MakeTransferItem(
                    "tr_ch5_avg_speed_02", tag,
                    "如果小车前 10 s 保持 2 m/s，后 10 s 保持 10 m/s（两段时间相等），全程平均速度是多少？",
                    "A. 3.33 m/s",
                    "B. 6.0 m/s",
                    "C. 8.0 m/s",
                    1, "math_weighted_ratio", cue,
                    "等时间分段时总路程 20 + 100 = 120 m，总时间 20 s，平均速度刚好等于 (2+10)/2 = 6.0 m/s。");
            }
            if (excludeItemId == "tr_ch5_avg_speed_02")
            {
                return MakeTransferItem(
                    "tr_ch5_avg_speed_stop_03", tag,
                    "小明骑行 900 m 共用骑行时间 150 s，途中因等红灯停留了 30 s。全程平均速度是多少？",
                    "A. 6.0 m/s（停留时间不计入总时间）",
                    "B. 7.5 m/s",
                    "C. 5.0 m/s（总路程 900 m 除以总时间 180 s）",
                    2, "math_weighted_ratio", cue,
                    "全程平均速度必须计入中途停留：总时间 180 s，v = 900 / 180 = 5.0 m/s。");
            }
            return MakeTransferItem(
                "tr_ch5_avg_speed_01", tag,
                "一辆小车沿直线跑完 100 m，前 50 m 速度为 2 m/s，后 50 m 速度为 10 m/s。全程的平均速度是多少？",
                "A. 3.33 m/s",
                "B. 6.0 m/s",
                "C. 5.0 m/s",
                0, "math_weighted_ratio", cue,
                "前 50 m 用时 25 s，后 50 m 用时 5 s，总时间 30 s，全程平均速度 v = 100 / 30 ≈ 3.33 m/s。");
        }
        // Default: M_MOTION_GRAPH_CONFUSE (rotates across 3 isomorphic items)
        string ch5Cue = "先读纵轴物理量(s 或 v)，再判斜率(s-t 水平线表示静止，v-t 水平线表示匀速)。";
        if (excludeItemId == "tr_ch5_graph_01")
        {
            return MakeTransferItem(
                "tr_ch5_graph_02", "M_MOTION_GRAPH_CONFUSE",
                "在 s-t 图像中，一条平行于时间轴且纵坐标为 s = 5 m 的水平直线，表示小车处于什么状态？",
                "A. 以 5 m/s 做匀速直线运动",
                "B. 静止在 5 m 刻度处",
                "C. 正在做加速运动",
                1, "math_coord_slope", ch5Cue,
                "s-t 图纵轴是路程/位置 s，时间推进而 s 始终停在 5 m，说明小车静止。");
        }
        if (excludeItemId == "tr_ch5_graph_02")
        {
            return MakeTransferItem(
                "tr_ch5_graph_slope_03", "M_MOTION_GRAPH_CONFUSE",
                "某小车的 s-t 图像在 0–2 s 从 0 m 上升到 6 m，在 2–5 s 保持 6 m 水平不动。那么 2–5 s 这一段的平均速度是多少？",
                "A. 2.0 m/s",
                "B. 1.2 m/s",
                "C. 0 m/s（该时间段内新增路程为 0）",
                2, "math_coord_slope", ch5Cue,
                "2–5 s 内路程增量 Δs = 6 m - 6 m = 0 m，因此该段平均速度为 0 m/s。");
        }
        return MakeTransferItem(
            "tr_ch5_graph_01", "M_MOTION_GRAPH_CONFUSE",
            "在 v-t 图像中，一条平行于时间轴且纵坐标为 v = 3 m/s 的水平直线，表示小车正在做什么运动？",
            "A. 以 3 m/s 做匀速直线运动",
            "B. 静止在 3 m 位置不动",
            "C. 速度随时间均匀增大",
            0, "math_coord_slope", ch5Cue,
            "v-t 图纵轴是速度 v，非零水平线表示任意时刻速度恒为 3 m/s，即匀速直线运动。");
    }

    public static InquiryLabState CreateCh1State()
    {
        InquiryLabState st = new InquiryLabState();
        st.ChapterId = 1;
        st.ExperimentId = 1;
        st.LabCode = "Ch1_Sound_Oscilloscope";
        st.ActiveMisconceptionTag = "M_SOUND_PITCH_LOUDNESS";
        st.MathLinkId = "math_wave_axes";
        st.MathProbeCue = "横轴表示时间，纵轴表示瞬时信号。比较等时窗内的周期数和偏离平衡位置的最大值。";
        st.SetImmediateMessage("先做上方猜想，再调频率与振幅观察波形。", "本地快轨");
        st.SetChips("频率→密", "振幅→高", "对比两项");
        st.SetPresetAction(true, "增振幅对比", "ch1_boost_amp");
        st.TransferItem = NextTransferItem("M_SOUND_PITCH_LOUDNESS", "");
        return st;
    }

    public static InquiryLabState CreateCh2State()
    {
        InquiryLabState st = new InquiryLabState();
        st.ChapterId = 2;
        st.ExperimentId = 1;
        st.LabCode = "Ch2_Optics_PlaneMirror";
        st.ActiveMisconceptionTag = "M_OPT_MIRROR_SIZE";
        st.MathLinkId = "math_symmetry_visual_angle";
        st.MathProbeCue = "区分轴对称成像的几何高度(像高=物高、像距=物距)与人眼视角夹角(近大远小)。";
        st.SetImmediateMessage("先做猜想，再拉远人物对比像高与视角。", "本地快轨");
        st.SetChips("像高不变", "视角变小", "看反射角");
        st.SetPresetAction(true, "拉远测高", "ch2_move_far");
        st.TransferItem = NextTransferItem("M_OPT_MIRROR_SIZE", "");
        return st;
    }

    public static InquiryLabState CreateCh3State()
    {
        InquiryLabState st = new InquiryLabState();
        st.ChapterId = 3;
        st.ExperimentId = 2;
        st.LabCode = "Ch3_Optics_ConvexLens";
        st.ActiveMisconceptionTag = "M_LENS_HALF_BLOCK";
        st.MathLinkId = "math_ray_bundle";
        st.MathProbeCue = "物体每一点发出的无数条光线构成光束，遮挡上半部仅减少进光量(亮度减半)，会聚像点不变。";
        st.SetImmediateMessage("先做猜想，再遮挡上半透镜看光路。", "本地快轨");
        st.SetChips("完整变暗", "缺一半?", "看下半束");
        st.SetPresetAction(true, "遮挡半镜", "ch3_toggle_block");
        st.TransferItem = NextTransferItem("M_LENS_HALF_BLOCK", "");
        return st;
    }

    public static InquiryLabState CreateCh4State()
    {
        InquiryLabState st = new InquiryLabState();
        st.ChapterId = 4;
        st.ExperimentId = 1;
        st.LabCode = "Ch4_Thermal_PhaseChange";
        st.ActiveMisconceptionTag = "M_PHASE_TEMP_RISE";
        st.MathLinkId = "math_piecewise_plateau";
        st.MathProbeCue = "读取 T-t 分段函数图像：水平平台段表示随时间 t 推进，温度 T 保持恒定，吸热用于拆散晶格。";
        st.SetImmediateMessage("先做猜想，再拖动游标看熔化平台。", "本地快轨");
        st.SetChips("平台恒温", "拆散晶格", "对比石蜡");
        st.SetPresetAction(true, "切套杯", "ch4_double_cup");
        st.TransferItem = NextTransferItem("M_PHASE_TEMP_RISE", "");
        return st;
    }

    public static InquiryLabState CreateCh5State()
    {
        InquiryLabState st = new InquiryLabState();
        st.ChapterId = 5;
        st.ExperimentId = 1;
        st.LabCode = "Ch5_Motion_DualGraph";
        st.ActiveMisconceptionTag = "M_MOTION_GRAPH_CONFUSE";
        st.MathLinkId = "math_coord_slope";
        st.MathProbeCue = "先读纵轴物理量(s 或 v)，再判斜率(s-t 水平线表示静止，v-t 水平线表示匀速)。";
        st.SetImmediateMessage("先做猜想，再切换模式对比 s-t 与 v-t。", "本地快轨");
        st.SetChips("s-t静止", "v-t匀速", "对比纵轴");
        st.SetPresetAction(true, "走停示例", "ch5_stop_segment");
        st.TransferItem = NextTransferItem("M_MOTION_GRAPH_CONFUSE", "");
        return st;
    }
}
