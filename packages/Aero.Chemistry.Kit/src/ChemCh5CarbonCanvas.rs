module Aero.Chemistry.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 5 (奇妙的二氧化碳, Stage 3):
// 5.1 Four Litmus Flowers & Staircase Candles, 5.2 CO2 Prep Passivation/Seal/Kipp/Splint (Hard Gate), 5.3 Carbon Cycle.
public class ChemCh5CarbonRenderer
{
    public static void Render(DrawingContext dc, ChemLabCanvas c, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint violet = ParseUtil.ParseColor("#FFB26BFF");
        uint teal = ParseUtil.ParseColor("#FF3FE0C0");
        uint red = ParseUtil.ParseColor("#FFEF6D6D");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");
        uint muted = ParseUtil.ParseColor("#FF95AFC6");

        if (c.SubMode == 1)
        {
            // 5.2 Hard Gate: Animated flask/Kipp apparatus + gas curve + passivation/unsealed/splint diagnosis
            bool useH2SO4 = c.ToggleA;
            bool unsealed = c.ToggleB;
            bool stopcockClosed = (c.ModeTag % 3 == 1);
            bool splintInside = (c.ModeTag % 3 == 2);
            bool hasErr = useH2SO4 || unsealed || splintInside;
            c.DrawBackdrop(dc, w, h, "5.2 ★ 二氧化碳实验室制法 · 钝化/液封/随开随停诊断台");

            // Left: Animated conical flask + long-neck funnel + marble + bubbles/crust
            float lx = 26.0f;
            float ly = 88.0f;
            float lw = w * 0.40f;
            float lh = 236.0f;
            dc.FillRoundedRect(lx, ly, lw, lh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102234"));
            dc.StrokeRoundedRect(lx, ly, lw, lh, 10.0f, 10.0f, hasErr ? red : teal, 1.4f);

            float fx = lx + lw * 0.46f;
            float fy = ly + 120.0f;
            // Flask body & acid level (pushed down when stopcock closed!)
            dc.StrokeRoundedRect(fx - 46.0f, fy - 18.0f, 92.0f, 96.0f, 14.0f, 14.0f, cyan, 1.8f);
            float acidTop = stopcockClosed ? (fy + 52.0f) : (fy + 22.0f);
            dc.FillRoundedRect(fx - 42.0f, acidTop, 84.0f, (fy + 74.0f) - acidTop, 6.0f, 6.0f, ParseUtil.ParseColor("#5538E2FF"));
            // Porous plate & marble chunks
            dc.DrawLine(fx - 42.0f, fy + 44.0f, fx + 42.0f, fy + 44.0f, muted, 2.0f);
            dc.FillRoundedRect(fx - 26.0f, fy + 32.0f, 18.0f, 12.0f, 4.0f, 4.0f, useH2SO4 ? ink : muted);
            dc.FillRoundedRect(fx + 4.0f, fy + 32.0f, 20.0f, 12.0f, 4.0f, 4.0f, useH2SO4 ? ink : muted);
            if (useH2SO4)
            {
                // White CaSO4 passivation crust around marble
                dc.StrokeRoundedRect(fx - 28.0f, fy + 30.0f, 22.0f, 16.0f, 5.0f, 5.0f, red, 1.8f);
                dc.StrokeRoundedRect(fx + 2.0f, fy + 30.0f, 24.0f, 16.0f, 5.0f, 5.0f, red, 1.8f);
            }
            // Long-neck funnel stem (short if unsealed!)
            float stemBot = unsealed ? (fy + 8.0f) : (fy + 66.0f);
            dc.DrawLine(fx - 12.0f, ly + 22.0f, fx - 12.0f, stemBot, unsealed ? red : ink, 3.0f);
            dc.StrokeRoundedRect(fx - 26.0f, ly + 12.0f, 28.0f, 16.0f, 4.0f, 4.0f, unsealed ? red : cyan, 1.4f);
            // Animated bubbles rising (steady in HCl; escaping out funnel if unsealed!)
            if (!useH2SO4 && !stopcockClosed)
            {
                int b = 0;
                while (b < 5)
                {
                    float by = (unsealed ? (fy + 20.0f) : (fy + 30.0f)) - ChemCoreClient.Wrap(c.AnimClock * 36.0f + (float)b * 14.0f, 62.0f);
                    float bx = unsealed ? (fx - 12.0f) : (fx + 10.0f + (float)(b % 3) * 10.0f);
                    dc.StrokeEllipse(bx, by, 3.5f, 3.5f, unsealed ? red : teal, 1.3f);
                    b = b + 1;
                }
            }
            // Gas collection jar & splint test on right side of apparatus box
            float jx = fx + 62.0f;
            dc.StrokeRoundedRect(jx, fy - 4.0f, 44.0f, 76.0f, 6.0f, 6.0f, cyan, 1.6f);
            float splintY = splintInside ? (fy + 38.0f) : (fy - 10.0f);
            dc.DrawLine(jx + 22.0f, splintY - 22.0f, jx + 22.0f, splintY, amber, 2.6f);
            dc.FillEllipse(jx + 22.0f, splintY, 5.0f, 5.0f, splintInside ? red : muted);
            dc.DrawText(splintInside ? "伸入瓶内✗" : "瓶口验满✓", jx - 8.0f, fy + 76.0f, 64.0f, 16.0f, "Droid Sans Fallback", 9.8f, splintInside ? red : teal, HorizontalAlignment.Center, VerticalAlignment.Top);

            // Right: Gas volume-time curve + diagnostic
            float rx = lx + lw + 14.0f;
            float rw = w - rx - 20.0f;
            dc.FillRoundedRect(rx, ly, rw, lh, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102234"));
            dc.StrokeRoundedRect(rx, ly, rw, lh, 10.0f, 10.0f, hasErr ? red : cyan, 1.3f);
            float gx0 = rx + 20.0f;
            float gx1 = rx + rw - 20.0f;
            float gyBot = ly + 132.0f;
            dc.DrawText("CO2 累计产气曲线 V–t", gx0, ly + 10.0f, rw - 40.0f, 18.0f, "Droid Sans Fallback", 12.0f, cyan);
            dc.DrawLine(gx0, gyBot, gx1, gyBot, muted, 1.0f);
            if (useH2SO4)
            {
                dc.DrawLine(gx0, gyBot, gx0 + 44.0f, gyBot - 22.0f, red, 2.8f);
                dc.DrawLine(gx0 + 44.0f, gyBot - 22.0f, gx1, gyBot - 24.0f, red, 2.8f);
            }
            else if (unsealed)
            {
                dc.DrawLine(gx0, gyBot, gx1, gyBot - 4.0f, red, 2.5f);
            }
            else if (stopcockClosed)
            {
                float midX = gx0 + (gx1 - gx0) * 0.45f;
                dc.DrawLine(gx0, gyBot, midX, gyBot - 68.0f, cyan, 2.8f);
                dc.DrawLine(midX, gyBot - 68.0f, gx1, gyBot - 68.0f, amber, 2.8f);
            }
            else
            {
                dc.DrawLine(gx0, gyBot, gx1, gyBot - 92.0f, teal, 2.8f);
                float u = ChemCoreClient.Wrap(c.AnimClock * 0.30f, 1.0f);
                dc.FillEllipse(gx0 + (gx1 - gx0) * u, gyBot - 92.0f * u, 5.0f, 5.0f, ink);
            }

            string statusMsg = useH2SO4 ? "故障：稀硫酸生成微溶 CaSO4 包裹大理石，反应迅速钝化骤停！"
                : (unsealed ? "故障：长颈漏斗下端未伸入液面下液封，CO2 从漏斗口逃逸！"
                : (splintInside ? "错误：验满木条伸入瓶内只能验存在，必须放集气瓶口处！"
                : (stopcockClosed ? "多孔隔板随开随停：关止水夹后气压升至 112.5 kPa，压回酸液固液分离！"
                : "规范态：块状大理石 + 稀盐酸平稳产气，向上排空气法，瓶口熄灭验满 ✓")));
            dc.DrawText(statusMsg, rx + 16.0f, ly + 150.0f, rw - 32.0f, 76.0f, "Droid Sans Fallback", 12.0f, hasErr ? red : ink);

            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "碳酸钙 + 盐酸 → 氯化钙 + 水 + 二氧化碳",
                useH2SO4 ? "CaCO3 + H2SO4 == CaSO4(微溶钝化) + H2O + CO2↑" : "CaCO3 + 2HCl == CaCl2 + H2O + CO2↑",
                !hasErr, hasErr ? "请修正试剂或装置" : "实验室制法规范");
            return;
        }

        if (c.SubMode == 2)
        {
            // 5.3 Animated Carbon Cycle balance & carbon neutrality panel (PRJ-C03)
            float fossil = Math.Clampf(c.ParamA > 1.0f ? c.ParamA * 10.0f : 60.0f, 10.0f, 100.0f);
            float sink = Math.Clampf(c.ParamB > 1.0f ? c.ParamB * 10.0f : 45.0f, 10.0f, 100.0f);
            float netFlux = fossil - sink;
            c.DrawBackdrop(dc, w, h, "5.3 自然界碳循环与碳中和平衡台 (PRJ-C03)");
            dc.FillRoundedRect(30.0f, 88.0f, w - 60.0f, 236.0f, 12.0f, 12.0f, ParseUtil.ParseColor("#FF102234"));
            dc.StrokeRoundedRect(30.0f, 88.0f, w - 60.0f, 236.0f, 12.0f, 12.0f, netFlux <= 0.0f ? teal : amber, 1.5f);

            // Animated horizontal flux bars
            float barMax = w - 240.0f;
            float pulse = Math.Sinf(c.AnimClock * 3.0f) * 3.0f;
            dc.DrawText("碳排放源（化石燃烧/煅烧）：" + ChemCoreClient.Fmt1(fossil), 52.0f, 108.0f, 280.0f, 20.0f, "Droid Sans Fallback", 12.2f, amber);
            dc.FillRoundedRect(52.0f, 134.0f, barMax * (fossil / 100.0f), 22.0f, 6.0f, 6.0f, amber);
            dc.DrawText("碳吸收汇（光合作用/CCS 捕集）：" + ChemCoreClient.Fmt1(sink), 52.0f, 174.0f, 280.0f, 20.0f, "Droid Sans Fallback", 12.2f, teal);
            dc.FillRoundedRect(52.0f, 200.0f, barMax * (sink / 100.0f), 22.0f, 6.0f, 6.0f, teal);
            // Moving flux particle
            float pxDot = 52.0f + ChemCoreClient.Wrap(c.AnimClock * 80.0f, barMax > 40.0f ? barMax : 40.0f);
            dc.FillEllipse(pxDot, netFlux > 0.0f ? 145.0f : 211.0f, 5.0f + pulse * 0.2f, 5.0f + pulse * 0.2f, ink);

            dc.DrawText(netFlux <= 0.0f ? "已达成碳中和 ✓（净通量 = " + ChemCoreClient.Fmt1(netFlux) + "）" : "净排放仍偏高（净通量 = +" + ChemCoreClient.Fmt1(netFlux) + "），继续减排增汇！", 52.0f, 250.0f, w - 104.0f, 28.0f, "Droid Sans Fallback", 14.0f, netFlux <= 0.0f ? teal : amber);
            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "碳排放 vs 碳吸收", "CH4 + 2O2 ==(点燃)== CO2 + 2H2O  |  CO2 + Ca(OH)2 == CaCO3↓ + H2O", netFlux <= 0.0f, "碳中和平衡评估");
            return;
        }

        // 5.1 Four Animated Litmus Flowers + Staircase Candles Density Demo
        bool heated = c.ToggleA;
        c.DrawBackdrop(dc, w, h, "5.1 二氧化碳性质 · 四朵石蕊纸花对照与阶梯蜡烛");
        int k = 0;
        float cardW = (w - 92.0f) * 0.25f;
        while (k < 4)
        {
            float fx = 26.0f + (float)k * (cardW + 12.0f);
            bool isRed = (k == 0) || (k == 3 && !heated);
            uint col = isRed ? red : violet;
            dc.FillRoundedRect(fx, 88.0f, cardW, 146.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102234"));
            dc.StrokeRoundedRect(fx, 88.0f, cardW, 146.0f, 10.0f, 10.0f, col, 1.3f);
            // Animated 4-petal flower
            float fcx = fx + cardW * 0.50f;
            float fcy = 136.0f + Math.Sinf(c.AnimClock * 2.2f + (float)k) * 2.5f;
            dc.FillEllipse(fcx - 10.0f, fcy, 10.0f, 10.0f, col);
            dc.FillEllipse(fcx + 10.0f, fcy, 10.0f, 10.0f, col);
            dc.FillEllipse(fcx, fcy - 10.0f, 10.0f, 10.0f, col);
            dc.FillEllipse(fcx, fcy + 10.0f, 10.0f, 10.0f, col);
            dc.FillEllipse(fcx, fcy, 6.0f, 6.0f, amber);
            if (k == 3 && heated)
            {
                float hw = Math.Sinf(c.AnimClock * 6.0f) * 4.0f;
                dc.DrawLine(fcx - 24.0f, 102.0f + hw, fcx + 24.0f, 102.0f - hw, amber, 1.8f);
            }
            string lbl = k == 0 ? "1.干花+醋酸\n(变红)" : (k == 1 ? "2.干花+纯水\n(仍紫)" : (k == 2 ? "3.干花+干CO2\n(仍紫!)" : (heated ? "4.加热分解\n(复紫!)" : "4.湿花+CO2\n(生碳酸变红)")));
            dc.DrawText(lbl, fx + 6.0f, 178.0f, cardW - 12.0f, 44.0f, "Droid Sans Fallback", 10.8f, ink, HorizontalAlignment.Center, VerticalAlignment.Top);
            k = k + 1;
        }
        // Bottom Staircase Candles density animation strip
        dc.FillRoundedRect(26.0f, 244.0f, w - 52.0f, 82.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102234"));
        dc.StrokeRoundedRect(26.0f, 244.0f, w - 52.0f, 82.0f, 10.0f, 10.0f, cyan, 1.1f);
        float cFl = Math.Sinf(c.AnimClock * 8.0f) * 2.5f;
        // Lower candle (extinguished by sinking CO2!) & Upper candle (still flickering)
        dc.FillRoundedRect(64.0f, 290.0f, 14.0f, 28.0f, 3.0f, 3.0f, ink);
        dc.FillEllipse(71.0f, 282.0f, 5.0f, 5.0f, muted); // extinguished smoke puff
        dc.FillRoundedRect(108.0f, 274.0f, 14.0f, 44.0f, 3.0f, 3.0f, ink);
        dc.FillEllipse(115.0f, 262.0f, 6.0f, 9.0f + cFl * 0.4f, amber);
        dc.DrawText("阶梯蜡烛实证：倾倒 CO2 使底层蜡烛先熄灭、上层后熄灭 → 证明 CO2 密度大于空气且不燃烧也不支持燃烧！", 148.0f, 266.0f, w - 190.0f, 44.0f, "Droid Sans Fallback", 11.8f, teal);

        SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "二氧化碳 + 水 → 碳酸", heated ? "H2CO3 ==(加热)== H2O + CO2↑" : "CO2 + H2O == H2CO3", true, "CO2 本身不使石蕊变红");
    }
}
