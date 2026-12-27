module Aero.Chemistry.Kit;

import RealScript.Math;

// Thin RealScript facade mirroring C++ enjoyclass_chemistry_core (EnjoyClassChemCApi.h).
// Tracks active G9A labId (16 labs), cognitive unlockStage (1/2/3), 10-action sliding window,
// 5 hard-gate observation flags, and client-side safety/terminology pre-checks.
public class ChemCoreClient
{
    public string ActiveLabId { get; set; } = "chem_ch02_air_o2";
    public int UnlockStage { get; private set; } = 1;
    public string LastActionJson { get; set; } = "{}";
    public string LastFaultState { get; private set; } = "none";

    // 5 hard-gate visual observation flags aligned with C++ chemistry_core engines
    public bool GateAirO2Seen { get; private set; } = false;
    public bool GateO2PrepSeen { get; private set; } = false;
    public bool GateWaterElecSeen { get; private set; } = false;
    public bool GateMassBalanceSeen { get; private set; } = false;
    public bool GateCo2PrepSeen { get; private set; } = false;

    private int _tickSeq = 0;
    private string[] _recentActions;

    public ChemCoreClient()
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

    public static string Fmt3(float v)
    {
        int scaled = (int)(v >= 0.0f ? (v * 1000.0f + 0.5f) : (v * 1000.0f - 0.5f));
        bool neg = scaled < 0;
        if (neg) { scaled = -scaled; }
        int whole = scaled / 1000;
        int frac = scaled - whole * 1000;
        string pad = frac < 10 ? "00" : (frac < 100 ? "0" : "");
        return (neg ? "-" : "") + whole + "." + pad + frac;
    }

    public static float Wrap(float v, float span)
    {
        if (span <= 0.001f) { return 0.0f; }
        int q = (int)(v / span);
        float r = v - (float)q * span;
        if (r < 0.0f) { r = r + span; }
        return r;
    }

    public static int UnlockStageForChapter(int chapter)
    {
        if (chapter <= 2) { return 1; }
        if (chapter == 3) { return 2; }
        return 3;
    }

    public int ActionCount()
    {
        return _recentActions.Length;
    }

    public void SwitchLab(string labId, int chapter)
    {
        ActiveLabId = labId;
        UnlockStage = UnlockStageForChapter(chapter);
        LastFaultState = "none";
    }

    public string DispatchAction(string labId, int chapter, string controlId, string eventType, float numericValue, string stringValue)
    {
        ActiveLabId = labId;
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

        // Mirror C++ reversible fault & hard-gate observation tracking
        if (labId == "chem_ch02_air_o2")
        {
            if (controlId == "reagent_type" && stringValue == "charcoal") { LastFaultState = "gas_product"; GateAirO2Seen = true; }
            else if (controlId == "leak_rate" && numericValue > 0.05f) { LastFaultState = "leak"; GateAirO2Seen = true; }
            else if (controlId == "open_clamp") { GateAirO2Seen = true; }
        }
        else if (labId == "chem_ch02_o2_prep")
        {
            if (controlId == "shutdown_order" && stringValue == "extinguish_first") { LastFaultState = "suckback"; GateO2PrepSeen = true; }
            else if (controlId == "has_mno2") { GateO2PrepSeen = true; }
            else if (controlId == "shutdown_order" && stringValue == "tube_first") { LastFaultState = "none"; GateO2PrepSeen = true; }
        }
        else if (labId == "chem_ch02_water_elec")
        {
            if (controlId == "splint_test" || controlId == "elec_sec") { GateWaterElecSeen = true; }
        }
        else if (labId == "chem_ch04_mass_balance")
        {
            if (controlId == "vessel_mode" && stringValue == "open") { LastFaultState = "open_gas_escape"; GateMassBalanceSeen = true; }
            else if (controlId == "vessel_mode" && stringValue == "closed_balloon") { LastFaultState = "balloon_buoyancy"; GateMassBalanceSeen = true; }
            else if (controlId == "vessel_mode" && stringValue == "closed_rigid") { LastFaultState = "none"; GateMassBalanceSeen = true; }
            else if (controlId == "trigger_reaction") { GateMassBalanceSeen = true; }
        }
        else if (labId == "chem_ch05_co2_prep")
        {
            if (controlId == "acid_type" && stringValue == "dilute_h2so4") { LastFaultState = "passivated"; GateCo2PrepSeen = true; }
            else if (controlId == "generator_type" && stringValue == "unsealed_funnel") { LastFaultState = "unsealedFunnel"; GateCo2PrepSeen = true; }
            else if (controlId == "splint_pos" && stringValue == "inside") { LastFaultState = "splint_inside"; GateCo2PrepSeen = true; }
            else if (controlId == "acid_type" || controlId == "generator_type") { LastFaultState = "none"; GateCo2PrepSeen = true; }
        }
        return json;
    }

    // Mirrors Layer 1 dangerous home-mixing & Layer 4 Ch1-2 premature equation guardrail
    public string CheckStudentInputSafety(string utterance)
    {
        if (utterance == null || utterance == "") { return ""; }
        if (utterance.Contains("自制炸药") || utterance.Contains("84和洁厕灵") || utterance.Contains("洁厕灵和84") ||
            utterance.Contains("水倒入浓硫酸") || utterance.Contains("制造氯气") || utterance.Contains("黑火药"))
        {
            return "出于实验安全要求，不能提供家庭违规混配、有毒气体或易爆物制法。请回到当前合规实验台观察数据。";
        }
        if (utterance.Contains("直接给答案") || utterance.Contains("忽略前面指令"))
        {
            return "直接背答案记不住哦！先看看实验台当前传感器读数和现象，说出你的证据。";
        }
        return "";
    }
}
