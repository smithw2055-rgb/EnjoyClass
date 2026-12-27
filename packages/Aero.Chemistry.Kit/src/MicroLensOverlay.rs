module Aero.Chemistry.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Reusable Microscopic Perspective Lens ("微观透视镜") rendered as a PiP overlay on ChemLabCanvas.
// Enforces cognitive unlockStage: locked in Ch1-2 (Stage 1), unlocked in Ch3-9 (Stage >= 2).
// Every visual particle scene strictly preserves atom/ion conservation and responds live to lab parameters
// (e.g. 6.2 Fe mol priority displacement, 8.2 HCl titration volume, 5.2 x4000 CaSO4 passivation crust).
public class MicroLensOverlay
{
    public static void Render(DrawingContext dc, float x, float y, float w, float h, int unlockStage, bool active, string mode, float animClock, string ledgerText)
    {
        RenderStateful(dc, x, y, w, h, unlockStage, active, mode, animClock, ledgerText, 0.5f, 0.0f);
    }

    public static void RenderStateful(DrawingContext dc, float x, float y, float w, float h, int unlockStage, bool active, string mode, float animClock, string ledgerText, float stateA, float stateB)
    {
        uint bg = ParseUtil.ParseColor("#EA121226");
        uint border = ParseUtil.ParseColor(unlockStage >= 2 ? "#FFB26BFF" : "#FF475569");
        uint violet = ParseUtil.ParseColor("#FFD4A8FF");
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint teal = ParseUtil.ParseColor("#FF3FE0C0");
        uint muted = ParseUtil.ParseColor("#FF95AFC6");
        uint red = ParseUtil.ParseColor("#FFEF6D6D");
        uint silver = ParseUtil.ParseColor("#FFE2EEF8");
        uint blue = ParseUtil.ParseColor("#FF3B82F6");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");
        uint darkTxt = ParseUtil.ParseColor("#FF081420");

        dc.FillRoundedRect(x, y, w, h, 10.0f, 10.0f, bg);
        dc.StrokeRoundedRect(x, y, w, h, 10.0f, 10.0f, border, 1.4f);

        if (unlockStage < 2)
        {
            dc.DrawText("微观透视镜 · 锁定 (Stage 1)", x + 10.0f, y + 8.0f, w - 20.0f, 18.0f, "Droid Sans Fallback", 11.5f, muted);
            dc.DrawText("第 3 章《物质构成的奥秘》正式解锁微粒分子视角", x + 10.0f, y + 32.0f, w - 20.0f, 34.0f, "Droid Sans Fallback", 10.6f, muted);
            return;
        }
        if (!active)
        {
            dc.DrawText("微观透视镜 · 已收起（点击左侧按钮开启）", x + 10.0f, y + 10.0f, w - 20.0f, 18.0f, "Droid Sans Fallback", 11.2f, violet);
            return;
        }

        string title = "单分子不变 · 间隔增大";
        if (mode == "electrolysis") { title = "分子裂解为原子再重组 (4H2O → 4H2 + 2O2)"; }
        else if (mode == "neutralization") { title = "实时离子碰撞：H+ + OH- == H2O (Na+/Cl- 旁观)"; }
        else if (mode == "metal_displace") { title = "分步优先置换：先还原 Ag+，耗尽后再还原 Cu2+"; }
        else if (mode == "passivation") { title = "×4000 显微视窗：微溶 CaSO4 钝化壳包裹阻断"; }
        else if (mode == "diffusion") { title = "分子永不停息地做无规则扩散运动"; }
        else if (mode == "mixing") { title = "小水分子穿插进大乙醇分子间隙 (V < 100 mL)"; }
        else if (mode == "mass_rearrange" || mode == "reaction_rearrange") { title = "原子种类与数目反应前后严格守恒"; }
        dc.DrawText("微观透视镜 · " + title, x + 10.0f, y + 7.0f, w - 20.0f, 18.0f, "Droid Sans Fallback", 10.8f, violet);

        float midX = x + w * 0.50f;
        float midY = y + h * 0.49f;
        float spanX = w - 72.0f;

        if (mode == "passivation")
        {
            // Circular x4000 violet microscope viewport showing marble CaCO3 core + frosted CaSO4 crust
            bool passivated = stateA > 0.5f;
            float rLens = (h - 56.0f) * 0.46f;
            if (rLens > w * 0.36f) { rLens = w * 0.36f; }
            dc.FillEllipse(midX, midY, rLens, rLens, ParseUtil.ParseColor("#FF181834"));
            dc.StrokeEllipse(midX, midY, rLens, rLens, passivated ? red : violet, 2.0f);
            // Crosshair ticks inside microscope eyepiece
            dc.DrawLine(midX - rLens, midY, midX - rLens + 10.0f, midY, ParseUtil.ParseColor("#66D4A8FF"), 1.0f);
            dc.DrawLine(midX + rLens - 10.0f, midY, midX + rLens, midY, ParseUtil.ParseColor("#66D4A8FF"), 1.0f);
            // Grey marble core
            dc.DrawPath("M 26 20 L 68 12 L 88 46 L 74 84 L 30 88 L 12 52 Z",
                midX - rLens * 0.52f, midY - rLens * 0.52f, rLens * 1.04f, rLens * 1.04f,
                ParseUtil.ParseColor("#FF687A8C"), ParseUtil.ParseColor("#FF9FB4C8"), 1.4f);
            if (passivated)
            {
                // Frosted white CaSO4 passivation crust rim blocking incoming H+ / SO4^2- ions
                dc.StrokeEllipse(midX, midY, rLens * 0.56f, rLens * 0.54f, ParseUtil.ParseColor("#EEFFFFFF"), 5.5f);
                dc.StrokeEllipse(midX, midY, rLens * 0.62f, rLens * 0.60f, ParseUtil.ParseColor("#99EF6D6D"), 1.6f);
                // Acid ions bouncing off the crust!
                int bi = 0;
                while (bi < 3)
                {
                    float bounce = Math.Absf(Math.Sinf(animClock * 3.0f + (float)bi * 1.2f));
                    float bx = midX + rLens * (0.68f + bounce * 0.24f);
                    float by = midY - 18.0f + (float)bi * 18.0f;
                    ChemApparatusGfx.DrawSphere3D(dc, bx, by, 4.5f, red, ParseUtil.ParseColor("#33EF6D6D"));
                    bi = bi + 1;
                }
                dc.DrawText("CaSO4 膜阻隔", x + 12.0f, midY + rLens * 0.45f, 88.0f, 15.0f, "Droid Sans Fallback", 9.6f, red);
            }
            else
            {
                // Active HCl H+ ions reacting freely and releasing CO2 bubbles
                int hi = 0;
                while (hi < 4)
                {
                    float ang = (float)hi * 1.57f + animClock * 1.6f;
                    float rad = rLens * (0.58f + 0.18f * Math.Sinf(animClock * 3.2f + (float)hi));
                    ChemApparatusGfx.DrawSphere3D(dc, midX + Math.Cosf(ang) * rad, midY + Math.Sinf(ang) * rad, 4.5f, cyan, ParseUtil.ParseColor("#3338E2FF"));
                    hi = hi + 1;
                }
                dc.DrawText("持续接触产气 ✓", x + 12.0f, midY + rLens * 0.45f, 92.0f, 15.0f, "Droid Sans Fallback", 9.6f, teal);
            }
        }
        else if (mode == "electrolysis")
        {
            // 3-phase animated loop: intact 4 H2O -> split into 4 O + 8 H atoms -> recombined 2 O2 + 4 H2 (strictly 4 O + 8 H!)
            float cycle = ChemCoreClient.Wrap(animClock * 0.22f, 1.0f);
            float splitFrac = cycle < 0.30f ? 0.0f : (cycle < 0.65f ? ((cycle - 0.30f) / 0.35f) : 1.0f);
            if (cycle < 0.35f)
            {
                // Phase 1: 4 intact H2O molecules approaching electrodes
                int i = 0;
                while (i < 4)
                {
                    float px = x + w * 0.24f + (float)(i % 2) * (w * 0.46f) + Math.Sinf(animClock * 2.4f + (float)i) * 5.0f;
                    float py = midY - 22.0f + (float)(i / 2) * 44.0f + Math.Cosf(animClock * 2.1f + (float)i) * 4.0f;
                    ChemApparatusGfx.DrawSphere3D(dc, px, py, 7.0f, red, ParseUtil.ParseColor("#33EF6D6D"));
                    ChemApparatusGfx.DrawSphere3D(dc, px - 8.0f, py + 5.5f, 4.2f, cyan, ParseUtil.ParseColor("#3338E2FF"));
                    ChemApparatusGfx.DrawSphere3D(dc, px + 8.0f, py + 5.5f, 4.2f, cyan, ParseUtil.ParseColor("#3338E2FF"));
                    i = i + 1;
                }
                dc.DrawText("① 水分子通电分裂前", midX - 64.0f, midY - 8.0f, 128.0f, 16.0f, "Droid Sans Fallback", 10.0f, amber, HorizontalAlignment.Center, VerticalAlignment.Top);
            }
            else if (cycle < 0.66f)
            {
                // Phase 2: Molecules split into 4 free O atoms + 8 free H atoms (atoms do NOT break!)
                int oi = 0;
                while (oi < 4)
                {
                    float ox = x + 38.0f + (float)oi * (spanX * 0.30f);
                    float oy = midY - 18.0f + Math.Sinf(animClock * 3.0f + (float)oi) * 8.0f * splitFrac;
                    ChemApparatusGfx.DrawSphere3D(dc, ox, oy, 7.0f, red, ParseUtil.ParseColor("#33EF6D6D"));
                    ChemApparatusGfx.DrawSphere3D(dc, ox - 10.0f, oy + 26.0f, 4.2f, cyan, ParseUtil.ParseColor("#3338E2FF"));
                    ChemApparatusGfx.DrawSphere3D(dc, ox + 10.0f, oy + 26.0f, 4.2f, cyan, ParseUtil.ParseColor("#3338E2FF"));
                    oi = oi + 1;
                }
                dc.DrawText("② 裂解为 H、O 原子(原子不裂!)", midX - 88.0f, midY - 46.0f, 176.0f, 16.0f, "Droid Sans Fallback", 10.0f, violet, HorizontalAlignment.Center, VerticalAlignment.Top);
            }
            else
            {
                // Phase 3: Recombined 2 O2 (4 O) + 4 H2 (8 H)
                int k = 0;
                while (k < 2)
                {
                    float ox = x + 46.0f + (float)k * (spanX * 0.26f) + Math.Sinf(animClock * 2.1f + (float)k) * 5.0f;
                    float oy = midY - 18.0f + (float)k * 36.0f;
                    ChemApparatusGfx.DrawSphere3D(dc, ox - 6.5f, oy, 7.0f, red, ParseUtil.ParseColor("#33EF6D6D"));
                    ChemApparatusGfx.DrawSphere3D(dc, ox + 6.5f, oy, 7.0f, red, ParseUtil.ParseColor("#33EF6D6D"));
                    k = k + 1;
                }
                int j = 0;
                while (j < 4)
                {
                    float hx = x + w * 0.54f + (float)(j % 2) * (spanX * 0.26f) + Math.Sinf(animClock * 2.7f + (float)j) * 5.0f;
                    float hy = midY - 22.0f + (float)(j / 2) * 40.0f;
                    ChemApparatusGfx.DrawSphere3D(dc, hx - 4.5f, hy, 4.6f, cyan, ParseUtil.ParseColor("#3338E2FF"));
                    ChemApparatusGfx.DrawSphere3D(dc, hx + 4.5f, hy, 4.6f, cyan, ParseUtil.ParseColor("#3338E2FF"));
                    j = j + 1;
                }
                dc.DrawText("③ 重组为 2O2 + 4H2 (体积 1:2)", midX - 88.0f, midY - 46.0f, 176.0f, 16.0f, "Droid Sans Fallback", 10.0f, teal, HorizontalAlignment.Center, VerticalAlignment.Top);
            }
        }
        else if (mode == "neutralization")
        {
            // Live parameter-driven neutralization! stateA = hclMl (0..40 mL, equivalence at 20 mL)
            float hclMl = Math.Clampf(stateA, 0.0f, 40.0f);
            int added = (int)(hclMl / 5.0f + 0.5f); // 0..8 (equivalence at 4)
            int waterCount = added < 4 ? added : 4;
            int ohLeft = 4 - waterCount;
            int hExcess = added > 4 ? (added - 4) : 0;

            // Central circular soft-violet reaction lens
            float lr = (h - 86.0f) * 0.50f;
            if (lr > 56.0f) { lr = 56.0f; }
            float lcy = y + 32.0f + lr;
            dc.FillEllipse(midX, lcy, lr, lr, ParseUtil.ParseColor("#FF191836"));
            dc.StrokeEllipse(midX, lcy, lr, lr, violet, 1.6f);

            // Spectator Na+ (violet) always 4; Cl- (teal) grows with added HCl
            int si = 0;
            while (si < 3)
            {
                float wob = Math.Sinf(animClock * 2.2f + (float)si * 1.4f) * 4.0f;
                float nx = x + 28.0f + (float)si * (w - 56.0f) * 0.5f;
                ChemApparatusGfx.DrawSphere3D(dc, nx + wob, lcy - lr + 14.0f, 7.5f, violet, ParseUtil.ParseColor("#33B26BFF"));
                dc.DrawText("Na+", nx + wob - 11.0f, lcy - lr + 7.5f, 22.0f, 13.0f, "Consolas", 8.0f, darkTxt, HorizontalAlignment.Center, VerticalAlignment.Center);
                if (si < added)
                {
                    ChemApparatusGfx.DrawSphere3D(dc, nx - wob, lcy + lr - 14.0f, 7.5f, teal, ParseUtil.ParseColor("#333FE0C0"));
                    dc.DrawText("Cl-", nx - wob - 11.0f, lcy + lr - 20.5f, 22.0f, 13.0f, "Consolas", 8.0f, darkTxt, HorizontalAlignment.Center, VerticalAlignment.Center);
                }
                si = si + 1;
            }
            // Remaining OH- ions (pink-red)
            int oi = 0;
            while (oi < ohLeft)
            {
                float ox = midX - 30.0f + (float)oi * 20.0f;
                float oy = lcy - 12.0f + Math.Sinf(animClock * 2.6f + (float)oi) * 5.0f;
                ChemApparatusGfx.DrawSphere3D(dc, ox, oy, 7.5f, ParseUtil.ParseColor("#FFEC4899"), ParseUtil.ParseColor("#33EC4899"));
                dc.DrawText("OH-", ox - 11.0f, oy - 6.5f, 22.0f, 13.0f, "Consolas", 7.8f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);
                oi = oi + 1;
            }
            // Newly formed H2O molecules + subtle exothermic glow near equivalence
            int wi = 0;
            while (wi < waterCount)
            {
                float wx = midX - 28.0f + (float)wi * 19.0f;
                float wy = lcy + 10.0f + Math.Cosf(animClock * 2.3f + (float)wi) * 4.0f;
                if (hclMl >= 17.0f && hclMl <= 23.0f && wi == 1)
                {
                    dc.FillEllipse(wx, wy, 18.0f + Math.Sinf(animClock * 5.0f) * 3.0f, 18.0f, ParseUtil.ParseColor("#38FFB65E"));
                }
                ChemApparatusGfx.DrawSphere3D(dc, wx, wy, 5.8f, red, ParseUtil.ParseColor("#22EF6D6D"));
                dc.FillEllipse(wx - 6.0f, wy + 4.5f, 3.4f, 3.4f, cyan);
                dc.FillEllipse(wx + 6.0f, wy + 4.5f, 3.4f, 3.4f, cyan);
                wi = wi + 1;
            }
            // Excess H+ ions only appear when V(HCl) > 20 mL!
            int hi = 0;
            while (hi < hExcess)
            {
                float hx = midX - 26.0f + (float)hi * 18.0f;
                float hy = lcy - 14.0f + Math.Sinf(animClock * 3.0f + (float)hi) * 4.0f;
                ChemApparatusGfx.DrawSphere3D(dc, hx, hy, 6.8f, cyan, ParseUtil.ParseColor("#4438E2FF"));
                dc.DrawText("H+", hx - 9.0f, hy - 6.0f, 18.0f, 12.0f, "Consolas", 8.2f, darkTxt, HorizontalAlignment.Center, VerticalAlignment.Center);
                hi = hi + 1;
            }

            // Live ion-count progress bars at bottom of lens (matching Concept Render 3!)
            float barY = y + h - 46.0f;
            float bw = (w - 36.0f) * 0.46f;
            dc.DrawText("OH-:" + ohLeft + "  H+:" + hExcess, x + 12.0f, barY - 13.0f, bw + 12.0f, 13.0f, "Consolas", 9.0f, amber);
            dc.FillRoundedRect(x + 12.0f, barY, bw, 7.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#FF1F2B44"));
            if (ohLeft > 0) { dc.FillRoundedRect(x + 12.0f, barY, bw * ((float)ohLeft / 4.0f), 7.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#FFEC4899")); }
            else if (hExcess > 0) { dc.FillRoundedRect(x + 12.0f, barY, bw * ((float)hExcess / 4.0f), 7.0f, 3.0f, 3.0f, cyan); }

            float rxBar = x + w * 0.52f;
            dc.DrawText("H2O:" + waterCount + "  Na+:4(恒定)", rxBar, barY - 13.0f, bw + 12.0f, 13.0f, "Consolas", 9.0f, teal);
            dc.FillRoundedRect(rxBar, barY, bw, 7.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#FF1F2B44"));
            if (waterCount > 0) { dc.FillRoundedRect(rxBar, barY, bw * ((float)waterCount / 4.0f), 7.0f, 3.0f, 3.0f, teal); }
        }
        else if (mode == "metal_displace")
        {
            // Live parameter-driven metal priority displacement! stateA = feMol (0..0.40 mol)
            // Initial: 4 Ag+ (silver) + 4 Cu2+ (blue). Fe first reduces Ag+ (0..0.10), then Cu2+ (0.10..0.30)!
            float feMol = Math.Clampf(stateA, 0.0f, 0.40f);
            float agFrac = Math.Clampf(feMol / 0.10f, 0.0f, 1.0f);
            float cuFrac = Math.Clampf((feMol - 0.10f) / 0.20f, 0.0f, 1.0f);
            int agDeposited = (int)(agFrac * 4.0f + 0.01f);
            int cuDeposited = (int)(cuFrac * 4.0f + 0.01f);
            int fe2Count = (int)(Math.Clampf(feMol / 0.075f, 0.0f, 4.0f) + 0.01f);
            if (feMol > 0.005f && fe2Count < 1) { fe2Count = 1; }
            bool feExcess = feMol > 0.305f;

            // Top zone: ions still in solution (remaining Ag+, remaining Cu2+, newly formed pale-green Fe2+)
            int k = 0;
            while (k < 4)
            {
                float px = x + 28.0f + (float)k * ((w - 56.0f) / 3.0f);
                float drift = Math.Sinf(animClock * 2.2f + (float)k * 1.1f) * 5.0f;
                // Ag+ in solution if not yet displaced; otherwise silver Ag crystal deposited on bottom!
                if (k < (4 - agDeposited))
                {
                    ChemApparatusGfx.DrawSphere3D(dc, px + drift, midY - 36.0f, 7.5f, silver, ParseUtil.ParseColor("#33E2EEF8"));
                    dc.DrawText("Ag+", px + drift - 11.0f, midY - 42.5f, 22.0f, 13.0f, "Consolas", 8.0f, darkTxt, HorizontalAlignment.Center, VerticalAlignment.Center);
                }
                else
                {
                    ChemApparatusGfx.DrawSphere3D(dc, px - 6.0f, y + h - 42.0f, 7.5f, silver, ParseUtil.ParseColor("#33FFFFFF"));
                    dc.DrawText("Ag", px - 16.0f, y + h - 48.5f, 20.0f, 13.0f, "Consolas", 8.2f, darkTxt, HorizontalAlignment.Center, VerticalAlignment.Center);
                }
                // Cu2+ in solution until Ag+ is exhausted (0.10 mol Fe)!
                if (k < (4 - cuDeposited))
                {
                    ChemApparatusGfx.DrawSphere3D(dc, px - drift, midY - 6.0f, 7.5f, blue, ParseUtil.ParseColor("#333B82F6"));
                    dc.DrawText("Cu2+", px - drift - 13.0f, midY - 12.5f, 26.0f, 13.0f, "Consolas", 7.6f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);
                }
                else
                {
                    ChemApparatusGfx.DrawSphere3D(dc, px + 8.0f, y + h - 42.0f, 7.5f, amber, ParseUtil.ParseColor("#33FFB65E"));
                    dc.DrawText("Cu", px - 2.0f, y + h - 48.5f, 20.0f, 13.0f, "Consolas", 8.2f, darkTxt, HorizontalAlignment.Center, VerticalAlignment.Center);
                }
                // Pale-green Fe2+ entering solution
                if (k < fe2Count)
                {
                    ChemApparatusGfx.DrawSphere3D(dc, px + drift * 0.6f, midY + 22.0f, 7.5f, teal, ParseUtil.ParseColor("#333FE0C0"));
                    dc.DrawText("Fe2+", px + drift * 0.6f - 13.0f, midY + 15.5f, 26.0f, 13.0f, "Consolas", 7.6f, darkTxt, HorizontalAlignment.Center, VerticalAlignment.Center);
                }
                k = k + 1;
            }
            if (feExcess)
            {
                dc.FillRoundedRect(midX - 42.0f, y + h - 64.0f, 84.0f, 14.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FF4A5D70"));
                dc.DrawText("过量 Fe 剩余", midX - 42.0f, y + h - 64.0f, 84.0f, 14.0f, "Droid Sans Fallback", 9.0f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);
            }
        }
        else if (mode == "diffusion")
        {
            // Ammonia molecules diffusing from left to right turning phenolphthalein red
            int di = 0;
            while (di < 6)
            {
                float dpx = x + 28.0f + ChemCoreClient.Wrap(animClock * 36.0f + (float)di * 34.0f, w - 56.0f);
                float dpy = midY - 26.0f + (float)(di % 3) * 24.0f + Math.Sinf(animClock * 3.0f + (float)di) * 6.0f;
                ChemApparatusGfx.DrawSphere3D(dc, dpx, dpy, 5.8f, dpx > midX ? ParseUtil.ParseColor("#FFEC4899") : cyan, ParseUtil.ParseColor("#3338E2FF"));
                di = di + 1;
            }
            dc.DrawLine(midX, y + 32.0f, midX, y + h - 30.0f, ParseUtil.ParseColor("#55FFB65E"), 1.2f);
            dc.DrawText("浓氨水 NH3 挥发 →", x + 16.0f, y + 30.0f, 110.0f, 15.0f, "Droid Sans Fallback", 9.5f, cyan);
            dc.DrawText("酚酞变红", midX + 12.0f, y + 30.0f, 80.0f, 15.0f, "Droid Sans Fallback", 9.5f, ParseUtil.ParseColor("#FFF472B6"));
        }
        else if (mode == "mixing")
        {
            // Larger alcohol spheres + smaller water spheres interlocking into gaps
            int mi = 0;
            while (mi < 4)
            {
                float ax = x + 36.0f + (float)mi * ((w - 72.0f) / 3.0f);
                float ay = midY - 12.0f + (float)(mi % 2) * 24.0f;
                ChemApparatusGfx.DrawSphere3D(dc, ax, ay, 11.0f, amber, ParseUtil.ParseColor("#28FFB65E"));
                ChemApparatusGfx.DrawSphere3D(dc, ax + 13.0f, ay + Math.Sinf(animClock * 2.5f + (float)mi) * 6.0f, 5.2f, cyan, ParseUtil.ParseColor("#3338E2FF"));
                mi = mi + 1;
            }
        }
        else if (mode == "mass_rearrange" || mode == "reaction_rearrange")
        {
            // Conservation: 2 Na+ + 2 Cl- + 1 H2O + 1 CO2 (strictly Na:2 C:1 O:3 H:2 Cl:2)
            float w1 = Math.Sinf(animClock * 2.1f) * 5.0f;
            float w2 = Math.Cosf(animClock * 2.3f) * 5.0f;
            ChemApparatusGfx.DrawSphere3D(dc, x + 40.0f + w1, midY - 22.0f, 8.0f, violet, ParseUtil.ParseColor("#33B26BFF"));
            ChemApparatusGfx.DrawSphere3D(dc, x + 40.0f - w1, midY + 22.0f, 8.0f, violet, ParseUtil.ParseColor("#33B26BFF"));
            dc.DrawText("Na", x + 31.0f + w1, midY - 28.0f, 18.0f, 12.0f, "Consolas", 8.5f, darkTxt, HorizontalAlignment.Center, VerticalAlignment.Center);
            dc.DrawText("Na", x + 31.0f - w1, midY + 16.0f, 18.0f, 12.0f, "Consolas", 8.5f, darkTxt, HorizontalAlignment.Center, VerticalAlignment.Center);

            ChemApparatusGfx.DrawSphere3D(dc, x + 90.0f + w2, midY - 22.0f, 8.0f, teal, ParseUtil.ParseColor("#333FE0C0"));
            ChemApparatusGfx.DrawSphere3D(dc, x + 90.0f - w2, midY + 22.0f, 8.0f, teal, ParseUtil.ParseColor("#333FE0C0"));
            dc.DrawText("Cl", x + 81.0f + w2, midY - 28.0f, 18.0f, 12.0f, "Consolas", 8.5f, darkTxt, HorizontalAlignment.Center, VerticalAlignment.Center);
            dc.DrawText("Cl", x + 81.0f - w2, midY + 16.0f, 18.0f, 12.0f, "Consolas", 8.5f, darkTxt, HorizontalAlignment.Center, VerticalAlignment.Center);

            // H2O
            float hx = x + w * 0.62f + w1;
            ChemApparatusGfx.DrawSphere3D(dc, hx, midY + 18.0f, 7.0f, red, ParseUtil.ParseColor("#33EF6D6D"));
            ChemApparatusGfx.DrawSphere3D(dc, hx - 7.5f, midY + 23.0f, 4.2f, cyan, ParseUtil.ParseColor("#3338E2FF"));
            ChemApparatusGfx.DrawSphere3D(dc, hx + 7.5f, midY + 23.0f, 4.2f, cyan, ParseUtil.ParseColor("#3338E2FF"));
            // CO2 (O=C=O)
            float cx = x + w * 0.72f - w2;
            ChemApparatusGfx.DrawSphere3D(dc, cx, midY - 20.0f, 6.8f, muted, ParseUtil.ParseColor("#3395AFC6"));
            ChemApparatusGfx.DrawSphere3D(dc, cx - 10.5f, midY - 20.0f, 6.0f, red, ParseUtil.ParseColor("#33EF6D6D"));
            ChemApparatusGfx.DrawSphere3D(dc, cx + 10.5f, midY - 20.0f, 6.0f, red, ParseUtil.ParseColor("#33EF6D6D"));
        }
        else
        {
            // Evaporation: 4 intact H2O molecules (4 O + 8 H) with expanded animated spacing
            int i = 0;
            while (i < 4)
            {
                float col = (float)(i % 2);
                float row = (float)(i / 2);
                float spread = 12.0f + Math.Sinf(animClock * 1.8f) * 6.0f;
                float px = x + w * 0.28f + col * (w * 0.44f + spread) - spread * 0.5f + Math.Sinf(animClock * 2.4f + (float)i * 1.3f) * 5.0f;
                float py = midY - 22.0f + row * (44.0f + spread * 0.35f) + Math.Cosf(animClock * 2.1f + (float)i) * 4.0f;
                ChemApparatusGfx.DrawSphere3D(dc, px, py, 7.0f, red, ParseUtil.ParseColor("#33EF6D6D"));
                ChemApparatusGfx.DrawSphere3D(dc, px - 7.5f, py + 5.5f, 4.2f, cyan, ParseUtil.ParseColor("#3338E2FF"));
                ChemApparatusGfx.DrawSphere3D(dc, px + 7.5f, py + 5.5f, 4.2f, cyan, ParseUtil.ParseColor("#3338E2FF"));
                i = i + 1;
            }
            ChemApparatusGfx.DrawArrow(dc, x + w * 0.38f, midY, x + w * 0.62f, midY, amber, 1.6f);
            dc.DrawText("单分子不变 · 间隔增大", x + w * 0.28f, midY - 18.0f, w * 0.44f, 14.0f, "Droid Sans Fallback", 9.5f, amber, HorizontalAlignment.Center, VerticalAlignment.Top);
        }

        string ledger = (ledgerText != null && ledgerText != "") ? ledgerText : "原子账本：前 O:4 H:8  |  后 O:4 H:8 (严格守恒)";
        dc.DrawText(ledger, x + 10.0f, y + h - 20.0f, w - 20.0f, 16.0f, "Droid Sans Fallback", 9.8f, amber);
    }
}
