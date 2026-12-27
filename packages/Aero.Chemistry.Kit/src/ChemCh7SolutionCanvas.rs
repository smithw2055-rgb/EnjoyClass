module Aero.Chemistry.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 7 (溶液, G9B): 7.1 Colored Solutions & Heat, 7.2 NaCl Prep Error Chain, 7.3 Exact Solubility Curve & Crystallization (Hard Gate).
public class ChemCh7SolutionRenderer
{
    // Exact 6-point Jiangsu textbook solubility table matching SolutionSolubilityEngine.cpp (0, 20, 40, 60, 80, 100 C)
    private static float Interp6(float tempC, float v0, float v20, float v40, float v60, float v80, float v100)
    {
        float t = Math.Clampf(tempC, 0.0f, 100.0f);
        if (t <= 20.0f) { return v0 + (v20 - v0) * (t / 20.0f); }
        if (t <= 40.0f) { return v20 + (v40 - v20) * ((t - 20.0f) / 20.0f); }
        if (t <= 60.0f) { return v40 + (v60 - v40) * ((t - 40.0f) / 20.0f); }
        if (t <= 80.0f) { return v60 + (v80 - v60) * ((t - 60.0f) / 20.0f); }
        return v80 + (v100 - v80) * ((t - 80.0f) / 20.0f);
    }

    private static float SolubilityAt(int solIdx, float tempC)
    {
        if (solIdx == 0) { return Interp6(tempC, 13.3f, 31.6f, 63.9f, 110.0f, 169.0f, 246.0f); }
        if (solIdx == 1) { return Interp6(tempC, 35.7f, 36.0f, 36.6f, 37.3f, 38.4f, 39.8f); }
        return Interp6(tempC, 0.185f, 0.165f, 0.141f, 0.116f, 0.094f, 0.077f);
    }

