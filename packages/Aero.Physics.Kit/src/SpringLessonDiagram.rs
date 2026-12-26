module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Vector schematic + 3-condition comparison diagram for Grade-8 Spring 21-section lesson reader.
// Mirrors G8A LessonDiagram.rs richness with per-section live physics graphics.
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

    private void DrawArrow(DrawingContext dc, float x0, float y0, float x1, float y1, uint col, float thick)
    {
        float dx = x1 - x0;
        float dy = y1 - y0;
        float len = Math.Sqrtf(dx * dx + dy * dy);
        if (len < 2.0f) { return; }
        float ux = dx / len;
        float uy = dy / len;
        dc.DrawLine(x0, y0, x1, y1, col, thick);
        dc.DrawLine(x1, y1, x1 - 7.0f * ux + 3.5f * uy, y1 - 7.0f * uy - 3.5f * ux, col, thick);
        dc.DrawLine(x1, y1, x1 - 7.0f * ux - 3.5f * uy, y1 - 7.0f * uy + 3.5f * ux, col, thick);
    }

    private void DrawSchematic(DrawingContext dc, float x, float y, float w, float h)
    {
        uint card = PhysicsThemeTokens.CardSurface();
        uint cyan = PhysicsThemeTokens.CobaltPrimary();
        uint amber = PhysicsThemeTokens.AmberAccent();
        uint teal = PhysicsThemeTokens.TealSecondary();
        uint ink = PhysicsThemeTokens.AxisInk();
        uint muted = PhysicsThemeTokens.SlateMuted();
        uint border = ParseUtil.ParseColor("#FF2A4159");

        dc.FillRoundedRect(x, y, w, h, 8.0f, 8.0f, card);
        dc.StrokeRoundedRect(x, y, w, h, 8.0f, 8.0f, border, 1.2f);
        float cx = x + w * 0.5f;
        float cy = y + h * 0.56f;

        if (_section == 0)
        {
            // 6.1 Balance beam stays level across shape/state/Moon
            dc.DrawLine(cx - 56.0f, cy - 10.0f, cx + 56.0f, cy - 10.0f, ink, 3.0f);
            dc.DrawLine(cx, cy - 10.0f, cx, cy + 36.0f, muted, 3.0f);
            dc.FillRoundedRect(cx - 68.0f, cy + 8.0f, 28.0f, 5.0f, 2.0f, 2.0f, cyan);
            dc.FillRoundedRect(cx + 40.0f, cy + 8.0f, 28.0f, 5.0f, 2.0f, 2.0f, cyan);
            if (_caseIdx == 0) { dc.FillRoundedRect(cx - 64.0f, cy - 2.0f, 20.0f, 9.0f, 3.0f, 3.0f, amber); }
            else { dc.FillEllipse(cx - 54.0f, cy, 9.0f, 8.0f, _caseIdx == 1 ? teal : amber); }
            dc.DrawText(_caseIdx == 2 ? "月球: m不变, G变小" : "天平水平: m 恒定", x + 10.0f, y + 8.0f, w - 20.0f, 18.0f, "Droid Sans Fallback", 11.0f, cyan);
            return;
        }
        if (_section == 1)
        {
            // 6.2 m-V constant slope line
            float ox = x + 28.0f; float oy = y + h - 20.0f;
            DrawArrow(dc, ox, oy, x + w - 18.0f, oy, ink, 1.5f);
            DrawArrow(dc, ox, oy, ox, y + 18.0f, ink, 1.5f);
            dc.DrawLine(ox, oy, x + w - 28.0f, y + 24.0f, cyan, 2.2f);
            float f = _caseIdx == 0 ? 0.90f : (_caseIdx == 1 ? 0.45f : 0.23f);
            dc.FillEllipse(ox + (w - 56.0f) * f, oy - (h - 44.0f) * f, 6.0f, 6.0f, amber);
            dc.DrawText("m-V 斜率恒为 ρ", x + 36.0f, y + 8.0f, w - 44.0f, 16.0f, "Droid Sans Fallback", 11.0f, teal);
            return;
        }
        if (_section == 2 || _section == 3)
        {
            // 6.3 Water film vs bubbles / 6.4 Attributes
            dc.FillRoundedRect(cx - 28.0f, cy - 20.0f, 56.0f, 40.0f, 10.0f, 10.0f, muted);
            if (_section == 2 && _caseIdx == 1) { dc.StrokeRoundedRect(cx - 33.0f, cy - 25.0f, 66.0f, 50.0f, 12.0f, 12.0f, cyan, 3.5f); }
            if (_section == 2 && _caseIdx == 2) { dc.StrokeEllipse(cx + 26.0f, cy - 12.0f, 9.0f, 9.0f, amber, 2.0f); }
            dc.DrawText(_section == 2 ? (_caseIdx == 1 ? "水膜→m大→ρ偏大" : (_caseIdx == 2 ? "气泡→V大→ρ偏小" : "标准顺序: ρ准确")) : "多维物理属性选材", x + 10.0f, y + 8.0f, w - 20.0f, 18.0f, "Droid Sans Fallback", 11.0f, amber);
            return;
        }
        if (_section == 4 || _section == 7)
        {
            // 7.1 Hooke spring / 7.4 Interaction pair
            if (_section == 4)
            {
                float ext = 24.0f + (float)_caseIdx * 20.0f;
                dc.DrawLine(cx - 24.0f, y + 26.0f, cx + 24.0f, y + 26.0f, muted, 2.5f);
                dc.DrawLine(cx, y + 26.0f, cx, y + 26.0f + ext, _caseIdx == 2 ? ParseUtil.ParseColor("#FFFF6B6B") : cyan, 3.0f);
                dc.FillRoundedRect(cx - 14.0f, y + 26.0f + ext, 28.0f, 16.0f, 3.0f, 3.0f, amber);
                dc.DrawText(_caseIdx == 2 ? "超限告警" : "F = k · Δx", x + 10.0f, y + 6.0f, w - 20.0f, 16.0f, "Droid Sans Fallback", 11.0f, cyan);
            }
            else
            {
                dc.FillRoundedRect(cx - 64.0f, cy - 12.0f, 32.0f, 24.0f, 4.0f, 4.0f, cyan);
                dc.FillRoundedRect(cx + 32.0f, cy - 12.0f, 32.0f, 24.0f, 4.0f, 4.0f, amber);
                DrawArrow(dc, cx - 32.0f, cy, cx + 4.0f, cy, cyan, 2.6f);
                DrawArrow(dc, cx + 32.0f, cy, cx - 4.0f, cy, amber, 2.6f);
                dc.DrawText("等大反向 · 异体", x + 10.0f, y + 8.0f, w - 20.0f, 16.0f, "Droid Sans Fallback", 11.0f, teal);
            }
            return;
        }
        if (_section == 5)
        {
            // 7.2 Slope & vertical gravity plumb line
            float rad = ((float)_caseIdx * 20.0f) * 0.01745329252f;
            float x0 = x + 22.0f; float y0 = y + h - 18.0f;
            float x1 = x0 + 120.0f * Math.Cosf(rad); float y1 = y0 - 120.0f * Math.Sinf(rad);
            dc.DrawLine(x0, y0, x0 + 126.0f, y0, muted, 1.4f);
            dc.DrawLine(x0, y0, x1, y1, ink, 3.0f);
            float bx = (x0 + x1) * 0.52f; float by = (y0 + y1) * 0.52f - 8.0f;
            dc.FillEllipse(bx, by, 6.0f, 6.0f, ink);
            DrawArrow(dc, bx, by, bx, by + 44.0f, amber, 2.8f);
            DrawArrow(dc, bx, by, bx + 36.0f * Math.Sinf(rad), by + 36.0f * Math.Cosf(rad), cyan, 1.8f);
            dc.DrawText("G 始终竖直向下", x + 10.0f, y + 8.0f, w - 20.0f, 16.0f, "Droid Sans Fallback", 11.0f, amber);
            return;
        }
        if (_section == 6)
        {
            // 7.3 Friction bench & walking push-off
            dc.DrawLine(x + 16.0f, cy + 24.0f, x + w - 16.0f, cy + 24.0f, muted, 2.2f);
            dc.FillRoundedRect(cx - 26.0f, cy - 6.0f, 52.0f, 28.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FF1D354A"));
            if (_caseIdx == 2)
            {
                DrawArrow(dc, cx, cy + 20.0f, cx + 52.0f, cy + 20.0f, teal, 3.0f);
                dc.DrawText("蹬地: 静摩擦向前", x + 10.0f, y + 8.0f, w - 20.0f, 16.0f, "Droid Sans Fallback", 11.0f, teal);
            }
            else
            {
                float pullLen = _caseIdx == 0 ? 28.0f : 56.0f;
                float fricLen = _caseIdx == 0 ? 28.0f : 40.0f;
                DrawArrow(dc, cx + 26.0f, cy + 8.0f, cx + 26.0f + pullLen, cy + 8.0f, cyan, 2.8f);
                DrawArrow(dc, cx - 26.0f, cy + 16.0f, cx - 26.0f - fricLen, cy + 16.0f, amber, 2.8f);
                dc.DrawText(_caseIdx == 0 ? "静止: f = F拉" : "加速: f 锁为 μN", x + 10.0f, y + 8.0f, w - 20.0f, 16.0f, "Droid Sans Fallback", 11.0f, amber);
            }
            return;
        }
        if (_section == 8)
        {
            // 8.1 Balance vs interaction + table removal
            if (_caseIdx != 2) { dc.FillRoundedRect(cx - 56.0f, cy + 16.0f, 112.0f, 9.0f, 3.0f, 3.0f, muted); }
            dc.FillRoundedRect(cx - 24.0f, cy - 10.0f, 48.0f, 26.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FF1D354A"));
            DrawArrow(dc, cx, cy + 4.0f, cx, cy + 44.0f, amber, 2.6f);
            if (_caseIdx != 2) { DrawArrow(dc, cx, cy - 10.0f, cx, cy - 42.0f, cyan, 2.6f); }
            dc.DrawText(_caseIdx == 2 ? "撤桌: N 消失 G 仍在" : "同体平衡 vs 异体作用", x + 10.0f, y + 8.0f, w - 20.0f, 16.0f, "Droid Sans Fallback", 11.0f, cyan);
            return;
        }
        if (_section == 9 || _section == 10)
        {
            // 8.2 Galileo track / 8.3 Inertia braking bars
            if (_section == 9)
            {
                dc.DrawLine(x + 16.0f, cy + 24.0f, x + w - 16.0f, cy + 24.0f, _caseIdx == 2 ? teal : muted, 3.0f);
                float pos = x + 30.0f + (float)_caseIdx * 48.0f;
                dc.FillRoundedRect(pos, cy + 4.0f, 30.0f, 16.0f, 4.0f, 4.0f, cyan);
                DrawArrow(dc, pos + 30.0f, cy + 12.0f, pos + 54.0f, cy + 12.0f, amber, 2.4f);
                dc.DrawText(_caseIdx == 2 ? "μ=0 恒速直线" : "阻力小→滑更远", x + 10.0f, y + 8.0f, w - 20.0f, 16.0f, "Droid Sans Fallback", 11.0f, teal);
            }
            else
            {
                float b1 = 110.0f;
                float b2 = _caseIdx == 1 ? 55.0f : 110.0f;
                dc.FillRoundedRect(x + 20.0f, y + 40.0f, b1, 16.0f, 4.0f, 4.0f, teal);
                dc.FillRoundedRect(x + 20.0f, y + 68.0f, b2, 16.0f, 4.0f, 4.0f, amber);
                dc.DrawText("惯性只看质量 m", x + 10.0f, y + 8.0f, w - 20.0f, 16.0f, "Droid Sans Fallback", 11.0f, amber);
            }
            return;
        }
        if (_section == 11 || _section == 12 || _section == 13)
        {
            // 9.1 Solid pressure / 9.2 3-vessels equal depth / 9.3 Atmos delta-P
            if (_section == 12)
            {
                float baseY = y + h - 18.0f;
                dc.FillRoundedRect(x + 20.0f, baseY - 46.0f, 38.0f, 46.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#6638BDF8"));
                dc.FillRoundedRect(x + 76.0f, baseY - 46.0f, 24.0f, 46.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#6638BDF8"));
                dc.FillRoundedRect(x + 122.0f, baseY - 46.0f, 12.0f, 46.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#6638BDF8"));
                dc.DrawLine(x + 16.0f, baseY - 46.0f, x + w - 16.0f, baseY - 46.0f, amber, 1.8f);
                dc.DrawText("等深 p = ρgh 相等", x + 10.0f, y + 8.0f, w - 20.0f, 16.0f, "Droid Sans Fallback", 11.0f, cyan);
            }
            else if (_section == 13)
            {
                float col = _caseIdx == 1 ? 56.0f : 6.0f;
                dc.FillRoundedRect(cx - 12.0f, y + h - 22.0f - col, 24.0f, col, 3.0f, 3.0f, cyan);
                dc.StrokeRoundedRect(cx - 16.0f, y + 32.0f, 32.0f, h - 54.0f, 4.0f, 4.0f, muted, 1.6f);
                dc.DrawText(_caseIdx == 1 ? "p外 > p内 压上液柱" : "Δp = 0 液柱不动", x + 10.0f, y + 8.0f, w - 20.0f, 16.0f, "Droid Sans Fallback", 11.0f, amber);
            }
            else
            {
                float fBar = _caseIdx == 0 ? 78.0f : (_caseIdx == 1 ? 66.0f : 112.0f);
                dc.FillRoundedRect(x + 20.0f, y + 40.0f, 78.0f, 15.0f, 3.0f, 3.0f, amber);
                dc.FillRoundedRect(x + 20.0f, y + 68.0f, fBar, 15.0f, 3.0f, 3.0f, teal);
                dc.DrawText("G vs 实际压力 F压", x + 10.0f, y + 8.0f, w - 20.0f, 16.0f, "Droid Sans Fallback", 11.0f, teal);
            }
            return;
        }
        if (_section == 14 || _section == 15)
        {
            // 9.4 F_buoy-h plateau / 9.5 Stone-boat V_disp bars
            if (_section == 14)
            {
                float ox = x + 22.0f; float oy = y + h - 18.0f;
                float px = ox + 48.0f; float py = oy - 54.0f;
                DrawArrow(dc, ox, oy, x + w - 16.0f, oy, ink, 1.4f);
                DrawArrow(dc, ox, oy, ox, y + 24.0f, ink, 1.4f);
                dc.DrawLine(ox, oy, px, py, cyan, 2.4f);
                dc.DrawLine(px, py, x + w - 24.0f, py, teal, 2.4f);
                float dx = _caseIdx == 0 ? ox : (_caseIdx == 1 ? (ox + px) * 0.5f : x + w - 42.0f);
                float dy = _caseIdx == 0 ? oy : (_caseIdx == 1 ? (oy + py) * 0.5f : py);
                dc.FillEllipse(dx, dy, 5.5f, 5.5f, amber);
                dc.DrawText("浸没后 F浮 走平", x + 28.0f, y + 8.0f, w - 34.0f, 16.0f, "Droid Sans Fallback", 11.0f, teal);
            }
            else
            {
                dc.FillRoundedRect(x + 20.0f, y + 40.0f, 118.0f, 16.0f, 4.0f, 4.0f, amber);
                dc.FillRoundedRect(x + 20.0f, y + 68.0f, 48.0f, 16.0f, 4.0f, 4.0f, teal);
                dc.DrawText("船载2.0L > 沉底0.8L", x + 10.0f, y + 8.0f, w - 20.0f, 16.0f, "Droid Sans Fallback", 11.0f, amber);
            }
            return;
        }
        // Ch10 (16..20): Scale ladder / electrostatic conservation / orbits
        if (_section == 17)
        {
            dc.FillRoundedRect(x + 18.0f, y + 42.0f, 56.0f, 18.0f, 6.0f, 6.0f, amber);
            dc.FillRoundedRect(x + w - 74.0f, y + 42.0f, 56.0f, 18.0f, 6.0f, 6.0f, cyan);
            DrawArrow(dc, x + 78.0f, y + 51.0f, x + w - 78.0f, y + 51.0f, teal, 2.2f);
            dc.DrawText("电子转移 · 总量守恒", x + 10.0f, y + 8.0f, w - 20.0f, 16.0f, "Droid Sans Fallback", 11.0f, teal);
        }
        else
        {
            dc.DrawLine(x + 18.0f, cy + 12.0f, x + w - 18.0f, cy + 12.0f, muted, 2.4f);
            float frac = _caseIdx == 0 ? 0.2f : (_caseIdx == 1 ? 0.55f : 0.85f);
            dc.FillEllipse(x + 18.0f + (w - 36.0f) * frac, cy + 12.0f, 7.5f, 7.5f, amber);
            dc.DrawText("跨数量级尺规阶梯", x + 10.0f, y + 8.0f, w - 20.0f, 16.0f, "Droid Sans Fallback", 11.0f, cyan);
        }
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth;
        if (w < 160.0f) { return; }
        uint bg = PhysicsThemeTokens.BenchBackground();
        uint cyan = PhysicsThemeTokens.CobaltPrimary();
        uint amber = PhysicsThemeTokens.AmberAccent();
        uint teal = PhysicsThemeTokens.TealSecondary();
        uint muted = PhysicsThemeTokens.SlateMuted();
        dc.FillRoundedRect(0.0f, 0.0f, w, 150.0f, 9.0f, 9.0f, bg);

        SpringLesson lesson = SpringLesson.At(_section);
        if (lesson == null) { return; }

        // Left: Vector schematic (184 px); Right: 3-case progression strip
        float schemW = w > 520.0f ? 184.0f : 148.0f;
        DrawSchematic(dc, 12.0f, 14.0f, schemW, 122.0f);

        float stripX = 12.0f + schemW + 12.0f;
        float stripW = w - stripX - 12.0f;
        float gap = 8.0f;
        float cw = (stripW - gap * 2.0f) / 3.0f;
        string stepEv = lesson.Cases[_caseIdx * 2 + 1];
        int i = 0;
        while (i < 3)
        {
            float cx = stripX + (float)i * (cw + gap);
            bool active = (i == _caseIdx);
            uint border = active ? cyan : ParseUtil.ParseColor("#FF2A4159");
            uint fill = active ? ParseUtil.ParseColor("#FF173046") : PhysicsThemeTokens.CardSurface();
            dc.FillRoundedRect(cx, 14.0f, cw, 122.0f, 8.0f, 8.0f, fill);
            dc.StrokeRoundedRect(cx, 14.0f, cw, 122.0f, 8.0f, 8.0f, border, active ? 1.8f : 1.0f);
            dc.DrawText("条件 " + (i + 1) + " · " + lesson.Cases[i * 2], cx + 8.0f, 24.0f, cw - 16.0f, 20.0f, "Droid Sans Fallback", 12.0f, active ? amber : muted);
            if (active)
            {
                string[] clauses = stepEv.Split("，");
                int ci = 0;
                while (ci < clauses.Length && ci < 3)
                {
                    string ln = ci < clauses.Length - 1 ? (clauses[ci] + "，") : clauses[ci];
                    dc.DrawText(ln, cx + 8.0f, 50.0f + (float)ci * 22.0f, cw - 16.0f, 20.0f, "Droid Sans Fallback", 10.8f, teal);
                    ci = ci + 1;
                }
            }
            else
            {
                dc.DrawText("点击上方切换对比", cx + 8.0f, 64.0f, cw - 16.0f, 24.0f, "Droid Sans Fallback", 11.0f, muted);
            }
            i = i + 1;
        }
    }
}
