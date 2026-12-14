module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Unified visual palette & 4-stage inquiry state tokens for Grade 8 physics labs.
// Light workbench (#F8FAFC) + dark slate telemetry bar (#1E293B) + cobalt/amber/teal semantics.
public class PhysicsThemeTokens
{
    public static uint BenchBackground() { return ParseUtil.ParseColor("#FFF8FAFC"); }
    public static uint TelemetrySurface() { return ParseUtil.ParseColor("#FF1E293B"); }
    public static uint CardSurface() { return ParseUtil.ParseColor("#FFFFFFFF"); }
    public static uint GridLine() { return ParseUtil.ParseColor("#FFCBD5E1"); }
    public static uint AxisInk() { return ParseUtil.ParseColor("#FF334155"); }
    public static uint CobaltPrimary() { return ParseUtil.ParseColor("#FF1D4ED8"); }  // Distance / Freq / Cooling
    public static uint AmberAccent() { return ParseUtil.ParseColor("#FFEA580C"); }    // Velocity / Amp / Heating
    public static uint TealSecondary() { return ParseUtil.ParseColor("#FF0D9488"); }  // Strobe / Coexistence / TrueVal

    // Extended semantic tokens for AI highlight pulses & status pills
    public static uint PulseBlueStroke() { return ParseUtil.ParseColor("#FF1D4ED8"); }
    public static uint PulseBlueFill() { return ParseUtil.ParseColor("#261D4ED8"); }
    public static uint PulseOrangeStroke() { return ParseUtil.ParseColor("#FFEA580C"); }
    public static uint PulseOrangeFill() { return ParseUtil.ParseColor("#26EA580C"); }
    public static uint TealSoftFill() { return ParseUtil.ParseColor("#220D9488"); }
    public static uint SlateMuted() { return ParseUtil.ParseColor("#FF64748B"); }
    public static uint DarkSnapshotBg() { return ParseUtil.ParseColor("#FF0F172A"); }
}

// Mirrors C++ UiHighlightDirective from IAiTutorProvider.hpp
public class UiHighlightDirective
{
    public string TargetElementId { get; set; } = "";
    public string Style { get; set; } = "pulse_blue"; // "pulse_blue" | "pulse_orange" | "draw_arrow"
    public float RemainingSec { get; set; } = 0.0f;
    public float TotalSec { get; set; } = 2.5f;
}

// Mirrors C++ SuggestedPresetAction from IAiTutorProvider.hpp
public class SuggestedPresetAction
{
    public bool Enabled { get; set; } = false;
    public string ButtonLabel { get; set; } = "";
    public string ActionJson { get; set; } = "";
}

// Mirrors a transfer quiz item from Resources/curriculum/transfer/*.json
public class TransferQuizItem
{
    public string ItemId { get; set; } = "";
    public string TargetTag { get; set; } = "";
    public string Prompt { get; set; } = "";
    public string OptionA { get; set; } = "";
    public string OptionB { get; set; } = "";
    public string OptionC { get; set; } = "";
    public int CorrectIndex { get; set; } = 1; // 0=A, 1=B, 2=C
    public string MathGapId { get; set; } = "";
    public string MathProbeCue { get; set; } = "";
    public string Explanation { get; set; } = "";
}

// Standardized per-lab inquiry & AI tutor session state (preserved across chapter route switches).
public class InquiryLabState
{
    public int ChapterId { get; set; } = 5;
    public int ExperimentId { get; set; } = 1;
    public string LabCode { get; set; } = "Ch5_Motion_DualGraph";
    public int StageIndex { get; set; } = 0; // 0=Conflict, 1=HandsOn, 2=Model, 3=Transfer
    public bool PredictionLocked { get; set; } = false;
    public string LockedPredictionId { get; set; } = "";
    public string ActiveMisconceptionTag { get; set; } = "";
    public string MisconceptionStatus { get; set; } = "UNSEEN"; // UNSEEN | ACTIVE | VERIFYING | RESOLVED | RELAPSED
    public int SocraticTier { get; set; } = 1;
    public int StuckTurns { get; set; } = 0;
    public int TriggerCount { get; set; } = 0;
    public int RelapseCount { get; set; } = 0;
    public string LastTriggerSource { get; set; } = "prediction_lock";
    public string MathLinkId { get; set; } = "";
    public string MathProbeCue { get; set; } = "";
    public string RouteBadge { get; set; } = "L1 本地快轨 (<20ms)";

