module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 8 (Force & Motion: Balance vs Pair, Galileo Track, Inertia Brake) animated vector renderer.
public class Ch8DynamicsRenderer
{
    public static void Render(DrawingContext dc, SpringLabCanvas c, float w, float h)
    {
        uint cyan = ParseUtil.ParseColor("#FF38D9F5");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint teal = ParseUtil.ParseColor("#FF4CDCC9");
        uint ink = ParseUtil.ParseColor("#FFE8F4FC");
        uint red = ParseUtil.ParseColor("#FFFF6B6B");
        uint steel = ParseUtil.ParseColor("#FF7A95AC");
        uint panel = ParseUtil.ParseColor("#FF142434");

        if (c.SubMode == 0)
        {
            // 8.1 Balance vs interaction (+ ToggleB lightweight cardboard cut check)
            bool tableOn = !c.ToggleA;
            float gVal = 2.0f * c.Gravity;
            c.DrawBackdrop(dc, w, h, c.ToggleB ? "8.1 轻质硬纸片 · 剪断验证同体条件" : "8.1 受力对象分离器 · 平衡力 vs 相互作用力");
            float cx = w * 0.44f;
            float by = h * 0.50f;
            if (c.ToggleB)
            {
                bool cut = c.ToggleA;
                float pulse = Math.Absf(Math.Sinf(c.AnimClock * 3.0f)) * 10.0f;
                float gap = cut ? (38.0f + pulse) : 0.0f;
                dc.FillRoundedRect(cx - 56.0f - gap, by - 22.0f, 54.0f, 44.0f, 4.0f, 4.0f, panel);
                dc.FillRoundedRect(cx + 2.0f + gap, by - 22.0f, 54.0f, 44.0f, 4.0f, 4.0f, panel);
                dc.StrokeRoundedRect(cx - 56.0f - gap, by - 22.0f, 54.0f, 44.0f, 4.0f, 4.0f, cyan, 1.6f);
                dc.StrokeRoundedRect(cx + 2.0f + gap, by - 22.0f, 54.0f, 44.0f, 4.0f, 4.0f, amber, 1.6f);
                c.DrawArrow(dc, cx - 56.0f - gap, by, cx - 130.0f - gap, by, cyan, 3.4f);
                c.DrawArrow(dc, cx + 56.0f + gap, by, cx + 130.0f + gap, by, amber, 3.4f);
                dc.DrawText(cut ? "纸片已剪断：两半瞬间飞向两侧（不在同一物体上，失衡）！" : "完整轻纸片：等大、反向、共线、同体 → 静止平衡", 56.0f, 96.0f, 490.0f, 24.0f, "Droid Sans Fallback", 14.5f, cut ? red : teal);
                return;
            }
            float fallOff = tableOn ? 0.0f : (Math.Absf(Math.Sinf(c.AnimClock * 2.8f)) * 16.0f);
            if (tableOn) { dc.FillRoundedRect(cx - 140.0f, by + 32.0f, 280.0f, 18.0f, 4.0f, 4.0f, steel); }
            dc.FillRoundedRect(cx - 56.0f, by - 26.0f + fallOff, 112.0f, 58.0f, 6.0f, 6.0f, panel);
            dc.StrokeRoundedRect(cx - 56.0f, by - 26.0f + fallOff, 112.0f, 58.0f, 6.0f, 6.0f, ink, 1.4f);
            dc.DrawText("书本 (2 kg)", cx - 34.0f, by - 8.0f + fallOff, 80.0f, 20.0f, "Droid Sans Fallback", 13.0f, ink);
            c.DrawArrow(dc, cx, by + 4.0f + fallOff, cx, by + 95.0f + fallOff, amber, 3.6f); // Gravity always exists!
            if (tableOn)
            {
                c.DrawArrow(dc, cx, by - 26.0f, cx, by - 105.0f, cyan, 3.6f);
                c.DrawArrow(dc, cx + 82.0f, by + 32.0f, cx + 82.0f, by + 100.0f, teal, 3.0f);
                dc.DrawText("支持力 N = " + LabPresetsCatalog.Fmt1(gVal) + " N (作用于书)", cx + 22.0f, by - 96.0f, 240.0f, 20.0f, "Droid Sans Fallback", 13.0f, cyan);
                dc.DrawText("对桌压力 = " + LabPresetsCatalog.Fmt1(gVal) + " N (作用于桌)", cx + 98.0f, by + 62.0f, 240.0f, 20.0f, "Droid Sans Fallback", 13.0f, teal);
            }
            else
            {
                dc.DrawText("已撤除桌面：支持力与对桌压力同步消失，重力仍在！", 80.0f, 96.0f, 460.0f, 24.0f, "Droid Sans Fallback", 15.0f, red);
            }
            dc.DrawText("重力 G = " + LabPresetsCatalog.Fmt1(gVal) + " N (始终作用于书)", cx - 220.0f, by + 76.0f, 220.0f, 20.0f, "Droid Sans Fallback", 13.0f, amber);
            return;
        }
        if (c.SubMode == 1)
        {
            // 8.2 Galileo frictionless track with live continuous gliding animation when μ = 0
            float mu = c.ModeTag == 0 ? 0.4f : (c.ModeTag == 1 ? 0.1f : (c.ModeTag == 2 ? 0.02f : 0.0f));
            string surf = c.ModeTag == 0 ? "毛巾 (μ=0.40)" : (c.ModeTag == 1 ? "棉布 (μ=0.10)" : (c.ModeTag == 2 ? "光滑木板 (μ=0.02)" : "理想无摩擦 (μ=0.00)"));
            float v0 = Math.Clampf(c.ParamA, 2.0f, 8.0f);
            float dist = mu > 0.001f ? (v0 * v0) / (2.0f * mu * c.Gravity) : 999.0f;
            c.DrawBackdrop(dc, w, h, "8.2 伽利略轨道 · 牛顿第一定律外推");
            dc.DrawText("轨道材质：" + surf, 56.0f, 82.0f, 300.0f, 22.0f, "Droid Sans Fallback", 15.0f, mu < 0.001f ? teal : cyan);
            dc.DrawText(mu < 0.001f ? "滑行距离：∞（恒速 " + LabPresetsCatalog.Fmt1(v0) + " m/s 匀速直线运动）" : "停下距离 s = " + LabPresetsCatalog.Fmt1(dist) + " m", 56.0f, 114.0f, 420.0f, 22.0f, "Droid Sans Fallback", 15.0f, amber);
            float ty = h * 0.66f;
            dc.DrawLine(56.0f, ty, w - 56.0f, ty, mu < 0.001f ? teal : steel, 5.0f);
            float normDist = Math.Clampf(dist / 40.0f, 0.08f, 0.85f);
            if (mu < 0.001f)
            {
                float gPh = c.AnimClock * (0.20f + v0 * 0.05f);
                normDist = gPh - (float)((int)gPh);
            }
            float cx = 76.0f + normDist * (w - 200.0f);
            dc.FillRoundedRect(cx - 28.0f, ty - 34.0f, 56.0f, 28.0f, 6.0f, 6.0f, cyan);
            c.DrawArrow(dc, cx + 28.0f, ty - 20.0f, cx + 28.0f + v0 * 10.0f, ty - 20.0f, amber, 3.0f);
            return;
        }
        // 8.3 Inertia equal braking force
        float m1 = Math.Clampf(c.ParamA, 0.5f, 5.0f);
        float v1 = Math.Clampf(c.ParamB, 2.0f, 10.0f);
        float brake = 10.0f;
        float a1 = brake / m1;
        float aRef = brake / 1.0f;
        c.DrawBackdrop(dc, w, h, "8.3 同制动力双控台 · 惯性只由质量决定");
        dc.DrawText("固定制动力 F = 10 N · 参考车 m = 1.0 kg，减速度 |a| = " + LabPresetsCatalog.Fmt2(aRef) + " m/s^2", 56.0f, 84.0f, 540.0f, 22.0f, "Droid Sans Fallback", 14.0f, teal);
        dc.DrawText("测试车 m = " + LabPresetsCatalog.Fmt1(m1) + " kg · 初速 " + LabPresetsCatalog.Fmt1(v1) + " m/s · 减速度 |a| = " + LabPresetsCatalog.Fmt2(a1) + " m/s^2", 56.0f, 118.0f, 540.0f, 22.0f, "Droid Sans Fallback", 14.0f, amber);
        float maxW = w - 180.0f;
        dc.FillRoundedRect(120.0f, 178.0f, Math.Clampf(aRef / 20.0f, 0.05f, 1.0f) * maxW, 34.0f, 6.0f, 6.0f, teal);
        dc.DrawText("参考车 |a|", 42.0f, 186.0f, 80.0f, 20.0f, "Droid Sans Fallback", 12.5f, ink);
        dc.FillRoundedRect(120.0f, 232.0f, Math.Clampf(a1 / 20.0f, 0.05f, 1.0f) * maxW, 34.0f, 6.0f, 6.0f, amber);
        dc.DrawText("测试车 |a|", 42.0f, 240.0f, 80.0f, 20.0f, "Droid Sans Fallback", 12.5f, ink);
        dc.DrawText("结论：改变初速度不影响减速度；只有改变质量才改变惯性大小。", 56.0f, 300.0f, 520.0f, 22.0f, "Droid Sans Fallback", 13.5f, cyan);
    }
}
