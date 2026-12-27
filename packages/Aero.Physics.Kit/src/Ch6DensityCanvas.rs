module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 6 (Physical Properties of Matter) modular renderer for SpringLabCanvas.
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
            float by = h * 0.52f;
            dc.FillRoundedRect(cx - 12.0f, by, 24.0f, 88.0f, 4.0f, 4.0f, steel);
            dc.FillRoundedRect(cx - 90.0f, by + 84.0f, 180.0f, 18.0f, 5.0f, 5.0f, panel);
            dc.DrawLine(cx - 125.0f, by - dy, cx + 125.0f, by + dy, ink, 5.0f);
            // Center pointer needle
            float needleDx = Math.Sinf(tilt) * 34.0f;
            dc.DrawLine(cx, by + 4.0f, cx + needleDx, by + 40.0f, Math.Absf(netLeftMinusRight) < 0.15f ? teal : amber, 2.2f);
            // Left pan
            dc.FillRoundedRect(cx - 165.0f, by - dy + 28.0f, 80.0f, 8.0f, 3.0f, 3.0f, cyan);
            dc.DrawLine(cx - 125.0f, by - dy, cx - 155.0f, by - dy + 28.0f, muted, 1.4f);
            dc.DrawLine(cx - 125.0f, by - dy, cx - 95.0f, by - dy + 28.0f, muted, 1.4f);
            // Right pan
            dc.FillRoundedRect(cx + 85.0f, by + dy + 28.0f, 80.0f, 8.0f, 3.0f, 3.0f, cyan);
            dc.DrawLine(cx + 125.0f, by + dy, cx + 95.0f, by + dy + 28.0f, muted, 1.4f);
            dc.DrawLine(cx + 125.0f, by + dy, cx + 155.0f, by + dy + 28.0f, muted, 1.4f);

            float objPanX = panSwapped ? (cx + 125.0f) : (cx - 125.0f);
            float objPanY = panSwapped ? (by + dy) : (by - dy);
            float wtPanX = panSwapped ? (cx - 125.0f) : (cx + 125.0f);
            float wtPanY = panSwapped ? (by - dy) : (by + dy);
            if (reshaped) { dc.FillRoundedRect(objPanX - 29.0f, objPanY + 14.0f, 58.0f, 14.0f, 6.0f, 6.0f, amber); }
            else { dc.FillEllipse(objPanX, objPanY + 10.0f, 20.0f, 18.0f, amber); }
            dc.FillRoundedRect(wtPanX - 20.0f, wtPanY + 2.0f, 40.0f, 26.0f, 3.0f, 3.0f, steel);
            dc.DrawText(panSwapped ? "左盘: 砝码 180g" : "左盘: 物体 178g", cx - 170.0f, by - dy + 42.0f, 110.0f, 16.0f, "Droid Sans Fallback", 10.5f, panSwapped ? red : cyan);
            dc.DrawText(panSwapped ? "右盘: 物体 178g" : "右盘: 砝码 175g", cx + 78.0f, by + dy + 42.0f, 110.0f, 16.0f, "Droid Sans Fallback", 10.5f, panSwapped ? amber : steel);

            // Rider bar on base showing 0..5 g left-edge reading
            float barX = cx - 82.0f;
            float barY = by + 114.0f;
            dc.DrawLine(barX, barY, barX + 164.0f, barY, steel, 3.0f);
            float rPx = barX + (riderG / 5.0f) * 150.0f;
            dc.FillRoundedRect(rPx, barY - 8.0f, 14.0f, 16.0f, 2.0f, 2.0f, cyan);
            dc.DrawLine(rPx, barY - 12.0f, rPx, barY + 10.0f, amber, 1.8f);
            dc.DrawText("游码读左端 = " + LabPresetsCatalog.Fmt1(riderG) + " g", barX + 20.0f, barY + 14.0f, 140.0f, 16.0f, "Droid Sans Fallback", 11.0f, amber);

            float rx = w * 0.64f;
            float rw = w - rx - 20.0f;
            dc.FillRoundedRect(rx, 74.0f, rw, h - 104.0f, 10.0f, 10.0f, panel);
            dc.StrokeRoundedRect(rx, 74.0f, rw, h - 104.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF29435C"), 1.0f);
            dc.DrawText(onMoon ? "环境：月球 (1.63 N/kg)" : "环境：地球", rx + 14.0f, 92.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 13.5f, onMoon ? amber : teal);
            dc.DrawText(reshaped ? "形态：捏扁 / 化水" : "形态：球块 / 固态", rx + 14.0f, 120.0f, rw - 24.0f, 18.0f, "Droid Sans Fallback", 12.5f, muted);
            dc.DrawText("真实质量：" + LabPresetsCatalog.Fmt1(massG) + " g", rx + 14.0f, 152.0f, rw - 24.0f, 22.0f, "Droid Sans Fallback", 15.0f, cyan);
            dc.DrawText("测力计重力：" + LabPresetsCatalog.Fmt2(weightN) + " N", rx + 14.0f, 184.0f, rw - 24.0f, 22.0f, "Droid Sans Fallback", 15.0f, amber);
            if (panSwapped)
            {
                dc.DrawText("⚠ 左码右物放反 (配 180 g 砝码)：", rx + 14.0f, 218.0f, rw - 24.0f, 18.0f, "Droid Sans Fallback", 11.5f, red);
                dc.DrawText("错读 m码+m游 = " + LabPresetsCatalog.Fmt1(weightsG + riderG) + " g", rx + 14.0f, 240.0f, rw - 24.0f, 18.0f, "Droid Sans Fallback", 11.5f, muted);
                dc.DrawText("纠偏 m码-m游 = " + LabPresetsCatalog.Fmt1(weightsG - riderG) + " g", rx + 14.0f, 262.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 12.5f, teal);
                dc.DrawText(Math.Absf(netLeftMinusRight) < 0.15f ? "✓ 游码 2.0 g 平衡：180 - 2 = 178 g" : "调游码至 2.0 g 观察横梁平衡", rx + 14.0f, 288.0f, rw - 24.0f, 36.0f, "Droid Sans Fallback", 11.0f, amber);
            }
            else
            {
                dc.DrawText("左物右码：175 + " + LabPresetsCatalog.Fmt1(riderG) + " = " + LabPresetsCatalog.Fmt1(weightsG + riderG) + " g", rx + 14.0f, 222.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 12.0f, ink);
                dc.DrawText("提示：质量不随形状/状态/位置改变。", rx + 14.0f, 256.0f, rw - 24.0f, 38.0f, "Droid Sans Fallback", 11.5f, teal);
            }
            return;
        }

        if (subMode == 1)
        {
            // 6.2 Laser cut & m-V scatter plot + hollow copper sphere + gas cylinder contrast
            int denom = modeTag == 0 ? 1 : (modeTag == 1 ? 2 : (modeTag == 2 ? 4 : 8));
            bool showHollow = toggleA;
            bool gasMode = toggleB;
            float rho = gasMode ? (1.43f / (float)denom) : 8.9f;
            float m = gasMode ? (14.3f / (float)denom) : (178.0f / (float)denom);
            float v = gasMode ? 10.0f : (m / rho);
            c.DrawBackdrop(dc, w, h, gasMode ? "6.2 钢瓶氧气用去一半 · V 不变故 ρ 减半" : (showHollow ? "6.2 实心斜率 vs 空心铜球鉴别 (ρ均 < ρ铜)" : "6.2 激光切割 · m-V 斜率点阵台"));

            float bw = gasMode ? 90.0f : (152.0f / Math.Sqrtf((float)denom));
            float bh = gasMode ? 120.0f : (104.0f / Math.Sqrtf((float)denom));
            dc.FillRoundedRect(64.0f, h * 0.40f - bh * 0.5f, bw, bh, gasMode ? 24.0f : 6.0f, gasMode ? 24.0f : 6.0f, gasMode ? ParseUtil.ParseColor("#FF1D4D6B") : ParseUtil.ParseColor("#FFB87333"));
            if (showHollow && !gasMode)
            {
                dc.FillEllipse(64.0f + bw * 0.5f, h * 0.40f, bw * 0.24f, bh * 0.24f, ParseUtil.ParseColor("#FF0C1826"));
                dc.StrokeEllipse(64.0f + bw * 0.5f, h * 0.40f, bw * 0.24f, bh * 0.24f, red, 1.8f);
            }
            dc.DrawText(gasMode ? ("剩余氧气：1/" + denom) : ("切割比例：1/" + denom), 56.0f, h * 0.65f, 190.0f, 20.0f, "Droid Sans Fallback", 13.5f, cyan);
            dc.DrawText("m = " + LabPresetsCatalog.Fmt1(m) + " g", 56.0f, h * 0.71f, 180.0f, 20.0f, "Droid Sans Fallback", 13.5f, ink);
            dc.DrawText("V = " + LabPresetsCatalog.Fmt1(v) + (gasMode ? " L (容积不变)" : " cm^3"), 56.0f, h * 0.77f, 200.0f, 20.0f, "Droid Sans Fallback", 13.5f, ink);
            dc.DrawText("ρ = " + LabPresetsCatalog.Fmt2(rho) + (gasMode ? " g/L" : " g/cm^3"), 56.0f, h * 0.83f, 210.0f, 22.0f, "Droid Sans Fallback", 14.5f, gasMode ? amber : teal);
            if (showHollow && !gasMode)
            {
                dc.DrawText("空心球：m=89g, V总=15cm³(实10/空5)", 46.0f, h * 0.89f, 250.0f, 18.0f, "Droid Sans Fallback", 11.0f, red);
                dc.DrawText("ρ均 = 5.93 g/cm³ < 8.90 (点落在线下)", 46.0f, h * 0.94f, 250.0f, 18.0f, "Droid Sans Fallback", 11.0f, amber);
            }

            float ox = w * 0.44f;
            float oy = h * 0.80f;
            float aw = w * 0.48f;
            float ah = h * 0.56f;
            c.DrawArrow(dc, ox, oy, ox + aw, oy, ink, 2.0f);
            c.DrawArrow(dc, ox, oy, ox, oy - ah, ink, 2.0f);
            dc.DrawText(gasMode ? "V (L)" : "V (cm^3)", ox + aw - 56.0f, oy + 20.0f, 68.0f, 18.0f, "Droid Sans Fallback", 12.0f, muted);
            dc.DrawText("m (g)", ox - 48.0f, oy - ah - 4.0f, 48.0f, 18.0f, "Droid Sans Fallback", 12.0f, muted);
            int ti = 0;
            while (ti <= 4)
            {
                float frac = (float)ti * 0.25f;
                float tx = ox + aw * 0.9f * frac;
                float ty = oy - ah * 0.9f * frac;
                dc.DrawLine(tx, oy - 3.0f, tx, oy + 4.0f, ink, 1.2f);
                dc.DrawText("" + (ti * 5), tx - 8.0f, oy + 6.0f, 28.0f, 15.0f, "Droid Sans Fallback", 10.5f, muted);
                dc.DrawLine(ox - 4.0f, ty, ox + 3.0f, ty, ink, 1.2f);
                int mv = (int)(178.0f * frac + 0.5f);
                dc.DrawText("" + mv, ox - 36.0f, ty - 7.0f, 30.0f, 15.0f, "Droid Sans Fallback", 10.5f, muted);
                ti = ti + 1;
            }
            dc.DrawText(gasMode ? "气体 V 固定，点竖直下落!" : "实心铜斜率 k = 8.90 g/cm^3", ox + aw * 0.34f, oy - ah * 0.94f, 190.0f, 18.0f, "Droid Sans Fallback", 12.0f, gasMode ? amber : cyan);
            dc.DrawLine(ox, oy, ox + aw * 0.9f, oy - ah * 0.9f, cyan, 2.4f);
            int k = 1;
            while (k <= 8)
            {
                if (k == 1 || k == 2 || k == 4 || k == 8)
                {
                    float f = 1.0f / (float)k;
                    float px = ox + aw * 0.9f * (gasMode ? 0.5f : f);
                    float py = oy - ah * 0.9f * f;
                    dc.FillEllipse(px, py, k == denom ? 9.0f : 5.5f, k == denom ? 9.0f : 5.5f, k == denom ? amber : cyan);
                }
                k = k * 2;
            }
            if (showHollow && !gasMode)
            {
                // Exact hollow copper sphere coordinate: V_total = 15 cm^3 (15/20 = 0.75), m = 89 g (89/178 = 0.50)
                float hx = ox + aw * 0.9f * 0.75f;
                float hy = oy - ah * 0.9f * 0.50f;
                dc.DrawLine(ox, oy, hx, hy, ParseUtil.ParseColor("#99FF6B6B"), 1.6f);
                dc.FillEllipse(hx, hy, 8.0f, 8.0f, red);
                dc.DrawText("空心球 (15, 89)", hx - 48.0f, hy + 12.0f, 120.0f, 16.0f, "Droid Sans Fallback", 11.0f, red);
            }
            return;
        }

        if (subMode == 2)
        {
            // 6.3 Density measurement order error + brine residual-liquid comparison
            bool dipFirst = toggleA;
            bool brineMode = toggleB;
            if (brineMode)
            {
                float residG = 2.4f;
                float mTotal = 55.0f;
                float vPoured = (mTotal - residG) / 1.10f;
                float rhoWrong = mTotal / vPoured;
                c.DrawBackdrop(dc, w, h, "6.3 盐水测密度 · 杯壁残液误差与差值法消偏");
                float cx = w * 0.28f;
                float cy = h * 0.52f;
                dc.StrokeRoundedRect(cx - 52.0f, cy - 60.0f, 104.0f, 118.0f, 6.0f, 6.0f, steel, 2.2f);
                dc.FillRoundedRect(cx - 48.0f, cy + 40.0f, 96.0f, 16.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#8838BDF8"));
                dc.DrawText("杯壁残留 " + LabPresetsCatalog.Fmt1(residG) + " g 盐水", cx - 64.0f, cy + 68.0f, 160.0f, 20.0f, "Droid Sans Fallback", 12.5f, amber);
                float bx = w * 0.52f;
                dc.FillRoundedRect(bx, 82.0f, w - bx - 22.0f, h - 116.0f, 10.0f, 10.0f, panel);
                dc.DrawText("常见错误流程：先称空杯 → 装盐水 → 全倒入量筒", bx + 16.0f, 104.0f, w - bx - 52.0f, 22.0f, "Droid Sans Fallback", 13.0f, red);
                dc.DrawText("倒入量筒体积 V测 偏小 (" + LabPresetsCatalog.Fmt1(vPoured) + " cm^3)", bx + 16.0f, 138.0f, w - bx - 52.0f, 22.0f, "Droid Sans Fallback", 13.0f, ink);
                dc.DrawText("错算密度 ρ测 = " + LabPresetsCatalog.Fmt2(rhoWrong) + " g/cm^3 (真值 1.10 → 偏大!)", bx + 16.0f, 174.0f, w - bx - 52.0f, 24.0f, "Droid Sans Fallback", 14.0f, amber);
                dc.DrawText("✓ 满分差值法：先称总质量 m1 → 倒出一部分读 V → 再称剩重 m2，ρ = (m1-m2)/V 无残液误差！", bx + 16.0f, 218.0f, w - bx - 52.0f, 64.0f, "Droid Sans Fallback", 13.0f, teal);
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
            float cy = h * 0.50f;
            dc.FillRoundedRect(cx - 56.0f, cy - 42.0f, 112.0f, 84.0f, 22.0f, 22.0f, steel);
            if (dipFirst)
            {
                dc.StrokeRoundedRect(cx - 64.0f, cy - 50.0f, 128.0f, 100.0f, 26.0f, 26.0f, cyan, 5.0f);
                dc.DrawText("表面水膜 +" + LabPresetsCatalog.Fmt1(filmG) + " g", cx - 64.0f, cy + 62.0f, 160.0f, 20.0f, "Droid Sans Fallback", 13.0f, cyan);
            }
            if (bubbleV > 0.05f)
            {
                float bp = 14.0f + bubbleV * 2.0f + Math.Sinf(animClock * 4.0f) * 1.5f;
                dc.StrokeEllipse(cx + 50.0f, cy - 30.0f, bp, bp, amber, 2.0f);
                dc.DrawText("粘附气泡 +" + LabPresetsCatalog.Fmt1(bubbleV) + " cm^3", cx - 64.0f, cy + 86.0f, 170.0f, 20.0f, "Droid Sans Fallback", 13.0f, amber);
            }
            float bx = w * 0.54f;
            dc.FillRoundedRect(bx, 86.0f, w - bx - 24.0f, h - 120.0f, 10.0f, 10.0f, panel);
            dc.DrawText(dipFirst ? "流程：先排水后称重 (颠倒)" : "流程：先称重后排水 (标准)", bx + 18.0f, 110.0f, 280.0f, 22.0f, "Droid Sans Fallback", 14.0f, dipFirst ? red : teal);
            dc.DrawText("m_测 = " + LabPresetsCatalog.Fmt1(mMeas) + " g (真值 54.0 g)", bx + 18.0f, 152.0f, 260.0f, 22.0f, "Droid Sans Fallback", 14.0f, ink);
            dc.DrawText("V_测 = " + LabPresetsCatalog.Fmt1(vMeas) + " cm^3 (真值 20.0 cm^3)", bx + 18.0f, 186.0f, 280.0f, 22.0f, "Droid Sans Fallback", 14.0f, ink);
            dc.DrawText("ρ_测 = " + LabPresetsCatalog.Fmt2(rhoMeas) + " g/cm^3 (真值 2.70)", bx + 18.0f, 226.0f, 280.0f, 24.0f, "Droid Sans Fallback", 16.0f, Math.Absf(errPct) < 0.2f ? teal : amber);
            dc.DrawText("相对偏差：" + (errPct >= 0.0f ? "+" : "") + LabPresetsCatalog.Fmt1(errPct) + "%", bx + 18.0f, 264.0f, 240.0f, 22.0f, "Droid Sans Fallback", 15.0f, Math.Absf(errPct) < 0.2f ? teal : red);
            return;
        }

        // 6.4 Attributes matrix
        c.DrawBackdrop(dc, w, h, "6.4 物质的物理属性 · 工程选材对比矩阵");
        string[] rows = "导电/导热|弹性|硬度|磁性|透光性".Split("|");
        string[] best = "铜/铝 (导体/锅底)，塑料/木头 (绝缘/锅柄)|弹簧钢/橡胶 (缓冲/测力)|金刚石 (玻璃刀)，铅 (较软)|铁/钴/镍 (铁磁性)|玻璃/亚克力 (窗镜)".Split("|");
        int ri = 0;
        while (ri < rows.Length)
        {
            float ry = 76.0f + (float)ri * 56.0f;
            dc.FillRoundedRect(36.0f, ry, w - 72.0f, 46.0f, 8.0f, 8.0f, ri == modeTag ? ParseUtil.ParseColor("#FF19354D") : panel);
            if (ri == modeTag) { dc.StrokeRoundedRect(36.0f, ry, w - 72.0f, 46.0f, 8.0f, 8.0f, cyan, 1.5f); }
            dc.DrawText(rows[ri], 54.0f, ry + 13.0f, 140.0f, 20.0f, "Droid Sans Fallback", 14.0f, ri == modeTag ? amber : cyan);
            dc.DrawText(best[ri], 198.0f, ry + 13.0f, w - 250.0f, 20.0f, "Droid Sans Fallback", 13.5f, ink);
            ri = ri + 1;
        }
    }
}
