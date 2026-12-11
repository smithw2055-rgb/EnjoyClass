module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;

// Unified visual palette & 4-stage inquiry state tokens for Grade 8 physics labs.
// Light workbench (#F8FAFC) + dark slate telemetry bar (#1E293B) + cobalt/amber/teal semantics.
public class PhysicsThemeTokens
{
    // Packed RGBA (0xRRGGBBAA) constants to avoid per-frame string parsing or GC churn.
    public static uint BenchBackground() { return 0xF8FAFCFFu; }
    public static uint TelemetrySurface() { return 0x1E293BFFu; }
    public static uint CardSurface() { return 0xFFFFFFFFu; }
    public static uint GridLine() { return 0xCBD5E1FFu; }
    public static uint AxisInk() { return 0x334155FFu; }
    public static uint CobaltPrimary() { return 0x1D4ED8FFu; }  // Distance / Freq / Cooling
    public static uint AmberAccent() { return 0xEA580CFFu; }    // Velocity / Amp / Heating
    public static uint TealSecondary() { return 0x0D9488FFu; }  // Strobe / Coexistence / TrueVal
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
