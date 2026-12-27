module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 6 (Physical Properties of Matter) animated modular vector renderer for SpringLabCanvas.
// Covers 6.1 Balance (Earth/Moon, shape/state, swapped-pan self-consistent error),
// 6.2 Laser Cut m-V slope + hollow copper sphere + gas cylinder V-const contrast,
// 6.3 Density order error (stone water film/bubbles + dynamic brine wall-residue vs difference method),
// 6.4 5-row engineering physical attributes matrix.
public class Ch6DensityRenderer
{
    public static void Render(DrawingContext dc, SpringLabCanvas c, float w, float h)
    {
        int subMode = c.SubMode;
        float gravity = c.Gravity;
        float paramA = c.ParamA;
        float paramB = c.ParamB;
        bool toggleA = c.ToggleA;
        bool toggleB = c.ToggleB;
        int modeTag = c.ModeTag;
        float animClock = c.AnimClock;

        uint cyan = ParseUtil.ParseColor("#FF38D9F5");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint teal = ParseUtil.ParseColor("#FF4CDCC9");
        uint ink = ParseUtil.ParseColor("#FFE8F4FC");
        uint muted = ParseUtil.ParseColor("#FF9DB1C6");
        uint red = ParseUtil.ParseColor("#FFFF6B6B");
        uint steel = ParseUtil.ParseColor("#FF7A95AC");
        uint panel = ParseUtil.ParseColor("#FF142434");

        if (subMode == 0)
        {
            // 6.1 Balance measure & Moon/shape/state invariance + swapped-pan self-consistent error demo
            bool onMoon = toggleA;
            bool reshaped = toggleB;
            bool panSwapped = (modeTag % 2 == 1);
            float gEff = onMoon ? 1.63f : gravity;
            float massG = 178.0f;
            float weightN = (massG / 1000.0f) * gEff;
            float riderG = Math.Clampf(paramA, 0.0f, 5.0f);
            float weightsG = panSwapped ? 180.0f : 175.0f;
            float netLeftMinusRight = panSwapped ? (weightsG - (massG + riderG)) : (massG - (weightsG + riderG));
            float sway = Math.Sinf(animClock * 2.2f) * 0.008f;
            float tilt = Math.Clampf(netLeftMinusRight * 0.03f + sway, -0.14f, 0.14f);
            float dy = Math.Sinf(tilt) * 125.0f;
            c.DrawBackdrop(dc, w, h, panSwapped ? "6.1 托盘天平 · 左码右物放反纠偏 (m物 = m码 - m游)" : "6.1 托盘天平 · 质量不变性对照台");

            float cx = w * 0.36f;
            float by = h * 0.50f;
            dc.FillRoundedRect(cx - 12.0f, by, 24.0f, 84.0f, 4.0f, 4.0f, steel);
            dc.FillRoundedRect(cx - 90.0f, by + 80.0f, 180.0f, 18.0f, 5.0f, 5.0f, panel);
            dc.DrawLine(cx - 125.0f, by - dy, cx + 125.0f, by + dy, ink, 5.0f);
            // Center pointer needle & scale
            float needleDx = Math.Sinf(tilt) * 34.0f;
            dc.DrawLine(cx, by + 4.0f, cx + needleDx, by + 40.0f, Math.Absf(netLeftMinusRight) < 0.15f ? teal : amber, 2.2f);
            // Left pan
            dc.FillRoundedRect(cx - 165.0f, by - dy + 28.0f, 80.0f, 8.0f, 3.0f, 3.0f, panSwapped ? red : cyan);
            dc.DrawLine(cx - 125.0f, by - dy, cx - 155.0f, by - dy + 28.0f, muted, 1.4f);
            dc.DrawLine(cx - 125.0f, by - dy, cx - 95.0f, by - dy + 28.0f, muted, 1.4f);
            // Right pan
            dc.FillRoundedRect(cx + 85.0f, by + dy + 28.0f, 80.0f, 8.0f, 3.0f, 3.0f, panSwapped ? red : cyan);
            dc.DrawLine(cx + 125.0f, by + dy, cx + 95.0f, by + dy + 28.0f, muted, 1.4f);
            dc.DrawLine(cx + 125.0f, by + dy, cx + 155.0f, by + dy + 28.0f, muted, 1.4f);

            float objPanX = panSwapped ? (cx + 125.0f) : (cx - 125.0f);
            float objPanY = panSwapped ? (by + dy) : (by - dy);
            float wtPanX = panSwapped ? (cx - 125.0f) : (cx + 125.0f);
            float wtPanY = panSwapped ? (by - dy) : (by + dy);
            if (reshaped) { dc.FillRoundedRect(objPanX - 29.0f, objPanY + 14.0f, 58.0f, 14.0f, 6.0f, 6.0f, amber); }
            else { dc.FillEllipse(objPanX, objPanY + 10.0f, 20.0f, 18.0f, amber); }
            dc.FillRoundedRect(wtPanX - 20.0f, wtPanY + 2.0f, 40.0f, 26.0f, 3.0f, 3.0f, steel);
            dc.DrawText(panSwapped ? "左盘: 砝码 180g" : "左盘: 物体 178g", cx - 170.0f, by - dy + 42.0f, 114.0f, 16.0f, "Droid Sans Fallback", 10.5f, panSwapped ? red : cyan);
            dc.DrawText(panSwapped ? "右盘: 物体 178g" : "右盘: 砝码 175g", cx + 78.0f, by + dy + 42.0f, 114.0f, 16.0f, "Droid Sans Fallback", 10.5f, panSwapped ? amber : steel);

            // Rider bar on base showing 0..5 g left-edge reading
            float barX = cx - 82.0f;
            float barY = by + 112.0f;
            dc.DrawLine(barX, barY, barX + 164.0f, barY, steel, 3.0f);
            float rPx = barX + (riderG / 5.0f) * 150.0f;
            dc.FillRoundedRect(rPx, barY - 8.0f, 14.0f, 16.0f, 2.0f, 2.0f, cyan);
            dc.DrawLine(rPx, barY - 12.0f, rPx, barY + 10.0f, amber, 1.8f);
            dc.DrawText("游码读左端 = " + LabPresetsCatalog.Fmt1(riderG) + " g", barX + 16.0f, barY + 14.0f, 150.0f, 16.0f, "Droid Sans Fallback", 11.0f, amber);

            float rx = w * 0.64f;
            float rw = w - rx - 20.0f;
            dc.FillRoundedRect(rx, 68.0f, rw, h - 114.0f, 10.0f, 10.0f, panel);
            dc.StrokeRoundedRect(rx, 68.0f, rw, h - 114.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF29435C"), 1.0f);
            dc.DrawText(onMoon ? "环境：月球 (1.63 N/kg)" : "环境：地球", rx + 14.0f, 84.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 13.5f, onMoon ? amber : teal);
            dc.DrawText(reshaped ? "形态：捏扁 / 化水" : "形态：球块 / 固态", rx + 14.0f, 110.0f, rw - 24.0f, 18.0f, "Droid Sans Fallback", 12.5f, muted);
            dc.DrawText("真实质量：" + LabPresetsCatalog.Fmt1(massG) + " g", rx + 14.0f, 142.0f, rw - 24.0f, 22.0f, "Droid Sans Fallback", 15.0f, cyan);
            dc.DrawText("测力计重力：" + LabPresetsCatalog.Fmt2(weightN) + " N", rx + 14.0f, 174.0f, rw - 24.0f, 22.0f, "Droid Sans Fallback", 15.0f, amber);
            if (panSwapped)
            {
                dc.DrawText("⚠ 左码右物放反 (配 180 g 砝码)：", rx + 14.0f, 208.0f, rw - 24.0f, 18.0f, "Droid Sans Fallback", 11.5f, red);
                dc.DrawText("错读 m码+m游 = " + LabPresetsCatalog.Fmt1(weightsG + riderG) + " g", rx + 14.0f, 230.0f, rw - 24.0f, 18.0f, "Droid Sans Fallback", 11.5f, muted);
                dc.DrawText("纠偏 m码-m游 = " + LabPresetsCatalog.Fmt1(weightsG - riderG) + " g", rx + 14.0f, 252.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 12.5f, teal);
                dc.DrawText(Math.Absf(netLeftMinusRight) < 0.15f ? "✓ 游码 2.0 g 平衡：180 - 2 = 178 g" : "调游码至 2.0 g 观察横梁平衡", rx + 14.0f, 278.0f, rw - 24.0f, 34.0f, "Droid Sans Fallback", 11.0f, amber);
            }
            else
            {
                dc.DrawText("左物右码：175 + " + LabPresetsCatalog.Fmt1(riderG) + " = " + LabPresetsCatalog.Fmt1(weightsG + riderG) + " g", rx + 14.0f, 212.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 12.0f, ink);
                dc.DrawText("提示：质量不随形状/状态/位置改变。", rx + 14.0f, 246.0f, rw - 24.0f, 38.0f, "Droid Sans Fallback", 11.5f, teal);
            }
            return;
        }

        if (subMode == 1)
        {
            // 6.2 Laser cut & m-V scatter plot + hollow copper sphere + gas cylinder contrast (dedicated axes!)
            int denom = modeTag == 0 ? 1 : (modeTag == 1 ? 2 : (modeTag == 2 ? 4 : 8));
            bool showHollow = toggleA;
            bool gasMode = toggleB;
            float rho = gasMode ? (1.43f / (float)denom) : 8.9f;
            float m = gasMode ? (14.3f / (float)denom) : (178.0f / (float)denom);
            float v = gasMode ? 10.0f : (m / rho);
            c.DrawBackdrop(dc, w, h, gasMode ? "6.2 钢瓶氧气用去一半 · 容积 V 不变故 ρ 减半" : (showHollow ? "6.2 实心斜率 vs 空心铜球鉴别 (ρ均 < ρ铜)" : "6.2 激光切割 · m-V 斜率点阵台"));

            float bw = gasMode ? 88.0f : (152.0f / Math.Sqrtf((float)denom));
            float bh = gasMode ? 116.0f : (102.0f / Math.Sqrtf((float)denom));
            float bx0 = 64.0f;
            float by0 = h * 0.38f - bh * 0.5f;
            if (gasMode)
            {
                // Steel oxygen cylinder with valve neck & animated sparse gas molecules
                dc.FillRoundedRect(bx0 + 28.0f, by0 - 16.0f, 32.0f, 18.0f, 4.0f, 4.0f, steel);
                dc.FillRoundedRect(bx0, by0, bw, bh, 22.0f, 22.0f, ParseUtil.ParseColor("#FF163A54"));
                dc.StrokeRoundedRect(bx0, by0, bw, bh, 22.0f, 22.0f, cyan, 1.8f);
                int molCount = denom == 1 ? 12 : (denom == 2 ? 6 : (denom == 4 ? 3 : 2));
                int mi = 0;
                while (mi < molCount)
                {
                    float mx = bx0 + 18.0f + (float)((mi * 19) % 52) + Math.Sinf(animClock * 4.5f + (float)mi * 1.4f) * 6.0f;
                    float my = by0 + 20.0f + (float)((mi * 23) % 76) + Math.Cosf(animClock * 3.8f + (float)mi * 1.9f) * 6.0f;
                    dc.FillEllipse(mx, my, 3.2f, 3.2f, teal);
                    mi = mi + 1;
                }
            }
            else
            {
                dc.FillRoundedRect(bx0, by0, bw, bh, 6.0f, 6.0f, ParseUtil.ParseColor("#FFB87333"));
                dc.StrokeRoundedRect(bx0, by0, bw, bh, 6.0f, 6.0f, amber, 1.4f);
                if (denom > 1)
                {
                    float scanY = by0 + (0.5f + 0.5f * Math.Sinf(animClock * 3.6f)) * bh;
                    dc.DrawLine(bx0 - 8.0f, scanY, bx0 + bw + 8.0f, scanY, red, 1.8f);
                }
                if (showHollow)
                {
                    dc.FillEllipse(bx0 + bw * 0.5f, h * 0.38f, bw * 0.24f, bh * 0.24f, ParseUtil.ParseColor("#FF0C1826"));
                    dc.StrokeEllipse(bx0 + bw * 0.5f, h * 0.38f, bw * 0.24f, bh * 0.24f, red, 1.8f);
                }
            }

            dc.DrawText(gasMode ? ("剩余氧气：1/" + denom) : ("切割比例：1/" + denom), 52.0f, h * 0.60f, 190.0f, 20.0f, "Droid Sans Fallback", 13.5f, cyan);
            dc.DrawText("m = " + LabPresetsCatalog.Fmt1(m) + " g", 52.0f, h * 0.66f, 180.0f, 20.0f, "Droid Sans Fallback", 13.5f, ink);
            dc.DrawText("V = " + LabPresetsCatalog.Fmt1(v) + (gasMode ? " L (容积锁死)" : " cm^3"), 52.0f, h * 0.72f, 200.0f, 20.0f, "Droid Sans Fallback", 13.5f, ink);
            dc.DrawText("ρ = " + LabPresetsCatalog.Fmt2(rho) + (gasMode ? " g/L" : " g/cm^3"), 52.0f, h * 0.78f, 210.0f, 22.0f, "Droid Sans Fallback", 14.5f, gasMode ? amber : teal);
            if (showHollow && !gasMode)
            {
                dc.DrawText("空心球：m=89g, V总=15cm³(实10/空5)", 44.0f, h * 0.84f, 250.0f, 18.0f, "Droid Sans Fallback", 11.0f, red);
                dc.DrawText("ρ均 = 5.93 g/cm³ < 8.90 (点落在线下)", 44.0f, h * 0.89f, 250.0f, 18.0f, "Droid Sans Fallback", 11.0f, amber);
            }

            float ox = w * 0.44f;
            float oy = h * 0.77f;
            float aw = w * 0.48f;
            float ah = h * 0.52f;
            c.DrawArrow(dc, ox, oy, ox + aw, oy, ink, 2.0f);
            c.DrawArrow(dc, ox, oy, ox, oy - ah, ink, 2.0f);
            dc.DrawText(gasMode ? "V (L)" : "V (cm^3)", ox + aw - 54.0f, oy + 18.0f, 66.0f, 18.0f, "Droid Sans Fallback", 12.0f, muted);
            dc.DrawText("m (g)", ox - 48.0f, oy - ah - 4.0f, 48.0f, 18.0f, "Droid Sans Fallback", 12.0f, muted);

            float yMax = gasMode ? 16.0f : 178.0f;
            int ti = 0;
            while (ti <= 4)
            {
                float frac = (float)ti * 0.25f;
                float tx = ox + aw * 0.9f * frac;
                float ty = oy - ah * 0.9f * frac;
                dc.DrawLine(tx, oy - 3.0f, tx, oy + 4.0f, ink, 1.2f);
                dc.DrawText("" + (ti * 5), tx - 8.0f, oy + 6.0f, 28.0f, 15.0f, "Droid Sans Fallback", 10.5f, muted);
                dc.DrawLine(ox - 4.0f, ty, ox + 3.0f, ty, ink, 1.2f);
                string mTick = gasMode ? LabPresetsCatalog.Fmt1(yMax * frac) : ("" + (int)(yMax * frac + 0.5f));
                dc.DrawText(mTick, ox - 38.0f, ty - 7.0f, 34.0f, 15.0f, "Droid Sans Fallback", 10.0f, muted);
                ti = ti + 1;
            }

            if (gasMode)
            {
                // Fixed V = 10 L vertical guide line + dynamic slope ray from origin to current (10 L, m)
                float v10X = ox + aw * 0.9f * 0.5f;
                dc.DrawLine(v10X, oy, v10X, oy - ah * 0.9f, ParseUtil.ParseColor("#66FFB65E"), 1.6f);
                float curY = oy - ah * 0.9f * (m / yMax);
                dc.DrawLine(ox, oy, v10X, curY, amber, 2.4f);
                dc.DrawText("V = 10 L 不变，放气使斜率 ρ 逐次减半！", ox + 12.0f, oy - ah - 2.0f, aw - 12.0f, 18.0f, "Droid Sans Fallback", 11.5f, amber);
                int k = 1;
                while (k <= 8)
                {
                    if (k == 1 || k == 2 || k == 4 || k == 8)
                    {
                        float mk = 14.3f / (float)k;
                        float py = oy - ah * 0.9f * (mk / yMax);
                        float pr = k == denom ? (8.5f + Math.Absf(Math.Sinf(animClock * 3.5f)) * 2.0f) : 5.0f;
                        dc.FillEllipse(v10X, py, pr, pr, k == denom ? amber : cyan);
                    }
                    k = k * 2;
                }
            }
            else
            {
                dc.DrawText("实心铜斜率 k = 8.90 g/cm^3", ox + aw * 0.34f, oy - ah * 0.94f, 190.0f, 18.0f, "Droid Sans Fallback", 12.0f, cyan);
                dc.DrawLine(ox, oy, ox + aw * 0.9f, oy - ah * 0.9f, cyan, 2.4f);
                int k = 1;
                while (k <= 8)
                {
                    if (k == 1 || k == 2 || k == 4 || k == 8)
                    {
                        float f = 1.0f / (float)k;
                        float px = ox + aw * 0.9f * f;
                        float py = oy - ah * 0.9f * f;
                        float pr = k == denom ? (8.5f + Math.Absf(Math.Sinf(animClock * 3.5f)) * 2.0f) : 5.5f;
                        dc.FillEllipse(px, py, pr, pr, k == denom ? amber : cyan);
                    }
                    k = k * 2;
                }
                if (showHollow)
                {
                    // Exact hollow copper sphere coordinate: V_total = 15 cm^3 (15/20 = 0.75), m = 89 g (89/178 = 0.50)
                    float hx = ox + aw * 0.9f * 0.75f;
                    float hy = oy - ah * 0.9f * 0.50f;
                    dc.DrawLine(ox, oy, hx, hy, ParseUtil.ParseColor("#99FF6B6B"), 1.6f);
                    dc.FillEllipse(hx, hy, 8.0f, 8.0f, red);
                    dc.DrawText("空心球 (15, 89)", hx - 48.0f, hy + 12.0f, 120.0f, 16.0f, "Droid Sans Fallback", 11.0f, red);
                }
            }
            return;
        }

        if (subMode == 2)
        {
            // 6.3 Density measurement order error + dynamic brine residual-liquid comparison
            bool dipFirst = toggleA;
            bool brineMode = toggleB;
            if (brineMode)
            {
                float residueMl = Math.Clampf(paramB > 0.1f ? paramB : 2.5f, 0.5f, 5.0f);
                float mSaltG = 55.0f;
                float vTrueMl = 50.0f;
                float vMeasMl = dipFirst ? (vTrueMl - residueMl) : vTrueMl;
                float rhoMeas = mSaltG / vMeasMl;
                float errPct = (rhoMeas - 1.10f) / 1.10f * 100.0f;
                c.DrawBackdrop(dc, w, h, dipFirst ? "6.3 盐水测密度 · 先空杯后全倒 (杯壁挂液误差)" : "6.3 盐水测密度 · 差量法 (m = m总 - m剩 消偏)");

                float cx = w * 0.27f;
                float cy = h * 0.49f;
                dc.StrokeRoundedRect(cx - 52.0f, cy - 58.0f, 104.0f, 114.0f, 6.0f, 6.0f, steel, 2.2f);
                if (dipFirst)
                {
                    float resH = 8.0f + residueMl * 3.8f;
                    dc.FillRoundedRect(cx - 48.0f, cy + 54.0f - resH, 96.0f, resH, 4.0f, 4.0f, ParseUtil.ParseColor("#9938BDF8"));
                    float dropY = cy - 28.0f + ((animClock * 26.0f) - (float)((int)(animClock * 26.0f / 54.0f)) * 54.0f);
                    dc.FillEllipse(cx - 42.0f, dropY, 3.2f, 4.5f, cyan);
                    dc.DrawText("杯壁挂液残余 -" + LabPresetsCatalog.Fmt1(residueMl) + " mL", cx - 68.0f, cy + 68.0f, 168.0f, 20.0f, "Droid Sans Fallback", 12.5f, amber);
                }
                else
                {
                    dc.FillRoundedRect(cx - 48.0f, cy + 20.0f, 96.0f, 34.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#664CDCC9"));
                    dc.DrawText("差量法：m = m总 - m剩", cx - 72.0f, cy + 68.0f, 174.0f, 20.0f, "Droid Sans Fallback", 12.5f, teal);
                }

                float bx = w * 0.50f;
                float bw = w - bx - 22.0f;
                dc.FillRoundedRect(bx, 74.0f, bw, h - 122.0f, 10.0f, 10.0f, panel);
                dc.StrokeRoundedRect(bx, 74.0f, bw, h - 122.0f, 10.0f, 10.0f, dipFirst ? red : teal, 1.2f);
                dc.DrawText(dipFirst ? "流程：先称空杯 → 装盐水 → 全倒入量筒 (有残液)" : "流程：差量法 (先总重 → 倒出测V → 再称剩重)", bx + 14.0f, 92.0f, bw - 28.0f, 22.0f, "Droid Sans Fallback", 12.8f, dipFirst ? red : teal);
                dc.DrawText("盐水质量 m = 55.0 g", bx + 14.0f, 126.0f, bw - 28.0f, 20.0f, "Droid Sans Fallback", 13.5f, ink);
                dc.DrawText("量筒体积 V测 = " + LabPresetsCatalog.Fmt1(vMeasMl) + " mL (真值 50.0 mL)", bx + 14.0f, 156.0f, bw - 28.0f, 20.0f, "Droid Sans Fallback", 13.5f, ink);
                dc.DrawText("ρ测 = " + LabPresetsCatalog.Fmt2(rhoMeas) + " g/cm^3 (真值 1.10)", bx + 14.0f, 192.0f, bw - 28.0f, 24.0f, "Droid Sans Fallback", 15.0f, dipFirst ? amber : teal);
                dc.DrawText("相对偏差：" + (errPct >= 0.0f ? "+" : "") + LabPresetsCatalog.Fmt1(errPct) + "%" + (dipFirst ? " (分母 V 偏小 → ρ 偏大!)" : " (残液完全抵消!)"), bx + 14.0f, 226.0f, bw - 28.0f, 22.0f, "Droid Sans Fallback", 13.0f, dipFirst ? red : teal);
                return;
            }
            float filmG = dipFirst ? Math.Clampf(paramA, 0.0f, 5.0f) : 0.0f;
            if (dipFirst && filmG < 0.1f) { filmG = 1.8f; }
            float bubbleV = Math.Clampf(paramB, 0.0f, 5.0f);
            float mMeas = 54.0f + filmG;
            float vMeas = 20.0f + bubbleV;
            float rhoMeas = mMeas / vMeas;
            float errPct = (rhoMeas - 2.70f) / 2.70f * 100.0f;
            c.DrawBackdrop(dc, w, h, "6.3 测密度误差 · 水膜与气泡显微台");

            float cx = w * 0.30f;
            float cy = h * 0.48f;
            dc.FillRoundedRect(cx - 56.0f, cy - 42.0f, 112.0f, 84.0f, 22.0f, 22.0f, steel);
            if (dipFirst)
            {
                dc.StrokeRoundedRect(cx - 64.0f, cy - 50.0f, 128.0f, 100.0f, 26.0f, 26.0f, cyan, 4.5f + Math.Absf(Math.Sinf(animClock * 3.0f)));
                dc.DrawText("表面水膜 +" + LabPresetsCatalog.Fmt1(filmG) + " g", cx - 64.0f, cy + 60.0f, 160.0f, 20.0f, "Droid Sans Fallback", 13.0f, cyan);
            }
            if (bubbleV > 0.05f)
            {
                float bp = 14.0f + bubbleV * 2.0f + Math.Sinf(animClock * 4.0f) * 1.5f;
                dc.StrokeEllipse(cx + 50.0f, cy - 30.0f - Math.Absf(Math.Sinf(animClock * 2.5f)) * 5.0f, bp, bp, amber, 2.0f);
                dc.DrawText("粘附气泡 +" + LabPresetsCatalog.Fmt1(bubbleV) + " cm^3", cx - 64.0f, cy + 84.0f, 170.0f, 20.0f, "Droid Sans Fallback", 13.0f, amber);
            }
            float bx = w * 0.54f;
            dc.FillRoundedRect(bx, 80.0f, w - bx - 24.0f, h - 128.0f, 10.0f, 10.0f, panel);
            dc.DrawText(dipFirst ? "流程：先排水后称重 (颠倒)" : "流程：先称重后排水 (标准)", bx + 18.0f, 102.0f, 280.0f, 22.0f, "Droid Sans Fallback", 14.0f, dipFirst ? red : teal);
            dc.DrawText("m_测 = " + LabPresetsCatalog.Fmt1(mMeas) + " g (真值 54.0 g)", bx + 18.0f, 144.0f, 260.0f, 22.0f, "Droid Sans Fallback", 14.0f, ink);
            dc.DrawText("V_测 = " + LabPresetsCatalog.Fmt1(vMeas) + " cm^3 (真值 20.0 cm^3)", bx + 18.0f, 178.0f, 280.0f, 22.0f, "Droid Sans Fallback", 14.0f, ink);
            dc.DrawText("ρ_测 = " + LabPresetsCatalog.Fmt2(rhoMeas) + " g/cm^3 (真值 2.70)", bx + 18.0f, 218.0f, 280.0f, 24.0f, "Droid Sans Fallback", 16.0f, Math.Absf(errPct) < 0.2f ? teal : amber);
            dc.DrawText("相对偏差：" + (errPct >= 0.0f ? "+" : "") + LabPresetsCatalog.Fmt1(errPct) + "%", bx + 18.0f, 256.0f, 240.0f, 22.0f, "Droid Sans Fallback", 15.0f, Math.Absf(errPct) < 0.2f ? teal : red);
            return;
        }

        // 6.4 Attributes matrix (all 5 rows selectable via modeTag % 5!)
        int selRow = modeTag % 5;
        c.DrawBackdrop(dc, w, h, "6.4 物质的物理属性 · 工程选材对比矩阵");
        string[] rows = "导电/导热|弹性|硬度|磁性|透光性".Split("|");
        string[] best = "铜/铝 (导体/锅底)，塑料/木头 (绝缘/锅柄)|弹簧钢/橡胶 (测力计/减震缓冲)|金刚石 (玻璃刀/钻头)，铅/蜡 (较软)|铁/钴/镍 (铁磁性筛选/指南针)|玻璃/亚克力 (光学透镜/窗镜)".Split("|");
        int ri = 0;
        while (ri < rows.Length)
        {
            float ry = 66.0f + (float)ri * 52.0f;
            bool active = (ri == selRow);
            dc.FillRoundedRect(36.0f, ry, w - 72.0f, 42.0f, 8.0f, 8.0f, active ? ParseUtil.ParseColor("#FF19354D") : panel);
            if (active) { dc.StrokeRoundedRect(36.0f, ry, w - 72.0f, 42.0f, 8.0f, 8.0f, cyan, 1.6f); }
            dc.FillEllipse(52.0f, ry + 21.0f, active ? 5.5f : 3.5f, active ? 5.5f : 3.5f, active ? amber : teal);
            dc.DrawText(rows[ri], 68.0f, ry + 11.0f, 120.0f, 20.0f, "Droid Sans Fallback", 14.0f, active ? amber : cyan);
            dc.DrawText(best[ri], 196.0f, ry + 11.0f, w - 248.0f, 20.0f, "Droid Sans Fallback", 13.2f, ink);
            ri = ri + 1;
        }
    }
}