    public static void Render(DrawingContext dc, ChemLabCanvas c, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint teal = ParseUtil.ParseColor("#FF3FE0C0");
        uint red = ParseUtil.ParseColor("#FFEF6D6D");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");
        uint muted = ParseUtil.ParseColor("#FF95AFC6");

        if (c.SubMode == 2)
        {
            // 7.3 Hard Gate: Exact KNO3 / NaCl / Ca(OH)2 multi-segment curves + live (T, S) dot + crystal beaker
            int solIdx = c.ModeTag % 3; // 0=KNO3, 1=NaCl, 2=Ca(OH)2
            float tempC = Math.Clampf(c.ParamA * 10.0f, 0.0f, 80.0f);
            float S = SolubilityAt(solIdx, tempC);
            float added = solIdx == 2 ? 0.165f : 60.0f;
            float crystal = added > S ? (added - S) : 0.0f;
            float satW = S / (100.0f + S) * 100.0f;
            bool dryOverheat = c.ToggleB;

            c.DrawBackdrop(dc, w, h, "7.3 ★ 溶解度曲线升降温析晶与 w=S/(100+S) 取证台");
            float gx = 28.0f;
            float gy = 88.0f;
            float gw = w * 0.50f;
            float gh = 236.0f;
            dc.FillRoundedRect(gx, gy, gw, gh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102234"));
            dc.StrokeRoundedRect(gx, gy, gw, gh, 10.0f, 10.0f, cyan, 1.2f);
            dc.DrawText("精确溶解度曲线 S (g/100g水) — " + (solIdx == 0 ? "KNO3(陡升)" : (solIdx == 1 ? "NaCl(平缓)" : "Ca(OH)2(升温反降!)")), gx + 12.0f, gy + 10.0f, gw - 24.0f, 20.0f, "Droid Sans Fallback", 11.8f, amber);

            // Axes (T: 0..80 C, S: 0..180 g)
            float ax0 = gx + 28.0f;
            float ax1 = gx + gw - 18.0f;
            float ayBot = gy + gh - 26.0f;
            float ayTop = gy + 38.0f;
            float axSpan = ax1 - ax0;
            float aySpan = ayBot - ayTop;
            dc.DrawLine(ax0, ayBot, ax1, ayBot, muted, 1.2f);
            dc.DrawLine(ax0, ayTop, ax0, ayBot, muted, 1.2f);

            // Multi-segment accurate curves for KNO3, NaCl, and Ca(OH)2 (magnified visual baseline for Ca(OH)2 clearly below KNO3/NaCl)
            int s = 0;
            while (s < 4)
            {
                float t0 = (float)s * 20.0f;
                float t1 = (float)(s + 1) * 20.0f;
                float x0 = ax0 + axSpan * (t0 / 80.0f);
                float x1 = ax0 + axSpan * (t1 / 80.0f);
                float k0 = ayBot - aySpan * (SolubilityAt(0, t0) / 180.0f);
                float k1 = ayBot - aySpan * (SolubilityAt(0, t1) / 180.0f);
                dc.DrawLine(x0, k0, x1, k1, solIdx == 0 ? cyan : ParseUtil.ParseColor("#5538E2FF"), solIdx == 0 ? 3.0f : 1.5f);
                float n0 = ayBot - aySpan * (SolubilityAt(1, t0) / 180.0f);
                float n1 = ayBot - aySpan * (SolubilityAt(1, t1) / 180.0f);
                dc.DrawLine(x0, n0, x1, n1, solIdx == 1 ? teal : ParseUtil.ParseColor("#553FE0C0"), solIdx == 1 ? 3.0f : 1.5f);
                // Ca(OH)2 plotted gently falling near the bottom axis (clearly < KNO3 and NaCl!)
                float c0 = ayBot - 10.0f * (SolubilityAt(2, t0) / 0.185f);
                float c1 = ayBot - 10.0f * (SolubilityAt(2, t1) / 0.185f);
                dc.DrawLine(x0, c0, x1, c1, solIdx == 2 ? red : ParseUtil.ParseColor("#66EF6D6D"), solIdx == 2 ? 3.0f : 1.5f);
                s = s + 1;
            }
            // Live moving vertical temperature cursor & point marker on active curve
            float curX = ax0 + axSpan * (tempC / 80.0f);
            float curY = solIdx == 2 ? (ayBot - 10.0f * (S / 0.185f)) : (ayBot - aySpan * (S / 180.0f));
            dc.DrawLine(curX, ayTop, curX, ayBot, amber, 1.3f);
            dc.FillEllipse(curX, curY, 5.5f, 5.5f, amber);
            dc.DrawText("0℃         20℃        40℃        60℃        80℃", ax0 - 4.0f, ayBot + 4.0f, axSpan + 12.0f, 16.0f, "Consolas", 9.5f, muted);

            // Right telemetry + animated crystallizing beaker
            float rx = gx + gw + 12.0f;
            float rw = w - rx - 20.0f;
            dc.FillRoundedRect(rx, gy, rw, gh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102234"));
            dc.StrokeRoundedRect(rx, gy, rw, gh, 10.0f, 10.0f, dryOverheat ? red : teal, 1.3f);
            string sStr = solIdx == 2 ? ChemCoreClient.Fmt3(S) : ChemCoreClient.Fmt1(S);
            string wStr = solIdx == 2 ? ChemCoreClient.Fmt3(satW) : ChemCoreClient.Fmt1(satW);
            string cStr = solIdx == 2 ? ChemCoreClient.Fmt3(crystal) : ChemCoreClient.Fmt1(crystal);
            dc.DrawText("温度 T = " + ChemCoreClient.Fmt1(tempC) + " ℃", rx + 12.0f, gy + 12.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 12.5f, amber);
            dc.DrawText("溶解度 S = " + sStr + " g / 100g水", rx + 12.0f, gy + 38.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 12.2f, cyan);
            dc.DrawText("饱和 w = S/(100+S) = " + wStr + "%", rx + 12.0f, gy + 64.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 11.8f, teal);
            dc.DrawText("投入 " + (solIdx == 2 ? "0.165" : "60.0") + " g → 析晶：" + cStr + " g", rx + 12.0f, gy + 90.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 12.0f, ink);

            // Mini beaker visualizing crystals piling at bottom (or splattering sparks on dryOverheat!)
            float bkx = rx + 16.0f;
            float bky = gy + 122.0f;
            dc.StrokeRoundedRect(bkx, bky, 64.0f, 64.0f, 6.0f, 6.0f, dryOverheat ? red : cyan, 1.6f);
            dc.FillRoundedRect(bkx + 3.0f, bky + 18.0f, 58.0f, 43.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#5538E2FF"));
            if (crystal > 0.001f)
            {
                float ch = solIdx == 2 ? 12.0f : Math.Clampf(crystal * 0.65f, 6.0f, 30.0f);
                dc.FillRoundedRect(bkx + 6.0f, bky + 60.0f - ch, 52.0f, ch, 3.0f, 3.0f, ink);
            }
            if (dryOverheat)
            {
                float sp = ChemCoreClient.Wrap(c.AnimClock * 34.0f, 26.0f);
                dc.FillEllipse(bkx + 22.0f, bky + 18.0f - sp, 4.0f, 4.0f, red);
                dc.FillEllipse(bkx + 42.0f, bky + 22.0f - sp * 0.8f, 4.0f, 4.0f, amber);
            }
            dc.DrawText(dryOverheat ? "警报！蒸干爆溅！\n见较多固体即熄灯\n利用余热蒸干" : (solIdx == 2 ? "Ca(OH)2 饱和稀溶液\n升温析晶·降温变不饱和" : "KNO3 20℃ 析 28.4 g\n粗盐用蒸发结晶"), rx + 92.0f, bky + 4.0f, rw - 104.0f, 70.0f, "Droid Sans Fallback", 10.8f, dryOverheat ? red : teal);

            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "饱和质量分数公式", "w_饱和 = S / (100 + S) × 100%  |  20℃ KNO3=31.6g, NaCl=36.0g", !dryOverheat, dryOverheat ? "蒸发过热爆溅" : "溶解度基准 100g 水");
            return;
        }

        if (c.SubMode == 1)
        {
            // 7.2 NaCl 6% prep error chain with visual balance + concentration bar
            bool swapped = c.ToggleA;
            bool spilled = c.ToggleB;
            float realSalt = swapped ? 1.0f : 3.0f;
            float realWater = 47.0f - (c.ModeTag % 3 == 1 ? 3.0f : (c.ModeTag % 3 == 2 ? -3.0f : 0.0f));
            float wPct = realSalt / (realSalt + realWater) * 100.0f;
            bool onTarget = Math.Absf(wPct - 6.0f) < 0.2f;
            c.DrawBackdrop(dc, w, h, "7.2 配制 50 g 6% NaCl 溶液 · 误差链推演台");
            dc.FillRoundedRect(32.0f, 88.0f, w - 64.0f, 236.0f, 12.0f, 12.0f, ParseUtil.ParseColor("#FF102234"));
            dc.StrokeRoundedRect(32.0f, 88.0f, w - 64.0f, 236.0f, 12.0f, 12.0f, onTarget ? teal : amber, 1.5f);
            dc.DrawText("实际称盐 m_质 = " + ChemCoreClient.Fmt1(realSalt) + " g (" + (swapped ? "左码右物偏小!" : "左物右码✓") + ")   |   实际量水 m_剂 = " + ChemCoreClient.Fmt1(realWater) + " g (" + (c.ModeTag % 3 == 1 ? "俯视偏少!" : (c.ModeTag % 3 == 2 ? "仰视偏多!" : "平视✓")) + ")", 50.0f, 108.0f, w - 100.0f, 24.0f, "Droid Sans Fallback", 12.2f, cyan);

            // Concentration gauge bar with 6.0% target marker
            float gx0 = 50.0f;
            float gw0 = w - 100.0f;
            dc.FillRoundedRect(gx0, 150.0f, gw0, 26.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FF182C42"));
            float fillW = Math.Clampf(gw0 * (wPct / 10.0f), 12.0f, gw0);
            dc.FillRoundedRect(gx0, 150.0f, fillW, 26.0f, 6.0f, 6.0f, onTarget ? teal : red);
            float mark6 = gx0 + gw0 * 0.60f;
            dc.DrawLine(mark6, 142.0f, mark6, 184.0f, amber, 2.2f);
            dc.DrawText("目标 6.0%", mark6 - 26.0f, 186.0f, 64.0f, 16.0f, "Droid Sans Fallback", 10.2f, amber);
            dc.DrawText("实配质量分数 w = " + ChemCoreClient.Fmt2(wPct) + "%", gx0, 212.0f, gw0, 26.0f, "Droid Sans Fallback", 15.0f, onTarget ? teal : red);
            dc.DrawText(spilled ? "装瓶洒出 5 mL：溶液具有均一性，剩余溶液质量分数严格不变（仍为 " + ChemCoreClient.Fmt2(wPct) + "%）！" : "误差分析口诀：只看分子 m_质 与分母 m_剂 的真实增减，洒出不影响浓度。", gx0, 254.0f, gw0, 46.0f, "Droid Sans Fallback", 12.0f, ink);
            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "溶质质量分数", "w = m_质 / (m_质 + m_剂) × 100%", onTarget, "均一性：洒出不变");
            return;
        }

        // 7.1 Animated Colored uniform solution beaker + live thermometer column
        bool endo = c.ToggleA;
        bool exo = c.ToggleB;
        float temp = endo ? 14.5f : (exo ? 43.0f : 25.0f);
        c.DrawBackdrop(dc, w, h, "7.1 均一有色溶液对照与溶解吸放热传感台");
        dc.FillRoundedRect(32.0f, 88.0f, w - 64.0f, 236.0f, 12.0f, 12.0f, ParseUtil.ParseColor("#FF102234"));
        dc.StrokeRoundedRect(32.0f, 88.0f, w - 64.0f, 236.0f, 12.0f, 12.0f, endo ? cyan : (exo ? red : amber), 1.4f);

        // Beaker with swirling solution color
        uint liqCol = endo ? ParseUtil.ParseColor("#6666EEFF") : (exo ? ParseUtil.ParseColor("#66FF8855") : ParseUtil.ParseColor("#882288EE"));
        dc.StrokeRoundedRect(64.0f, 126.0f, 108.0f, 152.0f, 10.0f, 10.0f, cyan, 1.8f);
        dc.FillRoundedRect(68.0f, 168.0f, 100.0f, 106.0f, 6.0f, 6.0f, liqCol);
        float swirl = Math.Sinf(c.AnimClock * 3.0f) * 18.0f;
        dc.FillEllipse(118.0f + swirl, 218.0f, 8.0f, 8.0f, ink);

        // Animated Thermometer column next to beaker
        float tx = 204.0f;
        dc.StrokeRoundedRect(tx, 118.0f, 22.0f, 154.0f, 11.0f, 11.0f, ink, 1.4f);
        float mercH = Math.Clampf((temp / 50.0f) * 136.0f, 14.0f, 140.0f);
        dc.FillRoundedRect(tx + 5.0f, 266.0f - mercH, 12.0f, mercH, 5.0f, 5.0f, endo ? cyan : (exo ? red : amber));
        dc.FillEllipse(tx + 11.0f, 272.0f, 12.0f, 12.0f, endo ? cyan : (exo ? red : amber));

        dc.DrawText(endo ? "样本：NH4NO3 溶于水\n强烈吸热降温 → 14.5 ℃" : (exo ? "样本：NaOH 溶于水\n强烈放热升温 → 43.0 ℃" : "样本：CuSO4 溶液（蓝色透明）\n均一、稳定、混合物 → 溶液不必无色！"), 250.0f, 126.0f, w - 300.0f, 64.0f, "Droid Sans Fallback", 13.5f, endo ? cyan : (exo ? red : amber));
        dc.DrawText("实时温度计：" + ChemCoreClient.Fmt1(temp) + " ℃\n\n• 溶液特征：均一性、稳定性、混合物\n• 洗涤剂去油污属于乳化作用（分散细小液滴），不是溶解", 250.0f, 204.0f, w - 300.0f, 96.0f, "Droid Sans Fallback", 12.0f, ink);
        SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "溶液特征与热效应", "均一、稳定、混合物（允许有色） | NH4NO3 吸热 / NaOH 放热", true, "辨析溶解与乳化");
    }
}
