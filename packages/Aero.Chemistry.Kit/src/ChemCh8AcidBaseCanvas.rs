module Aero.Chemistry.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 8 (常见的酸、碱、盐, G9B):
// 8.1 0-14 Rainbow pH Strip + Dual Readout (Integer pH Paper vs Digital Sensor — fixes C-07!) + Conc H2SO4 Dilution,
// 8.2 Neutralization Titration matching Concept Render 3 (Retort Stand + Burette + Swirling Phenolphthalein Flask +
//     pH/T Probe + Exact pH-V Curve + Mini ΔT Peak Gauge + LIVE Parameter-Driven MicroLens — fixes C-05!),
// 8.3 Metathesis Test Tube + Na2CO3 Ion Lens + 3-Redline Purifier + Synced SymbolicBar (fixes C-08!).
public class ChemCh8AcidBaseRenderer
{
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
        uint violet = ParseUtil.ParseColor("#FFD4A8FF");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");
        uint muted = ParseUtil.ParseColor("#FF95AFC6");
        uint panel = ParseUtil.ParseColor("#FF102234");

        if (c.SubMode == 1)
        {
            // 8.2 Hard Gate matching Concept Render 3!
            float hclMl = Math.Clampf(c.ParamA * 5.0f, 0.0f, 40.0f);
            float ph = TitrationPh(hclMl);
            float totalV = 20.0f + hclMl;
            float reactedMol = (hclMl < 20.0f ? hclMl : 20.0f) * 0.001f;
            float tempC = 25.0f + (reactedMol * 57300.0f * 0.70f) / (totalV * 4.184f);

            c.DrawBackdrop(dc, w, h, "8.2 ★ 酸碱中和滴定 · 20 mL 1.0 mol/L NaOH + 1.0 mol/L 稀 HCl");

            // Left: Retort stand + graduated glass burette + dripping droplets + swirling phenolphthalein conical flask + digital pH/T probe
            float lx = 22.0f;
            float ly = 86.0f;
            float lw = 148.0f;
            float lh = 238.0f;
            dc.FillRoundedRect(lx, ly, lw, lh, 10.0f, 10.0f, panel);
            dc.StrokeRoundedRect(lx, ly, lw, lh, 10.0f, 10.0f, cyan, 1.2f);
            float benchY = ly + lh - 22.0f;
            float fx = lx + lw * 0.56f;
            ChemApparatusGfx.DrawRetortStand(dc, lx + 22.0f, benchY, ly + 16.0f, ly + 52.0f, fx - 10.0f);
            ChemApparatusGfx.DrawBurette(dc, fx, ly + 14.0f, 92.0f, 0.90f - (hclMl / 46.0f), hclMl > 0.1f, c.AnimClock);

            // Swirling phenolphthalein flask: magenta (>10) -> soft pink (8.2..10) -> clear (<=8.2)!
            uint flaskCol = ph > 10.0f ? ParseUtil.ParseColor("#B8EC4899")
                : (ph > 8.2f ? ParseUtil.ParseColor("#88F472B6") : ParseUtil.ParseColor("#447CE2FF"));
            ChemApparatusGfx.DrawConicalFlask(dc, fx, benchY - 76.0f, 76.0f, 76.0f, 0.42f + (hclMl / 160.0f), flaskCol, cyan);
            // Slim stainless pH/T sensor probe immersed into flask
            dc.DrawLine(fx + 26.0f, benchY - 82.0f, fx + 10.0f, benchY - 12.0f, ink, 2.4f);
            // Magnetic stirrer swirl glow inside flask bottom
            dc.FillEllipse(fx + Math.Sinf(c.AnimClock * 7.0f) * 8.0f, benchY - 8.0f, 9.0f, 3.0f, ParseUtil.ParseColor("#99FFFFFF"));
            dc.DrawText(ph > 8.2f ? "酚酞：粉红" : "酚酞：无色 ✓", lx + 8.0f, benchY + 4.0f, lw - 16.0f, 16.0f, "Droid Sans Fallback", 10.2f, ph > 8.2f ? ParseUtil.ParseColor("#FFF472B6") : teal, HorizontalAlignment.Center, VerticalAlignment.Top);

            // Center: Exact S-shaped pH-V curve + mini ΔT temperature peak inset
            float gx = lx + lw + 10.0f;
            float gw = (w - gx - 20.0f) * 0.52f;
            dc.FillRoundedRect(gx, ly, gw, lh, 10.0f, 10.0f, panel);
            dc.StrokeRoundedRect(gx, ly, gw, lh, 10.0f, 10.0f, cyan, 1.2f);
            dc.DrawText("pH=" + ChemCoreClient.Fmt2(ph) + " | V=" + ChemCoreClient.Fmt1(hclMl) + " mL | T=" + ChemCoreClient.Fmt1(tempC) + "℃", gx + 10.0f, ly + 8.0f, gw - 20.0f, 18.0f, "Droid Sans Fallback", 10.4f, amber);

            float cx0 = gx + 24.0f;
            float cx1 = gx + gw - 14.0f;
            float cyTop = ly + 36.0f;
            float cyBot = ly + lh - 66.0f;
            float cxSpan = cx1 - cx0;
            float cySpan = cyBot - cyTop;
            dc.DrawLine(cx0, cyBot, cx1, cyBot, muted, 1.0f);
            dc.DrawLine(cx0, cyTop, cx0, cyBot, muted, 1.0f);
            ChemApparatusGfx.DrawDashedLine(dc, cx0, cyTop + cySpan * 0.50f, cx1, cyTop + cySpan * 0.50f, ParseUtil.ParseColor("#663FE0C0"), 1.0f);
            float prevX = cx0;
            float prevY = cyBot - cySpan * (TitrationPh(0.0f) / 14.0f);
            int step = 1;
            while (step <= 20)
            {
                float vv = (float)step * 2.0f;
                float nx = cx0 + cxSpan * (vv / 40.0f);
                float ny = cyBot - cySpan * (TitrationPh(vv) / 14.0f);
                uint segCol = vv < 20.0f ? ParseUtil.ParseColor("#FFF472B6") : (vv == 20.0f ? teal : cyan);
                dc.DrawLine(prevX, prevY, nx, ny, segCol, 2.4f);
                prevX = nx; prevY = ny;
                step = step + 1;
            }
            float dotX = cx0 + cxSpan * (hclMl / 40.0f);
            float dotY = cyBot - cySpan * (ph / 14.0f);
            ChemApparatusGfx.DrawDashedLine(dc, dotX, cyTop, dotX, cyBot, ParseUtil.ParseColor("#66FFB65E"), 1.1f);
            ChemApparatusGfx.DrawSphere3D(dc, dotX, dotY, 5.8f, amber, ParseUtil.ParseColor("#44FFB65E"));

            // Mini ΔT temperature peak curve below pH-V curve!
            float tyTop = cyBot + 16.0f;
            float tyBot = ly + lh - 18.0f;
            float txMid = cx0 + cxSpan * 0.50f;
            dc.DrawText("温度峰值曲线 (放热 ΔT_max = +4.8℃ @ 20 mL)", cx0, tyTop - 13.0f, cxSpan, 13.0f, "Droid Sans Fallback", 9.0f, amber);
            dc.DrawLine(cx0, tyBot, txMid, tyTop + 2.0f, amber, 2.0f);
            dc.DrawLine(txMid, tyTop + 2.0f, cx1, tyBot - 8.0f, amber, 2.0f);
            float tDotY = tyBot - ((tempC - 25.0f) / 5.0f) * (tyBot - tyTop - 2.0f);
            dc.FillEllipse(dotX, tDotY, 4.5f, 4.5f, ink);

            // Right: LIVE Parameter-Driven MicroLensOverlay (fixes C-05!)
            float mx = gx + gw + 10.0f;
            float mw = w - mx - 18.0f;
            MicroLensOverlay.RenderStateful(dc, mx, ly, mw, lh, 3, c.MicroLensOn, "neutralization", c.AnimClock,
                hclMl < 19.5f ? "碱过量：OH- 逐步消耗，Na+ 恒定" : (hclMl <= 20.5f ? "恰好中和：OH-/H+ 均耗尽生成 H2O ✓" : "酸过量：出现游离 H+，溶质 NaCl+HCl"),
                hclMl, 0.0f);

            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "氢氧化钠 + 盐酸 → 氯化钠 + 水", "NaOH + HCl == NaCl + H2O  (放热·微观 H+ + OH- == H2O)", true, "pH 突变 + 温度峰实证");
            return;
        }

        if (c.SubMode == 2)
        {
            // 8.3 Hard Gate: Metathesis test tube + Na2CO3 ion lens + 3-redline inspector + SYNCED SymbolicBar (fixes C-08!)
            bool noRxnPair = c.ToggleA;
            bool focusNa2CO3 = c.ToggleB;
            int purify = c.ModeTag % 3; // 0=hcl(ok), 1=h2so4(new impurity), 2=agno3(consumes NaCl)
            c.DrawBackdrop(dc, w, h, "8.3 ★ 纯碱盐非碱透视、复分解矩阵与除杂三红线质检台");
            dc.FillRoundedRect(26.0f, 86.0f, w - 52.0f, 238.0f, 12.0f, 12.0f, panel);
            dc.StrokeRoundedRect(26.0f, 86.0f, w - 52.0f, 238.0f, 12.0f, 12.0f, purify == 0 && !noRxnPair ? teal : red, 1.5f);

            // Left realistic reaction glass test tube with specular reflection & settling blue Cu(OH)2 precipitate
            float tx = 58.0f;
            dc.FillRoundedRect(tx, 114.0f, 56.0f, 168.0f, 20.0f, 20.0f, ParseUtil.ParseColor("#1E64BEEB"));
            dc.FillRoundedRect(tx + 3.0f, 160.0f, 50.0f, 118.0f, 16.0f, 16.0f, noRxnPair ? ParseUtil.ParseColor("#44EAF6FF") : ParseUtil.ParseColor("#5538E2FF"));
            if (!noRxnPair)
            {
                dc.FillRoundedRect(tx + 5.0f, 248.0f, 46.0f, 28.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF2563EB"));
                int pr = 0;
                while (pr < 5)
                {
                    float py = 174.0f + ChemCoreClient.Wrap(c.AnimClock * 32.0f + (float)pr * 16.0f, 72.0f);
                    dc.FillEllipse(tx + 12.0f + (float)pr * 8.0f, py, 3.6f, 3.6f, ParseUtil.ParseColor("#FF3B82F6"));
                    pr = pr + 1;
                }
            }
            dc.StrokeRoundedRect(tx, 114.0f, 56.0f, 168.0f, 20.0f, 20.0f, cyan, 1.8f);
            dc.DrawLine(tx + 9.0f, 126.0f, tx + 9.0f, 266.0f, ParseUtil.ParseColor("#55FFFFFF"), 2.0f);

            float rx = 142.0f;
            float rw = w - rx - 42.0f;
            dc.FillRoundedRect(rx, 98.0f, rw, 34.0f, 6.0f, 6.0f, focusNa2CO3 ? ParseUtil.ParseColor("#FF251A42") : ParseUtil.ParseColor("#FF14283D"));
            dc.DrawText("1. 纯碱透视：Na2CO3 = 2Na+ + CO3²-（无 OH-，显碱性但严格属“盐”非“碱”！）", rx + 8.0f, 106.0f, rw - 16.0f, 20.0f, "Droid Sans Fallback", 11.8f, focusNa2CO3 ? violet : cyan);
            dc.DrawText(noRxnPair ? "2. 复分解反例：NaCl + KNO3 → 不反应！（无 ↓、无 ↑、无 H2O，自由离子数不变）" : "2. 复分解成立：2NaOH + CuSO4 == Cu(OH)2↓(蓝絮) + Na2SO4（自由离子减少 ✓）", rx, 144.0f, rw, 28.0f, "Droid Sans Fallback", 11.8f, noRxnPair ? amber : teal);
            string purMsg = purify == 0 ? "3. 除杂 NaCl(含 Na2CO3) 选稀盐酸：通过 ✓（转为 NaCl+H2O+CO2↑，不增不减易分）"
                : (purify == 1 ? "3. 除杂失败 ✗（稀硫酸）：引入新杂质 Na2SO4（违背“不增”红线！）"
                : "3. 除杂失败 ✗（AgNO3）：消耗主成分 NaCl 生 AgCl↓（违背“不减”红线！）");
            dc.DrawText(purMsg, rx, 186.0f, rw, 44.0f, "Droid Sans Fallback", 11.8f, purify == 0 ? teal : red);

            // 3-redline traffic-light badges
            dc.FillRoundedRect(rx, 248.0f, 118.0f, 32.0f, 6.0f, 6.0f, purify == 1 ? ParseUtil.ParseColor("#55EF4444") : ParseUtil.ParseColor("#4422C55E"));
            dc.DrawText(purify == 1 ? "不增新杂 ✗" : "不增新杂 ✓", rx + 6.0f, 255.0f, 106.0f, 18.0f, "Droid Sans Fallback", 11.0f, purify == 1 ? red : teal, HorizontalAlignment.Center, VerticalAlignment.Center);
            dc.FillRoundedRect(rx + 128.0f, 248.0f, 118.0f, 32.0f, 6.0f, 6.0f, purify == 2 ? ParseUtil.ParseColor("#55EF4444") : ParseUtil.ParseColor("#4422C55E"));
            dc.DrawText(purify == 2 ? "不减主料 ✗" : "不减主料 ✓", rx + 134.0f, 255.0f, 106.0f, 18.0f, "Droid Sans Fallback", 11.0f, purify == 2 ? red : teal, HorizontalAlignment.Center, VerticalAlignment.Center);
            dc.FillRoundedRect(rx + 256.0f, 248.0f, 118.0f, 32.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#4422C55E"));
            dc.DrawText("易分离 ✓", rx + 262.0f, 255.0f, 106.0f, 18.0f, "Droid Sans Fallback", 11.0f, teal, HorizontalAlignment.Center, VerticalAlignment.Center);

            // Synced SymbolicBar matching active visual experiment (fixes C-08!)
            string sym8 = purify != 0 ? (purify == 1 ? "Na2CO3 + H2SO4 == Na2SO4(新杂!) + H2O + CO2↑" : "NaCl + AgNO3 == AgCl↓(耗主料!) + NaNO3")
                : (noRxnPair ? "NaCl + KNO3 —不反应→ (无 ↓/↑/H2O)" : "2NaOH + CuSO4 == Cu(OH)2↓ + Na2SO4  |  除杂: Na2CO3+2HCl");
            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "复分解与除杂红线", sym8, purify == 0, purify == 0 ? "三红线校验通过" : "触发除杂红线拦截");
            return;
        }

        // 8.1 Full 0-14 Rainbow pH Strip + Dual Readout (Integer pH Paper vs Digital Sensor — fixes C-07!) + Realistic Conc H2SO4 Dilution Beaker
        bool wet = c.ToggleA;
        bool waterIntoAcid = c.ToggleB;
        float truePh = Math.Clampf(c.ParamA >= 1.0f ? c.ParamA : 2.0f, 1.0f, 13.0f);
        float measPh = !wet ? truePh : (truePh < 6.8f ? (truePh + 0.8f < 7.0f ? truePh + 0.8f : 7.0f) : (truePh > 7.2f ? (truePh - 0.8f > 7.0f ? truePh - 0.8f : 7.0f) : 7.0f));
        int paperIntPh = (int)(measPh + 0.5f);
        c.DrawBackdrop(dc, w, h, "8.1 pH 0–14 标尺、试纸整数读数与浓硫酸稀释安全台");

        // Top half: 14-segment pH rainbow strip with dual readout
        dc.FillRoundedRect(26.0f, 86.0f, w - 52.0f, 108.0f, 10.0f, 10.0f, panel);
        dc.StrokeRoundedRect(26.0f, 86.0f, w - 52.0f, 108.0f, 10.0f, 10.0f, cyan, 1.2f);
        float sx0 = 46.0f;
        float sw = (w - 92.0f) / 14.0f;
        int pi = 0;
        while (pi < 14)
        {
            dc.FillRoundedRect(sx0 + (float)pi * sw + 1.0f, 104.0f, sw - 2.0f, 24.0f, 3.0f, 3.0f, PhColor((float)pi + 0.5f));
            dc.DrawText("" + (pi + 1), sx0 + (float)pi * sw, 130.0f, sw, 14.0f, "Consolas", 9.5f, muted, HorizontalAlignment.Center, VerticalAlignment.Top);
            pi = pi + 1;
        }
        float ptrX = sx0 + (measPh - 0.5f) * sw;
        dc.FillEllipse(ptrX, 96.0f, 5.5f, 5.5f, ink);
        dc.DrawText("广泛 pH 试纸比色读数（只读整数）= " + paperIntPh + "   |   数字化 pH 计精测 = " + ChemCoreClient.Fmt1(measPh) + (wet ? "（湿润稀释向 7 靠！）" : "（干燥准确 ✓）"), 46.0f, 156.0f, w - 92.0f, 24.0f, "Droid Sans Fallback", 11.6f, cyan);

        // Bottom half: Realistic borosilicate dilution beaker with pouring acid stream & stirring glass rod (or splash alert!)
        dc.FillRoundedRect(26.0f, 204.0f, w - 52.0f, 120.0f, 10.0f, 10.0f, panel);
        dc.StrokeRoundedRect(26.0f, 204.0f, w - 52.0f, 120.0f, 10.0f, 10.0f, waterIntoAcid ? red : teal, 1.5f);
        ChemApparatusGfx.DrawBeaker(dc, 54.0f, 224.0f, 80.0f, 84.0f, 0.58f, waterIntoAcid ? ParseUtil.ParseColor("#88EF4444") : ParseUtil.ParseColor("#6638E2FF"), waterIntoAcid ? red : cyan);
        if (waterIntoAcid)
        {
            int sp = 0;
            while (sp < 6)
            {
                float sy = 254.0f - ChemCoreClient.Wrap(c.AnimClock * 68.0f + (float)sp * 11.0f, 44.0f);
                dc.FillEllipse(64.0f + (float)sp * 11.0f, sy, 4.2f, 4.2f, red);
                sp = sp + 1;
            }
        }
        else
        {
            // Concentrated H2SO4 trickling down inner right wall + stirring glass rod
            dc.DrawLine(126.0f, 214.0f, 126.0f, 268.0f, amber, 2.8f);
            float stx = 92.0f + Math.Sinf(c.AnimClock * 4.2f) * 14.0f;
            dc.DrawLine(stx, 212.0f, stx - 8.0f, 298.0f, ink, 2.4f);
        }
        dc.DrawText(waterIntoAcid ? "危险红警！严禁把水倒入浓硫酸（水密度小浮表面剧烈放热沸腾飞溅，128 ℃）！\n必须立刻修正为“酸入水、沿器壁、慢慢倒、不断搅”！" : "浓硫酸稀释规范：浓硫酸沿杯壁慢慢注入水中，玻璃棒不断搅拌散热（38.0 ℃ 安全）✓", 156.0f, 230.0f, w - 202.0f, 70.0f, "Droid Sans Fallback", 12.0f, waterIntoAcid ? red : teal);

        SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "酸碱性与稀释规范", "广泛 pH 试纸读整数  |  浓硫酸稀释必须“酸入水”", !waterIntoAcid, waterIntoAcid ? "水入酸飞溅红警" : "稀释操作规范");
    }
}
