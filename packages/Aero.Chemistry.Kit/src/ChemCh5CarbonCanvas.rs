module Aero.Chemistry.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 5 (奇妙的二氧化碳, Stage 3):
// 5.1 Four Litmus Flowers + Staircase Candles + Plastic Bottle 88 kPa Contrast,
// 5.2 CO2 Lab Prep matching Concept Render 2 (Retort Stand + Porous-Plate Conical Flask with marble ON TOP,
//     submerged thistle funnel with pressurized rising acid column, cyan stopcock, delivery tube, upright gas jar + mouth splint,
//     x4000 frosted CaSO4 passivation circular microscope inset, & 3-curve comparison incl. Na2CO3 powder!),
// 5.3 Carbon Cycle & Carbon Neutrality Balance.
public class ChemCh5CarbonRenderer
{
    public static void Render(DrawingContext dc, ChemLabCanvas c, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint amber = ParseUtil.ParseColor("#FFB86B14");
        uint violet = ParseUtil.ParseColor("#FFB26BFF");
        uint teal = ParseUtil.ParseColor("#FF1A845C");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        uint muted = ParseUtil.ParseColor("#FF68707A");
        uint panel = ParseUtil.ParseColor("#FFFEFDFB");

        if (c.SubMode == 1)
        {
            // 5.2 Hard Gate matching Concept Render 2!
            bool useH2SO4 = c.ToggleA;
            bool unsealed = c.ToggleB;
            int mode = c.ModeTag % 4; // 0=steady HCl, 1=stopcock closed (Kipp), 2=splint inside, 3=Na2CO3 powder runaway
            bool stopcockClosed = (mode == 1);
            bool splintInside = (mode == 2);
            bool na2co3Powder = (mode == 3) && !useH2SO4;
            bool hasErr = useH2SO4 || unsealed || splintInside || na2co3Powder;
            c.DrawBackdrop(dc, w, h, "5.2 ★ 二氧化碳实验室制法 · 钝化微镜 / 液封 / 随开随停诊断台");

            // Left: Retort stand + borosilicate conical flask + porous plate + marble ON TOP + thistle funnel + stopcock delivery tube + upright gas jar
            float lx = 24.0f;
            float ly = 86.0f;
            float lw = w * 0.46f;
            float lh = 238.0f;
            dc.FillRoundedRect(lx, ly, lw, lh, 10.0f, 10.0f, panel);
            dc.StrokeRoundedRect(lx, ly, lw, lh, 10.0f, 10.0f, hasErr ? red : teal, 1.4f);

            float benchY = ly + lh - 18.0f;
            float fx = lx + lw * 0.34f;
            float fTop = ly + 72.0f;
            float fH = benchY - fTop;
            // Retort stand holding flask neck
            ChemApparatusGfx.DrawRetortStand(dc, lx + 20.0f, benchY, ly + 20.0f, fTop + 26.0f, fx - 14.0f);

            // Conical flask: when stopcockClosed, acid level drops BELOW porous plate & rises up into thistle funnel bulb!
            float fillFrac = stopcockClosed ? 0.16f : 0.44f;
            ChemApparatusGfx.DrawConicalFlask(dc, fx, fTop, 96.0f, fH, fillFrac, ParseUtil.ParseColor("#5538E2FF"), cyan);

            // Perforated porous plate positioned mid-lower chamber; marble chunks sit ON TOP of the porous plate!
            float plateY = benchY - 46.0f;
            ChemApparatusGfx.DrawDashedLine(dc, fx - 32.0f, plateY, fx + 32.0f, plateY, muted, 2.4f);
            if (na2co3Powder)
            {
                // Fine white Na2CO3 powder pile reacting violently!
                dc.FillRoundedRect(fx - 26.0f, plateY - 8.0f, 52.0f, 8.0f, 3.0f, 3.0f, ink);
            }
            else
            {
                // Grey-white marble chunks resting ON TOP of porous plate (separated from acid when stopcock closed!)
                dc.FillRoundedRect(fx - 24.0f, plateY - 12.0f, 16.0f, 11.0f, 3.0f, 3.0f, useH2SO4 ? ink : muted);
                dc.FillRoundedRect(fx - 4.0f, plateY - 13.0f, 17.0f, 12.0f, 3.0f, 3.0f, useH2SO4 ? ink : muted);
                dc.FillRoundedRect(fx + 14.0f, plateY - 10.0f, 12.0f, 9.0f, 3.0f, 3.0f, useH2SO4 ? ink : muted);
                if (useH2SO4)
                {
                    dc.StrokeRoundedRect(fx - 26.0f, plateY - 14.0f, 20.0f, 15.0f, 4.0f, 4.0f, red, 1.8f);
                    dc.StrokeRoundedRect(fx - 6.0f, plateY - 15.0f, 21.0f, 16.0f, 4.0f, 4.0f, red, 1.8f);
                }
            }
            // Rubber stopper on conical flask neck
            dc.FillRoundedRect(fx - 16.0f, fTop - 6.0f, 32.0f, 12.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#FF2E3E50"));

            // Long-neck glass thistle funnel: submerged below acid level when sealed; short & leaking when unsealed;
            // shows pressurized cyan acid column pushed UP into funnel bulb when stopcockClosed!
            float fnX = fx - 7.0f;
            float stemBot = unsealed ? (fTop + 56.0f) : (benchY - 10.0f);
            dc.DrawLine(fnX, ly + 36.0f, fnX, stemBot, unsealed ? red : ParseUtil.ParseColor("#CC9FD6EA"), 3.8f);
            if (stopcockClosed)
            {
                // Pressurized acid column pushed up into funnel stem & bulb!
                dc.DrawLine(fnX, ly + 36.0f, fnX, stemBot, cyan, 2.6f);
                dc.FillEllipse(fnX, ly + 26.0f, 14.0f, 11.0f, ParseUtil.ParseColor("#8838E2FF"));
            }
            else
            {
                dc.FillEllipse(fnX, ly + 26.0f, 14.0f, 11.0f, ParseUtil.ParseColor("#2268C2EE"));
            }
            dc.StrokeEllipse(fnX, ly + 26.0f, 14.0f, 11.0f, unsealed ? red : cyan, 1.6f);

            // Animated effervescent CO2 bubbles (steady for HCl; runaway storm for Na2CO3; escaping out funnel if unsealed!)
            if (!useH2SO4 && !stopcockClosed)
            {
                int bCount = na2co3Powder ? 10 : 5;
                float bSpd = na2co3Powder ? 68.0f : 34.0f;
                int b = 0;
                while (b < bCount)
                {
                    float by = (unsealed ? (fTop + 62.0f) : (plateY - 6.0f)) - ChemCoreClient.Wrap(c.AnimClock * bSpd + (float)b * 11.0f, 64.0f);
                    float bx = unsealed ? fnX : (fx - 16.0f + (float)(b % 4) * 11.0f);
                    dc.StrokeEllipse(bx, by, na2co3Powder ? 4.2f : 3.2f, na2co3Powder ? 4.2f : 3.2f, unsealed ? red : (na2co3Powder ? amber : teal), 1.3f);
                    b = b + 1;
                }
            }

            // Bent glass delivery tube with cyan stopcock valve leading into upright gas collection jar!
            float jarX = lx + lw - 78.0f;
            float jarY = ly + 106.0f;
            float jarW = 58.0f;
            float jarH = benchY - jarY;
            float tubeY = ly + 52.0f;
            dc.DrawLine(fx + 7.0f, fTop - 4.0f, fx + 7.0f, tubeY, ParseUtil.ParseColor("#CC9FD6EA"), 3.4f);
            dc.DrawLine(fx + 7.0f, tubeY, jarX + jarW * 0.42f, tubeY, ParseUtil.ParseColor("#CC9FD6EA"), 3.4f);
            dc.DrawLine(jarX + jarW * 0.42f, tubeY, jarX + jarW * 0.42f, benchY - 12.0f, ParseUtil.ParseColor("#CC9FD6EA"), 3.4f);
            // Cyan stopcock valve on delivery tube
            float vX = (fx + 7.0f + jarX + jarW * 0.42f) * 0.50f;
            dc.FillRoundedRect(vX - 9.0f, tubeY - 5.0f, 18.0f, 10.0f, 3.0f, 3.0f, stopcockClosed ? amber : ParseUtil.ParseColor("#FF154E68"));
            dc.StrokeRoundedRect(vX - 9.0f, tubeY - 5.0f, 18.0f, 10.0f, 3.0f, 3.0f, stopcockClosed ? amber : cyan, 1.4f);
            dc.DrawText(stopcockClosed ? "止水夹闭" : "止水夹开", vX - 24.0f, tubeY - 20.0f, 52.0f, 14.0f, "Droid Sans Fallback", 8.6f, stopcockClosed ? amber : cyan, HorizontalAlignment.Center, VerticalAlignment.Top);

            // Upright gas collection jar + horizontal burning wooden splint right at jar mouth (or red error when inside!)
            ChemApparatusGfx.DrawGasJar(dc, jarX, jarY, jarW, jarH, 0.0f, ParseUtil.ParseColor("#00000000"), cyan, false, false);
            float splintY = splintInside ? (jarY + 56.0f) : (jarY - 5.0f);
            dc.DrawLine(jarX + jarW + 14.0f, splintY - 8.0f, jarX + jarW * 0.58f, splintY, ParseUtil.ParseColor("#FFD4A056"), 3.0f);
            if (splintInside)
            {
                dc.FillEllipse(jarX + jarW * 0.58f, splintY, 5.5f, 5.5f, red);
                dc.DrawText("伸入瓶内 ✗", jarX - 8.0f, benchY + 2.0f, 74.0f, 14.0f, "Droid Sans Fallback", 9.0f, red, HorizontalAlignment.Center, VerticalAlignment.Top);
            }
            else
            {
                // Extinguished smoke wisp right at bottle mouth when CO2 is full!
                dc.FillEllipse(jarX + jarW * 0.58f, splintY - 3.0f, 4.5f, 4.5f, ParseUtil.ParseColor("#99EAF6FF"));
                dc.DrawText("瓶口熄灭 ✓", jarX - 8.0f, benchY + 2.0f, 74.0f, 14.0f, "Droid Sans Fallback", 9.0f, teal, HorizontalAlignment.Center, VerticalAlignment.Top);
            }

            // Right column: Top = circular x4000 Passivation Microscope Lens; Bottom = 3-Curve Gas Production Telemetry!
            float rx = lx + lw + 12.0f;
            float rw = w - rx - 18.0f;
            MicroLensOverlay.RenderStateful(dc, rx, ly, rw, 118.0f, 3, true, "passivation", c.AnimClock,
                useH2SO4 ? "微溶 CaSO4 结晶壳阻断酸液接触！" : (na2co3Powder ? "粉末接触面积过大 → 喷涌失控！" : "块状大理石 + 稀盐酸平稳持续反应 ✓"),
                useH2SO4 ? 1.0f : 0.0f, 0.0f);

            float cyBox = ly + 124.0f;
            float chBox = lh - 124.0f;
            dc.FillRoundedRect(rx, cyBox, rw, chBox, 10.0f, 10.0f, panel);
            dc.StrokeRoundedRect(rx, cyBox, rw, chBox, 10.0f, 10.0f, hasErr ? red : cyan, 1.2f);
            float gx0 = rx + 16.0f;
            float gx1 = rx + rw - 16.0f;
            float gyBot = cyBox + 72.0f;
            dc.DrawText("CO2 产气曲线 V–t（对照：稀盐酸 / 稀硫酸 / 碳酸钠粉末）", gx0, cyBox + 7.0f, rw - 32.0f, 16.0f, "Droid Sans Fallback", 10.2f, cyan);
            dc.DrawLine(gx0, gyBot, gx1, gyBot, muted, 1.0f);
            // Reference curves: steady HCl (teal), flat passivated H2SO4 (red), steep Na2CO3 runaway (amber)
            dc.DrawLine(gx0, gyBot, gx1, gyBot - 44.0f, teal, (!hasErr && !stopcockClosed) ? 3.0f : 1.3f);
            dc.DrawLine(gx0, gyBot, gx0 + 36.0f, gyBot - 13.0f, red, useH2SO4 ? 3.0f : 1.2f);
            dc.DrawLine(gx0 + 36.0f, gyBot - 13.0f, gx1, gyBot - 14.0f, red, useH2SO4 ? 3.0f : 1.2f);
            dc.DrawLine(gx0, gyBot, gx0 + 28.0f, gyBot - 46.0f, amber, na2co3Powder ? 3.0f : 1.2f);
            dc.DrawLine(gx0 + 28.0f, gyBot - 46.0f, gx1, gyBot - 46.0f, amber, na2co3Powder ? 3.0f : 1.2f);
            if (stopcockClosed)
            {
                float midX = gx0 + (gx1 - gx0) * 0.45f;
                dc.DrawLine(gx0, gyBot, midX, gyBot - 24.0f, cyan, 3.0f);
                dc.DrawLine(midX, gyBot - 24.0f, gx1, gyBot - 24.0f, amber, 3.0f);
            }

            string statusMsg = useH2SO4 ? "钝化停气：稀硫酸生成微溶 CaSO4 覆盖大理石表面！"
                : (na2co3Powder ? "喷涌失控：碳酸钠粉末接触面积过大，速率过快难收集！"
                : (unsealed ? "漏气警报：长颈漏斗下端未液封，CO2 从漏斗口逃逸！"
                : (splintInside ? "验满误区：木条伸入瓶内仅验存在，须放集气瓶口处！"
                : (stopcockClosed ? "随开随停：关止水夹气压升至 112.5 kPa 压回酸液固液分离！"
                : "规范态：块状大理石 + 稀盐酸平稳产气，向上排空气瓶口验满 ✓"))));
            dc.DrawText(statusMsg, gx0, cyBox + 78.0f, rw - 32.0f, 32.0f, "Droid Sans Fallback", 10.6f, hasErr ? red : ink);

            string eqStr = useH2SO4 ? "CaCO3 + H2SO4 == CaSO4(微溶) + H2O + CO2↑"
                : (na2co3Powder ? "Na2CO3 + 2HCl == 2NaCl + H2O + CO2↑ (过快)" : "CaCO3 + 2HCl == CaCl2 + H2O + CO2↑");
            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "碳酸钙 + 盐酸 → 氯化钙 + 水 + 二氧化碳", eqStr, !hasErr, hasErr ? "请修正试剂或装置" : "实验室制法规范");
            return;
        }

        if (c.SubMode == 2)
        {
            // 5.3 Carbon Cycle & Carbon Neutrality Balance (PRJ-C03)
            float fossil = Math.Clampf(c.ParamA > 0.5f ? c.ParamA * 10.0f : 60.0f, 10.0f, 100.0f);
            float sink = Math.Clampf(c.ParamB > 0.5f ? c.ParamB * 10.0f : 45.0f, 10.0f, 100.0f);
            float netFlux = fossil - sink;
            c.DrawBackdrop(dc, w, h, "5.3 自然界碳循环与碳中和平衡台 (PRJ-C03)");
            dc.FillRoundedRect(28.0f, 88.0f, w - 56.0f, 236.0f, 12.0f, 12.0f, panel);
            dc.StrokeRoundedRect(28.0f, 88.0f, w - 56.0f, 236.0f, 12.0f, 12.0f, netFlux <= 0.0f ? teal : amber, 1.5f);

            float barMax = w - 220.0f;
            dc.DrawText("碳排放源（化石燃料燃烧 / 工业煅烧）：" + ChemCoreClient.Fmt1(fossil), 48.0f, 108.0f, 320.0f, 20.0f, "Droid Sans Fallback", 12.2f, amber);
            dc.FillRoundedRect(48.0f, 134.0f, barMax * (fossil / 100.0f), 22.0f, 6.0f, 6.0f, amber);
            dc.DrawText("碳吸收汇（绿植光合作用 / CCS 捕集）：" + ChemCoreClient.Fmt1(sink), 48.0f, 174.0f, 320.0f, 20.0f, "Droid Sans Fallback", 12.2f, teal);
            dc.FillRoundedRect(48.0f, 200.0f, barMax * (sink / 100.0f), 22.0f, 6.0f, 6.0f, teal);
            float pxDot = 48.0f + ChemCoreClient.Wrap(c.AnimClock * 84.0f, barMax > 40.0f ? barMax : 40.0f);
            ChemApparatusGfx.DrawSphere3D(dc, pxDot, netFlux > 0.0f ? 145.0f : 211.0f, 5.2f, ink, ParseUtil.ParseColor("#443FE0C0"));

            dc.DrawText(netFlux <= 0.0f ? "已达成碳中和 ✓（净碳通量 = " + ChemCoreClient.Fmt1(netFlux) + "）" : "净排放仍偏高（净碳通量 = +" + ChemCoreClient.Fmt1(netFlux) + "），继续减排增汇！", 48.0f, 250.0f, w - 96.0f, 28.0f, "Droid Sans Fallback", 13.8f, netFlux <= 0.0f ? teal : amber);
            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "碳排放 vs 碳吸收", "CH4 + 2O2 ==(点燃)== CO2 + 2H2O  |  CO2 + Ca(OH)2 == CaCO3↓ + H2O", netFlux <= 0.0f, "碳中和平衡评估");
            return;
        }

