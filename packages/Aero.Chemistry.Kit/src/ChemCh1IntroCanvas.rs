module Aero.Chemistry.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 1 (开启化学之门, Stage 1): 1.1 Showcase, 1.2 Change vs Property, 1.3 Graduated Cylinder Parallax & Lamp Safety.
public class ChemCh1IntroRenderer
{
    public static void Render(DrawingContext dc, ChemLabCanvas c, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint teal = ParseUtil.ParseColor("#FF3FE0C0");
        uint red = ParseUtil.ParseColor("#FFEF6D6D");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");
        uint muted = ParseUtil.ParseColor("#FF95AFC6");

        if (c.SubMode == 2)
        {
            // 1.3 Graduated cylinder parallax using exact tan(angle) matching C++ engine
            c.DrawBackdrop(dc, w, h, "1.3 量筒凹液面俯仰视几何误差与酒精灯安全台");
            float angleDeg = Math.Clampf(c.ParamA, -30.0f, 30.0f);
            float targetMl = Math.Clampf(c.ParamB > 5.0f ? c.ParamB : 50.0f, 10.0f, 90.0f);
            bool measureMode = c.ToggleA;
            float rad = angleDeg * 0.0174533f;
            float cosR = Math.Cosf(rad);
            float tanR = Math.Sinf(rad) / (cosR > 0.2f ? cosR : 0.2f);
            float delta = 6.5f * tanR;
            float realMl = measureMode ? Math.Clampf(targetMl - delta, 0.0f, 100.0f) : targetMl;
            float readMl = measureMode ? targetMl : Math.Clampf(targetMl + delta, 0.0f, 100.0f);

            float cx = w * 0.34f;
            float botY = h - 86.0f;
            float topY = 86.0f;
            float span = botY - topY;

            // Base & Glass graduated cylinder
            dc.FillRoundedRect(cx - 58.0f, botY, 116.0f, 10.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FF2A455E"));
            dc.StrokeRoundedRect(cx - 46.0f, topY, 92.0f, span, 8.0f, 8.0f, cyan, 2.0f);
            float liqH = span * (realMl / 100.0f);
            float meniscusY = botY - liqH;
            dc.FillRoundedRect(cx - 42.0f, meniscusY, 84.0f, liqH, 4.0f, 4.0f, ParseUtil.ParseColor("#6638E2FF"));
            // Animated subtle concave meniscus curve
            float wave = Math.Sinf(c.AnimClock * 2.4f) * 1.2f;
            dc.DrawLine(cx - 42.0f, meniscusY - 4.0f, cx, meniscusY + 2.0f + wave, cyan, 2.0f);
            dc.DrawLine(cx, meniscusY + 2.0f + wave, cx + 42.0f, meniscusY - 4.0f, cyan, 2.0f);
            // Graduated tick marks 10..90 mL with labels
            int tick = 10;
            while (tick <= 90)
            {
                float ty = botY - span * ((float)tick / 100.0f);
                bool major = (tick % 20 == 0);
                dc.DrawLine(cx + (major ? 16.0f : 26.0f), ty, cx + 44.0f, ty, major ? ink : muted, major ? 1.5f : 1.0f);
                if (major) { dc.DrawText("" + tick, cx + 50.0f, ty - 7.0f, 28.0f, 14.0f, "Consolas", 9.5f, muted); }
                tick = tick + 10;
            }

            // Virtual eye & animated sight ray cutting meniscus bottom
            float eyeX = cx - 144.0f;
            float eyeY = Math.Clampf(meniscusY - angleDeg * 2.1f, topY + 6.0f, botY - 6.0f);
            float hitY = botY - span * (readMl / 100.0f);
            dc.StrokeEllipse(eyeX, eyeY, 15.0f, 9.0f, amber, 1.8f);
            dc.FillEllipse(eyeX + 4.0f, eyeY, 5.0f, 5.0f, cyan);
            bool level = Math.Absf(angleDeg) < 1.0f;
            dc.DrawLine(eyeX + 15.0f, eyeY, cx + 46.0f, hitY, level ? teal : red, 2.0f);
            dc.FillEllipse(cx + 46.0f, hitY, 4.5f, 4.5f, level ? teal : red);

            // Right telemetry readout card + animated alcohol lamp safety inset
            float rx = w * 0.56f;
            float rw = w * 0.40f;
            dc.FillRoundedRect(rx, 86.0f, rw, 156.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102234"));
            dc.StrokeRoundedRect(rx, 86.0f, rw, 156.0f, 10.0f, 10.0f, cyan, 1.1f);
            dc.DrawText(measureMode ? "模式：定体积量取 (目标 " + ChemCoreClient.Fmt1(targetMl) + " mL)" : "模式：读固定液柱", rx + 12.0f, 96.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 12.0f, cyan);
            dc.DrawText("视线倾角：" + ChemCoreClient.Fmt1(angleDeg) + "°" + (angleDeg > 1.0f ? "（俯视）" : (angleDeg < -1.0f ? "（仰视）" : "（平视）")), rx + 12.0f, 124.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 12.0f, amber);
            dc.DrawText("视线读数 V_读 = " + ChemCoreClient.Fmt1(readMl) + " mL", rx + 12.0f, 152.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 13.0f, ink);
            dc.DrawText("真实体积 V_真 = " + ChemCoreClient.Fmt1(realMl) + " mL", rx + 12.0f, 180.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 13.0f, teal);
            dc.DrawText(level ? "平视无误差：V_读 = V_真 ✓" : (measureMode ? (angleDeg > 0.0f ? "俯视量取：真实体积偏小！" : "仰视量取：真实体积偏大！") : (angleDeg > 0.0f ? "俯视读数：读数偏大！" : "仰视读数：读数偏小！")), rx + 12.0f, 210.0f, rw - 24.0f, 20.0f, "Droid Sans Fallback", 11.2f, level ? teal : red);

            // Animated Alcohol Lamp Safety Box
            float ly = 252.0f;
            dc.FillRoundedRect(rx, ly, rw, 94.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102234"));
            dc.StrokeRoundedRect(rx, ly, rw, 94.0f, 10.0f, 10.0f, c.ToggleB ? red : teal, 1.3f);
            float fl = Math.Sinf(c.AnimClock * 8.0f) * 3.0f;
            dc.FillRoundedRect(rx + 26.0f, ly + 48.0f, 36.0f, 32.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#6638E2FF"));
            dc.StrokeRoundedRect(rx + 26.0f, ly + 48.0f, 36.0f, 32.0f, 8.0f, 8.0f, cyan, 1.3f);
            dc.FillEllipse(rx + 44.0f, ly + 32.0f + fl * 0.4f, c.ToggleB ? (14.0f + fl) : 7.0f, c.ToggleB ? 16.0f : 11.0f, c.ToggleB ? red : amber);
            dc.DrawText(c.ToggleB ? "警报！严禁嘴吹酒精灯\n易引发灯内回火爆炸！" : "酒精灯安全规范：\n灯帽盖灭 · 禁止互点 · 滴管悬空", rx + 78.0f, ly + 20.0f, rw - 90.0f, 58.0f, "Droid Sans Fallback", 11.2f, c.ToggleB ? red : teal);

            SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 1, "误差规律：读数“俯大仰小”  |  定体积量取“俯小仰大”", "", !c.ToggleB, c.ToggleB ? "触发安全警示" : "规范操作校验");
            return;
        }

        // 1.1 / 1.2 Animated Physical vs Chemical Change apparatus bench
        bool isChem = c.ToggleA || (c.ModeTag % 2 == 1);
        c.DrawBackdrop(dc, w, h, c.SubMode == 0 ? "1.1 认识化学科学 · 创造新物质与绿色化学" : "1.2 物理变化 vs 化学变化本质对照台");

        float bx = 34.0f;
        float by = 88.0f;
        float bw = w * 0.48f;
        float bh = 250.0f;
        dc.FillRoundedRect(bx, by, bw, bh, 12.0f, 12.0f, ParseUtil.ParseColor("#FF102234"));
        dc.StrokeRoundedRect(bx, by, bw, bh, 12.0f, 12.0f, isChem ? amber : cyan, 1.5f);
        dc.DrawText(isChem ? "化学变化台：加热绿色碱式碳酸铜" : "物理变化台：加热沸腾的水", bx + 14.0f, by + 12.0f, bw - 28.0f, 22.0f, "Droid Sans Fallback", 13.0f, isChem ? amber : cyan);

        float acx = bx + bw * 0.48f;
        float acy = by + 132.0f;
        float flick = Math.Sinf(c.AnimClock * 7.5f) * 3.0f;
        // Flame underneath
        dc.FillEllipse(acx, acy + 56.0f + flick * 0.3f, 10.0f, 15.0f + flick * 0.4f, amber);
        dc.FillEllipse(acx, acy + 60.0f, 5.0f, 8.0f, cyan);

        if (!isChem)
        {
            // Boiling beaker with animated rising steam bubbles
            dc.StrokeRoundedRect(acx - 46.0f, acy - 36.0f, 92.0f, 76.0f, 6.0f, 6.0f, cyan, 2.0f);
            dc.FillRoundedRect(acx - 42.0f, acy - 6.0f, 84.0f, 42.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#6638E2FF"));
            int b = 0;
            while (b < 5)
            {
                float phase = ChemCoreClient.Wrap(c.AnimClock * 42.0f + (float)b * 17.0f, 64.0f);
                float bpx = acx - 28.0f + (float)b * 14.0f + Math.Sinf(c.AnimClock * 3.0f + (float)b) * 3.0f;
                float bpy = acy + 30.0f - phase;
                dc.StrokeEllipse(bpx, bpy, 4.0f, 4.0f, bpy < acy - 6.0f ? muted : ink, 1.2f);
                b = b + 1;
            }
        }
        else
        {
            // Heating green powder turning black + tube into cloudy limewater
            dc.StrokeRoundedRect(acx - 66.0f, acy - 16.0f, 96.0f, 34.0f, 10.0f, 10.0f, ink, 1.8f);
            float t = 0.5f + 0.5f * Math.Sinf(c.AnimClock * 1.4f);
            dc.FillRoundedRect(acx - 56.0f, acy + 2.0f, 38.0f, 12.0f, 4.0f, 4.0f, t > 0.5f ? ParseUtil.ParseColor("#FF2A323A") : teal);
            dc.DrawLine(acx + 30.0f, acy, acx + 76.0f, acy, muted, 3.0f);
            dc.DrawLine(acx + 76.0f, acy, acx + 76.0f, acy + 42.0f, muted, 3.0f);
            // Limewater test tube turning cloudy white with bubbles
            dc.StrokeRoundedRect(acx + 58.0f, acy + 6.0f, 36.0f, 54.0f, 6.0f, 6.0f, cyan, 1.5f);
            dc.FillRoundedRect(acx + 61.0f, acy + 24.0f, 30.0f, 33.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#88EAF6FF"));
            float bubY = acy + 46.0f - ChemCoreClient.Wrap(c.AnimClock * 26.0f, 24.0f);
            dc.FillEllipse(acx + 76.0f, bubY, 3.5f, 3.5f, ink);
        }

        dc.DrawText(isChem ? "变黑(CuO)+水珠(H2O)+浑浊(CO2) → 生成新物质！" : "仅液态水变为水蒸气，冷却复原 → 无新物质！", bx + 14.0f, by + bh - 34.0f, bw - 28.0f, 24.0f, "Droid Sans Fallback", 11.8f, isChem ? teal : ink);

        float rx2 = bx + bw + 14.0f;
        float rw2 = w - rx2 - 20.0f;
        dc.FillRoundedRect(rx2, by, rw2, 138.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF102234"));
        dc.StrokeRoundedRect(rx2, by, rw2, 138.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FF335577"), 1.1f);
        dc.DrawText("核心辨析标尺", rx2 + 12.0f, by + 12.0f, rw2 - 24.0f, 20.0f, "Droid Sans Fallback", 12.5f, amber);
        dc.DrawText("• 变化本质：有无新物质生成\n• 发光/放热/冒泡/变色只是伴随现象\n• 性质=“能/易/可”(能力)\n• 变化=“正在发生”(过程)", rx2 + 12.0f, by + 40.0f, rw2 - 24.0f, 88.0f, "Droid Sans Fallback", 11.5f, ink);
        MicroLensOverlay.Render(dc, rx2, by + 148.0f, rw2, 102.0f, 1, false, "locked", c.AnimClock, "");
        SymbolicBar.Render(dc, 14.0f, h - 50.0f, w - 28.0f, 38.0f, 1, isChem ? "碱式碳酸铜 —加热→ 氧化铜 + 水 + 二氧化碳" : "水(液) —加热→ 水蒸气(气)（无新物质）", "", true, "Stage 1 仅展示文字表达式");
    }
}
