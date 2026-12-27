module Aero.Chemistry.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 8 (常见的酸、碱、盐, G9B):
// 8.1 pH Rainbow Strip & Conc H2SO4 Dilution, 8.2 Exact Neutralization pH-V & Moving Cursor (Hard Gate), 8.3 Metathesis & Purification (Hard Gate).
public class ChemCh8AcidBaseRenderer
{
    // Exact theoretical pH for 20 mL 1.0 mol/L NaOH + V mL 1.0 mol/L HCl matching AcidBaseSaltEngine.cpp
    private static float TitrationPh(float v)
    {
        if (v <= 0.1f) { return 14.00f; }
        if (v <= 5.0f) { return 14.00f + (13.78f - 14.00f) * (v / 5.0f); }
        if (v <= 10.0f) { return 13.78f + (13.52f - 13.78f) * ((v - 5.0f) / 5.0f); }
        if (v <= 15.0f) { return 13.52f + (13.15f - 13.52f) * ((v - 10.0f) / 5.0f); }
        if (v < 19.8f) { return 13.15f + (12.41f - 13.15f) * ((v - 15.0f) / 4.8f); }
        if (v <= 20.2f) { return 7.00f; }
        if (v <= 25.0f) { return 1.61f + (0.95f - 1.61f) * ((v - 20.2f) / 4.8f); }
        if (v <= 30.0f) { return 0.95f + (0.70f - 0.95f) * ((v - 25.0f) / 5.0f); }
        if (v <= 35.0f) { return 0.70f + (0.56f - 0.70f) * ((v - 30.0f) / 5.0f); }
        return 0.56f + (0.48f - 0.56f) * ((v - 35.0f) / 5.0f);
    }

    private static uint PhColor(float ph)
    {
        if (ph < 3.0f) { return ParseUtil.ParseColor("#FFEF4444"); }
        if (ph < 5.0f) { return ParseUtil.ParseColor("#FFF97316"); }
        if (ph < 6.5f) { return ParseUtil.ParseColor("#FFEAB308"); }
        if (ph <= 7.5f) { return ParseUtil.ParseColor("#FF22C55E"); }
        if (ph < 9.5f) { return ParseUtil.ParseColor("#FF06B6D4"); }
        if (ph < 11.5f) { return ParseUtil.ParseColor("#FF3B82F6"); }
        return ParseUtil.ParseColor("#FF8B5CF6");
    }

