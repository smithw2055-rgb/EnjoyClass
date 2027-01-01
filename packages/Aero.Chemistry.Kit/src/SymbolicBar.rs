module Aero.Chemistry.Kit;

import Aero.Native;
import Aero.UI;

// Progressive Symbolic & Conservation Bar ("符号与守恒校验条") pinned at bottom of ChemLabCanvas.
// Stage 1 (Ch1-2): word expression only (hides chemical equations);
// Stage 2 (Ch3): chemical formulas & valence algebraic sum check;
// Stage 3 (Ch4-5): balanced chemical equations, reaction conditions & ↑/↓ validation.
public class SymbolicBar
{
    public static void Render(DrawingContext dc, float x, float y, float w, float h, int unlockStage, string wordExpr, string chemExpr, bool valid, string diagnostic)
    {
        uint bg = ParseUtil.ParseColor("#FFFBF8F2");
        uint border = ParseUtil.ParseColor(valid ? "#FF1D9CB5" : "#FFB63B32");
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint teal = ParseUtil.ParseColor("#FF1EA872");
        uint amber = ParseUtil.ParseColor("#FF9A5A12");
        uint violet = ParseUtil.ParseColor("#FF6847C4");
        uint red = ParseUtil.ParseColor("#FFB63B32");

        dc.FillRoundedRect(x, y, w, h, 8.0f, 8.0f, bg);
        dc.StrokeRoundedRect(x, y, w, h, 8.0f, 8.0f, border, 1.1f);

        string stagePill = unlockStage == 1 ? "宏观现象"
            : (unlockStage == 2 ? "微粒与化学式" : "方程式与守恒");
        uint pillCol = unlockStage == 1 ? cyan : (unlockStage == 2 ? violet : teal);
        dc.FillRoundedRect(x + 8.0f, y + 6.0f, 128.0f, h - 12.0f, 5.0f, 5.0f, ParseUtil.ParseColor("#FFF2ECE0"));
        dc.DrawText(stagePill, x + 14.0f, y + 10.0f, 118.0f, 18.0f, "Droid Sans Fallback", 11.0f, pillCol, HorizontalAlignment.Center, VerticalAlignment.Top);

        string expr = (chemExpr != null && chemExpr != "") ? chemExpr : wordExpr;
        dc.DrawText(expr, x + 146.0f, y + 9.0f, w - 320.0f, 20.0f, "Droid Sans Fallback", 12.2f, valid ? ParseUtil.ParseColor("#FF1F252B") : red);

        string diag = (diagnostic != null && diagnostic != "") ? diagnostic : (valid ? "守恒与规范校验通过" : "请检查配平与符号规范");
        dc.DrawText(diag, x + w - 172.0f, y + 10.0f, 162.0f, 18.0f, "Droid Sans Fallback", 10.5f, valid ? amber : red, HorizontalAlignment.Right, VerticalAlignment.Top);
    }
}
