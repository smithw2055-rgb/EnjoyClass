module Aero.Chemistry.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 7 (溶液, G9B):
// 7.1 5 Mutually-Exclusive Samples (CuSO4 / NH4NO3 / NaOH / Mud Suspension / Oil+Detergent Emulsion) + Glass Thermometer,
// 7.2 NaCl 6% Prep Error Chain (mini balance + cylinder + concentration gauge + uniform spill),
// 7.3 Exact Solubility Curves (KNO3 / NaCl) + Dedicated Magnified Ca(OH)2 Inset + Crystallizing Beaker / Evap Splatter!
public class ChemCh7SolutionRenderer
{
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
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint amber = ParseUtil.ParseColor("#FFB86B14");
        uint teal = ParseUtil.ParseColor("#FF1A845C");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        uint muted = ParseUtil.ParseColor("#FF68707A");
        uint panel = ParseUtil.ParseColor("#FFFEFDFB");

        if (c.SubMode == 2)
        {
            // 7.3 Hard Gate: KNO3 & NaCl accurate curves + dedicated magnified inset for Ca(OH)2 (0..0.20 g)!
            int solIdx = c.ModeTag % 3; // 0=KNO3, 1=NaCl, 2=Ca(OH)2
            float tempC = Math.Clampf(c.ParamA * 10.0f, 0.0f, 80.0f);
            float S = SolubilityAt(solIdx, tempC);
            float added = solIdx == 2 ? 0.165f : 60.0f;
            float crystal = added > S ? (added - S) : 0.0f;
            float satW = S / (100.0f + S) * 100.0f;
            bool dryOverheat = c.ToggleB;

            c.DrawBackdrop(dc, w, h, "7.3 ★ 溶解度曲线升降温析晶与 w=S/(100+S) 取证台");
            float gx = 24.0f;
            float gy = 86.0f;
            float gw = w * 0.50f;
            float gh = 238.0f;
            dc.FillRoundedRect(gx, gy, gw, gh, 10.0f, 10.0f, panel);
            dc.StrokeRoundedRect(gx, gy, gw, gh, 10.0f, 10.0f, cyan, 1.2f);
            dc.DrawText("溶解度曲线 S (g/100g水) — " + (solIdx == 0 ? "KNO3 (陡升)" : (solIdx == 1 ? "NaCl (平缓)" : "Ca(OH)2 (局部放大 0–0.20g)")), gx + 12.0f, gy + 10.0f, gw - 24.0f, 20.0f, "Droid Sans Fallback", 11.4f, amber);

            float ax0 = gx + 32.0f;
            float ax1 = gx + gw - 18.0f;
            float ayBot = gy + gh - 26.0f;
            float ayTop = gy + 38.0f;
            float axSpan = ax1 - ax0;
            float aySpan = ayBot - ayTop;
            dc.DrawLine(ax0, ayBot, ax1, ayBot, muted, 1.2f);
            dc.DrawLine(ax0, ayTop, ax0, ayBot, muted, 1.2f);

            if (solIdx == 2)
            {
                // Dedicated magnified 0..0.20 g axis for Ca(OH)2 so there is ZERO scale distortion!
                dc.DrawText("0.20g", gx + 2.0f, ayTop - 4.0f, 28.0f, 14.0f, "Consolas", 8.5f, red);
                dc.DrawText("0.10g", gx + 2.0f, ayTop + aySpan * 0.5f - 6.0f, 28.0f, 14.0f, "Consolas", 8.5f, muted);
                int s = 0;
                while (s < 4)
                {
                    float t0 = (float)s * 20.0f;
                    float t1 = (float)(s + 1) * 20.0f;
                    float x0 = ax0 + axSpan * (t0 / 80.0f);
                    float x1 = ax0 + axSpan * (t1 / 80.0f);
                    float c0 = ayBot - aySpan * (SolubilityAt(2, t0) / 0.20f);
                    float c1 = ayBot - aySpan * (SolubilityAt(2, t1) / 0.20f);
                    dc.DrawLine(x0, c0, x1, c1, red, 3.0f);
                    s = s + 1;
                }
                float curX = ax0 + axSpan * (tempC / 80.0f);
                float curY = ayBot - aySpan * (S / 0.20f);
                ChemApparatusGfx.DrawDashedLine(dc, curX, ayTop, curX, ayBot, amber, 1.3f);
                dc.FillEllipse(curX, curY, 6.0f, 6.0f, amber);
                dc.DrawText("注：微溶物局部放大坐标（0–0.20 g），远小于 KNO3/NaCl！", ax0 + 6.0f, ayTop + 4.0f, axSpan - 12.0f, 16.0f, "Droid Sans Fallback", 9.6f, red);
            }
            else
            {
                dc.DrawText("180g", gx + 2.0f, ayTop - 4.0f, 28.0f, 14.0f, "Consolas", 8.5f, muted);
                dc.DrawText("90g", gx + 6.0f, ayTop + aySpan * 0.5f - 6.0f, 24.0f, 14.0f, "Consolas", 8.5f, muted);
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
                    s = s + 1;
                }
                float curX = ax0 + axSpan * (tempC / 80.0f);
                float curY = ayBot - aySpan * (S / 180.0f);
                ChemApparatusGfx.DrawDashedLine(dc, curX, ayTop, curX, ayBot, amber, 1.3f);
                dc.FillEllipse(curX, curY, 6.0f, 6.0f, amber);
            }
            dc.DrawText("0℃        20℃       40℃       60℃       80℃", ax0 - 4.0f, ayBot + 4.0f, axSpan + 12.0f, 16.0f, "Droid Sans Fallback", 9.2f, muted);

