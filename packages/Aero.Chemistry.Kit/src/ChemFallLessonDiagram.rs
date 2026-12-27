module Aero.Chemistry.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Animated vector chemistry diagram renderer for synchronized G9A (Ch1-5) & G9B (Ch6-9) lesson reader.
public class ChemFallLessonDiagram : CustomDrawElement
{
    public int TermMode { get; set; } = 0; // 0=G9A (0..15), 1=G9B (0..12)
    public int Section { get; set; } = 0;
    public int ActiveCase { get; set; } = 0; // 0..2
    private float _clock = 0.0f;

    public override string GetTypeName() { return "ChemFallLessonDiagram"; }

    public void StepAnim(float dt)
    {
        _clock = _clock + dt;
        if (_clock > 628.3185f) { _clock = _clock - 628.3185f; }
        InvalidateDraw();
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth;
        float h = this.ActualHeight;
        if (w < 100.0f || h < 80.0f) { return; }

        uint bg = ParseUtil.ParseColor("#FF0A1826");
        uint border = ParseUtil.ParseColor("#FF254561");
        uint cyan = ParseUtil.ParseColor("#FF38E2FF");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");
        uint violet = ParseUtil.ParseColor("#FFD4A8FF");
        uint teal = ParseUtil.ParseColor("#FF3FE0C0");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");
        uint red = ParseUtil.ParseColor("#FFEF6D6D");

        dc.FillRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, bg);
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, border, 1.0f);

        float cx = w * 0.50f;
        float cy = h * 0.56f;
        float pulse = Math.Sinf(_clock * 2.5f) * 4.0f;

        if (TermMode == 1)
        {
            ChemSpringLesson sp = ChemSpringLesson.At(Section);
            dc.DrawText("九下化学图解 · " + sp.Title, 14.0f, 10.0f, w - 28.0f, 20.0f, "Droid Sans Fallback", 12.5f, violet);
            if (Section <= 2)
            {
                // Ch6: Metal reactivity & priority displacement bars
                float bar1 = ActiveCase == 0 ? 110.0f : (ActiveCase == 1 ? 148.0f : 148.0f);
                float bar2 = ActiveCase == 0 ? 18.0f : (ActiveCase == 1 ? 92.0f : 140.0f);
                dc.FillRoundedRect(cx - 110.0f, cy - 36.0f, bar1, 18.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FFD8E6F2"));
                dc.DrawText("Ag 优先析出", cx - 104.0f, cy - 34.0f, 96.0f, 16.0f, "Droid Sans Fallback", 10.5f, ParseUtil.ParseColor("#FF081420"));
                dc.FillRoundedRect(cx - 110.0f, cy - 8.0f, bar2, 18.0f, 4.0f, 4.0f, amber);
                dc.DrawText("Cu 次之析出", cx - 104.0f, cy - 6.0f, 96.0f, 16.0f, "Droid Sans Fallback", 10.5f, ParseUtil.ParseColor("#FF081420"));
                dc.FillRoundedRect(cx - 110.0f, cy + 20.0f, ActiveCase == 2 ? 78.0f : 24.0f, 18.0f, 4.0f, 4.0f, teal);
                dc.DrawText("浅绿 Fe2+", cx - 104.0f, cy + 22.0f, 96.0f, 16.0f, "Droid Sans Fallback", 10.5f, ParseUtil.ParseColor("#FF081420"));
                dc.DrawText("金属规律：距越远越先置换；铁单质置换一律呈浅绿 +2 价", 14.0f, h - 24.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 11.0f, ink);
            }
            else if (Section <= 5)
            {
                // Ch7: Solubility curves KNO3 (steep up) / NaCl (flat) / Ca(OH)2 (very low & gently falling)
                dc.StrokeRoundedRect(cx - 118.0f, cy - 48.0f, 236.0f, 88.0f, 8.0f, 8.0f, border, 1.2f);
                dc.DrawLine(cx - 104.0f, cy + 20.0f, cx - 20.0f, cy + 2.0f, cyan, ActiveCase == 0 ? 3.0f : 1.6f);
                dc.DrawLine(cx - 20.0f, cy + 2.0f, cx + 104.0f, cy - 38.0f, cyan, ActiveCase == 0 ? 3.0f : 1.6f);
                dc.DrawLine(cx - 104.0f, cy + 4.0f, cx + 104.0f, cy + 1.0f, teal, ActiveCase == 1 ? 3.0f : 1.6f);
                dc.DrawLine(cx - 104.0f, cy + 32.0f, cx + 104.0f, cy + 36.0f, red, ActiveCase == 2 ? 3.0f : 1.6f);
                float curX = cx - 40.0f + pulse * 6.0f;
                dc.DrawLine(curX, cy - 42.0f, curX, cy + 36.0f, amber, 1.4f);
                dc.DrawText("溶解度：w_饱和 = S/(100+S)×100%，Ca(OH)2 远低于 KNO3 且升温反降", 14.0f, h - 24.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 11.0f, ink);
            }
            else if (Section <= 8)
            {
                // Ch8: Titration S-curve pH 13 -> 7 -> 2
                dc.StrokeRoundedRect(cx - 118.0f, cy - 48.0f, 236.0f, 88.0f, 8.0f, 8.0f, border, 1.2f);
                dc.DrawLine(cx - 104.0f, cy - 30.0f, cx - 10.0f, cy - 22.0f, red, 2.4f);
                dc.DrawLine(cx - 10.0f, cy - 22.0f, cx + 10.0f, cy + 22.0f, teal, 3.0f);
                dc.DrawLine(cx + 10.0f, cy + 22.0f, cx + 104.0f, cy + 30.0f, cyan, 2.4f);
                dc.FillEllipse(cx, cy + pulse * 0.3f, 6.0f, 6.0f, amber);
                dc.DrawText("酸碱盐：中和实质 H+ + OH- == H2O；复分解须有↓/↑/H2O", 14.0f, h - 24.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 11.0f, teal);
            }
            else
            {
                // Ch9: Energy / Organic vs Inorganic Carbon sorting cards
                dc.FillRoundedRect(cx - 118.0f, cy - 36.0f, 108.0f, 64.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FF122638"));
                dc.StrokeRoundedRect(cx - 118.0f, cy - 36.0f, 108.0f, 64.0f, 8.0f, 8.0f, teal, 1.5f);
                dc.DrawText("有机物\nCH4 / 塑料", cx - 112.0f, cy - 24.0f, 96.0f, 42.0f, "Droid Sans Fallback", 11.0f, teal, HorizontalAlignment.Center, VerticalAlignment.Center);
                dc.FillRoundedRect(cx + 10.0f, cy - 36.0f, 108.0f, 64.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FF1F1B38"));
                dc.StrokeRoundedRect(cx + 10.0f, cy - 36.0f, 108.0f, 64.0f, 8.0f, 8.0f, amber, 1.5f);
                dc.DrawText("无机含碳例外\nCO2 / CaCO3", cx + 16.0f, cy - 24.0f, 96.0f, 42.0f, "Droid Sans Fallback", 11.0f, amber, HorizontalAlignment.Center, VerticalAlignment.Center);
                dc.DrawText("化学与社会：氢能零碳、酸雨 pH<5.6、CO/CO2/碳酸盐属无机", 14.0f, h - 24.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 11.0f, ink);
            }
            return;
        }

        ChemFallLesson lesson = ChemFallLesson.At(Section);
        dc.DrawText("九上化学图解 · " + lesson.Title, 14.0f, 10.0f, w - 28.0f, 20.0f, "Droid Sans Fallback", 12.5f, violet);

        if (Section <= 2)
        {
            // Ch1: Graduated cylinder & meniscus parallax / change comparison
            dc.StrokeRoundedRect(cx - 34.0f, cy - 52.0f, 68.0f, 104.0f, 6.0f, 6.0f, cyan, 1.8f);
            dc.FillRoundedRect(cx - 31.0f, cy - 4.0f, 62.0f, 53.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#6638E2FF"));
            float eyeY = ActiveCase == 1 ? (cy - 34.0f) : (ActiveCase == 2 ? (cy + 22.0f) : (cy - 4.0f));
            dc.FillEllipse(cx - 95.0f, eyeY, 8.0f, 6.0f, amber);
            dc.DrawLine(cx - 86.0f, eyeY, cx + 34.0f, cy - 4.0f, amber, 1.5f);
            dc.DrawText(ActiveCase == 1 ? "俯视：读数偏大 / 量取偏小" : (ActiveCase == 2 ? "仰视：读数偏小 / 量取偏大" : "平视凹液面最低处：V_读 = V_真"), 14.0f, h - 24.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 11.0f, ink);
        }
        else if (Section <= 6)
        {
            // Ch2: Sealed jar + O2 pressure drop / Hofmann 2:1 tubes
            dc.StrokeRoundedRect(cx - 110.0f, cy - 48.0f, 88.0f, 96.0f, 8.0f, 8.0f, cyan, 1.8f);
            float fillH = Section == 3 ? (ActiveCase == 0 ? 22.0f : (ActiveCase == 1 ? 11.0f : 3.0f)) : 48.0f;
            dc.FillRoundedRect(cx - 107.0f, cy + 46.0f - fillH, 82.0f, fillH, 3.0f, 3.0f, ParseUtil.ParseColor("#7738E2FF"));
            dc.FillEllipse(cx - 66.0f, cy - 10.0f + pulse * 0.4f, 14.0f, 10.0f, Section == 5 && ActiveCase == 2 ? red : amber);
            // Right mini sensor bar
            dc.FillRoundedRect(cx + 12.0f, cy - 44.0f, 120.0f, 88.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FF122334"));
            dc.DrawLine(cx + 22.0f, cy + 28.0f, cx + 52.0f, cy - 22.0f, amber, 2.0f);
            dc.DrawLine(cx + 52.0f, cy - 22.0f, cx + 118.0f, ActiveCase == 2 ? (cy + 24.0f) : (cy + 8.0f), teal, 2.0f);
            dc.DrawText("传感实证：" + (Section == 6 ? "阴极 H2 : 阳极 O2 = 2 : 1" : "密闭压降 Δp 与速率/产量对比"), 14.0f, h - 24.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 11.0f, ink);
        }
        else if (Section <= 9)
        {
            // Ch3: Microscopic particle cluster & Bohr 2-8-1 rings
            dc.StrokeEllipse(cx, cy, 52.0f, 52.0f, ParseUtil.ParseColor("#66B26BFF"), 1.5f);
            dc.StrokeEllipse(cx, cy, 32.0f, 32.0f, ParseUtil.ParseColor("#AA38E2FF"), 1.5f);
            dc.FillEllipse(cx, cy, 13.0f, 13.0f, amber);
            dc.DrawText("+11", cx - 12.0f, cy - 8.0f, 24.0f, 16.0f, "Consolas", 10.5f, ParseUtil.ParseColor("#FF081420"), HorizontalAlignment.Center, VerticalAlignment.Center);
            float ex = cx + Math.Cosf(_clock * 1.8f) * 52.0f;
            float ey = cy + Math.Sinf(_clock * 1.8f) * 52.0f;
            dc.FillEllipse(ex, ey, 5.0f, 5.0f, cyan);
            dc.DrawText("微观解锁：质子数锁元素种类，化合价代数和严格等于 0", 14.0f, h - 24.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 11.0f, violet);
        }
        else if (Section <= 12)
        {
            // Ch4: Conservation balance beam & atom ledger
            float tilt = (Section == 11 && ActiveCase == 0) ? 10.0f : (ActiveCase == 1 ? 3.0f : 0.0f);
            dc.DrawLine(cx - 88.0f, cy - tilt, cx + 88.0f, cy + tilt, ink, 3.2f);
            dc.FillRoundedRect(cx - 10.0f, cy, 20.0f, 44.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FF607D94"));
            dc.FillRoundedRect(cx - 110.0f, cy - tilt + 10.0f, 44.0f, 12.0f, 3.0f, 3.0f, cyan);
            dc.FillRoundedRect(cx + 66.0f, cy + tilt + 10.0f, 44.0f, 12.0f, 3.0f, 3.0f, amber);
            dc.DrawText("守恒本质：化学反应前后原子种类、数目、质量三不变", 14.0f, h - 24.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 11.0f, teal);
        }
        else
        {
            // Ch5: Four litmus flowers & CO2 passivation / Kipp stopcock
            int k = 0;
            while (k < 4)
            {
                float fx = cx - 96.0f + (float)k * 64.0f;
                uint flowerCol = (k == 0 || k == 3) ? red : violet;
                dc.FillEllipse(fx, cy - 6.0f, 16.0f, 16.0f, flowerCol);
                dc.StrokeEllipse(fx, cy - 6.0f, 16.0f, 16.0f, ink, 1.2f);
                dc.DrawText("" + (k + 1), fx - 6.0f, cy - 14.0f, 12.0f, 16.0f, "Consolas", 11.0f, ink, HorizontalAlignment.Center, VerticalAlignment.Center);
                k = k + 1;
            }
            dc.DrawText("CO2 四花对照：第 3 朵(干+干CO2)仍紫，第 4 朵(湿+CO2)生碳酸变红", 14.0f, h - 24.0f, w - 28.0f, 16.0f, "Droid Sans Fallback", 11.0f, ink);
        }
    }
}