    public string TutorMessage { get; set; } = "请先观察现象并完成你的初始预测。";
    public string QuickChip0 { get; set; } = "我观察到现象变化了";
    public string QuickChip1 { get; set; } = "再给我一点提示";
    public string QuickChip2 { get; set; } = "我想试一次反例";
    public string SnapshotJson { get; set; } = "{}";

    public SuggestedPresetAction PresetAction { get; set; }
    public UiHighlightDirective ActiveHighlight { get; set; }
    public TransferQuizItem TransferItem { get; set; }

    private float _pulseClock = 0.0f;
    private string _streamFullText = "";
    private int _streamRevealLen = 0;
    private float _streamAccumSec = 0.0f;
    private bool _isStreaming = false;

    public InquiryLabState()
    {
        PresetAction = new SuggestedPresetAction();
        ActiveHighlight = new UiHighlightDirective();
        TransferItem = new TransferQuizItem();
    }

    public void SetChips(string c0, string c1, string c2)
    {
        QuickChip0 = c0;
        QuickChip1 = c1;
        QuickChip2 = c2;
    }

    public void SetPresetAction(bool enabled, string label, string actionJson)
    {
        if (PresetAction == null) { PresetAction = new SuggestedPresetAction(); }
        PresetAction.Enabled = enabled;
        PresetAction.ButtonLabel = label;
        PresetAction.ActionJson = actionJson;
    }

    public void SetHighlight(string targetId, string style, float durationSec)
    {
        if (ActiveHighlight == null) { ActiveHighlight = new UiHighlightDirective(); }
        ActiveHighlight.TargetElementId = targetId;
        ActiveHighlight.Style = style;
        ActiveHighlight.TotalSec = durationSec > 0.2f ? durationSec : 2.5f;
        ActiveHighlight.RemainingSec = ActiveHighlight.TotalSec;
        _pulseClock = 0.0f;
    }

    public void ClearHighlight()
    {
        if (ActiveHighlight != null)
        {
            ActiveHighlight.TargetElementId = "";
            ActiveHighlight.RemainingSec = 0.0f;
        }
    }

    public bool IsHighlightActive(string targetId)
    {
        if (ActiveHighlight == null) { return false; }
        return ActiveHighlight.RemainingSec > 0.0f && ActiveHighlight.TargetElementId == targetId;
    }

    public float GetHighlightPulseAlpha(string targetId)
    {
        if (!IsHighlightActive(targetId)) { return 0.0f; }
        return 0.55f + 0.45f * Math.Sinf(_pulseClock * 7.5f);
    }

    public bool StepHighlight(float dt)
    {
        if (ActiveHighlight == null || ActiveHighlight.RemainingSec <= 0.0f)
        {
            return false;
        }
        _pulseClock = _pulseClock + dt;
        ActiveHighlight.RemainingSec = ActiveHighlight.RemainingSec - dt;
        if (ActiveHighlight.RemainingSec <= 0.0f)
        {
            ActiveHighlight.RemainingSec = 0.0f;
            ActiveHighlight.TargetElementId = "";
        }
        return true;
    }

    // Begins incremental typewriter streaming for L2 / Socratic tutor replies.
    public void BeginStreamMessage(string fullText, string routeBadge)
    {
        RouteBadge = routeBadge;
        _streamFullText = fullText;
        _streamRevealLen = 0;
        _streamAccumSec = 0.0f;
        _isStreaming = true;
        TutorMessage = "";
    }

