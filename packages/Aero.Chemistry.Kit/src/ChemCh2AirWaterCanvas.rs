module Aero.Chemistry.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 2 (空气与水资源, Stage 1 — strictly Chinese substance names, NO chemical formulas!):
// 2.1 Air O2 3-Stage Animated Apparatus (matching Concept Render 1!) + Volume vs Mass bar,
// 2.2 All 4 O2 Combustion Samples (Iron / Sulfur / Charcoal / Red Phosphorus),
// 2.3 H2O2 Catalyst Dual-Curve + Tilted KMnO4 Tube with Water-Displacement Jar & Suckback Alert,
// 2.4 Realistic H-shaped Hofmann Water Electrolysis Voltameter (2:1).
public class ChemCh2AirWaterRenderer
{
    public static void Render(DrawingContext dc, ChemLabCanvas c, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint teal = ParseUtil.ParseColor("#FF3FE0C0");
        uint red = ParseUtil.ParseColor("#FFEF6D6D");
        uint violet = ParseUtil.ParseColor("#FFB26BFF");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");
        uint muted = ParseUtil.ParseColor("#FF95AFC6");
        uint panel = ParseUtil.ParseColor("#FF102234");

        if (c.SubMode == 0)
        {
            // 2.1 Hard Gate: 3-stage realistic animated Red Phosphorus O2 measurement matching Concept Render 1!
            bool charcoal = c.ToggleA;
            bool leaking = c.ToggleB;
            bool showVolMass = (c.ModeTag % 2 == 1);
            float dose = Math.Clampf(c.ParamA > 0.1f ? c.ParamA : 1.0f, 0.3f, 1.5f);
            float risePct = charcoal ? 1.2f : (leaking ? 11.5f : (21.0f * (dose < 1.0f ? dose : 1.0f)));
            float finalKpa = 101.3f * (1.0f - risePct / 100.0f);

            // 3-stage synchronized cycle: 0..0.30 burning/smoke/spike; 0.30..0.66 cooling/pressure drop; 0.66..1.0 clamp open & water rises!
            float u = ChemCoreClient.Wrap(c.AnimClock * 0.14f, 1.0f);
            bool burning = u < 0.32f;
            bool clampOpen = u >= 0.66f;
            float liveRiseFrac = clampOpen ? ((risePct / 100.0f) * Math.Clampf((u - 0.66f) / 0.24f, 0.0f, 1.0f)) : 0.0f;

            c.DrawBackdrop(dc, w, h, "2.1 ★ 空气氧气含量测定 · 密闭压强传感器对照台");

            // Left: Borosilicate wide-mouth gas jar + bent delivery tube + pinch clamp + cyan water beaker!
            float jx = 26.0f;
            float jy = 104.0f;
            float jw = 136.0f;
            float jh = 210.0f;
            ChemApparatusGfx.DrawGasJar(dc, jx, jy, jw, jh, liveRiseFrac, ParseUtil.ParseColor("#8838E2FF"), cyan, true, true);

            // Combustion spoon hanging from stopper
            float spX = jx + jw * 0.44f;
            float spY = jy + 114.0f;
            dc.DrawLine(spX, jy - 8.0f, spX, spY, muted, 2.2f);
            dc.DrawPath("M 0 0 L 100 0 L 82 100 L 18 100 Z", spX - 14.0f, spY, 28.0f, 10.0f, muted, ink, 1.0f);
            if (burning)
            {
                ChemApparatusGfx.DrawFlame(dc, spX, spY, 0.72f, charcoal ? red : amber, ParseUtil.ParseColor("#FFFFF4B8"), c.AnimClock);
            }
            else
            {
                dc.FillEllipse(spX, spY - 2.0f, 8.0f, 4.0f, charcoal ? ParseUtil.ParseColor("#FF333D48") : ParseUtil.ParseColor("#CC6A3636"));
            }
            // Realistic billowing white smoke during burning & early cooling (NOT during charcoal!)
            if (!charcoal && u < 0.64f)
            {
                int sm = 0;
                while (sm < 5)
                {
                    float sy = spY - 14.0f - ChemCoreClient.Wrap(c.AnimClock * 18.0f + (float)sm * 14.0f, 52.0f);
                    float sx = spX + Math.Sinf(c.AnimClock * 2.0f + (float)sm * 1.5f) * 26.0f;
                    dc.FillEllipse(sx, sy, 12.0f + (float)sm * 2.2f, 8.0f, ParseUtil.ParseColor("#48EAF6FF"));
                    sm = sm + 1;
                }
            }

            // Bent glass delivery tube + metallic pinch clamp + cyan water beaker right next to jar
            float bkx = jx + jw + 22.0f;
            float bky = jy + 124.0f;
            float bkw = 68.0f;
            float bkh = 88.0f;
            float tubeTopY = jy - 18.0f;
            float tubeRightX = bkx + bkw * 0.48f;
            dc.DrawLine(jx + jw * 0.62f, jy - 6.0f, jx + jw * 0.62f, tubeTopY, ParseUtil.ParseColor("#CC9FD6EA"), 4.0f);
            dc.DrawLine(jx + jw * 0.62f, tubeTopY, tubeRightX, tubeTopY, ParseUtil.ParseColor("#CC9FD6EA"), 4.0f);
            dc.DrawLine(tubeRightX, tubeTopY, tubeRightX, bky + bkh - 18.0f, ParseUtil.ParseColor("#CC9FD6EA"), 4.0f);
            // Animated water inflow pulse along delivery tube when clamp opens!
            if (clampOpen && !charcoal)
            {
                float fp = ChemCoreClient.Wrap(c.AnimClock * 2.4f, 1.0f);
                float fx = tubeRightX - fp * (tubeRightX - (jx + jw * 0.62f));
                dc.FillEllipse(fx, tubeTopY, 4.2f, 4.2f, cyan);
            }
            // Pinch clamp icon (glowing teal when open, amber when closed)
            float clY = jy + 62.0f;
            dc.FillRoundedRect(tubeRightX - 11.0f, clY - 5.0f, 22.0f, 10.0f, 3.0f, 3.0f, clampOpen ? teal : amber);
            dc.DrawText(clampOpen ? "止水夹开" : "止水夹闭", tubeRightX - 24.0f, clY + 7.0f, 52.0f, 14.0f, "Droid Sans Fallback", 8.8f, clampOpen ? teal : amber, HorizontalAlignment.Center, VerticalAlignment.Top);
            ChemApparatusGfx.DrawBeaker(dc, bkx, bky, bkw, bkh, clampOpen && !charcoal ? 0.44f : 0.64f, ParseUtil.ParseColor("#7738E2FF"), cyan);

            string stageLbl = burning ? "① 点燃放热冲峰" : (!clampOpen ? "② 熄灭冷却压降" : "③ 开夹压水回流");
            dc.DrawText(stageLbl + " · " + (charcoal ? "木炭产二氧化碳补压" : (leaking ? "装置漏气压降不足" : "红磷耗氧生大量白烟")),
                jx, jy + jh + 8.0f, 232.0f, 18.0f, "Droid Sans Fallback", 10.6f, charcoal || leaking ? red : teal);

            // Right telemetry panel: p-t curve OR Volume-vs-Mass fraction contrast bar
            float px = bkx + bkw + 16.0f;
            float py = 86.0f;
            float pw = w - px - 18.0f;
            float ph = 182.0f;
            dc.FillRoundedRect(px, py, pw, ph, 10.0f, 10.0f, panel);
            dc.StrokeRoundedRect(px, py, pw, ph, 10.0f, 10.0f, cyan, 1.1f);

            if (showVolMass)
            {
                dc.DrawText("空气成分辨析：体积分数(教材 21%) vs 质量分数(约 23.2%)", px + 12.0f, py + 12.0f, pw - 24.0f, 20.0f, "Droid Sans Fallback", 11.4f, amber);
                float bw0 = pw - 32.0f;
                dc.DrawText("按体积分数计（标准）：氮气 78%  |  氧气 21%  |  其他 1%", px + 12.0f, py + 44.0f, bw0, 18.0f, "Droid Sans Fallback", 11.0f, cyan);
                dc.FillRoundedRect(px + 12.0f, py + 66.0f, bw0 * 0.78f, 18.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FF335577"));
                dc.FillRoundedRect(px + 14.0f + bw0 * 0.78f, py + 66.0f, bw0 * 0.21f, 18.0f, 4.0f, 4.0f, teal);
                dc.DrawText("按质量分数计（氧气密度大于氮气）：氮气 75.5% | 氧气 23.2%", px + 12.0f, py + 102.0f, bw0, 18.0f, "Droid Sans Fallback", 11.0f, amber);
                dc.FillRoundedRect(px + 12.0f, py + 124.0f, bw0 * 0.755f, 18.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FF335577"));
                dc.FillRoundedRect(px + 14.0f + bw0 * 0.755f, py + 124.0f, bw0 * 0.232f, 18.0f, 4.0f, 4.0f, amber);
                dc.DrawText("结论：空气中“氧气约占 1/5 (21%)”严格指体积分数！", px + 12.0f, py + 154.0f, bw0, 18.0f, "Droid Sans Fallback", 11.0f, teal);
            }
            else
            {
                dc.DrawText("密闭气压 p–t | 冷却最低=" + ChemCoreClient.Fmt1(finalKpa) + " kPa | 回水=" + ChemCoreClient.Fmt1(risePct) + "%", px + 10.0f, py + 9.0f, pw - 20.0f, 18.0f, "Droid Sans Fallback", 10.8f, amber);
                float baseLineY = py + ph * 0.50f;
                float peakY = py + 42.0f;
                float coolY = baseLineY + (101.3f - finalKpa) * 2.1f;
                float x0 = px + 20.0f;
                float x1 = px + pw * 0.26f;
                float x2 = px + pw * 0.66f;
                float x3 = px + pw - 18.0f;
                ChemApparatusGfx.DrawDashedLine(dc, x0, baseLineY, x3, baseLineY, ParseUtil.ParseColor("#5595AFC6"), 1.0f);
                dc.DrawLine(x0, baseLineY, x1, peakY, amber, 2.4f);
                dc.DrawLine(x1, peakY, x2, coolY, charcoal || leaking ? red : amber, 2.4f);
                dc.DrawLine(x2, coolY, x3, baseLineY, cyan, 2.4f);
                // Synchronized moving cursor dot matching the 3-stage jar animation!
                float dotX = x0 + (x3 - x0) * u;
                float dotY = u < 0.26f ? (baseLineY + (peakY - baseLineY) * (u / 0.26f))
                    : (u < 0.66f ? (peakY + (coolY - peakY) * ((u - 0.26f) / 0.40f))
                    : (coolY + (baseLineY - coolY) * ((u - 0.66f) / 0.34f)));
                dc.FillEllipse(dotX, dotY, 6.0f, 6.0f, ink);
                dc.StrokeEllipse(dotX, dotY, 9.0f, 9.0f, amber, 1.2f);
                dc.DrawText("101.3 kPa", x3 - 54.0f, baseLineY - 15.0f, 54.0f, 13.0f, "Consolas", 8.8f, muted);
                dc.DrawText("放热冲峰", x1 - 22.0f, peakY - 15.0f, 58.0f, 13.0f, "Droid Sans Fallback", 9.5f, amber);
                dc.DrawText("冷却压降→开夹回压", x2 - 44.0f, coolY + 6.0f, 118.0f, 14.0f, "Droid Sans Fallback", 9.6f, cyan);
            }

            MicroLensOverlay.Render(dc, px, py + ph + 8.0f, pw, 72.0f, 1, false, "locked", c.AnimClock, "");
            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 1, charcoal ? "木炭 + 氧气 —点燃→ 二氧化碳（气体补压无效）" : "红磷 + 氧气 —点燃→ 五氧化二磷（文字表达式）", "", !charcoal && !leaking, charcoal ? "木炭产气反证" : "瓶内气压小于大气压");
            return;
        }

        if (c.SubMode == 2)
        {
            // 2.3 Hard Gate: H2O2 catalyst dual-curve + Tilted KMnO4 Tube with Water-Displacement Jar & Suckback (fixes C-03 & C-06!)
            bool kmno4Mode = c.ToggleB;
            bool hasCat = !c.ToggleA;
            bool extinguishFirst = (c.ModeTag % 2 == 1);
            c.DrawBackdrop(dc, w, h, kmno4Mode ? "2.3 ★ 高锰酸钾加热排水法制氧 · 防倒吸压强警报台" : "2.3 ★ 过氧化氢制氧 · 催化剂速率与总产量双曲线台");

            float px = 26.0f;
            float py = 86.0f;
            float pw = w - 52.0f;
            float ph = 248.0f;
            dc.FillRoundedRect(px, py, pw, ph, 10.0f, 10.0f, panel);
            dc.StrokeRoundedRect(px, py, pw, ph, 10.0f, 10.0f, kmno4Mode && extinguishFirst ? red : cyan, 1.4f);

            if (!kmno4Mode)
            {
                // Realistic conical flask + catalyst powder + rising bubbles
                float fx = px + 84.0f;
                ChemApparatusGfx.DrawConicalFlask(dc, fx, py + 72.0f, 96.0f, 124.0f, 0.42f, ParseUtil.ParseColor("#6638E2FF"), cyan);
                if (hasCat)
                {
                    dc.FillRoundedRect(fx - 30.0f, py + 184.0f, 60.0f, 8.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#FF2D333E"));
                }
                float speed = hasCat ? 58.0f : 16.0f;
                int b = 0;
                while (b < (hasCat ? 8 : 3))
                {
                    float by = py + 180.0f - ChemCoreClient.Wrap(c.AnimClock * speed + (float)b * 14.0f, 76.0f);
                    float bx = fx - 18.0f + (float)(b % 4) * 12.0f;
                    dc.StrokeEllipse(bx, by, 3.6f, 3.6f, ink, 1.2f);
                    b = b + 1;
                }
                dc.DrawText(hasCat ? "加二氧化锰：剧烈冒泡" : "无催化剂：缓慢冒泡", fx - 64.0f, py + 206.0f, 128.0f, 18.0f, "Droid Sans Fallback", 10.6f, hasCat ? cyan : amber, HorizontalAlignment.Center, VerticalAlignment.Top);

                // Right dual V_O2-t curves converging to identical horizontal plateau
                float gx0 = px + 178.0f;
                float gx1 = px + pw - 22.0f;
                float topY = py + 58.0f;
                float botY = py + ph - 46.0f;
                dc.DrawText("等量过氧化氢分解产氧曲线：加二氧化锰变陡，终值平台完全重合！", gx0, py + 14.0f, gx1 - gx0, 20.0f, "Droid Sans Fallback", 11.4f, amber);
                ChemApparatusGfx.DrawDashedLine(dc, gx0, topY, gx1, topY, teal, 1.2f);
                float kneeFast = gx0 + (gx1 - gx0) * 0.24f;
                dc.DrawLine(gx0, botY, kneeFast, topY + 3.0f, cyan, hasCat ? 3.2f : 1.6f);
                dc.DrawLine(kneeFast, topY + 3.0f, gx1, topY, cyan, hasCat ? 3.2f : 1.6f);
                float kneeSlow = gx0 + (gx1 - gx0) * 0.72f;
                dc.DrawLine(gx0, botY, kneeSlow, topY + 5.0f, amber, hasCat ? 1.6f : 3.2f);
                dc.DrawLine(kneeSlow, topY + 5.0f, gx1, topY, amber, hasCat ? 1.6f : 3.2f);
                float u = ChemCoreClient.Wrap(c.AnimClock * 0.25f, 1.0f);
                float cxDot = gx0 + (gx1 - gx0) * u;
                float cyFast = cxDot < kneeFast ? (botY + (topY + 3.0f - botY) * ((cxDot - gx0) / (kneeFast - gx0))) : topY;
                float cySlow = cxDot < kneeSlow ? (botY + (topY + 5.0f - botY) * ((cxDot - gx0) / (kneeSlow - gx0))) : topY;
                dc.FillEllipse(cxDot, cyFast, 5.0f, 5.0f, cyan);
                dc.FillEllipse(cxDot, cySlow, 5.0f, 5.0f, amber);
                dc.DrawText(hasCat ? "当前高亮：加二氧化锰（快）· 终产量 = 2446.5 mL" : "当前高亮：无催化剂（慢）· 终产量仍为 2446.5 mL", gx0, botY + 12.0f, gx1 - gx0, 18.0f, "Droid Sans Fallback", 11.0f, ink);
            }
            else
            {
                // Authentic KMnO4 apparatus: retort stand + mouth-tilted-downward tube + cotton plug + alcohol lamp + delivery tube + inverted collection jar in trough!
                dc.DrawText(extinguishFirst ? "警报！先熄灯后撤导管 → 管内降至 84.5 kPa，冷水倒吸冲入滚烫试管！" : "规范收尾：先将导管移出水面，再熄灭酒精灯（103.0 kPa 安全）", px + 14.0f, py + 10.0f, pw - 28.0f, 22.0f, "Droid Sans Fallback", 11.8f, extinguishFirst ? red : teal);
                float benchY = py + ph - 18.0f;
                float tubeX = px + 62.0f;
                float tubeY = py + 72.0f;
                ChemApparatusGfx.DrawRetortStand(dc, px + 34.0f, benchY, py + 44.0f, tubeY + 24.0f, tubeX + 66.0f);
                ChemApparatusGfx.DrawTiltedTestTube(dc, tubeX, tubeY, 126.0f, 44.0f, ParseUtil.ParseColor("#BB7D3C98"), true, extinguishFirst ? red : ink);
                ChemApparatusGfx.DrawAlcoholLamp(dc, tubeX + 26.0f, benchY, 0.85f, !extinguishFirst, false, c.AnimClock);

                // Water trough + inverted water-displacement gas collection jar on right
                float trX = px + pw - 196.0f;
                float trY = py + 150.0f;
                float trW = 166.0f;
                float trH = 78.0f;
                dc.FillRoundedRect(trX + 3.0f, trY + 24.0f, trW - 6.0f, trH - 27.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#5538E2FF"));
                dc.StrokeRoundedRect(trX, trY, trW, trH, 6.0f, 6.0f, cyan, 1.7f);
                // Inverted gas collection jar submerged in water trough
                float jarX = trX + 76.0f;
                float jarY = py + 80.0f;
                float gasH = extinguishFirst ? 44.0f : (24.0f + ChemCoreClient.Wrap(c.AnimClock * 10.0f, 52.0f));
                dc.FillRoundedRect(jarX + 3.0f, jarY + 3.0f, 62.0f, gasH, 5.0f, 5.0f, ParseUtil.ParseColor("#33FFB65E"));
                dc.FillRoundedRect(jarX + 3.0f, jarY + 3.0f + gasH, 62.0f, 114.0f - gasH, 3.0f, 3.0f, ParseUtil.ParseColor("#7738E2FF"));
                dc.StrokeRoundedRect(jarX, jarY, 68.0f, 120.0f, 8.0f, 8.0f, cyan, 1.7f);
                dc.DrawText("排水集气瓶", jarX - 4.0f, jarY - 16.0f, 76.0f, 14.0f, "Droid Sans Fallback", 9.5f, cyan, HorizontalAlignment.Center, VerticalAlignment.Top);

                // Bent delivery tube from tilted test tube mouth into inverted jar (or lifted out of water when safe!)
                float tStartX = tubeX + 134.0f;
                float tStartY = tubeY + 23.0f;
                float elbowX = trX + 36.0f;
                float tipY = extinguishFirst ? (trY + 56.0f) : (trY - 6.0f);
                dc.DrawLine(tStartX, tStartY, elbowX, tStartY, extinguishFirst ? red : cyan, 4.0f);
                dc.DrawLine(elbowX, tStartY, elbowX, tipY, extinguishFirst ? red : cyan, 4.0f);
                if (extinguishFirst)
                {
                    dc.DrawLine(elbowX, tipY, jarX + 26.0f, tipY, red, 4.0f);
                    // Animated red cold-water slug rushing BACKWARD up the tube into hot test tube!
                    float phase = ChemCoreClient.Wrap(c.AnimClock * 74.0f, elbowX - tStartX);
                    dc.FillEllipse(elbowX - phase, tStartY, 6.5f, 6.5f, red);
                    ChemApparatusGfx.DrawArrow(dc, elbowX - 18.0f, tStartY + 18.0f, tStartX + 16.0f, tStartY + 18.0f, red, 2.2f);
                    dc.DrawText("冷水倒吸！", tStartX + 12.0f, tStartY + 24.0f, 96.0f, 16.0f, "Droid Sans Fallback", 10.5f, red);
                }
                else
                {
                    float bubY = jarY + 114.0f - ChemCoreClient.Wrap(c.AnimClock * 36.0f, 108.0f - gasH > 10.0f ? 108.0f - gasH : 10.0f);
                    dc.StrokeEllipse(jarX + 34.0f, bubY, 3.8f, 3.8f, ink, 1.2f);
                    dc.DrawText("导管已离水面 ✓", elbowX - 32.0f, tipY - 18.0f, 90.0f, 15.0f, "Droid Sans Fallback", 9.6f, teal);
                }
            }

            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 1, kmno4Mode ? "高锰酸钾 —加热→ 锰酸钾 + 二氧化锰 + 氧气" : "过氧化氢 —二氧化锰→ 水 + 氧气（一变两不变）", "", !(kmno4Mode && extinguishFirst), kmno4Mode && extinguishFirst ? "触发倒吸警报" : "Stage 1 文字表达式");
            return;
        }

        if (c.SubMode == 3)
        {
            // 2.4 Hard Gate: Realistic H-shaped Hofmann Water Electrolysis Voltameter (2:1, zero chemical formulas!)
            float sec = Math.Clampf(c.ParamA > 0.1f ? c.ParamA * 20.0f : 40.0f, 10.0f, 60.0f);
            float o2Ml = sec * 0.25f;
            float h2Ml = o2Ml * 2.0f;
            c.DrawBackdrop(dc, w, h, "2.4 ★ 水的组成与净化 · 霍夫曼电解器 2:1 取证台");
            float cx = w * 0.34f;
            // Central reservoir funnel + horizontal glass bridge
            dc.DrawLine(cx - 54.0f, 226.0f, cx + 54.0f, 226.0f, cyan, 6.0f);
            dc.DrawLine(cx, 112.0f, cx, 226.0f, cyan, 5.0f);
            dc.FillEllipse(cx, 104.0f, 18.0f, 13.0f, ParseUtil.ParseColor("#4438E2FF"));
            dc.StrokeEllipse(cx, 104.0f, 18.0f, 13.0f, cyan, 1.6f);

            // Cathode (left, -) & Anode (right, +) graduated glass tubes with top stopcocks
            float h2H = 166.0f * (h2Ml / 35.0f);
            float o2H = 166.0f * (o2Ml / 35.0f);
            // Left tube (H2, 2V)
            dc.FillRoundedRect(cx - 108.0f, 100.0f, 52.0f, h2H, 4.0f, 4.0f, ParseUtil.ParseColor("#5538E2FF"));
            dc.FillRoundedRect(cx - 108.0f, 100.0f + h2H, 52.0f, 196.0f - h2H, 4.0f, 4.0f, ParseUtil.ParseColor("#3368C2EE"));
            dc.StrokeRoundedRect(cx - 110.0f, 96.0f, 56.0f, 204.0f, 8.0f, 8.0f, cyan, 1.9f);
            // Right tube (O2, 1V)
            dc.FillRoundedRect(cx + 56.0f, 100.0f, 52.0f, o2H, 4.0f, 4.0f, ParseUtil.ParseColor("#55FFB65E"));
            dc.FillRoundedRect(cx + 56.0f, 100.0f + o2H, 52.0f, 196.0f - o2H, 4.0f, 4.0f, ParseUtil.ParseColor("#3368C2EE"));
            dc.StrokeRoundedRect(cx + 54.0f, 96.0f, 56.0f, 204.0f, 8.0f, 8.0f, amber, 1.9f);
            // Platinum electrodes + DC power pack wiring
            dc.FillRoundedRect(cx - 86.0f, 272.0f, 8.0f, 24.0f, 2.0f, 2.0f, ink);
            dc.FillRoundedRect(cx + 78.0f, 272.0f, 8.0f, 24.0f, 2.0f, 2.0f, ink);
            dc.DrawLine(cx - 82.0f, 300.0f, cx - 26.0f, 314.0f, cyan, 2.0f);
            dc.DrawLine(cx + 82.0f, 300.0f, cx + 26.0f, 314.0f, amber, 2.0f);
            dc.FillRoundedRect(cx - 32.0f, 304.0f, 64.0f, 20.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FF1B334B"));
            dc.StrokeRoundedRect(cx - 32.0f, 304.0f, 64.0f, 20.0f, 4.0f, 4.0f, teal, 1.2f);
            dc.DrawText("− 直流 +", cx - 30.0f, 307.0f, 60.0f, 14.0f, "Droid Sans Fallback", 9.6f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);

            // Rising bubbles: 2x density on cathode, 1x on anode
            int bh = 0;
            while (bh < 6)
            {
                float spanH = 176.0f - h2H;
                float by = 276.0f - ChemCoreClient.Wrap(c.AnimClock * 46.0f + (float)bh * 22.0f, spanH > 14.0f ? spanH : 14.0f);
                dc.StrokeEllipse(cx - 96.0f + (float)(bh % 3) * 14.0f, by, 3.6f, 3.6f, cyan, 1.3f);
                bh = bh + 1;
            }
            int bo = 0;
            while (bo < 3)
            {
                float spanO = 176.0f - o2H;
                float by = 276.0f - ChemCoreClient.Wrap(c.AnimClock * 26.0f + (float)bo * 36.0f, spanO > 14.0f ? spanO : 14.0f);
                dc.StrokeEllipse(cx + 68.0f + (float)bo * 12.0f, by, 3.6f, 3.6f, amber, 1.3f);
                bo = bo + 1;
            }
            dc.DrawText("负极(−) 氢气：" + ChemCoreClient.Fmt1(h2Ml) + " mL", cx - 134.0f, 76.0f, 124.0f, 18.0f, "Droid Sans Fallback", 10.6f, cyan);
            dc.DrawText("正极(+) 氧气：" + ChemCoreClient.Fmt1(o2Ml) + " mL", cx + 38.0f, 76.0f, 124.0f, 18.0f, "Droid Sans Fallback", 10.6f, amber);

            float rx = w * 0.56f;
            float rw = w - rx - 20.0f;
            dc.FillRoundedRect(rx, 88.0f, rw, 232.0f, 10.0f, 10.0f, panel);
            dc.StrokeRoundedRect(rx, 88.0f, rw, 232.0f, 10.0f, 10.0f, teal, 1.2f);
            dc.DrawText("正氧负氢 · 氢二氧一", rx + 14.0f, 102.0f, rw - 28.0f, 22.0f, "Droid Sans Fallback", 13.0f, teal);
            dc.DrawText("• 气体体积比 氢气 : 氧气 = 2 : 1\n• 负极气体点燃呈淡蓝色火焰（氢气）\n• 正极气体使带火星木条复燃（氧气）\n• 结论：水由氢元素和氧元素组成\n  （水是纯净物，不含氢气和氧气）", rx + 14.0f, 134.0f, rw - 28.0f, 166.0f, "Droid Sans Fallback", 11.6f, ink);
            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 1, "水 —通电→ 氢气 + 氧气（正氧负氢，氢二氧一）", "", true, "元素守恒取证通过");
            return;
        }

        // 2.2 All 4 O2 Burn Samples (0=Iron, 1=Sulfur, 2=Charcoal, 3=Red Phosphorus) in realistic gas jar!
        bool pure = !c.ToggleA;
        bool noWater = c.ToggleB;
        int sample = c.ModeTag % 4; // 0=iron, 1=sulfur, 2=charcoal, 3=red_phosphorus
        c.DrawBackdrop(dc, w, h, "2.2 性质活泼的氧气 · 四种物质空气 vs 纯氧燃烧对照台");
        float jx2 = 44.0f;
        float jy2 = 96.0f;
        float jw2 = 166.0f;
        float jh2 = 220.0f;
        bool needsWater = (sample == 0 || sample == 1);
        float jarWater = (!noWater && needsWater) ? 0.14f : 0.0f;
        ChemApparatusGfx.DrawGasJar(dc, jx2, jy2, jw2, jh2, jarWater, ParseUtil.ParseColor("#7738E2FF"), (noWater && sample == 0) ? red : cyan, false, false);

        float wx = jx2 + jw2 * 0.50f;
        float wy = jy2 + 118.0f;
        dc.DrawLine(wx, jy2 - 4.0f, wx, wy, muted, 2.2f);
        if (sample == 0)
        {
            // Spiral iron wire + sparkling shower in pure O2 vs dim red glow in air
            if (pure)
            {
                int sp = 0;
                while (sp < 10)
                {
                    float ang = (float)sp * 0.628f + c.AnimClock * 2.8f;
                    float rad = 16.0f + ChemCoreClient.Wrap(c.AnimClock * 46.0f + (float)sp * 9.0f, 44.0f);
                    dc.DrawLine(wx, wy, wx + Math.Cosf(ang) * rad, wy + Math.Sinf(ang) * rad, sp % 2 == 0 ? amber : ink, 1.8f);
                    sp = sp + 1;
                }
                dc.FillEllipse(wx, wy, 10.0f, 10.0f, amber);
                float dropY = wy + 14.0f + ChemCoreClient.Wrap(c.AnimClock * 68.0f, jh2 - 134.0f);
                dc.FillEllipse(wx + Math.Sinf(c.AnimClock * 5.0f) * 8.0f, dropY, 4.5f, 4.5f, red);
            }
            else
            {
                dc.FillEllipse(wx, wy, 8.0f, 8.0f, ParseUtil.ParseColor("#AAEF6D6D"));
            }
        }
        else if (sample == 1)
        {
            // Sulfur: bright blue-violet flame in pure O2 vs faint pale-blue flame in air!
            dc.FillRoundedRect(wx - 14.0f, wy, 28.0f, 8.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#FFEAB308"));
            ChemApparatusGfx.DrawFlame(dc, wx, wy, pure ? 1.15f : 0.65f, pure ? violet : ParseUtil.ParseColor("#8838E2FF"), pure ? cyan : ink, c.AnimClock);
        }
        else if (sample == 2)
        {
            // Charcoal: dazzling white glow in pure O2 vs dull red ember in air
            dc.FillRoundedRect(wx - 12.0f, wy - 6.0f, 24.0f, 16.0f, 5.0f, 5.0f, ParseUtil.ParseColor("#FF2A323A"));
            if (pure)
            {
                dc.FillEllipse(wx, wy, 22.0f + Math.Sinf(c.AnimClock * 7.0f) * 3.0f, 22.0f, ParseUtil.ParseColor("#55FFFFFF"));
                dc.FillEllipse(wx, wy, 11.0f, 11.0f, ink);
            }
            else
            {
                dc.FillEllipse(wx, wy, 12.0f, 10.0f, ParseUtil.ParseColor("#88EF6D6D"));
            }
        }
        else
        {
            // Red phosphorus: dense billowing white smoke particles (烟, solid!)
            dc.FillRoundedRect(wx - 14.0f, wy, 28.0f, 8.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#FF8C2D2D"));
            ChemApparatusGfx.DrawFlame(dc, wx, wy, pure ? 1.05f : 0.72f, amber, ink, c.AnimClock);
            int sm2 = 0;
            while (sm2 < 6)
            {
                float sy = wy - 14.0f - ChemCoreClient.Wrap(c.AnimClock * 22.0f + (float)sm2 * 13.0f, 64.0f);
                float sx = wx + Math.Sinf(c.AnimClock * 2.5f + (float)sm2) * 30.0f;
                dc.FillEllipse(sx, sy, 13.0f, 8.5f, ParseUtil.ParseColor("#66EAF6FF"));
                sm2 = sm2 + 1;
            }
        }

        float rx3 = 236.0f;
        float rw3 = w - rx3 - 20.0f;
        dc.FillRoundedRect(rx3, jy2, rw3, jh2, 12.0f, 12.0f, panel);
        dc.StrokeRoundedRect(rx3, jy2, rw3, jh2, 12.0f, 12.0f, (noWater && sample == 0) ? red : amber, 1.4f);
        string phenText = "";
        string wordExpr = "";
        if (sample == 0)
        {
            phenText = pure ? "样本：铁丝 · 纯氧(100%)\n剧烈燃烧、火星四射、放出热量、生成黑色固体" : "样本：铁丝 · 空气(21%)\n氧气浓度低，铁丝仅持续红热不能剧烈燃烧";
            wordExpr = "铁 + 氧气 —点燃→ 四氧化三铁（文字表达式）";
        }
        else if (sample == 1)
        {
            phenText = pure ? "样本：硫磺 · 纯氧(100%)\n发出明亮蓝紫色火焰、放热、产生有刺激性气味气体" : "样本：硫磺 · 空气(21%)\n发出微弱淡蓝色火焰、放热、产生刺激性气味气体";
            wordExpr = "硫 + 氧气 —点燃→ 二氧化硫（文字表达式）";
        }
        else if (sample == 2)
        {
            phenText = pure ? "样本：木炭 · 纯氧(100%)\n剧烈燃烧、发出白光、放热、生成使石灰水变浑浊的气体" : "样本：木炭 · 空气(21%)\n持续红热、放出热量";
            wordExpr = "碳 + 氧气 —点燃→ 二氧化碳（文字表达式）";
        }
        else
        {
            phenText = pure ? "样本：红磷 · 纯氧(100%)\n剧烈燃烧、发出白光、放热、产生大量白烟（固体小颗粒）" : "样本：红磷 · 空气(21%)\n发出黄光、放热、产生大量白烟（绝非白雾！）";
            wordExpr = "红磷 + 氧气 —点燃→ 五氧化二磷（文字表达式）";
        }
        dc.DrawText(phenText, rx3 + 16.0f, jy2 + 16.0f, rw3 - 32.0f, 54.0f, "Droid Sans Fallback", 12.2f, ink);
        dc.DrawText("规范红线：\n① 固体小颗粒叫“白烟”，液滴叫“白雾”\n② 实验现象禁写生成物化学名称（只写感官观察）\n③ 氧气只具助燃性，本身不能燃烧、不可作燃料", rx3 + 16.0f, jy2 + 84.0f, rw3 - 32.0f, 82.0f, "Droid Sans Fallback", 11.4f, amber);
        dc.DrawText((noWater && sample == 0) ? "警报！铁丝燃烧瓶底未留水或细沙，高温熔融物溅落炸裂瓶底！" : (sample == 1 ? "提示：硫燃烧瓶底留水用于吸收有害刺激性气体 ✓" : "安全防护：瓶底水垫层 / 规范操作已就绪 ✓"), rx3 + 16.0f, jy2 + 174.0f, rw3 - 32.0f, 36.0f, "Droid Sans Fallback", 11.2f, (noWater && sample == 0) ? red : teal);
        SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 1, wordExpr, "", !(noWater && sample == 0), (noWater && sample == 0) ? "缺少瓶底水垫" : "现象规范校验");
    }
}