    public static void Render(DrawingContext dc, ChemLabCanvas c, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint teal = ParseUtil.ParseColor("#FF3FE0C0");
        uint red = ParseUtil.ParseColor("#FFEF6D6D");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");
        uint muted = ParseUtil.ParseColor("#FF95AFC6");

        if (c.SubMode == 1)
        {
            // 8.2 Hard Gate: Animated Burette + Phenolphthalein Flask + Exact pH-V curve with MOVING cursor dot + MicroLens
            float hclMl = Math.Clampf(c.ParamA * 5.0f, 0.0f, 40.0f);
            float ph = TitrationPh(hclMl);
            float totalV = 20.0f + hclMl;
            float reactedMol = (hclMl < 20.0f ? hclMl : 20.0f) * 0.001f;
            float tempC = 25.0f + (reactedMol * 57300.0f * 0.70f) / (totalV * 4.184f);

            c.DrawBackdrop(dc, w, h, "8.2 ★ 酸碱中和滴定 · 20 mL 1.0 mol/L NaOH + 稀 HCl");

            // Left: pH-V S-curve + animated phenolphthalein flask inset
            float gx = 24.0f;
            float gy = 88.0f;
            float gw = w * 0.49f;
            float gh = 236.0f;
            dc.FillRoundedRect(gx, gy, gw, gh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102234"));
            dc.StrokeRoundedRect(gx, gy, gw, gh, 10.0f, 10.0f, cyan, 1.2f);
            dc.DrawText("pH = " + ChemCoreClient.Fmt2(ph) + "  |  V(HCl) = " + ChemCoreClient.Fmt1(hclMl) + " mL  |  T = " + ChemCoreClient.Fmt1(tempC) + " ℃", gx + 10.0f, gy + 10.0f, gw - 20.0f, 20.0f, "Droid Sans Fallback", 11.2f, amber);

            // Mini dripping burette + phenolphthalein flask on far left
            float fx = gx + 48.0f;
            dc.DrawLine(fx, gy + 38.0f, fx, gy + 86.0f, ink, 4.0f);
            float dropY = gy + 90.0f + ChemCoreClient.Wrap(c.AnimClock * 54.0f, 42.0f);
            if (hclMl > 0.1f) { dc.FillEllipse(fx, dropY, 3.0f, 4.5f, cyan); }
            dc.StrokeRoundedRect(fx - 26.0f, gy + 124.0f, 52.0f, 64.0f, 10.0f, 10.0f, cyan, 1.6f);
            // Phenolphthalein color: magenta when pH > 8.2, colorless when <= 8.2
            uint flaskCol = ph > 8.2f ? ParseUtil.ParseColor("#AAEC4899") : ParseUtil.ParseColor("#44EAF6FF");
            dc.FillRoundedRect(fx - 22.0f, gy + 148.0f, 44.0f, 37.0f, 6.0f, 6.0f, flaskCol);
            dc.DrawText(ph > 8.2f ? "酚酞：红" : "酚酞：无色", fx - 32.0f, gy + 194.0f, 68.0f, 16.0f, "Droid Sans Fallback", 10.0f, ph > 8.2f ? ParseUtil.ParseColor("#FFF472B6") : teal, HorizontalAlignment.Center, VerticalAlignment.Top);

            // Multi-segment pH-V curve on right side of left card
            float cx0 = gx + 96.0f;
            float cx1 = gx + gw - 16.0f;
            float cyTop = gy + 44.0f;
            float cyBot = gy + gh - 34.0f;
            float cxSpan = cx1 - cx0;
            float cySpan = cyBot - cyTop;
            dc.DrawLine(cx0, cyBot, cx1, cyBot, muted, 1.0f);
            dc.DrawLine(cx0, cyTop + cySpan * 0.50f, cx1, cyTop + cySpan * 0.50f, ParseUtil.ParseColor("#443FE0C0"), 1.0f);
            float prevX = cx0;
            float prevY = cyBot - cySpan * (TitrationPh(0.0f) / 14.0f);
            int step = 1;
            while (step <= 20)
            {
                float vv = (float)step * 2.0f;
                float nx = cx0 + cxSpan * (vv / 40.0f);
                float ny = cyBot - cySpan * (TitrationPh(vv) / 14.0f);
                uint segCol = vv < 20.0f ? red : (vv == 20.0f ? teal : cyan);
                dc.DrawLine(prevX, prevY, nx, ny, segCol, 2.4f);
                prevX = nx;
                prevY = ny;
                step = step + 1;
            }
            // LIVE MOVING cursor dot driven by actual hclMl!
            float dotX = cx0 + cxSpan * (hclMl / 40.0f);
            float dotY = cyBot - cySpan * (ph / 14.0f);
            dc.DrawLine(dotX, cyTop, dotX, cyBot, ParseUtil.ParseColor("#55FFB65E"), 1.1f);
            dc.FillEllipse(dotX, dotY, 6.5f, 6.5f, amber);
            dc.StrokeEllipse(dotX, dotY, 9.0f, 9.0f, ink, 1.2f);
            dc.DrawText("V=20 mL 恰好中和 (pH=7.0, T_峰=29.8℃)", cx0, gy + gh - 22.0f, cxSpan + 8.0f, 16.0f, "Droid Sans Fallback", 10.0f, teal);

            MicroLensOverlay.Render(dc, gx + gw + 12.0f, gy, w - gx - gw - 32.0f, gh, 3, c.MicroLensOn, "neutralization", c.AnimClock, "微观实质：H+ + OH- == H2O（Na+、Cl- 旁观守恒）");
            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "氢氧化钠 + 盐酸 → 氯化钠 + 水", "NaOH + HCl == NaCl + H2O  (放热·微观 H+ + OH- == H2O)", true, "pH 突变 + 温度峰实证");
            return;
        }

        if (c.SubMode == 2)
        {
            // 8.3 Hard Gate: Animated metathesis test tube + 3-redline purification inspector
            bool noRxnPair = c.ToggleA;
            int purify = c.ModeTag % 3; // 0=hcl(ok), 1=h2so4(new impurity), 2=agno3(consumes NaCl)
            c.DrawBackdrop(dc, w, h, "8.3 ★ 纯碱盐非碱透视、复分解矩阵与除杂三红线质检台");
            dc.FillRoundedRect(28.0f, 88.0f, w - 56.0f, 236.0f, 12.0f, 12.0f, ParseUtil.ParseColor("#FF102234"));
            dc.StrokeRoundedRect(28.0f, 88.0f, w - 56.0f, 236.0f, 12.0f, 12.0f, purify == 0 && !noRxnPair ? teal : red, 1.5f);

            // Left animated test tube showing blue Cu(OH)2 precipitate settling vs clear no-reaction
            float tx = 66.0f;
            dc.StrokeRoundedRect(tx, 118.0f, 54.0f, 164.0f, 16.0f, 16.0f, cyan, 1.8f);
            dc.FillRoundedRect(tx + 3.0f, 162.0f, 48.0f, 116.0f, 10.0f, 10.0f, noRxnPair ? ParseUtil.ParseColor("#44EAF6FF") : ParseUtil.ParseColor("#5538E2FF"));
            if (!noRxnPair)
            {
                // Blue Cu(OH)2 precipitate particles settling to bottom
                dc.FillRoundedRect(tx + 5.0f, 250.0f, 44.0f, 26.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FF2563EB"));
                int pr = 0;
                while (pr < 4)
                {
                    float py = 176.0f + ChemCoreClient.Wrap(c.AnimClock * 32.0f + (float)pr * 18.0f, 72.0f);
                    dc.FillEllipse(tx + 14.0f + (float)pr * 9.0f, py, 3.5f, 3.5f, ParseUtil.ParseColor("#FF3B82F6"));
                    pr = pr + 1;
                }
            }
            // Right purification bubbles if HCl selected
            float rx = 148.0f;
            float rw = w - rx - 46.0f;
            dc.DrawText("1. 纯碱分类：Na2CO3 = 2Na+ + CO3²-（无 OH-，显碱性但属“盐”非“碱”！）", rx, 106.0f, rw, 26.0f, "Droid Sans Fallback", 12.2f, cyan);
            dc.DrawText(noRxnPair ? "2. 复分解判定：NaCl + KNO3 → 不反应！（无 ↓、无 ↑、无 H2O）" : "2. 复分解成立：2NaOH + CuSO4 == Cu(OH)2↓(蓝) + Na2SO4（自由离子减少！）", rx, 146.0f, rw, 28.0f, "Droid Sans Fallback", 12.2f, noRxnPair ? amber : teal);
            string purMsg = purify == 0 ? "3. 除杂 NaCl(含 Na2CO3) 选稀盐酸：通过 ✓（转为 NaCl+H2O+CO2↑，不增不减易分）"
                : (purify == 1 ? "3. 除杂失败 ✗（稀硫酸）：引入新杂质 Na2SO4（违背“不增”红线！）"
                : "3. 除杂失败 ✗（AgNO3）：消耗主成分 NaCl 生 AgCl↓（违背“不减”红线！）");
            dc.DrawText(purMsg, rx, 190.0f, rw, 44.0f, "Droid Sans Fallback", 12.2f, purify == 0 ? teal : red);

            // 3-redline traffic-light badges
            dc.FillRoundedRect(rx, 250.0f, 118.0f, 32.0f, 6.0f, 6.0f, purify == 1 ? ParseUtil.ParseColor("#55EF4444") : ParseUtil.ParseColor("#4422C55E"));
            dc.DrawText(purify == 1 ? "不增新杂 ✗" : "不增新杂 ✓", rx + 6.0f, 257.0f, 106.0f, 18.0f, "Droid Sans Fallback", 11.2f, purify == 1 ? red : teal, HorizontalAlignment.Center, VerticalAlignment.Center);
            dc.FillRoundedRect(rx + 130.0f, 250.0f, 118.0f, 32.0f, 6.0f, 6.0f, purify == 2 ? ParseUtil.ParseColor("#55EF4444") : ParseUtil.ParseColor("#4422C55E"));
            dc.DrawText(purify == 2 ? "不减主料 ✗" : "不减主料 ✓", rx + 136.0f, 257.0f, 106.0f, 18.0f, "Droid Sans Fallback", 11.2f, purify == 2 ? red : teal, HorizontalAlignment.Center, VerticalAlignment.Center);
            dc.FillRoundedRect(rx + 260.0f, 250.0f, 118.0f, 32.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#4422C55E"));
            dc.DrawText("易分离 ✓", rx + 266.0f, 257.0f, 106.0f, 18.0f, "Droid Sans Fallback", 11.2f, teal, HorizontalAlignment.Center, VerticalAlignment.Center);

            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "复分解与除杂红线", noRxnPair ? "NaCl + KNO3 —不反应→" : "Na2CO3 + 2HCl == 2NaCl + H2O + CO2↑", purify == 0, purify == 0 ? "三红线校验通过" : "触发除杂红线拦截");
            return;
        }

        // 8.1 Full 0-14 Rainbow pH Strip (ParamA sweeps 1..13) + Wet paper swatch + Animated Conc H2SO4 Dilution Beaker
        bool wet = c.ToggleA;
        bool waterIntoAcid = c.ToggleB;
        float truePh = Math.Clampf(c.ParamA >= 1.0f ? c.ParamA : 2.0f, 1.0f, 13.0f);
        float measPh = !wet ? truePh : (truePh < 6.8f ? (truePh + 0.8f < 7.0f ? truePh + 0.8f : 7.0f) : (truePh > 7.2f ? (truePh - 0.8f > 7.0f ? truePh - 0.8f : 7.0f) : 7.0f));
        c.DrawBackdrop(dc, w, h, "8.1 pH 0–14 标尺、湿润试纸误差与浓硫酸稀释安全台");

        // Top half: 14-segment pH rainbow strip with live pointer
        dc.FillRoundedRect(28.0f, 88.0f, w - 56.0f, 108.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102234"));
        dc.StrokeRoundedRect(28.0f, 88.0f, w - 56.0f, 108.0f, 10.0f, 10.0f, cyan, 1.2f);
        float sx0 = 48.0f;
        float sw = (w - 96.0f) / 14.0f;
        int pi = 0;
        while (pi < 14)
        {
            dc.FillRoundedRect(sx0 + (float)pi * sw + 1.0f, 106.0f, sw - 2.0f, 24.0f, 3.0f, 3.0f, PhColor((float)pi + 0.5f));
            dc.DrawText("" + (pi + 1), sx0 + (float)pi * sw, 132.0f, sw, 14.0f, "Consolas", 9.5f, muted, HorizontalAlignment.Center, VerticalAlignment.Top);
            pi = pi + 1;
        }
        float ptrX = sx0 + (measPh - 0.5f) * sw;
        dc.FillEllipse(ptrX, 98.0f, 5.5f, 5.5f, ink);
        dc.DrawText("真实 pH = " + ChemCoreClient.Fmt1(truePh) + "   |   试纸读数 = " + ChemCoreClient.Fmt1(measPh) + (wet ? "（湿润稀释：酸偏大、碱偏小、中性不变）" : "（干燥试纸准确）"), 48.0f, 158.0f, w - 96.0f, 24.0f, "Droid Sans Fallback", 12.2f, cyan);

        // Bottom half: Animated Conc H2SO4 dilution beaker
        dc.FillRoundedRect(28.0f, 206.0f, w - 56.0f, 118.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102234"));
        dc.StrokeRoundedRect(28.0f, 206.0f, w - 56.0f, 118.0f, 10.0f, 10.0f, waterIntoAcid ? red : teal, 1.5f);
        dc.StrokeRoundedRect(58.0f, 226.0f, 74.0f, 82.0f, 8.0f, 8.0f, waterIntoAcid ? red : cyan, 1.8f);
        dc.FillRoundedRect(61.0f, 260.0f, 68.0f, 45.0f, 4.0f, 4.0f, waterIntoAcid ? ParseUtil.ParseColor("#88EF4444") : ParseUtil.ParseColor("#6638E2FF"));
        // Stirring glass rod or splash droplets
        if (waterIntoAcid)
        {
            int sp = 0;
            while (sp < 5)
            {
                float sy = 258.0f - ChemCoreClient.Wrap(c.AnimClock * 65.0f + (float)sp * 11.0f, 40.0f);
                dc.FillEllipse(70.0f + (float)sp * 12.0f, sy, 4.5f, 4.5f, red);
                sp = sp + 1;
            }
        }
        else
        {
            float stx = 95.0f + Math.Sinf(c.AnimClock * 4.0f) * 14.0f;
            dc.DrawLine(stx, 214.0f, stx - 8.0f, 298.0f, ink, 2.5f);
        }
        dc.DrawText(waterIntoAcid ? "危险红警！严禁水倒入浓硫酸（密度小浮表面沸腾飞溅，128 ℃）！\n必须立刻修正为“酸入水、沿器壁、慢慢倒、不断搅”！" : "浓硫酸稀释规范：浓硫酸沿杯壁慢慢注入水中，玻璃棒不断搅拌散热（38.0 ℃ 安全）✓", 156.0f, 232.0f, w - 204.0f, 70.0f, "Droid Sans Fallback", 12.2f, waterIntoAcid ? red : teal);

        SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "酸碱性与稀释规范", "pH < 7 酸性(越小越强)  |  pH = 7 中性  |  pH > 7 碱性", !waterIntoAcid, waterIntoAcid ? "水入酸飞溅红警" : "稀释操作规范");
    }
}
