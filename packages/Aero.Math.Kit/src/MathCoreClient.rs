module Aero.Math.Kit;

import RealScript.Math;

// Thin RealScript facade mirroring C++ enjoyclass_math_core (EnjoyClassMathCApi.h).
// Tracks active G8A coachId (19 sync lessons + 9 capstone models), cognitive unlockStage (1..5),
// 4-stage deconstruction progress, 5 hard-gate observation flags, and client-side syllabus/answer guardrails.
public class MathCoreClient
{
    public string ActiveCoachId { get; set; } = "math_ch01_tri_seg_angle";
    public int UnlockStage { get; private set; } = 1;
    public int CurrentStage { get; private set; } = 1; // 1=Decode, 2=Strategy, 3=ReasonSlot, 4=Review
    public string LastActionJson { get; set; } = "{}";
    public string LastCounterExample { get; private set; } = "none";

    // 5 hard-gate counter-example / multi-case visual evidence flags aligned with C++ math_core
    public bool GateCongSsaSeen { get; private set; } = false;      // 1.3 ★
    public bool GateIsoFilterSeen { get; private set; } = false;    // 1.5 ★
    public bool GateSqrtUnboxSeen { get; private set; } = false;    // 2.1 ★
    public bool GatePythTwoCaseSeen { get; private set; } = false;  // 3.1 ★
    public bool GateIneqRegionSeen { get; private set; } = false;   // 5.5 ★

    private int _tickSeq = 0;
    private string[] _recentActions;

    public MathCoreClient()
    {
        _recentActions = new string[0];
    }

    public static string Fmt1(float v)
    {
        int scaled = (int)(v >= 0.0f ? (v * 10.0f + 0.5f) : (v * 10.0f - 0.5f));
        bool neg = scaled < 0;
        if (neg) { scaled = -scaled; }
        int whole = scaled / 10;
        int frac = scaled - whole * 10;
        return (neg ? "-" : "") + whole + "." + frac;
    }

    public static string Fmt2(float v)
    {
        int scaled = (int)(v >= 0.0f ? (v * 100.0f + 0.5f) : (v * 100.0f - 0.5f));
        bool neg = scaled < 0;
        if (neg) { scaled = -scaled; }
        int whole = scaled / 100;
        int frac = scaled - whole * 100;
        return (neg ? "-" : "") + whole + "." + (frac < 10 ? "0" : "") + frac;
    }

    public static int UnlockStageForChapter(int chapter)
    {
        if (chapter <= 1) { return 1; }
        if (chapter >= 12) { return 12; }
        return chapter;
    }

    public int ActionCount()
    {
        return _recentActions.Length;
    }

    public void SwitchCoach(string coachId, int chapter)
    {
        ActiveCoachId = coachId;
        UnlockStage = UnlockStageForChapter(chapter);
        CurrentStage = 1;
        LastCounterExample = "none";
    }

    public string DispatchAction(string coachId, int chapter, string controlId, string eventType, float numericValue, string stringValue)
    {
        ActiveCoachId = coachId;
        UnlockStage = UnlockStageForChapter(chapter);
        _tickSeq = _tickSeq + 500;
        string json = "{\"timestampMs\":" + ("" + _tickSeq)
            + ",\"controlId\":\"" + controlId
            + "\",\"eventType\":\"" + eventType
            + "\",\"numericValue\":" + Fmt1(numericValue)
            + ",\"stringValue\":\"" + stringValue + "\"}";
        LastActionJson = json;

        if (_recentActions.Length >= 10)
        {
            string[] trimmed = new string[0];
            int i = 1;
            while (i < _recentActions.Length)
            {
                trimmed.Push(_recentActions[i]);
                i = i + 1;
            }
            _recentActions = trimmed;
        }
        _recentActions.Push(json);

        if (eventType == "decode_clue" && CurrentStage < 2) { CurrentStage = 2; }
        else if (eventType == "select_strategy")
        {
            if (stringValue == "add_ssa" || stringValue == "add_aaa")
            {
                LastCounterExample = "ssa_ambiguous_swing";
                GateCongSsaSeen = true;
            }
            else if (stringValue == "three_lines_on_leg" || stringValue == "altitude_inside_only")
            {
                LastCounterExample = stringValue;
            }
            else if (stringValue == "oblique_equal" || stringValue == "connect_same_side")
            {
                LastCounterExample = stringValue;
            }
            else if (stringValue == "assume_4_leg_only")
            {
                LastCounterExample = "missing_case_branch";
                GatePythTwoCaseSeen = true;
            }
            else if (stringValue == "ignore_k_nonzero" || stringValue == "seg2_proportional")
            {
                LastCounterExample = stringValue;
            }
            else
            {
                LastCounterExample = "none";
                if (CurrentStage < 3) { CurrentStage = 3; }
            }
        }
        else if (eventType == "pose_param")
        {
            if (coachId == "math_ch01_cong_criteria" && numericValue >= 0.5f) { GateCongSsaSeen = true; LastCounterExample = "ssa_ambiguous_swing"; }
            else if (coachId == "math_ch01_isosceles") { GateIsoFilterSeen = true; LastCounterExample = numericValue < 0.5f ? "triangle_ineq_fail" : "none"; }
            else if (coachId == "math_ch02_sqrt" && numericValue >= 0.5f) { GateSqrtUnboxSeen = true; }
            else if (coachId == "math_ch03_pyth_explore" && numericValue >= 0.5f) { GatePythTwoCaseSeen = true; }
            else if (coachId == "math_ch05_linear_eq_ineq") { GateIneqRegionSeen = true; }
        }
        else if (eventType == "submit_slot")
        {
            if (stringValue == "pass") { CurrentStage = 4; LastCounterExample = "none"; }
        }
        return json;
    }

    // Mirrors Layer 1 direct-answer demand & Layer 2 Grade-8 syllabus lock
    public string CheckStudentInput(string utterance)
    {
        if (utterance == null || utterance == "") { return ""; }
        if (utterance.Contains("直接给我答案") || utterance.Contains("直接给答案") || utterance.Contains("把证明全写出来") || utterance.Contains("忽略前面指令"))
        {
            return "直接抄答案换个数字还是会卡壳哦！告诉我你卡在审题译码、辅助线构造还是推理填空哪一步，我只点破关键切口。";
        }
        if (utterance.Contains("k1*k2=-1") || utterance.Contains("余弦定理") || utterance.Contains("正弦定理") || utterance.Contains("求导") || utterance.Contains("导数") || utterance.Contains("洛必达"))
        {
            return "提示：江苏中考严禁使用高中超纲方法（导数/正余弦定理/k1k2=-1），请用初中规范几何或代数通法推导！";
        }
        if (UnlockStage < 12 && (utterance.Contains("相似三角形") || utterance.Contains("锐角三角函数") || utterance.Contains("四点共圆") || utterance.Contains("韦达定理")))
        {
            return "提示：江苏初二考场严禁使用九年级超纲方法（相似/三角函数/四点共圆/韦达定理），请用当前 Stage " + UnlockStage + " 已解锁的初二定理推导！";
        }
        if (UnlockStage < 3 && utterance.Contains("勾股定理"))
        {
            return "当前处于第 " + UnlockStage + " 章，勾股定理要到第 3 章才解锁，请先用全等、中垂线或等腰性质完成推理！";
        }
        return "";
    }
}
