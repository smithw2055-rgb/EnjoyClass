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
        int whole = scaled / 10;
        int frac = scaled - whole * 10;
        string s = ("" + whole) + "." + ("" + frac);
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

    // Rotates to an alternate isomorphic question from transfer/ch1..ch5.json when retesting the same tag.
    public static TransferQuizItem NextTransferItem(string tag, string excludeItemId)
    {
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
                "B. 波形 B，因为单位时间内波峰更密集（频率更高）",
                "C. 一样尖细，因为都在 10 ms 窗口内",
                1, "math_wave_axes", cue,
                "音调看横轴时间窗口内的波峰疏密(频率)，响度看纵轴高度(振幅)。");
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
                "A. 小于 1.65 m，因为离镜子越远像越小",
                "B. 仍然等于 1.65 m，只是人眼视角张角变小",
                "C. 等于 0.55 m，缩小为原来的三分之一",
                1, "math_symmetry_visual_angle", cue,
                "平面镜成像始终与物体等大，离远觉得变小是因为人眼视角夹角减小。");
        }
        if (tag == "M_OPT_REFLECT_ANGLE")
        {
            return MakeTransferItem(
                "tr_ch2_reflect_angle_01", tag,
                "激光斜射向平面镜，入射光线与镜面夹角为 35°。保持入射光不变，转动镜面使其与镜面夹角变为 25°，此时反射角是多少？",
                "A. 25°",
                "B. 55°",
                "C. 65°",
                2, "math_complementary_angle",
                "法线垂直于镜面，入射角与光线-镜面夹角互余(之和为 90 度)。",
                "法线垂直于镜面，新入射角为 90° - 25° = 65°，由反射定律可知反射角等于入射角，也为 65°。");
        }
        if (tag == "M_OPT_SHADOW_IMAGE")
        {
            return MakeTransferItem(
                "tr_ch2_pinhole_01", tag,
                "晴朗夏日树荫下地面有许多圆形亮斑。把树叶间缝隙换成更小的三角形孔，地面上亮斑的形状及成因是什么？",
                "A. 三角形亮斑，是树叶缝隙的影子",
                "B. 圆形亮斑，是太阳通过小孔成的倒立实像",
                "C. 三角形亮斑，是太阳经过小孔成的虚像",
                1, "math_similar_triangle",
                "孔径足够小时，像的形状只与发光物体一致，与小孔形状无关。",
                "小孔成像由光的直线传播形成，孔够小时成太阳的倒立实像，与小孔形状无关。");
        }
        if (tag == "M_LENS_HALF_BLOCK")
        {
            string cue = "物体每一点发出的无数条光线构成光束，遮挡上半部仅减少进光量(亮度减半)，汇聚像点不变。";
            if (excludeItemId == "tr_ch3_lens_half_block_01")
            {
                return MakeTransferItem(
                    "tr_ch3_lens_bug_center_02", tag,
                    "用焦距 f = 10 cm 的照相机拍远处风景时，一只小飞虫停在镜头正中央的镜片表面上。拍出来的照片会出现什么现象？",
                    "A. 照片正中央出现清晰的大飞虫黑影",
                    "B. 风景画面依然完整，不会出现飞虫清晰像，只是整体略微变暗",
                    "C. 照片上半部分彻底消失",
                    1, "math_ray_bundle", cue,
                    "飞虫贴在镜片表面仅遮挡一小块通光面积，周围镜片仍汇聚完整风景像，只是进光量略减。");
            }
            return MakeTransferItem(
                "tr_ch3_lens_half_block_01", tag,
                "蜡烛通过凸透镜在光屏上成清晰倒立实像。用黑纸挡住凸透镜上半部分后，光屏上烛焰的像会怎么变化？",
                "A. 像缺掉上半部分，只剩下半截",
                "B. 像依然完整，只是整体亮度变暗",
                "C. 像缺掉下半部分，因为成的是倒立的像",
                1, "math_ray_bundle", cue,
                "下半块透镜仍把来自烛焰每一点的光线汇聚到同一像点，故像完整仅变暗。");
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
            return MakeTransferItem(
                "tr_ch4_boil_double_cup_01", tag,
                "标准大气压下，大烧杯中盛有 100°C 沸水，把盛冷水的小试管浸入其中（不触底）。最终小试管里的水会怎样？",
                "A. 升到 100°C 后与大烧杯里的水一起沸腾",
                "B. 达到 100°C 但因内外温差 ΔT = 0 无法继续吸热，所以不会沸腾",
                "C. 温度永远达不到 100°C",
                1, "math_temp_diff_zero",
                "判断热传递判据 ΔT = T外 - T内 = 0，温差为零时净热流归零。",
                "沸腾需要达到沸点且继续吸热；套杯同温时 ΔT = 0，净热流归零故不能沸腾。");
        }
        if (tag == "M_PHASE_WHITE_GAS")
        {
            return MakeTransferItem(
                "tr_ch4_white_gas_kettle_01", tag,
                "烧水时水壶嘴上方几厘米处冒出浓浓白气，但紧贴壶嘴口处反而透明看不见。关于白气本质正确的是？",
                "A. 白气是汽化产生的白色水蒸气",
                "B. 白气是高温水蒸气遇冷空气液化形成的大量小水滴",
                "C. 紧贴壶嘴口处没有水蒸气",
                1, "math_piecewise_plateau",
                "水蒸气无色透明看不见，遇冷放热液化成液态小水滴才呈现白气。",
                "水蒸气是无色透明气体，飘出壶嘴遇冷液化成微小液滴散射光线形成白气。");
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
            "A. 静止在 3 m 位置不动",
            "B. 以 3 m/s 做匀速直线运动",
            "C. 速度随时间均匀增大",
            1, "math_coord_slope", ch5Cue,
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
        st.SetImmediateMessage("先完成上方盲猜预测，再调节频率(音调)与振幅(响度)，观察蓝色波峰疏密与橙色高度的变化。", "L1 本地快轨");
        st.SetChips("频率越高波峰越密", "振幅越大波峰越高", "帮我对比音调与响度");
        st.SetPresetAction(true, "保持 440Hz 增大振幅", "ch1_boost_amp");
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
        st.SetImmediateMessage("先完成盲猜预测，再拖动镜前人物或点击工具栏拉远至 240 cm，对比上方青碧色像高标尺与下方人眼视角锥！", "L1 本地快轨");
        st.SetChips("像高始终等于物高 160cm", "离远只是人眼视角变小", "切到反射量角器看看");
        st.SetPresetAction(true, "一键拉远至 240 cm 测高", "ch2_move_far");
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
        st.MathProbeCue = "物体每一点发出的无数条光线构成光束，遮挡上半部仅减少进光量(亮度减半)，汇聚像点不变。";
        st.SetImmediateMessage("先锁定你的盲猜预测，再点击「遮挡上半透镜」观察 21 条光束穿过下半镜汇聚到同一像点的过程。", "L1 本地快轨");
        st.SetChips("像依然完整但变暗了", "像好像少了一半", "高亮下半透镜汇聚光束");
        st.SetPresetAction(true, "一键遮挡上半透镜", "ch3_toggle_block");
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
        st.SetImmediateMessage("先完成盲猜预测，再拖动下方 T-t 曲线游标进入 BC 熔化平台，观察蓝色动能条锁温与橙色晶格势能条增长！", "L1 本地快轨");
        st.SetChips("熔化平台温度锁在熔点不变", "热量用来拆散规则晶格", "切到石蜡对比非晶体曲线");
        st.SetPresetAction(true, "一键切换双层套杯 ΔT=0", "ch4_double_cup");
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
        st.SetImmediateMessage("先完成盲猜预测，再切换「静止 / 匀速 / 三段走走停停」或直接拖动画布，对比 s-t 与 v-t 水平线。", "L1 本地快轨");
        st.SetChips("s-t水平线说明没动", "v-t水平线说明匀速", "高亮双图纵轴对比");
        st.SetPresetAction(true, "切到三段走走停停", "ch5_stop_segment");
        st.TransferItem = NextTransferItem("M_MOTION_GRAPH_CONFUSE", "");
        return st;
    }
}