        // 5.1 Four Animated Litmus Flowers + Staircase Candles OR Squeezed Plastic Bottle (88 kPa)
        bool heated = c.ToggleA;
        bool bottleMode = c.ToggleB;
        c.DrawBackdrop(dc, w, h, "5.1 二氧化碳性质 · 四朵石蕊纸花对照与密度/溶解度实验");
        int k = 0;
        float cardW = (w - 88.0f) * 0.25f;
        while (k < 4)
        {
            float fx = 24.0f + (float)k * (cardW + 12.0f);
            bool isRed = (k == 0) || (k == 3 && !heated);
            uint col = isRed ? red : violet;
            dc.FillRoundedRect(fx, 86.0f, cardW, 144.0f, 10.0f, 10.0f, panel);
            dc.StrokeRoundedRect(fx, 86.0f, cardW, 144.0f, 10.0f, 10.0f, col, 1.3f);
            float fcx = fx + cardW * 0.50f;
            float fcy = 132.0f + Math.Sinf(c.AnimClock * 2.2f + (float)k) * 2.2f;
            // Mini glass jar rim around flowers 3 & 4 (placed in CO2 jars)
            if (k >= 2) { dc.StrokeRoundedRect(fcx - 24.0f, 102.0f, 48.0f, 62.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#6638E2FF"), 1.3f); }
            dc.FillEllipse(fcx - 10.0f, fcy, 9.5f, 9.5f, col);
            dc.FillEllipse(fcx + 10.0f, fcy, 9.5f, 9.5f, col);
            dc.FillEllipse(fcx, fcy - 10.0f, 9.5f, 9.5f, col);
            dc.FillEllipse(fcx, fcy + 10.0f, 9.5f, 9.5f, col);
            dc.FillEllipse(fcx, fcy, 5.5f, 5.5f, amber);
            if (k == 3 && heated)
            {
                float hw = Math.Sinf(c.AnimClock * 6.0f) * 4.0f;
                dc.DrawLine(fcx - 24.0f, 98.0f + hw, fcx + 24.0f, 98.0f - hw, amber, 2.0f);
            }
            string lbl = k == 0 ? "1.干花+醋酸\n(变红)" : (k == 1 ? "2.干花+纯水\n(仍紫)" : (k == 2 ? "3.干花+干CO2\n(仍紫!)" : (heated ? "4.吹风加热\n(碳酸分解复紫!)" : "4.湿花+CO2\n(生碳酸变红)")));
            dc.DrawText(lbl, fx + 6.0f, 174.0f, cardW - 12.0f, 46.0f, "Droid Sans Fallback", 10.4f, ink, HorizontalAlignment.Center, VerticalAlignment.Top);
            k = k + 1;
        }

        // Bottom strip: Staircase Candles OR Squeezed Soft Plastic Bottle (88 kPa)
        dc.FillRoundedRect(24.0f, 240.0f, w - 48.0f, 86.0f, 10.0f, 10.0f, panel);
        dc.StrokeRoundedRect(24.0f, 240.0f, w - 48.0f, 86.0f, 10.0f, 10.0f, cyan, 1.1f);
        if (bottleMode)
        {
            // Squeezed plastic bottle visual + inward atmospheric pressure arrows
            dc.DrawPath("M 35 0 L 65 0 L 65 18 L 88 32 L 74 62 L 88 94 L 12 94 L 26 62 L 12 32 L 35 18 Z",
                64.0f, 250.0f, 52.0f, 66.0f, ParseUtil.ParseColor("#4438E2FF"), cyan, 1.6f);
            ChemApparatusGfx.DrawArrow(dc, 38.0f, 286.0f, 68.0f, 286.0f, amber, 2.2f);
            ChemApparatusGfx.DrawArrow(dc, 142.0f, 286.0f, 112.0f, 286.0f, amber, 2.2f);
            dc.DrawText("软塑料瓶加水振荡压瘪实证：CO2 溶于水使瓶内气压降至 88.0 kPa（小于外界大气压 101.3 kPa），大气压将瓶压瘪！", 162.0f, 260.0f, w - 200.0f, 48.0f, "Droid Sans Fallback", 11.8f, amber);
        }
        else
        {
            // Transparent beaker with lower extinguished candle & upper flickering candle
            ChemApparatusGfx.DrawBeaker(dc, 44.0f, 246.0f, 98.0f, 74.0f, 0.0f, ParseUtil.ParseColor("#00000000"), cyan);
            dc.FillRoundedRect(64.0f, 290.0f, 13.0f, 26.0f, 2.0f, 2.0f, ink);
            dc.FillEllipse(70.5f, 282.0f, 5.0f, 5.0f, muted);
            dc.FillRoundedRect(102.0f, 274.0f, 13.0f, 42.0f, 2.0f, 2.0f, ink);
            ChemApparatusGfx.DrawFlame(dc, 108.5f, 274.0f, 0.52f, amber, ParseUtil.ParseColor("#FFFFF3B0"), c.AnimClock);
            dc.DrawText("阶梯蜡烛实证：倾倒 CO2 使底层蜡烛先熄灭、上层后熄灭 → 证明 CO2 密度大于空气且不燃烧也不支持燃烧！", 158.0f, 262.0f, w - 196.0f, 44.0f, "Droid Sans Fallback", 11.6f, teal);
        }

        SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 3, "二氧化碳 + 水 → 碳酸", heated ? "H2CO3 ==(加热)== H2O + CO2↑" : "CO2 + H2O == H2CO3", true, "CO2 本身不使石蕊变红");
    }
}
