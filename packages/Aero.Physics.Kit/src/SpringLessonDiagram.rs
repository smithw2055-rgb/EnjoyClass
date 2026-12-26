module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Compact observation diagram for Grade-8 Spring 21-section lesson reader.
public class SpringLessonDiagram : CustomDrawElement
{
    private int _section = 0;
    private int _caseIdx = 0;
    public override string GetTypeName() { return "SpringLessonDiagram"; }

    public void ShowCase(int section, int caseIdx)
    {
        _section = section;
        _caseIdx = caseIdx;
        InvalidateDraw();
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth;
        if (w < 100.0f) { return; }
        uint bg = PhysicsThemeTokens.BenchBackground();
        uint cyan = PhysicsThemeTokens.CobaltPrimary();
        uint amber = PhysicsThemeTokens.AmberAccent();
        uint teal = PhysicsThemeTokens.TealSecondary();
        uint muted = PhysicsThemeTokens.SlateMuted();
        dc.FillRoundedRect(0.0f, 0.0f, w, 150.0f, 9.0f, 9.0f, bg);

        SpringLesson lesson = SpringLesson.At(_section);
        if (lesson == null) { return; }
        string stepLabel = lesson.Cases[_caseIdx * 2];
        string stepEv = lesson.Cases[_caseIdx * 2 + 1];

        // Visual 3-slot progression strip highlighting active control case
        float pad = 16.0f;
        float gap = 12.0f;
        float cw = (w - pad * 2.0f - gap * 2.0f) / 3.0f;
        int i = 0;
        while (i < 3)
        {
            float cx = pad + (float)i * (cw + gap);
            bool active = (i == _caseIdx);
            uint border = active ? cyan : ParseUtil.ParseColor("#FF2A4159");
            uint fill = active ? ParseUtil.ParseColor("#FF173046") : PhysicsThemeTokens.CardSurface();
            dc.FillRoundedRect(cx, 22.0f, cw, 106.0f, 8.0f, 8.0f, fill);
            dc.StrokeRoundedRect(cx, 22.0f, cw, 106.0f, 8.0f, 8.0f, border, active ? 1.8f : 1.0f);
            dc.DrawText("条件 " + (i + 1) + " · " + lesson.Cases[i * 2], cx + 10.0f, 34.0f, cw - 20.0f, 20.0f, "Droid Sans Fallback", 12.5f, active ? amber : muted);
            if (active)
            {
                string[] clauses = stepEv.Split("，");
                int ci = 0;
                while (ci < clauses.Length && ci < 3)
                {
                    string ln = ci < clauses.Length - 1 ? (clauses[ci] + "，") : clauses[ci];
                    dc.DrawText(ln, cx + 10.0f, 60.0f + (float)ci * 20.0f, cw - 20.0f, 20.0f, "Droid Sans Fallback", 11.0f, teal);
                    ci = ci + 1;
                }
            }
            else
            {
                dc.DrawText("点击上方切换对比", cx + 10.0f, 68.0f, cw - 20.0f, 24.0f, "Droid Sans Fallback", 11.5f, muted);
            }
            i = i + 1;
        }
    }
}
