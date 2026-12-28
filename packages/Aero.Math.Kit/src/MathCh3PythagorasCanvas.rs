module Aero.Math.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 3 (勾股定理, Stage 3) 4-layer MTSDF vector diagram renderer.
// SubMode: 0=3.1★(ZhaoShuang & Two Hypotenuse Cases), 1=3.2(Converse Max Side), 2=3.3(Fold Shadow & Cylinder Unfold)
public class MathCh3PythagorasRenderer
{
    public static void Render(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint royal = ParseUtil.ParseColor("#FF438BFF");
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint teal = ParseUtil.ParseColor("#FF3FE0C0");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint red = ParseUtil.ParseColor("#FFEF6D6D");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");
        uint muted = ParseUtil.ParseColor("#FF8DA8C4");

        float pose = Math.Clampf(s.PoseParam, 0.0f, 1.0f);
        float topY = s.CounterExampleOn ? 78.0f : 52.0f;
        float panelH = h - topY - 56.0f;

        if (s.SubMode == 0)
        {
            // 3.1 ★ Hard Gate: Side-by-side Hypotenuse Ambiguity (3,4 -> 5 vs √7) + Zhao Shuang Square
            s.DrawBackdrop(dc, w, h, "3.1 ★ 勾股定理 · 赵爽弦图面积证与未定斜边双构型（3, 4 ⇒ 5 或 √7）");
            bool caseB = (s.CaseIndex == 1) || pose >= 0.5f;
            float cw = (w - 64.0f) * 0.48f;
            float lx = 24.0f;
            float by = topY + panelH - 36.0f;

            // Left: Case A (3,4 are legs -> hypotenuse 5)
            dc.FillRoundedRect(lx, topY + 6.0f, cw, panelH - 12.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F233B"));
            dc.StrokeRoundedRect(lx, topY + 6.0f, cw, panelH - 12.0f, 10.0f, 10.0f, !caseB ? cyan : muted, !caseB ? 1.8f : 1.0f);
            dc.DrawText("构型①：3、4 同为直角边 ⇒ 斜边 c = 5", lx + 12.0f, topY + 14.0f, cw - 24.0f, 20.0f, "Droid Sans Fallback", 12.0f, cyan);
            float tx = lx + 46.0f;
            dc.DrawLine(tx, by, tx + 136.0f, by, cyan, 2.6f);
            dc.DrawLine(tx, by, tx, by - 102.0f, cyan, 2.6f);
            dc.DrawLine(tx, by - 102.0f, tx + 136.0f, by, teal, 2.8f);
            dc.StrokeRoundedRect(tx, by - 14.0f, 14.0f, 14.0f, 0.0f, 0.0f, amber, 1.4f);
            dc.DrawText("3", tx - 16.0f, by - 58.0f, 20.0f, 16.0f, "Consolas", 12.0f, ink);
            dc.DrawText("4", tx + 62.0f, by + 6.0f, 20.0f, 16.0f, "Consolas", 12.0f, ink);
            dc.DrawText("斜边 = 5", tx + 76.0f, by - 68.0f, 76.0f, 16.0f, "Droid Sans Fallback", 11.5f, teal);

            // Right: Case B (4 is hypotenuse -> other leg √7)
            float rx = lx + cw + 16.0f;
            dc.FillRoundedRect(rx, topY + 6.0f, cw, panelH - 12.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102438"));
            dc.StrokeRoundedRect(rx, topY + 6.0f, cw, panelH - 12.0f, 10.0f, 10.0f, caseB ? amber : muted, caseB ? 1.8f : 1.0f);
            dc.DrawText("构型②：4 作斜边 ⇒ 另一直角边 = √7", rx + 12.0f, topY + 14.0f, cw - 24.0f, 20.0f, "Droid Sans Fallback", 12.0f, amber);
            float tx2 = rx + 46.0f;
            dc.DrawLine(tx2, by, tx2 + 90.0f, by, amber, 2.6f);
            dc.DrawLine(tx2, by, tx2, by - 102.0f, cyan, 2.6f);
            dc.DrawLine(tx2, by - 102.0f, tx2 + 90.0f, by, red, 2.8f);
            dc.StrokeRoundedRect(tx2, by - 14.0f, 14.0f, 14.0f, 0.0f, 0.0f, amber, 1.4f);
            dc.DrawText("3", tx2 - 16.0f, by - 58.0f, 20.0f, 16.0f, "Consolas", 12.0f, ink);
            dc.DrawText("√(4²-3²)=√7", tx2 + 12.0f, by + 6.0f, 110.0f, 16.0f, "Droid Sans Fallback", 11.0f, amber);
            dc.DrawText("斜边 = 4", tx2 + 54.0f, by - 64.0f, 76.0f, 16.0f, "Droid Sans Fallback", 11.5f, red);

            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 3, s.CurrentStage, "未指明斜边必须双解 {5, √7} · 弦图小正方形 (b-a)²=1", caseB && !s.CounterExampleOn, caseB ? "双解取证 ✓" : "切构型②验 √7");
            return;
        }

        if (s.SubMode == 2)
        {
            // 3.3 Fold Shadow Triangle: Rect AB=6, BC=8, Rt△EFC (4, x, 8-x)
            s.DrawBackdrop(dc, w, h, "3.3 勾股定理应用 · 矩形折叠重影与 Rt△EFC 勾股方程建构");
            float rx0 = 42.0f;
            float ry0 = topY + 20.0f;
            float rw = 240.0f; // BC=8 (scale 30)
            float rh = 180.0f; // AB=6 (scale 30)
            dc.StrokeRoundedRect(rx0, ry0, rw, rh, 2.0f, 2.0f, muted, 1.5f);
            // Diagonal AC
            dc.DrawLine(rx0, ry0, rx0 + rw, ry0 + rh, cyan, 1.8f);
            // Fold point E on BC: BE=3 -> x=rx0+90
            float ex = rx0 + 90.0f;
            float ey = ry0 + rh;
            // Point F on AC at distance 6 from A (6/10 of AC)
            float fx = rx0 + rw * 0.6f;
            float fy = ry0 + rh * 0.6f;
            // Fold crease AE
            dc.DrawLine(rx0, ry0, ex, ey, amber, 2.4f);
            // Highlight Rt△EFC
            dc.DrawLine(ex, ey, rx0 + rw, ry0 + rh, teal, 2.8f);
            dc.DrawLine(ex, ey, fx, fy, teal, 2.8f);
            dc.DrawLine(fx, fy, rx0 + rw, ry0 + rh, teal, 2.8f);
            dc.FillEllipse(fx, fy, 4.5f, 4.5f, amber);
            dc.DrawText("A", rx0 - 16.0f, ry0 - 8.0f, 20.0f, 16.0f, "Consolas", 11.5f, ink);
            dc.DrawText("B", rx0 - 16.0f, ey - 8.0f, 20.0f, 16.0f, "Consolas", 11.5f, muted);
            dc.DrawText("E (BE=x)", ex - 22.0f, ey + 6.0f, 76.0f, 16.0f, "Droid Sans Fallback", 10.5f, amber);
            dc.DrawText("C", rx0 + rw + 6.0f, ey - 8.0f, 20.0f, 16.0f, "Consolas", 11.5f, ink);
            dc.DrawText("F (AF=6, FC=4)", fx + 8.0f, fy - 18.0f, 118.0f, 16.0f, "Droid Sans Fallback", 10.5f, teal);

            float cardX = rx0 + rw + 48.0f;
            float cardW = w - cardX - 24.0f;
            dc.FillRoundedRect(cardX, ry0, cardW, rh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF0F233B"));
            dc.StrokeRoundedRect(cardX, ry0, cardW, rh, 10.0f, 10.0f, royal, 1.3f);
            dc.DrawText("折叠四步方程建模", cardX + 12.0f, ry0 + 12.0f, cardW - 24.0f, 20.0f, "Droid Sans Fallback", 12.2f, cyan);
            dc.DrawText("1. 对称搬运：AF=AB=6, EF=BE=x\n2. 勾股对角线：AC=10 ⇒ FC=4\n3. 剩余底段：EC = 8 - x\n4. Rt△EFC 方程：x² + 4² = (8-x)²\n   解得 x = 3（BE = 3）！", cardX + 12.0f, ry0 + 42.0f, cardW - 24.0f, 128.0f, "Droid Sans Fallback", 11.4f, ink);

            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 3, s.CurrentStage, "折叠全等搬运 → Rt△EFC 列 x²+4²=(8-x)²", !s.CounterExampleOn, "BE = 3 ✓");
            return;
        }

        // SubMode 1: 3.2 Converse Max Side Check (Quad ABCD: 3,4,5 + 5,12,13)
        s.DrawBackdrop(dc, w, h, "3.2 勾股定理的逆定理 · 连对角线 AC=5 与最大边 13 对直角校验");
        float ox = 80.0f;
        float oy = topY + panelH - 36.0f;
        dc.DrawLine(ox, oy, ox + 120.0f, oy, cyan, 2.5f);         // BC=4
        dc.DrawLine(ox, oy, ox, oy - 90.0f, cyan, 2.5f);          // AB=3
        dc.DrawLine(ox, oy - 90.0f, ox + 120.0f, oy, amber, 2.6f); // AC=5
        dc.DrawLine(ox + 120.0f, oy, ox + 225.0f, oy - 135.0f, teal, 2.5f); // CD=12
        dc.DrawLine(ox, oy - 90.0f, ox + 225.0f, oy - 135.0f, red, 2.8f);   // AD=13 (max side)
        dc.DrawText("最大边 AD=13 正对 ∠ACD=90°", ox + 250.0f, topY + 42.0f, 240.0f, 22.0f, "Droid Sans Fallback", 12.2f, teal);
        dc.DrawText("先验 5² + 12² = 169 = 13²\n再算面积 S = 6 + 30 = 36！", ox + 250.0f, topY + 76.0f, 240.0f, 54.0f, "Droid Sans Fallback", 11.6f, ink);
        StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 3, s.CurrentStage, "先定最大边 AD=13 验 5²+12²=13²", !s.CounterExampleOn, "面积 = 36 ✓");
    }
}
