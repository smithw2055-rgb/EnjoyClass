module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 8 (Force & Motion: Balance vs Pair, Galileo Ramp Track, Inertia Dual-Lane Braking Race) animated renderer.
public class Ch8DynamicsRenderer
{
    public static void Render(DrawingContext dc, SpringLabCanvas c, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint amber = ParseUtil.ParseColor("#FFD97706");
        uint teal = ParseUtil.ParseColor("#FF0F8B6C");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        uint muted = ParseUtil.ParseColor("#FF5C6670");
        uint red = ParseUtil.ParseColor("#FFC84632");
        uint steel = ParseUtil.ParseColor("#FF6B7B8C");
        uint panel = ParseUtil.ParseColor("#FFF9F6F0");

        if (c.SubMode == 0)
        {
            // 8.1 Balance vs interaction (+ ToggleB lightweight cardboard cut check with pulley strings!)
            bool tableOn = !c.ToggleA;
            float gVal = 2.0f * c.Gravity;
            c.DrawBackdrop(dc, w, h, c.ToggleB ? "8.1 轻质硬纸片 · 剪断验证同体条件" : "8.1 受力对象分离器 · 平衡力 vs 相互作用力");
            float cx = w * 0.44f;
            float by = h * 0.50f;
            if (c.ToggleB)
            {
                bool cut = c.ToggleA;
                float pulse = Math.Absf(Math.Sinf(c.AnimClock * 3.0f)) * 12.0f;
                float gap = cut ? (38.0f + pulse) : 0.0f;
                // Left & right fixed pulleys
                dc.StrokeEllipse(cx - 178.0f, by, 14.0f, 14.0f, steel, 2.2f);
                dc.StrokeEllipse(cx + 178.0f, by, 14.0f, 14.0f, steel, 2.2f);
                dc.DrawLine(cx - 192.0f, by, cx - 192.0f, by + 62.0f, muted, 1.8f);
                dc.DrawLine(cx + 192.0f, by, cx + 192.0f, by + 62.0f, muted, 1.8f);
                dc.FillRoundedRect(cx - 204.0f, by + 62.0f, 24.0f, 24.0f, 3.0f, 3.0f, cyan);
                dc.FillRoundedRect(cx + 180.0f, by + 62.0f, 24.0f, 24.0f, 3.0f, 3.0f, amber);

                dc.FillRoundedRect(cx - 56.0f - gap, by - 22.0f, 54.0f, 44.0f, 4.0f, 4.0f, panel);
                dc.FillRoundedRect(cx + 2.0f + gap, by - 22.0f, 54.0f, 44.0f, 4.0f, 4.0f, panel);
                dc.StrokeRoundedRect(cx - 56.0f - gap, by - 22.0f, 54.0f, 44.0f, 4.0f, 4.0f, cyan, 1.6f);
                dc.StrokeRoundedRect(cx + 2.0f + gap, by - 22.0f, 54.0f, 44.0f, 4.0f, 4.0f, amber, 1.6f);
                c.DrawArrow(dc, cx - 56.0f - gap, by, cx - 156.0f, by, cyan, 3.2f);
                c.DrawArrow(dc, cx + 56.0f + gap, by, cx + 156.0f, by, amber, 3.2f);
                if (cut)
                {
                    dc.DrawLine(cx - 8.0f, by - 36.0f, cx + 8.0f, by + 36.0f, red, 2.0f);
                    dc.DrawLine(cx + 8.0f, by - 36.0f, cx - 8.0f, by + 36.0f, red, 2.0f);
                }
                dc.DrawText(cut ? "纸片已剪断：两半瞬间飞向两侧（不在同一物体上，失衡）！" : "完整轻纸片：等大、反向、共线、同体 → 静止平衡", 48.0f, 84.0f, w - 96.0f, 24.0f, "Droid Sans Fallback", 14.5f, cut ? red : teal);
                return;
            }
            float fallOff = tableOn ? 0.0f : (Math.Absf(Math.Sinf(c.AnimClock * 2.8f)) * 18.0f);
            if (tableOn) { dc.FillRoundedRect(cx - 140.0f, by + 32.0f, 280.0f, 18.0f, 4.0f, 4.0f, steel); }
            dc.FillRoundedRect(cx - 56.0f, by - 26.0f + fallOff, 112.0f, 58.0f, 6.0f, 6.0f, panel);
            dc.StrokeRoundedRect(cx - 56.0f, by - 26.0f + fallOff, 112.0f, 58.0f, 6.0f, 6.0f, ink, 1.4f);
            dc.DrawText("书本 (2 kg)", cx - 34.0f, by - 8.0f + fallOff, 80.0f, 20.0f, "Droid Sans Fallback", 13.0f, ink);
            dc.FillEllipse(cx, by + 4.0f + fallOff, 4.5f, 4.5f, amber);
            c.DrawArrow(dc, cx, by + 4.0f + fallOff, cx, by + 95.0f + fallOff, amber, 3.6f); // Gravity always exists!
            if (tableOn)
            {
                dc.FillEllipse(cx, by - 26.0f, 4.5f, 4.5f, cyan);
                dc.FillEllipse(cx + 82.0f, by + 32.0f, 4.5f, 4.5f, teal);
                c.DrawArrow(dc, cx, by - 26.0f, cx, by - 105.0f, cyan, 3.6f);
                c.DrawArrow(dc, cx + 82.0f, by + 32.0f, cx + 82.0f, by + 100.0f, teal, 3.0f);
                dc.DrawText("支持力 N = " + LabPresetsCatalog.Fmt1(gVal) + " N (作用于书)", cx + 22.0f, by - 96.0f, 240.0f, 20.0f, "Droid Sans Fallback", 13.0f, cyan);
                dc.DrawText("对桌压力 = " + LabPresetsCatalog.Fmt1(gVal) + " N (作用于桌)", cx + 98.0f, by + 62.0f, 240.0f, 20.0f, "Droid Sans Fallback", 13.0f, teal);
            }
            else
            {
                dc.DrawText("已撤除桌面：支持力与对桌压力同步消失，重力仍在！", 60.0f, 84.0f, w - 120.0f, 24.0f, "Droid Sans Fallback", 15.0f, red);
            }
            dc.DrawText("重力 G = " + LabPresetsCatalog.Fmt1(gVal) + " N (始终作用于书)", cx - 220.0f, by + 76.0f, 220.0f, 20.0f, "Droid Sans Fallback", 13.0f, amber);
            return;
        }

        if (c.SubMode == 1)
        {
            // 8.2 Galileo inclined-ramp release + non-saturating track scale + animated deceleration / endless μ=0 glide!
            float mu = c.ModeTag == 0 ? 0.4f : (c.ModeTag == 1 ? 0.1f : (c.ModeTag == 2 ? 0.02f : 0.0f));
            string surf = c.ModeTag == 0 ? "毛巾 (μ=0.40)" : (c.ModeTag == 1 ? "棉布 (μ=0.10)" : (c.ModeTag == 2 ? "光滑木板 (μ=0.02)" : "理想无摩擦 (μ=0.00)"));
            float v0 = Math.Clampf(c.ParamA, 2.0f, 8.0f);
            float dist = mu > 0.001f ? (v0 * v0) / (2.0f * mu * c.Gravity) : 999.0f;
            c.DrawBackdrop(dc, w, h, "8.2 伽利略斜面轨道 · 牛顿第一定律科学外推");

            dc.DrawText("轨道材质：" + surf + "   |   底端初速 v0 = " + LabPresetsCatalog.Fmt1(v0) + " m/s", 52.0f, 76.0f, w - 104.0f, 22.0f, "Droid Sans Fallback", 14.5f, mu < 0.001f ? teal : cyan);
            dc.DrawText(mu < 0.001f ? "滑行距离：∞（阻力归零，以 " + LabPresetsCatalog.Fmt1(v0) + " m/s 匀速直线永动）" : "水平滑行停下距离 s = v0² / (2μg) = " + LabPresetsCatalog.Fmt1(dist) + " m",
                52.0f, 108.0f, w - 104.0f, 22.0f, "Droid Sans Fallback", 14.5f, amber);

            float ty = h * 0.68f;
            float rampLeftX = 48.0f;
            float rampFootX = 148.0f;
            float trackEndX = w - 48.0f;
            float trackSpan = trackEndX - rampFootX - 40.0f;

            // Left inclined release ramp (same height h -> same v0 control variable!)
            dc.DrawLine(rampLeftX, ty - 68.0f, rampFootX, ty, steel, 5.0f);
            dc.DrawLine(rampLeftX, ty - 68.0f, rampLeftX, ty, muted, 1.5f);
            dc.DrawText("同高度释放", rampLeftX - 4.0f, ty - 88.0f, 76.0f, 16.0f, "Droid Sans Fallback", 10.5f, muted);

            // Horizontal track colored by surface roughness
            uint trackCol = c.ModeTag == 0 ? ParseUtil.ParseColor("#FFB87333") : (c.ModeTag == 1 ? ParseUtil.ParseColor("#FF6A8CA6") : (c.ModeTag == 2 ? steel : teal));
            dc.DrawLine(rampFootX, ty, trackEndX, ty, trackCol, 5.5f);

            // Non-saturating sqrt visual scale so changing v0 or μ ALWAYS visibly shifts stopping mark!
            float stopNorm = Math.Clampf(Math.Sqrtf(dist) / 14.0f, 0.10f, 0.90f);
            float cartX = rampFootX;
            float curV = v0;
            if (mu < 0.001f)
            {
                float gPh = c.AnimClock * (0.20f + v0 * 0.045f);
                float gf = gPh - (float)((int)gPh);
                cartX = rampFootX + 20.0f + gf * trackSpan;
            }
            else
            {
                // Live cyclic deceleration glide: 0..0.72 decelerating to stopNorm, 0.72..1.0 resting at stop flag
                float cyc = c.AnimClock * 0.36f;
                float u = cyc - (float)((int)cyc);
                float fMove = u < 0.72f ? (u / 0.72f) : 1.0f;
                float easeOut = 1.0f - (1.0f - fMove) * (1.0f - fMove);
                cartX = rampFootX + 18.0f + easeOut * (stopNorm * trackSpan);
                curV = v0 * (1.0f - fMove);
                float stopX = rampFootX + 18.0f + stopNorm * trackSpan;
                dc.DrawLine(stopX, ty - 44.0f, stopX, ty, amber, 1.6f);
                dc.DrawText("停靠点 " + LabPresetsCatalog.Fmt1(dist) + "m", stopX - 34.0f, ty - 62.0f, 100.0f, 16.0f, "Droid Sans Fallback", 10.5f, amber);
            }

            // Lifelike wheeled cart
            dc.FillRoundedRect(cartX - 24.0f, ty - 28.0f, 48.0f, 20.0f, 5.0f, 5.0f, cyan);
            dc.FillEllipse(cartX - 13.0f, ty - 6.0f, 5.5f, 5.5f, ink);
            dc.FillEllipse(cartX + 13.0f, ty - 6.0f, 5.5f, 5.5f, ink);
            if (curV > 0.25f)
            {
                c.DrawArrow(dc, cartX + 26.0f, ty - 18.0f, cartX + 26.0f + curV * 8.5f, ty - 18.0f, mu < 0.001f ? teal : amber, 2.8f);
            }
            dc.DrawText("结论：阻力越小速度衰减越慢；若阻力为 0，无需推力也能永远匀速直线运动！", 52.0f, h - 62.0f, w - 104.0f, 20.0f, "Droid Sans Fallback", 12.2f, teal);
            return;
        }

        // 8.3 Inertia equal braking force: |a| bar comparison + live dual-lane braking track!
        float m1 = Math.Clampf(c.ParamA, 0.5f, 5.0f);
        float v1 = Math.Clampf(c.ParamB, 2.0f, 10.0f);
        float vRef = 4.0f;
        float brake = 10.0f;
        float a1 = brake / m1;
        float aRef = brake / 1.0f;
        float sRef = (vRef * vRef) / (2.0f * aRef);
        float s1 = (v1 * v1) / (2.0f * a1);
        c.DrawBackdrop(dc, w, h, "8.3 同制动力双控台 · 惯性只由质量决定 (与速度无关)");

        dc.DrawText("固定制动力 F = 10 N · 参考车 (1.0 kg, v0=4 m/s)：|a| = " + LabPresetsCatalog.Fmt2(aRef) + " m/s², 刹距 " + LabPresetsCatalog.Fmt1(sRef) + " m", 48.0f, 68.0f, w - 96.0f, 20.0f, "Droid Sans Fallback", 13.0f, teal);
        dc.DrawText("测试车 (" + LabPresetsCatalog.Fmt1(m1) + " kg, v0=" + LabPresetsCatalog.Fmt1(v1) + " m/s)：|a| = " + LabPresetsCatalog.Fmt2(a1) + " m/s², 刹距 " + LabPresetsCatalog.Fmt1(s1) + " m", 48.0f, 94.0f, w - 96.0f, 20.0f, "Droid Sans Fallback", 13.0f, amber);

        // Top: Deceleration |a| comparison bars (proving speed v1 does NOT change |a|!)
        float barX = 128.0f;
        float maxW = w - 196.0f;
        dc.FillRoundedRect(barX, 128.0f, Math.Clampf(aRef / 20.0f, 0.05f, 1.0f) * maxW, 22.0f, 5.0f, 5.0f, teal);
        dc.DrawText("参考车 |a|", 48.0f, 130.0f, 76.0f, 18.0f, "Droid Sans Fallback", 12.0f, ink);
        dc.FillRoundedRect(barX, 158.0f, Math.Clampf(a1 / 20.0f, 0.05f, 1.0f) * maxW, 22.0f, 5.0f, 5.0f, amber);
        dc.DrawText("测试车 |a|", 48.0f, 160.0f, 76.0f, 18.0f, "Droid Sans Fallback", 12.0f, ink);

        // Bottom: Live animated dual-lane braking race track!
        float lane1Y = h * 0.64f;
        float lane2Y = h * 0.78f;
        float startX = 68.0f;
        float laneW = w - 144.0f;
        dc.DrawLine(startX, lane1Y, startX + laneW, lane1Y, ParseUtil.ParseColor("#664CDCC9"), 2.4f);
        dc.DrawLine(startX, lane2Y, startX + laneW, lane2Y, ParseUtil.ParseColor("#66FFB65E"), 2.4f);

        float cycB = c.AnimClock * 0.34f;
        float uB = cycB - (float)((int)cycB);
        float tSim = uB * 3.5f;
        float tStopRef = vRef / aRef;
        float tStop1 = v1 / a1;
        float tr = tSim < tStopRef ? tSim : tStopRef;
        float t1 = tSim < tStop1 ? tSim : tStop1;
        float curSRef = vRef * tr - 0.5f * aRef * tr * tr;
        float curS1 = v1 * t1 - 0.5f * a1 * t1 * t1;
        float maxScaleS = 16.0f;
        float xRef = startX + Math.Clampf(curSRef / maxScaleS, 0.0f, 0.94f) * laneW;
        float x1 = startX + Math.Clampf(curS1 / maxScaleS, 0.0f, 0.94f) * laneW;

        // Reference car (teal)
        dc.FillRoundedRect(xRef - 18.0f, lane1Y - 22.0f, 36.0f, 16.0f, 4.0f, 4.0f, teal);
        dc.FillEllipse(xRef - 10.0f, lane1Y - 4.0f, 4.5f, 4.5f, ink);
        dc.FillEllipse(xRef + 10.0f, lane1Y - 4.0f, 4.5f, 4.5f, ink);
        // Test car (amber, width scales slightly with mass m1)
        float cw1 = 30.0f + m1 * 7.0f;
        dc.FillRoundedRect(x1 - cw1 * 0.5f, lane2Y - 24.0f, cw1, 18.0f, 4.0f, 4.0f, amber);
        dc.FillEllipse(x1 - cw1 * 0.3f, lane2Y - 4.0f, 4.5f, 4.5f, ink);
        dc.FillEllipse(x1 + cw1 * 0.3f, lane2Y - 4.0f, 4.5f, 4.5f, ink);

        dc.DrawText("结论：调初速度只改刹车距离而不改减速度 |a|；只有改质量才改变惯性大小！", 48.0f, h - 62.0f, w - 96.0f, 20.0f, "Droid Sans Fallback", 12.2f, cyan);
    }
}
