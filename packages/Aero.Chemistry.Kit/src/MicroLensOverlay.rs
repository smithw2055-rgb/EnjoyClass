module Aero.Chemistry.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Reusable Microscopic Perspective Lens ("微观透视镜") rendered as a PiP overlay on ChemLabCanvas.
// Enforces cognitive unlockStage: locked in Ch1-2 (Stage 1), unlocked in Ch3-9 (Stage >= 2).
// Every visual particle scene strictly preserves atom count (e.g. 4 H2O <-> 2 O2 + 4 H2).
public class MicroLensOverlay
{
    public static void Render(DrawingContext dc, float x, float y, float w, float h, int unlockStage, bool active, string mode, float animClock, string ledgerText)
    {
        uint bg = ParseUtil.ParseColor("#E6141226");
        uint border = ParseUtil.ParseColor(unlockStage >= 2 ? "#FFB26BFF" : "#FF475569");
        uint violet = ParseUtil.ParseColor("#FFD4A8FF");
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint teal = ParseUtil.ParseColor("#FF3FE0C0");
        uint muted = ParseUtil.ParseColor("#FF95AFC6");
        uint red = ParseUtil.ParseColor("#FFEF6D6D");
        uint silver = ParseUtil.ParseColor("#FFD8E6F2");

        dc.FillRoundedRect(x, y, w, h, 10.0f, 10.0f, bg);
        dc.StrokeRoundedRect(x, y, w, h, 10.0f, 10.0f, border, 1.4f);

        if (unlockStage < 2)
        {
            dc.DrawText("微观透视镜 · 锁定 (Stage 1)", x + 10.0f, y + 8.0f, w - 20.0f, 18.0f, "Droid Sans Fallback", 11.5f, muted);
            dc.DrawText("第 3 章《物质构成的奥秘》解锁微粒分子视角", x + 10.0f, y + 34.0f, w - 20.0f, 34.0f, "Droid Sans Fallback", 10.8f, muted);
            return;
        }
        if (!active)
        {
            dc.DrawText("微观透视镜 · 已收起（点击按钮开启）", x + 10.0f, y + 10.0f, w - 20.0f, 18.0f, "Droid Sans Fallback", 11.2f, violet);
            return;
        }

        string title = "单分子不变·间隔增大";
        if (mode == "electrolysis") { title = "分子裂解为原子再重组 (4H2O → 2O2 + 4H2)"; }
        else if (mode == "neutralization") { title = "微观实质：H+ + OH- == H2O (Na+/Cl- 旁观)"; }
        else if (mode == "metal_displace") { title = "离子置换：Fe → Fe2+，优先析 Ag 再析 Cu"; }
        else if (mode == "mass_rearrange" || mode == "reaction_rearrange") { title = "原子种类与数目反应前后严格守恒"; }
        dc.DrawText("微观透视镜 · " + title, x + 10.0f, y + 7.0f, w - 20.0f, 18.0f, "Droid Sans Fallback", 11.0f, violet);

        float midY = y + h * 0.48f;
        float spanX = w - 72.0f;

        if (mode == "electrolysis")
        {
            // Strict conservation: 2 O2 (4 red O) + 4 H2 (8 cyan H) == 4 H2O (4 O + 8 H)
            int k = 0;
            while (k < 2)
            {
                float ox = x + 46.0f + (float)k * (spanX * 0.28f) + Math.Sinf(animClock * 2.1f + (float)k) * 5.0f;
                float oy = midY - 22.0f + (float)k * 38.0f + Math.Cosf(animClock * 1.9f + (float)k) * 4.0f;
                dc.FillEllipse(ox - 6.5f, oy, 7.0f, 7.0f, red);
                dc.FillEllipse(ox + 6.5f, oy, 7.0f, 7.0f, red);
                k = k + 1;
            }
            int j = 0;
            while (j < 4)
            {
                float col = (float)(j % 2);
                float row = (float)(j / 2);
                float hx = x + w * 0.54f + col * (spanX * 0.28f) + Math.Sinf(animClock * 2.7f + (float)j * 1.3f) * 6.0f;
                float hy = midY - 26.0f + row * 44.0f + Math.Cosf(animClock * 2.4f + (float)j) * 5.0f;
                dc.FillEllipse(hx - 4.5f, hy, 4.8f, 4.8f, cyan);
                dc.FillEllipse(hx + 4.5f, hy, 4.8f, 4.8f, cyan);
                j = j + 1;
            }
        }
        else if (mode == "neutralization")
        {
            // Spectator Na+ (violet), Cl- (teal) + paired H2O forming from H+ & OH-
            int k = 0;
            while (k < 3)
            {
                float sx = x + 38.0f + (float)k * (spanX * 0.42f);
                float wob = Math.Sinf(animClock * 2.2f + (float)k * 1.4f) * 5.0f;
                dc.FillEllipse(sx + wob, midY - 30.0f, 8.0f, 8.0f, violet);
                dc.DrawText("Na+", sx + wob - 11.0f, midY - 37.0f, 22.0f, 14.0f, "Consolas", 8.5f, ParseUtil.ParseColor("#FF081420"), HorizontalAlignment.Center, VerticalAlignment.Center);
                dc.FillEllipse(sx - wob, midY + 28.0f, 8.0f, 8.0f, teal);
                dc.DrawText("Cl-", sx - wob - 11.0f, midY + 21.0f, 22.0f, 14.0f, "Consolas", 8.5f, ParseUtil.ParseColor("#FF081420"), HorizontalAlignment.Center, VerticalAlignment.Center);
                // Central H2O formed
                float wx = sx + 22.0f + Math.Cosf(animClock * 2.5f + (float)k) * 4.0f;
                dc.FillEllipse(wx, midY, 6.5f, 6.5f, red);
                dc.FillEllipse(wx - 7.0f, midY + 5.0f, 3.8f, 3.8f, cyan);
                dc.FillEllipse(wx + 7.0f, midY + 5.0f, 3.8f, 3.8f, cyan);
                k = k + 1;
            }
        }
        else if (mode == "metal_displace")
        {
            // Fe2+ (teal) entering solution + Ag (silver) & Cu (amber) depositing on bottom
            int k = 0;
            while (k < 4)
            {
                float px = x + 36.0f + (float)k * (spanX * 0.30f);
                float drift = Math.Sinf(animClock * 2.3f + (float)k * 1.1f) * 6.0f;
                dc.FillEllipse(px + drift, midY - 22.0f, 8.0f, 8.0f, teal);
                dc.DrawText("Fe2+", px + drift - 14.0f, midY - 29.0f, 28.0f, 14.0f, "Consolas", 8.0f, ParseUtil.ParseColor("#FF081420"), HorizontalAlignment.Center, VerticalAlignment.Center);
                dc.FillEllipse(px, midY + 24.0f, 7.5f, 7.5f, k < 2 ? silver : amber);
                dc.DrawText(k < 2 ? "Ag" : "Cu", px - 10.0f, midY + 17.0f, 20.0f, 14.0f, "Consolas", 8.5f, ParseUtil.ParseColor("#FF081420"), HorizontalAlignment.Center, VerticalAlignment.Center);
                k = k + 1;
            }
        }
        else if (mode == "mass_rearrange" || mode == "reaction_rearrange")
        {
            // Conservation: 2 Na+ + 2 Cl- + 1 H2O + 1 CO2 (strictly Na:2 C:1 O:3 H:2 Cl:2)
            float w1 = Math.Sinf(animClock * 2.1f) * 5.0f;
            float w2 = Math.Cosf(animClock * 2.3f) * 5.0f;
            dc.FillEllipse(x + 42.0f + w1, midY - 22.0f, 8.0f, 8.0f, violet);
            dc.FillEllipse(x + 42.0f - w1, midY + 22.0f, 8.0f, 8.0f, violet);
            dc.FillEllipse(x + 92.0f + w2, midY - 22.0f, 8.0f, 8.0f, teal);
            dc.FillEllipse(x + 92.0f - w2, midY + 22.0f, 8.0f, 8.0f, teal);
            // H2O
            float hx = x + w * 0.62f + w1;
            dc.FillEllipse(hx, midY + 18.0f, 7.0f, 7.0f, red);
            dc.FillEllipse(hx - 7.5f, midY + 23.0f, 4.0f, 4.0f, cyan);
            dc.FillEllipse(hx + 7.5f, midY + 23.0f, 4.0f, 4.0f, cyan);
            // CO2 (O=C=O)
            float cx = x + w * 0.72f - w2;
            dc.FillEllipse(cx, midY - 20.0f, 6.5f, 6.5f, muted);
            dc.FillEllipse(cx - 10.5f, midY - 20.0f, 6.0f, 6.0f, red);
            dc.FillEllipse(cx + 10.5f, midY - 20.0f, 6.0f, 6.0f, red);
        }
        else
        {
            // Evaporation: 4 intact H2O molecules (4 O + 8 H) with expanded animated spacing!
            int i = 0;
            while (i < 4)
            {
                float col = (float)(i % 2);
                float row = (float)(i / 2);
                float spread = 12.0f + Math.Sinf(animClock * 1.8f) * 6.0f;
                float px = x + w * 0.28f + col * (w * 0.44f + spread) - spread * 0.5f + Math.Sinf(animClock * 2.4f + (float)i * 1.3f) * 6.0f;
                float py = midY - 24.0f + row * (46.0f + spread * 0.4f) + Math.Cosf(animClock * 2.1f + (float)i) * 5.0f;
                dc.FillEllipse(px, py, 7.0f, 7.0f, red);
                dc.FillEllipse(px - 7.5f, py + 5.5f, 4.0f, 4.0f, cyan);
                dc.FillEllipse(px + 7.5f, py + 5.5f, 4.0f, 4.0f, cyan);
                i = i + 1;
            }
            // Spacing double arrow indicator
            dc.DrawLine(x + w * 0.36f, midY, x + w * 0.64f, midY, amber, 1.4f);
            dc.DrawText("间距增大", x + w * 0.36f, midY - 16.0f, w * 0.28f, 14.0f, "Droid Sans Fallback", 9.5f, amber, HorizontalAlignment.Center, VerticalAlignment.Top);
        }

        string ledger = (ledgerText != null && ledgerText != "") ? ledgerText : "原子账本：前 O:4 H:8  |  后 O:4 H:8 (严格守恒)";
        dc.DrawText(ledger, x + 10.0f, y + h - 20.0f, w - 20.0f, 16.0f, "Droid Sans Fallback", 10.0f, amber);
    }
}
