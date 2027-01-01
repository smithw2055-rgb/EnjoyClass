module Aero.Math.Kit;

import Aero.Native;
import Aero.UI;

// Bottom 4-stage reasoning & theorem-toolbox status strip rendered inside MathDiagramStage.
// Mirrors MATH_G8A_PROBLEM_COACH_PROTOCOLS.md:
// Stage 1 审题译码 -> Stage 2 破题与辅助线 -> Stage 3 核心推理槽/多解 -> Stage 4 复盘与变式放行
public class StepReasoningPanel
{
    public static bool SuppressRender { get; set; } = false;

    public static void Render(DrawingContext dc, float x, float y, float w, float h, int unlockStage, int currentStage, string formulaOrRule, bool passed, string statusTag)
    {
        if (SuppressRender) { return; }
        uint bg = ParseUtil.ParseColor("#FFFBF8F2");
        uint border = passed ? ParseUtil.ParseColor("#FF24AD7A") : ParseUtil.ParseColor("#FFD8D1C4");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        uint royal = ParseUtil.ParseColor("#FF157A8E");
        uint teal = ParseUtil.ParseColor("#FF1A845C");
        uint muted = ParseUtil.ParseColor("#FF68707A");

        dc.FillRoundedRect(x, y, w, h, 8.0f, 8.0f, bg);
        dc.StrokeRoundedRect(x, y, w, h, 8.0f, 8.0f, border, 1.15f);

        string s1 = currentStage == 1 ? "【译码】" : "译码";
        string s2 = currentStage == 2 ? "【破题】" : "破题";
        string s3 = currentStage == 3 ? "【推理】" : "推理";
        string s4 = currentStage == 4 ? "【变式】" : "变式";
        string chain = s1 + " → " + s2 + " → " + s3 + " → " + s4;

        dc.FillRoundedRect(x + 8.0f, y + 6.0f, 198.0f, h - 12.0f, 5.0f, 5.0f, ParseUtil.ParseColor("#FFE2F4F7"));
        FormulaDraw.Text(dc, chain, x + 14.0f, y + 11.0f, 188.0f, 18.0f, "Droid Sans Fallback", 10.8f, currentStage >= 4 ? teal : royal);

        string toolInfo = currentStage == 1 ? "找出已知条件和目标量" : (currentStage == 2 ? "观察图中变化，寻找不变量" : formulaOrRule);
        if (currentStage < 3) { statusTag = "定理箱 " + unlockStage; }
        FormulaDraw.Text(dc, toolInfo, x + 216.0f, y + 11.0f, w - 348.0f, 18.0f, "Droid Sans Fallback", 11.2f, ink);

        dc.FillRoundedRect(x + w - 124.0f, y + 6.0f, 116.0f, h - 12.0f, 5.0f, 5.0f, passed ? ParseUtil.ParseColor("#FFE6F7EF") : ParseUtil.ParseColor("#FFF4EFE5"));
        FormulaDraw.Text(dc, statusTag != "" ? statusTag : (passed ? "验真通过 ✓" : "分步拆解中"), x + w - 118.0f, y + 11.0f, 106.0f, 18.0f, "Droid Sans Fallback", 10.6f, passed ? teal : muted);
    }
}