            // Right telemetry + realistic crystallizing beaker / evaporating dish
            float rx = gx + gw + 12.0f;
            float rw = w - rx - 18.0f;
            dc.FillRoundedRect(rx, gy, rw, gh, 10.0f, 10.0f, panel);
            dc.StrokeRoundedRect(rx, gy, rw, gh, 10.0f, 10.0f, dryOverheat ? red : teal, 1.3f);
            string sStr = solIdx == 2 ? ChemCoreClient.Fmt3(S) : ChemCoreClient.Fmt1(S);
            string wStr = solIdx == 2 ? ChemCoreClient.Fmt3(satW) : ChemCoreClient.Fmt1(satW);
            string cStr = solIdx == 2 ? ChemCoreClient.Fmt3(crystal) : ChemCoreClient.Fmt1(crystal);
            dc.DrawText("温度 T = " + ChemCoreClient.Fmt1(tempC) + " ℃", rx + 12.0f, gy + 12.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 12.2f, amber);
            dc.DrawText("溶解度 S = " + sStr + " g / 100g水", rx + 12.0f, gy + 36.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 12.0f, cyan);
            dc.DrawText("饱和 w = S/(100+S) = " + wStr + "%", rx + 12.0f, gy + 60.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 11.6f, teal);
            dc.DrawText("投入 " + (solIdx == 2 ? "0.165" : "60.0") + " g → 析晶：" + cStr + " g", rx + 12.0f, gy + 84.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 11.8f, ink);

