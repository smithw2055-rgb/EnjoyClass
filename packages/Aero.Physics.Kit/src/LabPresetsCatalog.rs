module Aero.Physics.Kit;

// Factory & shared formatting helpers for Grade-8 Fall InquiryLabState presets.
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
        st.TransferItem.ItemId = "tr_ch1_pitch_loudness_01";
        st.TransferItem.TargetTag = "M_SOUND_PITCH_LOUDNESS";
        st.TransferItem.Prompt = "相同 10 ms 窗口内，波形 A 上下很高但只有 2 个波峰，波形 B 较矮但有 6 个波峰。哪一段声音更尖细（音调更高）？";
        st.TransferItem.OptionA = "A. 波形 A，因为波峰上下更高";
        st.TransferItem.OptionB = "B. 波形 B，因为单位时间内波峰更密集（频率更高）";
        st.TransferItem.OptionC = "C. 一样尖细，因为都在 10 ms 窗口内";
        st.TransferItem.CorrectIndex = 1;
        st.TransferItem.MathGapId = "math_wave_axes";
        st.TransferItem.MathProbeCue = st.MathProbeCue;
        st.TransferItem.Explanation = "音调看横轴时间窗口内的波峰疏密(频率)，响度看纵轴高度(振幅)。";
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
        st.TransferItem.ItemId = "tr_ch2_mirror_size_01";
        st.TransferItem.TargetTag = "M_OPT_MIRROR_SIZE";
        st.TransferItem.Prompt = "身高 1.65 m 的同学站在竖直平面镜前 1 m 处，向后退到距镜面 3 m 处时，镜中像的高度是多少？";
        st.TransferItem.OptionA = "A. 小于 1.65 m，因为离镜子越远像越小";
        st.TransferItem.OptionB = "B. 仍然等于 1.65 m，只是人眼视角张角变小";
        st.TransferItem.OptionC = "C. 等于 0.55 m，缩小为原来的三分之一";
        st.TransferItem.CorrectIndex = 1;
        st.TransferItem.MathGapId = "math_symmetry_visual_angle";
        st.TransferItem.MathProbeCue = st.MathProbeCue;
        st.TransferItem.Explanation = "平面镜成像始终与物体等大，离远觉得变小是因为人眼视角夹角减小。";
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
        st.TransferItem.ItemId = "tr_ch3_lens_half_block_01";
        st.TransferItem.TargetTag = "M_LENS_HALF_BLOCK";
        st.TransferItem.Prompt = "蜡烛通过凸透镜在光屏上成清晰倒立实像。用黑纸挡住凸透镜上半部分后，光屏上烛焰的像会怎么变化？";
        st.TransferItem.OptionA = "A. 像缺掉上半部分，只剩下半截";
        st.TransferItem.OptionB = "B. 像依然完整，只是整体亮度变暗";
        st.TransferItem.OptionC = "C. 像缺掉下半部分，因为成的是倒立的像";
        st.TransferItem.CorrectIndex = 1;
        st.TransferItem.MathGapId = "math_ray_bundle";
        st.TransferItem.MathProbeCue = st.MathProbeCue;
        st.TransferItem.Explanation = "下半块透镜仍把来自烛焰每一点的光线汇聚到同一像点，故像完整仅变暗。";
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
        st.TransferItem.ItemId = "tr_ch4_temp_rise_melt_01";
        st.TransferItem.TargetTag = "M_PHASE_TEMP_RISE";
        st.TransferItem.Prompt = "对 0 C 的冰水混合物持续缓慢加热，在冰块全部熔化之前，温度计示数和吸收热量的去向如何？";
        st.TransferItem.OptionA = "A. 只要持续吸热，温度就一定会不断升高";
        st.TransferItem.OptionB = "B. 温度保持 0 C 不变（水平平台），热量用于拆散晶体规则晶格";
        st.TransferItem.OptionC = "C. 温度不变说明这段时间没有吸收热量";
        st.TransferItem.CorrectIndex = 1;
        st.TransferItem.MathGapId = "math_piecewise_plateau";
        st.TransferItem.MathProbeCue = st.MathProbeCue;
        st.TransferItem.Explanation = "晶体熔化持续吸热但温度锁在熔点不变，热量转化为晶格拆解势能。";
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
        st.TransferItem.ItemId = "tr_ch5_graph_01";
        st.TransferItem.TargetTag = "M_MOTION_GRAPH_CONFUSE";
        st.TransferItem.Prompt = "在 v-t 图像中，一条平行于时间轴且纵坐标为 v = 3 m/s 的水平直线，表示小车正在做什么运动？";
        st.TransferItem.OptionA = "A. 静止在 3 m 位置不动";
        st.TransferItem.OptionB = "B. 以 3 m/s 做匀速直线运动";
        st.TransferItem.OptionC = "C. 速度随时间均匀增大";
        st.TransferItem.CorrectIndex = 1;
        st.TransferItem.MathGapId = "math_coord_slope";
        st.TransferItem.MathProbeCue = st.MathProbeCue;
        st.TransferItem.Explanation = "v-t 图纵轴是速度 v，非零水平线表示任意时刻速度恒为 3 m/s，即匀速直线运动。";
        return st;
    }
}
