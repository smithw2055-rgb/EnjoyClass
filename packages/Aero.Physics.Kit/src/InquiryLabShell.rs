module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;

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
}

public class InquiryLabState
{
    public int ChapterId { get; set; } = 5;
    public int ExperimentId { get; set; } = 1;
    public int StageIndex { get; set; } = 0; // 0=Conflict, 1=HandsOn, 2=Model, 3=Transfer
    public string ActiveMisconceptionTag { get; set; } = "";
    public string TutorMessage { get; set; } = "请先观察现象并完成你的初始预测。";
    public bool PredictionLocked { get; set; } = false;
}
