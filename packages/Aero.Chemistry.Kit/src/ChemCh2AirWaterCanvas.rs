module Aero.Chemistry.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 2 (空气与水资源, Stage 1): 2.1 Air O2 Pressure Curve (Hard Gate), 2.2 O2 Burn, 2.3 O2 Prep/Suckback (Hard Gate), 2.4 Water Electrolysis (Hard Gate).
public class ChemCh2AirWaterRenderer
{
    public static void Render(DrawingContext dc, ChemLabCanvas c, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint teal = ParseUtil.ParseColor("#FF3FE0C0");
        uint red = ParseUtil.ParseColor("#FFEF6D6D");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");
        uint muted = ParseUtil.ParseColor("#FF95AFC6");

        if (c.SubMode == 0)
        {
            // 2.1 Hard Gate: Red phosphorus vs charcoal + true-scale 1/5 (21%) water column + live p-t sensor dot
            bool charcoal = c.ToggleA;
            bool leaking = c.ToggleB;
            float dose = Math.Clampf(c.ParamA > 0.1f ? c.ParamA : 1.0f, 0.3f, 1.5f);
            float risePct = charcoal ? 1.2f : (leaking ? 11.5f : (21.0f * (dose < 1.0f ? dose : 1.0f)));
            float finalKpa = 101.3f * (1.0f - risePct / 100.0f);

            c.DrawBackdrop(dc, w, h, "2.1 ★ 空气氧气含量测定 · 密闭压强传感器对照台");
            float jx = 46.0f;
            float jy = 88.0f;
            float jw = 178.0f;
            float jh = 236.0f;
            dc.StrokeRoundedRect(jx, jy, jw, jh, 10.0f, 10.0f, cyan, 2.0f);
            // 5 equal volume divisions on jar (1/5, 2/5, 3/5, 4/5)
            int d = 1;
            while (d <= 4)
            {
                float dy = jy + jh - jh * ((float)d * 0.20f);
                dc.DrawLine(jx + jw - 18.0f, dy, jx + jw, dy, d == 1 ? teal : muted, d == 1 ? 1.8f : 1.0f);
                d = d + 1;
            }
            // True-scale water rise (exact percentage of inner jar height!)
            float waterH = jh * (risePct / 100.0f);
            dc.FillRoundedRect(jx + 3.0f, jy + jh - waterH, jw - 6.0f, waterH, 3.0f, 3.0f, ParseUtil.ParseColor("#7738E2FF"));
            float fifthY = jy + jh - jh * 0.21f;
            dc.DrawLine(jx - 6.0f, fifthY, jx + jw + 6.0f, fifthY, teal, 1.5f);
            dc.DrawText("理论 1/5 (21% 体积分数)", jx + 8.0f, fifthY - 18.0f, 162.0f, 16.0f, "Droid Sans Fallback", 10.2f, teal);

            // Combustion spoon + glowing flame + billowing white smoke puffs
            float spX = jx + jw * 0.50f;
            float spY = jy + 104.0f;
            dc.DrawLine(spX, jy, spX, spY, muted, 2.2f);
            dc.FillRoundedRect(spX - 16.0f, spY, 32.0f, 9.0f, 4.0f, 4.0f, muted);
            float flick = Math.Sinf(c.AnimClock * 9.0f) * 3.0f;
            dc.FillEllipse(spX, spY - 10.0f, 10.0f + flick * 0.3f, 13.0f + flick * 0.5f, charcoal ? red : amber);
            if (!charcoal)
            {
                int sm = 0;
                while (sm < 4)
                {
                    float sy = spY - 22.0f - ChemCoreClient.Wrap(c.AnimClock * 20.0f + (float)sm * 16.0f, 52.0f);
                    float sx = spX + Math.Sinf(c.AnimClock * 2.2f + (float)sm * 1.6f) * 24.0f;
                    dc.FillEllipse(sx, sy, 10.0f + (float)sm * 2.0f, 7.0f, ParseUtil.ParseColor("#55EAF6FF"));
                    sm = sm + 1;
                }
            }
            dc.DrawText(charcoal ? "木炭产 CO2 补压" : (leaking ? "装置漏气致压降不足" : "红磷耗氧生大量白烟"), jx + 8.0f, jy + 12.0f, jw - 16.0f, 20.0f, "Droid Sans Fallback", 11.2f, charcoal || leaking ? red : amber);

            // Right p-t pressure curve panel with animated moving trace cursor
            float px = 252.0f;
            float py = 88.0f;
            float pw = w - px - 20.0f;
            float ph = 186.0f;
            dc.FillRoundedRect(px, py, pw, ph, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102234"));
            dc.StrokeRoundedRect(px, py, pw, ph, 10.0f, 10.0f, cyan, 1.1f);
            dc.DrawText("密闭气压曲线 p–t  |  终压 = " + ChemCoreClient.Fmt1(finalKpa) + " kPa  |  水位 = " + ChemCoreClient.Fmt1(risePct) + "%", px + 12.0f, py + 10.0f, pw - 24.0f, 18.0f, "Droid Sans Fallback", 11.2f, amber);
            float baseLineY = py + ph * 0.54f;
            float peakY = py + 44.0f;
            float coolY = baseLineY + (101.3f - finalKpa) * 2.2f;
            float x0 = px + 24.0f;
            float x1 = px + pw * 0.28f;
            float x2 = px + pw * 0.72f;
            float x3 = px + pw - 24.0f;
            dc.DrawLine(x0, baseLineY, x1, peakY, amber, 2.4f);
            dc.DrawLine(x1, peakY, x2, coolY, charcoal || leaking ? red : teal, 2.4f);
            dc.DrawLine(x2, coolY, x3, baseLineY, cyan, 2.0f);
            // Animated sensor cursor dot sweeping along p-t trace
            float u = ChemCoreClient.Wrap(c.AnimClock * 0.28f, 1.0f);
            float dotX = x0 + (x3 - x0) * u;
            float dotY = u < 0.28f ? (baseLineY + (peakY - baseLineY) * (u / 0.28f))
                : (u < 0.72f ? (peakY + (coolY - peakY) * ((u - 0.28f) / 0.44f))
                : (coolY + (baseLineY - coolY) * ((u - 0.72f) / 0.28f)));
            dc.FillEllipse(dotX, dotY, 5.5f, 5.5f, ink);
            dc.DrawText("点燃放热峰", x1 - 24.0f, peakY - 16.0f, 80.0f, 14.0f, "Droid Sans Fallback", 10.0f, amber);
            dc.DrawText("冷却压降→开夹回压", x2 - 42.0f, coolY + 6.0f, 120.0f, 14.0f, "Droid Sans Fallback", 10.0f, cyan);

            MicroLensOverlay.Render(dc, px, py + ph + 10.0f, pw, 72.0f, 1, false, "locked", c.AnimClock, "");
            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 1, charcoal ? "木炭 + 氧气 —点燃→ 二氧化碳（气体补压无效）" : "红磷 + 氧气 —点燃→ 五氧化二磷（文字表达式）", "", !charcoal && !leaking, charcoal ? "木炭产气反证" : "p_内 < p_外 压水");
            return;
        }

        if (c.SubMode == 2)
        {
            // 2.3 Hard Gate: O2 Prep (H2O2 catalyst rate vs yield + KMnO4 suckback animated apparatus)
            bool kmno4Mode = c.ToggleB;
            bool hasMnO2 = !c.ToggleA;
            bool extinguishFirst = (c.ModeTag % 2 == 1);
            c.DrawBackdrop(dc, w, h, kmno4Mode ? "2.3 ★ 高锰酸钾加热制氧 · 防倒吸压强警报台" : "2.3 ★ 双氧水制氧 · 催化剂速率与总产量双曲线台");

            float px = 28.0f;
            float py = 88.0f;
            float pw = w - 56.0f;
            float ph = 246.0f;
            dc.FillRoundedRect(px, py, pw, ph, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102234"));
            dc.StrokeRoundedRect(px, py, pw, ph, 10.0f, 10.0f, kmno4Mode && extinguishFirst ? red : cyan, 1.4f);

            if (!kmno4Mode)
            {
                // Left animated bubbling conical flask
                float fx = px + 84.0f;
                float fy = py + 132.0f;
                dc.StrokeRoundedRect(fx - 44.0f, fy - 42.0f, 88.0f, 96.0f, 12.0f, 12.0f, cyan, 1.8f);
                dc.FillRoundedRect(fx - 40.0f, fy + 4.0f, 80.0f, 46.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#5538E2FF"));
                if (hasMnO2) { dc.FillRoundedRect(fx - 32.0f, fy + 40.0f, 64.0f, 8.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#FF3A3F4A")); }
                float speed = hasMnO2 ? 56.0f : 16.0f;
                int b = 0;
                while (b < (hasMnO2 ? 7 : 3))
                {
                    float by = fy + 38.0f - ChemCoreClient.Wrap(c.AnimClock * speed + (float)b * 15.0f, 66.0f);
                    float bx = fx - 22.0f + (float)(b % 4) * 14.0f;
                    dc.StrokeEllipse(bx, by, 4.0f, 4.0f, ink, 1.2f);
                    b = b + 1;
                }
                dc.DrawText(hasMnO2 ? "加 MnO2：剧烈冒泡" : "无 MnO2：缓慢冒泡", fx - 54.0f, fy + 62.0f, 114.0f, 18.0f, "Droid Sans Fallback", 10.8f, hasMnO2 ? cyan : amber, HorizontalAlignment.Center, VerticalAlignment.Top);

                // Right dual V_O2-t curves converging to exact same horizontal plateau
                float gx0 = px + 180.0f;
                float gx1 = px + pw - 24.0f;
                float topY = py + 56.0f;
                float botY = py + ph - 46.0f;
                dc.DrawText("等量过氧化氢分解 V_O2–t：加 MnO2 变陡，但终值平台完全重合！", gx0, py + 14.0f, gx1 - gx0, 20.0f, "Droid Sans Fallback", 11.8f, amber);
                dc.DrawLine(gx0, topY, gx1, topY, teal, 1.2f);
                // Fast curve (MnO2)
                float kneeFast = gx0 + (gx1 - gx0) * 0.24f;
                dc.DrawLine(gx0, botY, kneeFast, topY + 3.0f, cyan, hasMnO2 ? 3.2f : 1.8f);
                dc.DrawLine(kneeFast, topY + 3.0f, gx1, topY, cyan, hasMnO2 ? 3.2f : 1.8f);
                // Slow curve (no MnO2)
                float kneeSlow = gx0 + (gx1 - gx0) * 0.72f;
                dc.DrawLine(gx0, botY, kneeSlow, topY + 5.0f, amber, hasMnO2 ? 1.8f : 3.2f);
                dc.DrawLine(kneeSlow, topY + 5.0f, gx1, topY, amber, hasMnO2 ? 1.8f : 3.2f);
                // Animated time cursor showing both converging to 2446.5 mL
                float u = ChemCoreClient.Wrap(c.AnimClock * 0.25f, 1.0f);
                float cxDot = gx0 + (gx1 - gx0) * u;
                float cyFast = cxDot < kneeFast ? (botY + (topY + 3.0f - botY) * ((cxDot - gx0) / (kneeFast - gx0))) : topY;
                float cySlow = cxDot < kneeSlow ? (botY + (topY + 5.0f - botY) * ((cxDot - gx0) / (kneeSlow - gx0))) : topY;
                dc.FillEllipse(cxDot, cyFast, 5.0f, 5.0f, cyan);
                dc.FillEllipse(cxDot, cySlow, 5.0f, 5.0f, amber);
                dc.DrawText(hasMnO2 ? "当前高亮：加 MnO2（快）· 终产量 = 2446.5 mL" : "当前高亮：无 MnO2（慢）· 终产量仍为 2446.5 mL", gx0, botY + 12.0f, gx1 - gx0, 18.0f, "Droid Sans Fallback", 11.2f, ink);
            }
            else
            {
                // Animated KMnO4 inclined test tube + alcohol lamp + delivery tube + water trough
                dc.DrawText(extinguishFirst ? "警报！先熄灯后撤导管 → 管内降至 84.5 kPa，冷水倒吸炸裂试管！" : "规范收尾：先将导管移出水面，再熄灭酒精灯（103.0 kPa 安全）", px + 14.0f, py + 14.0f, pw - 28.0f, 22.0f, "Droid Sans Fallback", 12.2f, extinguishFirst ? red : teal);
                // Test tube & cotton plug
                dc.StrokeRoundedRect(px + 42.0f, py + 84.0f, 130.0f, 38.0f, 12.0f, 12.0f, extinguishFirst ? red : ink, 2.0f);
                dc.FillRoundedRect(px + 50.0f, py + 94.0f, 44.0f, 20.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#AA8E44AD"));
                dc.FillRoundedRect(px + 148.0f, py + 90.0f, 12.0f, 26.0f, 4.0f, 4.0f, ink); // cotton plug
                if (!extinguishFirst)
                {
                    float fl = Math.Sinf(c.AnimClock * 8.0f) * 3.0f;
                    dc.FillEllipse(px + 74.0f, py + 144.0f, 9.0f, 14.0f + fl * 0.4f, amber);
                }
                // Delivery tube & water trough
                float tEndX = px + pw - 96.0f;
                dc.DrawLine(px + 172.0f, py + 102.0f, tEndX, py + 102.0f, extinguishFirst ? red : cyan, 4.5f);
                dc.DrawLine(tEndX, py + 102.0f, tEndX, extinguishFirst ? (py + 188.0f) : (py + 132.0f), extinguishFirst ? red : cyan, 4.5f);
                dc.StrokeRoundedRect(tEndX - 58.0f, py + 150.0f, 118.0f, 68.0f, 6.0f, 6.0f, cyan, 1.8f);
                dc.FillRoundedRect(tEndX - 54.0f, py + 172.0f, 110.0f, 42.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#6638E2FF"));
                // Animated slug moving left (suckback!) or right (O2 bubbles!)
                float phase = ChemCoreClient.Wrap(c.AnimClock * 90.0f, tEndX - px - 180.0f);
                float flowX = extinguishFirst ? (tEndX - phase) : (px + 180.0f + phase);
                dc.FillEllipse(flowX, py + 102.0f, 7.5f, 7.5f, extinguishFirst ? red : teal);
                dc.DrawText(extinguishFirst ? "◀── 倒吸冷水冲向滚烫试管 ◀──" : "──▶ 导管已离水面 · 安全撤灯 ──▶", px + 180.0f, py + 124.0f, pw - 340.0f, 20.0f, "Droid Sans Fallback", 11.8f, extinguishFirst ? red : teal);
            }

            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 1, kmno4Mode ? "高锰酸钾 —加热→ 锰酸钾 + 二氧化锰 + 氧气" : "过氧化氢 —二氧化锰→ 水 + 氧气（一变两不变）", "", !(kmno4Mode && extinguishFirst), kmno4Mode && extinguishFirst ? "触发倒吸警报" : "Stage 1 文字表达式");
            return;
        }

        if (c.SubMode == 3)
        {
            // 2.4 Hard Gate: Animated Hofmann Water Electrolysis 2:1 with rising H2 (2x) & O2 (1x) bubbles
            float sec = Math.Clampf(c.ParamA > 0.1f ? c.ParamA * 20.0f : 40.0f, 10.0f, 60.0f);
            float o2Ml = sec * 0.25f;
            float h2Ml = o2Ml * 2.0f;
            c.DrawBackdrop(dc, w, h, "2.4 ★ 水的组成与净化 · 霍夫曼电解器 2:1 取证台");
            float cx = w * 0.36f;
            // Crossbar connecting H-tubes
            dc.DrawLine(cx - 46.0f, 232.0f, cx + 46.0f, 232.0f, cyan, 4.0f);
            dc.StrokeRoundedRect(cx - 110.0f, 90.0f, 64.0f, 214.0f, 8.0f, 8.0f, cyan, 2.0f);
            dc.StrokeRoundedRect(cx + 46.0f, 90.0f, 64.0f, 214.0f, 8.0f, 8.0f, amber, 2.0f);
            float h2H = 180.0f * (h2Ml / 35.0f);
            float o2H = 180.0f * (o2Ml / 35.0f);
            // Water below gas pockets
            dc.FillRoundedRect(cx - 106.0f, 94.0f + h2H, 56.0f, 206.0f - h2H, 4.0f, 4.0f, ParseUtil.ParseColor("#4438E2FF"));
            dc.FillRoundedRect(cx + 50.0f, 94.0f + o2H, 56.0f, 206.0f - o2H, 4.0f, 4.0f, ParseUtil.ParseColor("#4438E2FF"));
            // Gas pockets at top
            dc.FillRoundedRect(cx - 106.0f, 94.0f, 56.0f, h2H, 4.0f, 4.0f, ParseUtil.ParseColor("#7738E2FF"));
            dc.FillRoundedRect(cx + 50.0f, 94.0f, 56.0f, o2H, 4.0f, 4.0f, ParseUtil.ParseColor("#77FFB65E"));
            // Rising bubbles: 6 on cathode (H2), 3 on anode (O2)
            int bh = 0;
            while (bh < 6)
            {
                float spanH = 196.0f - h2H;
                float by = 294.0f - ChemCoreClient.Wrap(c.AnimClock * 46.0f + (float)bh * 24.0f, spanH > 16.0f ? spanH : 16.0f);
                dc.StrokeEllipse(cx - 94.0f + (float)(bh % 3) * 16.0f, by, 3.8f, 3.8f, cyan, 1.3f);
                bh = bh + 1;
            }
            int bo = 0;
            while (bo < 3)
            {
                float spanO = 196.0f - o2H;
                float by = 294.0f - ChemCoreClient.Wrap(c.AnimClock * 26.0f + (float)bo * 38.0f, spanO > 16.0f ? spanO : 16.0f);
                dc.StrokeEllipse(cx + 66.0f + (float)bo * 12.0f, by, 3.8f, 3.8f, amber, 1.3f);
                bo = bo + 1;
            }
            dc.DrawText("阴极(−) H2：" + ChemCoreClient.Fmt1(h2Ml) + " mL", cx - 126.0f, 312.0f, 128.0f, 18.0f, "Droid Sans Fallback", 11.2f, cyan);
            dc.DrawText("阳极(+) O2：" + ChemCoreClient.Fmt1(o2Ml) + " mL", cx + 30.0f, 312.0f, 128.0f, 18.0f, "Droid Sans Fallback", 11.2f, amber);

            float rx = w * 0.57f;
            float rw = w - rx - 20.0f;
            dc.FillRoundedRect(rx, 90.0f, rw, 214.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102234"));
            dc.StrokeRoundedRect(rx, 90.0f, rw, 214.0f, 10.0f, 10.0f, teal, 1.2f);
            dc.DrawText("正氧负氢 · 氢二氧一", rx + 14.0f, 104.0f, rw - 28.0f, 22.0f, "Droid Sans Fallback", 13.0f, teal);
            dc.DrawText("• 体积比 V(H2) : V(O2) = 2 : 1\n• 阴极气体点燃呈淡蓝焰（氢气）\n• 阳极使带火星木条复燃（氧气）\n• 结论：水由氢元素和氧元素组成\n  （纯净物不含氢气和氧气分子）", rx + 14.0f, 136.0f, rw - 28.0f, 148.0f, "Droid Sans Fallback", 11.8f, ink);
            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 1, "水 —通电→ 氢气 + 氧气（正氧负氢，氢二氧一）", "", true, "元素守恒取证通过");
            return;
        }

        // 2.2 O2 Burn comparison with animated sparkling iron wire in gas jar
        bool pure = !c.ToggleA;
        bool noWater = c.ToggleB;
        c.DrawBackdrop(dc, w, h, "2.2 性质活泼的氧气 · 燃烧现象规范（白烟/白雾/助燃性）");
        float jx2 = 52.0f;
        float jy2 = 92.0f;
        float jw2 = 166.0f;
        float jh2 = 224.0f;
        dc.StrokeRoundedRect(jx2, jy2, jw2, jh2, 10.0f, 10.0f, noWater ? red : cyan, 2.0f);
        if (!noWater)
        {
            dc.FillRoundedRect(jx2 + 3.0f, jy2 + jh2 - 28.0f, jw2 - 6.0f, 25.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#7738E2FF"));
        }
        // Spiral iron wire + sparks in pure O2 vs dim red glow in air
        float wx = jx2 + jw2 * 0.50f;
        float wy = jy2 + 108.0f;
        dc.DrawLine(wx, jy2, wx, wy, muted, 2.4f);
        if (pure)
        {
            int sp = 0;
            while (sp < 8)
            {
                float ang = (float)sp * 0.785f + c.AnimClock * 2.5f;
                float rad = 16.0f + ChemCoreClient.Wrap(c.AnimClock * 40.0f + (float)sp * 9.0f, 42.0f);
                dc.DrawLine(wx, wy, wx + Math.Cosf(ang) * rad, wy + Math.Sinf(ang) * rad, sp % 2 == 0 ? amber : ink, 1.8f);
                sp = sp + 1;
            }
            dc.FillEllipse(wx, wy, 10.0f, 10.0f, amber);
            // Falling molten globule
            float dropY = wy + 14.0f + ChemCoreClient.Wrap(c.AnimClock * 65.0f, jh2 - 124.0f);
            dc.FillEllipse(wx + Math.Sinf(c.AnimClock * 5.0f) * 8.0f, dropY, 4.5f, 4.5f, red);
        }
        else
        {
            dc.FillEllipse(wx, wy, 8.0f, 8.0f, ParseUtil.ParseColor("#AAEF6D6D"));
        }

        float rx3 = 246.0f;
        float rw3 = w - rx3 - 20.0f;
        dc.FillRoundedRect(rx3, jy2, rw3, jh2, 12.0f, 12.0f, ParseUtil.ParseColor("#FF102234"));
        dc.StrokeRoundedRect(rx3, jy2, rw3, jh2, 12.0f, 12.0f, noWater ? red : amber, 1.4f);
        dc.DrawText(pure ? "环境：纯氧 (100%)\n铁丝剧烈燃烧、火星四射、放热、生成黑色固体" : "环境：空气 (21%)\n氧气浓度低，铁丝仅红热不能剧烈燃烧", rx3 + 16.0f, jy2 + 18.0f, rw3 - 32.0f, 52.0f, "Droid Sans Fallback", 12.5f, ink);
        dc.DrawText("规范红线：\n① 红磷燃烧产生“白烟”(固体颗粒)，绝非“白雾”\n② 实验现象禁写产物化学名（不写“四氧化三铁”）\n③ 氧气只具助燃性，本身不可作燃料", rx3 + 16.0f, jy2 + 86.0f, rw3 - 32.0f, 80.0f, "Droid Sans Fallback", 11.8f, amber);
        dc.DrawText(noWater ? "警报！瓶底未留水或细沙，高温熔融物溅落炸裂瓶底！" : "安全防护：瓶底已预留水垫层吸收熔融物热量 ✓", rx3 + 16.0f, jy2 + 176.0f, rw3 - 32.0f, 34.0f, "Droid Sans Fallback", 11.5f, noWater ? red : teal);
        SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 1, "铁 + 氧气 —点燃→ 四氧化三铁（文字表达式）", "", !noWater, noWater ? "缺少瓶底水垫" : "现象规范校验");
    }
}
