module Aero.Math.Kit;

import Aero.Native;
import Aero.UI;

// Bottom 4-stage reasoning & theorem-toolbox status strip rendered inside MathDiagramStage.
// Mirrors MATH_G8A_PROBLEM_COACH_PROTOCOLS.md:
// Stage 1 审题译码 -> Stage 2 破题与辅助线 -> Stage 3 核心推理槽/多解 -> Stage 4 复盘与变式放行
public class StepReasoningPanel
{
    public static void Render(DrawingContext dc, float x, float y, float w, float h, int unlockStage, int currentStage, string formulaOrRule, bool passed, string statusTag)
    {
        uint bg = ParseUtil.ParseColor("#FF0B1C30");
        uint border = passed ? ParseUtil.ParseColor("#FF3FE0C0") : ParseUtil.ParseColor("#FF438BFF");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");
        uint royal = ParseUtil.ParseColor("#FF9CC5FF");
        uint teal = ParseUtil.ParseColor("#FF3FE0C0");
        uint muted = ParseUtil.ParseColor("#FF7A9AB8");

        dc.FillRoundedRect(x, y, w, h, 8.0f, 8.0f, bg);
        dc.StrokeRoundedRect(x, y, w, h, 8.0f, 8.0f, border, 1.15f);

        string s1 = currentStage >= 1 ? "①译码" : "①译码";
        string s2 = currentStage >= 2 ? "②破题" : "②破题";
        string s3 = currentStage >= 3 ? "③推理" : "③推理";
        string s4 = currentStage >= 4 ? "④变式" : "④变式";
        string chain = s1 + " → " + s2 + " → " + s3 + " → " + s4;

        dc.FillRoundedRect(x + 8.0f, y + 6.0f, 198.0f, h - 12.0f, 5.0f, 5.0f, ParseUtil.ParseColor("#FF142D4C"));
        dc.DrawText(chain, x + 14.0f, y + 11.0f, 188.0f, 18.0f, "Droid Sans Fallback", 10.8f, currentStage >= 4 ? teal : royal);

        string toolInfo = "Stage " + unlockStage + " 定理箱 · " + formulaOrRule;
        dc.DrawText(toolInfo, x + 216.0f, y + 11.0f, w - 348.0f, 18.0f, "Droid Sans Fallback", 11.2f, ink);

        dc.FillRoundedRect(x + w - 124.0f, y + 6.0f, 116.0f, h - 12.0f, 5.0f, 5.0f, passed ? ParseUtil.ParseColor("#2E3FE0C0") : ParseUtil.ParseColor("#33438BFF"));
        dc.DrawText(statusTag != "" ? statusTag : (passed ? "验真通过 ✓" : "分步拆解中"), x + w - 118.0f, y + 11.0f, 106.0f, 18.0f, "Droid Sans Fallback", 10.6f, passed ? teal : muted);
    }
}