            float bkx = rx + 14.0f;
            float bky = gy + 116.0f;
            ChemApparatusGfx.DrawBeaker(dc, bkx, bky, 68.0f, 72.0f, 0.68f, ParseUtil.ParseColor("#5538E2FF"), dryOverheat ? red : cyan);
            if (crystal > 0.001f)
            {
                float ch = solIdx == 2 ? 10.0f : Math.Clampf(crystal * 0.65f, 6.0f, 28.0f);
                dc.FillRoundedRect(bkx + 7.0f, bky + 68.0f - ch, 54.0f, ch, 3.0f, 3.0f, ink);
            }
            if (dryOverheat)
            {
                float sp = ChemCoreClient.Wrap(c.AnimClock * 36.0f, 28.0f);
                dc.FillEllipse(bkx + 22.0f, bky + 16.0f - sp, 4.0f, 4.0f, red);
                dc.FillEllipse(bkx + 44.0f, bky + 20.0f - sp * 0.8f, 4.0f, 4.0f, amber);
            }
            string note7 = dryOverheat ? "警报！蒸干过热爆溅！\n见较多固体即熄灯\n利用余热蒸干"
                : (solIdx == 0 ? "KNO3 曲线陡峭：\n60℃→20℃ 降温析晶\n（析出 28.4 g）"
                : (solIdx == 1 ? "NaCl 曲线平缓：\n20℃ 饱和 w=26.5%\n提纯宜蒸发结晶"
                : "Ca(OH)2 饱和稀溶液：\n升温反而析晶\n降温变不饱和！"));
            dc.DrawText(note7, rx + 92.0f, bky + 4.0f, rw - 104.0f, 82.0f, "Droid Sans Fallback", 10.6f, dryOverheat ? red : teal);

            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "饱和质量分数公式", "w_饱和 = S / (100 + S) × 100%  |  20℃ KNO3=31.6g, NaCl=36.0g", !dryOverheat, dryOverheat ? "蒸发过热爆溅" : "溶解度基准 100g 水");
            return;
        }

        if (c.SubMode == 1)
        {
            // 7.2 NaCl 6% prep error chain with mini balance + concentration bar + spilling bottle
            bool swapped = c.ToggleA;
            bool spilled = c.ToggleB;
            float realSalt = swapped ? 1.0f : 3.0f;
            float realWater = 47.0f - (c.ModeTag % 3 == 1 ? 3.0f : (c.ModeTag % 3 == 2 ? -3.0f : 0.0f));
            float wPct = realSalt / (realSalt + realWater) * 100.0f;
            bool onTarget = Math.Absf(wPct - 6.0f) < 0.2f;
            c.DrawBackdrop(dc, w, h, "7.2 配制 50 g 6% NaCl 溶液 · 误差链推演台");
            dc.FillRoundedRect(28.0f, 86.0f, w - 56.0f, 238.0f, 12.0f, 12.0f, panel);
            dc.StrokeRoundedRect(28.0f, 86.0f, w - 56.0f, 238.0f, 12.0f, 12.0f, onTarget ? teal : amber, 1.5f);
            dc.DrawText("称盐 m_质 = " + ChemCoreClient.Fmt1(realSalt) + " g (" + (swapped ? "左码右物偏小!" : "左物右码✓") + ")   |   量水 m_剂 = " + ChemCoreClient.Fmt1(realWater) + " g (" + (c.ModeTag % 3 == 1 ? "俯视偏少!" : (c.ModeTag % 3 == 2 ? "仰视偏多!" : "平视✓")) + ")", 48.0f, 106.0f, w - 96.0f, 24.0f, "Droid Sans Fallback", 12.0f, cyan);

            float gx0 = 48.0f;
            float gw0 = w - 96.0f;
            dc.FillRoundedRect(gx0, 148.0f, gw0, 26.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FF182C42"));
            float fillW = Math.Clampf(gw0 * (wPct / 10.0f), 12.0f, gw0);
            dc.FillRoundedRect(gx0, 148.0f, fillW, 26.0f, 6.0f, 6.0f, onTarget ? teal : red);
            float mark6 = gx0 + gw0 * 0.60f;
            dc.DrawLine(mark6, 140.0f, mark6, 182.0f, amber, 2.2f);
            dc.DrawText("目标 6.0%", mark6 - 26.0f, 184.0f, 64.0f, 16.0f, "Droid Sans Fallback", 10.2f, amber);
            dc.DrawText("实配质量分数 w = " + ChemCoreClient.Fmt2(wPct) + "%", gx0, 210.0f, gw0, 26.0f, "Droid Sans Fallback", 15.0f, onTarget ? teal : red);
            dc.DrawText(spilled ? "装瓶洒出 5 mL：溶液具有均一性，剩余溶液质量分数严格不变（仍为 " + ChemCoreClient.Fmt2(wPct) + "%）！" : "误差分析口诀：只看分子 m_质 与分母 m_剂 的真实增减，装瓶洒出不影响浓度。", gx0, 252.0f, gw0, 46.0f, "Droid Sans Fallback", 11.8f, ink);
            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "溶质质量分数", "w = m_质 / (m_质 + m_剂) × 100%", onTarget, "均一性：洒出不变");
            return;
        }

        // 7.1 Clean 5-Sample Showcase (0=CuSO4 blue, 1=NH4NO3 cooling, 2=NaOH warming, 3=Mud suspension, 4=Oil+Soap emulsion)
        int sm = c.ModeTag % 5;
        if (sm == 0 && c.ToggleA) { sm = 1; }
        else if (sm == 0 && c.ToggleB) { sm = 2; }
        float temp = sm == 1 ? 14.5f : (sm == 2 ? 43.0f : 25.0f);
        uint borderCol = sm == 1 ? cyan : (sm == 2 ? red : (sm == 3 ? amber : teal));
        c.DrawBackdrop(dc, w, h, "7.1 均一有色溶液、浊液乳化与溶解吸放热传感台");
        dc.FillRoundedRect(28.0f, 86.0f, w - 56.0f, 238.0f, 12.0f, 12.0f, panel);
        dc.StrokeRoundedRect(28.0f, 86.0f, w - 56.0f, 238.0f, 12.0f, 12.0f, borderCol, 1.4f);

        uint liqCol = sm == 0 ? ParseUtil.ParseColor("#992288EE")
            : (sm == 1 ? ParseUtil.ParseColor("#6666EEFF")
            : (sm == 2 ? ParseUtil.ParseColor("#66FF8855")
            : (sm == 3 ? ParseUtil.ParseColor("#668B6B4A") : ParseUtil.ParseColor("#66E8C864"))));
        ChemApparatusGfx.DrawBeaker(dc, 58.0f, 124.0f, 112.0f, 156.0f, 0.72f, liqCol, cyan);
        if (sm == 3)
        {
            // Mud settling to brown sediment at bottom (unstable suspension!)
            dc.FillRoundedRect(64.0f, 250.0f, 100.0f, 26.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FF6E4B2E"));
            int p = 0;
            while (p < 5)
            {
                float py = 180.0f + ChemCoreClient.Wrap(c.AnimClock * 20.0f + (float)p * 14.0f, 68.0f);
                dc.FillEllipse(76.0f + (float)p * 18.0f, py, 3.5f, 3.5f, ParseUtil.ParseColor("#FF8C6239"));
                p = p + 1;
            }
        }
        else if (sm == 4)
        {
            // Emulsified fine golden oil micro-droplets dispersed by detergent!
            int d = 0;
            while (d < 8)
            {
                float dx = 76.0f + (float)(d % 4) * 22.0f + Math.Sinf(c.AnimClock * 2.4f + (float)d) * 5.0f;
                float dy = 186.0f + (float)(d / 4) * 34.0f + Math.Cosf(c.AnimClock * 2.1f + (float)d) * 5.0f;
                dc.FillEllipse(dx, dy, 5.0f, 5.0f, amber);
                dc.StrokeEllipse(dx, dy, 6.5f, 6.5f, cyan, 1.0f);
                d = d + 1;
            }
        }
        else
        {
            // Uniform swirling crystal dissolving into homogeneous solution
            float swirl = Math.Sinf(c.AnimClock * 3.0f) * 20.0f;
            dc.DrawLine(114.0f + swirl * 0.4f, 110.0f, 114.0f - swirl * 0.3f, 264.0f, ParseUtil.ParseColor("#AAEAF6FF"), 2.4f);
        }

        // Glass thermometer column
        float tx = 200.0f;
        dc.StrokeRoundedRect(tx, 118.0f, 22.0f, 152.0f, 11.0f, 11.0f, ink, 1.4f);
        float mercH = Math.Clampf((temp / 50.0f) * 134.0f, 14.0f, 138.0f);
        dc.FillRoundedRect(tx + 5.0f, 264.0f - mercH, 12.0f, mercH, 5.0f, 5.0f, sm == 1 ? cyan : (sm == 2 ? red : amber));
        dc.FillEllipse(tx + 11.0f, 270.0f, 12.0f, 12.0f, sm == 1 ? cyan : (sm == 2 ? red : amber));

        string sDesc = sm == 0 ? "样本：CuSO4 溶液（蓝色透明）\n均一、稳定、混合物 → 溶液不必无色！"
            : (sm == 1 ? "样本：NH4NO3 溶于水\n强烈吸热降温 → 14.5 ℃"
            : (sm == 2 ? "样本：NaOH 固体溶于水\n强烈放热升温 → 43.0 ℃"
            : (sm == 3 ? "样本：泥水（悬浊液）\n静置沉淀分层，不均一不稳定，不是溶液！"
            : "样本：油水 + 洗洁精（乳化作用）\n将大油滴分散为细小液滴随水冲走，非溶解！")));
        dc.DrawText(sDesc, 246.0f, 120.0f, w - 294.0f, 64.0f, "Droid Sans Fallback", 13.0f, borderCol);
        dc.DrawText("实时温度计：" + ChemCoreClient.Fmt1(temp) + " ℃\n\n• 溶液特征：均一性、稳定性、混合物（允许有色）\n• 常见有色溶液：CuSO4 蓝、FeSO4 浅绿、FeCl3 棕黄", 246.0f, 200.0f, w - 294.0f, 96.0f, "Droid Sans Fallback", 11.8f, ink);
        SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "溶液特征与热效应", "均一、稳定、混合物（可有色） | NH4NO3 吸热 / NaOH 放热", true, "辨析溶液、浊液与乳化");
    }
}