    public void SetImmediateMessage(string text, string routeBadge)
    {
        RouteBadge = routeBadge;
        _streamFullText = text;
        _streamRevealLen = text.Length;
        _isStreaming = false;
        TutorMessage = text;
    }

    public bool StepStream(float dt)
    {
        if (!_isStreaming) { return false; }
        _streamAccumSec = _streamAccumSec + dt;
        if (_streamAccumSec < 0.028f) { return false; }
        _streamAccumSec = 0.0f;

        _streamRevealLen = _streamRevealLen + 2;
        if (_streamRevealLen >= _streamFullText.Length)
        {
            _streamRevealLen = _streamFullText.Length;
            _isStreaming = false;
            TutorMessage = _streamFullText;
        }
        else
        {
            TutorMessage = _streamFullText.Substring(0, _streamRevealLen);
        }
        return true;
    }

    public int PriorityRank()
    {
        if (MisconceptionStatus == "RELAPSED") { return 0; }
        if (MisconceptionStatus == "ACTIVE") { return 1; }
        if (MisconceptionStatus == "VERIFYING") { return 2; }
        if (MisconceptionStatus == "RESOLVED") { return 3; }
        return 4;
    }
}

// Reusable 4-Stage Inquiry Progress Bar rendered at the top of the lab workbench.
public class InquiryStageStepperElement : CustomDrawElement
{
    public int StageIndex { get; set; } = 0; // 0..3
    public string StatusBadge { get; set; } = "UNSEEN";
    public string LabSubtitle { get; set; } = "";

    public InquiryStageStepperElement() : base()
    {
    }

    public override string GetTypeName()
    {
        return "InquiryStageStepperElement";
    }

    public void SetProgress(int stageIndex, string statusBadge, string subtitle)
    {
        StageIndex = stageIndex;
        StatusBadge = statusBadge;
        LabSubtitle = subtitle;
        InvalidateDraw();
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth > 240.0f ? this.ActualWidth : 860.0f;
        float h = this.ActualHeight > 28.0f ? this.ActualHeight : 42.0f;

        dc.FillRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, PhysicsThemeTokens.CardSurface());
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, PhysicsThemeTokens.GridLine(), 1.0f);

        string[] labels = new string[0];
        labels.Push("1. 认知冲突盲猜");
        labels.Push("2. 动手变量探究");
        labels.Push("3. 微观透视建构");
        labels.Push("4. 苏格拉底迁移");

        float padX = 12.0f;
        float gap = 8.0f;
        float stepW = (w - padX * 2.0f - gap * 3.0f) * 0.25f;
        if (stepW < 80.0f) { stepW = 80.0f; }

        int i = 0;
        while (i < 4)
        {
            float sx = padX + (float)i * (stepW + gap);
            float sy = 6.0f;
            float sh = h - 12.0f;

            uint fillCol = PhysicsThemeTokens.BenchBackground();
            uint strokeCol = PhysicsThemeTokens.GridLine();
            uint textCol = PhysicsThemeTokens.SlateMuted();

            if (i < StageIndex)
            {
                fillCol = PhysicsThemeTokens.TealSoftFill();
                strokeCol = PhysicsThemeTokens.TealSecondary();
                textCol = PhysicsThemeTokens.TealSecondary();
            }
            else if (i == StageIndex)
            {
                fillCol = PhysicsThemeTokens.PulseBlueFill();
                strokeCol = PhysicsThemeTokens.CobaltPrimary();
                textCol = PhysicsThemeTokens.CobaltPrimary();
            }

            dc.FillRoundedRect(sx, sy, stepW, sh, 6.0f, 6.0f, fillCol);
            dc.StrokeRoundedRect(sx, sy, stepW, sh, 6.0f, 6.0f, strokeCol, i == StageIndex ? 1.8f : 1.0f);
            dc.DrawText(labels[i], sx + 10.0f, sy + (sh - 16.0f) * 0.5f, stepW - 16.0f, 18.0f, "Droid Sans Fallback", 12.0f, textCol);
            i = i + 1;
        }
    }
}
