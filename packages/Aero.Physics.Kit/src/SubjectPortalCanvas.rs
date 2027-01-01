module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// App Home Page: Jiangsu Junior High Multi-Subject Portal with Live Hover Progress Popover.
// High-craft rendering using owned RadialGradientBrush / LinearGradientBrush blooms,
// smooth MTSDF SVG arcs (zero segmented line banding), and vertically-centered typography.
public class SubjectPortalCanvas : CustomDrawElement
{
    public Action<int> OnSubjectSelected; // 0=Math, 1=Physics, 2=Chem, 3=Bio, 4=History, 5=Geo
    public Action OnResumeClicked;

    public int PhysicsG8APassed { get; set; } = 0;   // 0..22
    public int PhysicsG8BPassed { get; set; } = 0;   // 0..21
    public int PhysicsOpenTags { get; set; } = 0;    // active/relapsed count
    public int ChemG9APassed { get; set; } = 0;      // 0..16
    public int ChemG9BPassed { get; set; } = 0;      // 0..13
    public int ChemOpenTags { get; set; } = 0;       // active/relapsed count
    public int MathG8APassed { get; set; } = 0;      // 0..19
    public int MathG8BPassed { get; set; } = 0;      // 0..23
    public int MathOpenTags { get; set; } = 0;       // active/relapsed count
    public string RecentTitle { get; set; } = "八上 第一章 声现象";
    public int HoveredIndex { get; private set; } = -1;

    private float _animTime = 0.0f;
    private float[] _cx;
    private float[] _cy;
    private float _emblemR = 58.0f;
    private float _resumeX = 0.0f;
    private float _resumeY = 0.0f;
    private float _resumeW = 0.0f;
    private float _resumeH = 54.0f;
    private bool _hoverResume = false;

    private float _popX = 0.0f;
    private float _popY = 0.0f;
    private float _popW = 0.0f;
    private float _popH = 0.0f;
    private bool _popVisible = false;

    // Owned smooth gradients (created once, zero per-frame allocation)
    private RadialGradientBrush _bgNebula;
    private RadialGradientBrush _bgCenterGlow;
    private LinearGradientBrush _ctaGrad;
    private LinearGradientBrush _glassCardGrad;
    private RadialGradientBrush[] _haloBrushes;
    private RadialGradientBrush[] _discBrushes;

    public SubjectPortalCanvas() : base()
    {
        this.Focusable = true;
        _cx = new float[6];
        _cy = new float[6];
        InitBrushes();
    }

    private void InitBrushes()
    {
        _bgNebula = new RadialGradientBrush(0.50f, 0.44f, 0.56f, 0.56f);
        _bgNebula.AddStop(ParseUtil.ParseColor("#38EFE4CF"), 0.0f);
        _bgNebula.AddStop(ParseUtil.ParseColor("#1AE8DFCC"), 0.55f);
        _bgNebula.AddStop(ParseUtil.ParseColor("#00F6F2E9"), 1.0f);

        _bgCenterGlow = new RadialGradientBrush(0.50f, 0.36f, 0.40f, 0.40f);
        _bgCenterGlow.AddStop(ParseUtil.ParseColor("#26D9EEF4"), 0.0f);
        _bgCenterGlow.AddStop(ParseUtil.ParseColor("#12E8E2F4"), 0.55f);
        _bgCenterGlow.AddStop(ParseUtil.ParseColor("#00F6F2E9"), 1.0f);

        _ctaGrad = new LinearGradientBrush(0.0f, 0.0f, 1.0f, 1.0f);
        _ctaGrad.AddStop(ParseUtil.ParseColor("#FF20A4BD"), 0.0f);
        _ctaGrad.AddStop(ParseUtil.ParseColor("#FF168399"), 1.0f);

        _glassCardGrad = new LinearGradientBrush(0.0f, 0.0f, 0.0f, 1.0f);
        _glassCardGrad.AddStop(ParseUtil.ParseColor("#FCFEFDFB"), 0.0f);
        _glassCardGrad.AddStop(ParseUtil.ParseColor("#FAF9F5EC"), 1.0f);

        _haloBrushes = new RadialGradientBrush[6];
        _discBrushes = new RadialGradientBrush[6];
        int i = 0;
        while (i < 6)
        {
            RadialGradientBrush hb = new RadialGradientBrush(0.50f, 0.50f, 0.50f, 0.50f);
            if (i == 0)
            {
                hb.AddStop(ParseUtil.ParseColor("#3A24B5D8"), 0.0f);
                hb.AddStop(ParseUtil.ParseColor("#1824B5D8"), 0.50f);
                hb.AddStop(ParseUtil.ParseColor("#0024B5D8"), 1.0f);
            }
            else if (i == 1)
            {
                hb.AddStop(ParseUtil.ParseColor("#441D9CB5"), 0.0f);
                hb.AddStop(ParseUtil.ParseColor("#1E1D9CB5"), 0.50f);
                hb.AddStop(ParseUtil.ParseColor("#001D9CB5"), 1.0f);
            }
            else if (i == 2)
            {
                hb.AddStop(ParseUtil.ParseColor("#3E8C6CE4"), 0.0f);
                hb.AddStop(ParseUtil.ParseColor("#1A8C6CE4"), 0.50f);
                hb.AddStop(ParseUtil.ParseColor("#008C6CE4"), 1.0f);
            }
            else if (i == 3)
            {
                hb.AddStop(ParseUtil.ParseColor("#3424AD7A"), 0.0f);
                hb.AddStop(ParseUtil.ParseColor("#1624AD7A"), 0.50f);
                hb.AddStop(ParseUtil.ParseColor("#0024AD7A"), 1.0f);
            }
            else if (i == 4)
            {
                hb.AddStop(ParseUtil.ParseColor("#38EFA038"), 0.0f);
                hb.AddStop(ParseUtil.ParseColor("#18EFA038"), 0.50f);
                hb.AddStop(ParseUtil.ParseColor("#00EFA038"), 1.0f);
            }
            else
            {
                hb.AddStop(ParseUtil.ParseColor("#345B76C8"), 0.0f);
                hb.AddStop(ParseUtil.ParseColor("#165B76C8"), 0.50f);
                hb.AddStop(ParseUtil.ParseColor("#005B76C8"), 1.0f);
            }
            _haloBrushes[i] = hb;

            RadialGradientBrush db = new RadialGradientBrush(0.50f, 0.32f, 0.65f, 0.65f);
            if (i == 0)
            {
                db.AddStop(ParseUtil.ParseColor("#FFFFFFFF"), 0.0f);
                db.AddStop(ParseUtil.ParseColor("#FFEBF7FA"), 1.0f);
            }
            else if (i == 1)
            {
                db.AddStop(ParseUtil.ParseColor("#FFFFFFFF"), 0.0f);
                db.AddStop(ParseUtil.ParseColor("#FFE6F4F7"), 1.0f);
            }
            else if (i == 2)
            {
                db.AddStop(ParseUtil.ParseColor("#FFFFFFFF"), 0.0f);
                db.AddStop(ParseUtil.ParseColor("#FFF1ECFA"), 1.0f);
            }
            else if (i == 3)
            {
                db.AddStop(ParseUtil.ParseColor("#FFFFFFFF"), 0.0f);
                db.AddStop(ParseUtil.ParseColor("#FFE8F6F0"), 1.0f);
            }
            else if (i == 4)
            {
                db.AddStop(ParseUtil.ParseColor("#FFFFFFFF"), 0.0f);
                db.AddStop(ParseUtil.ParseColor("#FFFBF1E3"), 1.0f);
            }
            else
            {
                db.AddStop(ParseUtil.ParseColor("#FFFFFFFF"), 0.0f);
                db.AddStop(ParseUtil.ParseColor("#FFECEFF9"), 1.0f);
            }
            _discBrushes[i] = db;
            i = i + 1;
        }
    }

    public override string GetTypeName() { return "SubjectPortalCanvas"; }

    public void SetPhysicsProgress(int g8aPassed, int g8bPassed, int openTags, string recentTitle)
    {
        PhysicsG8APassed = g8aPassed < 0 ? 0 : (g8aPassed > 22 ? 22 : g8aPassed);
        PhysicsG8BPassed = g8bPassed < 0 ? 0 : (g8bPassed > 21 ? 21 : g8bPassed);
        PhysicsOpenTags = openTags < 0 ? 0 : openTags;
        RecentTitle = (recentTitle != null && recentTitle != "") ? recentTitle : "八上 第一章 声现象";
        InvalidateDraw();
    }

    public void SetChemProgress(int g9aPassed, int g9bPassed, int openTags)
    {
        ChemG9APassed = g9aPassed < 0 ? 0 : (g9aPassed > 16 ? 16 : g9aPassed);
        ChemG9BPassed = g9bPassed < 0 ? 0 : (g9bPassed > 13 ? 13 : g9bPassed);
        ChemOpenTags = openTags < 0 ? 0 : openTags;
        InvalidateDraw();
    }

    public void SetMathProgress(int g8aPassed, int g8bPassed, int openTags)
    {
        MathG8APassed = g8aPassed < 0 ? 0 : (g8aPassed > 19 ? 19 : g8aPassed);
        MathG8BPassed = g8bPassed < 0 ? 0 : (g8bPassed > 23 ? 23 : g8bPassed);
        MathOpenTags = openTags < 0 ? 0 : openTags;
        InvalidateDraw();
    }

    public void SetHoveredSubject(int idx)
    {
        int next = (idx >= 0 && idx < 6) ? idx : -1;
        if (HoveredIndex != next)
        {
            HoveredIndex = next;
            InvalidateDraw();
        }
    }

    public void StepAnim(float dt)
    {
        _animTime = _animTime + dt;
        if (_animTime > 628.3185f) { _animTime = _animTime - 628.3185f; }
        InvalidateDraw();
    }

    private void ComputeLayout(float w, float h)
    {
        float midX = w * 0.50f;
        float spanX = Math.Clampf(w * 0.295f, 280.0f, 445.0f);
        float topY = h * 0.365f;
        float botY = h * 0.675f;
        _emblemR = Math.Clampf(h * 0.068f, 52.0f, 62.0f);

        _cx[0] = midX - spanX;
        _cy[0] = topY + 20.0f;
        _cx[1] = midX;
        _cy[1] = topY - 46.0f;
        _cx[2] = midX + spanX;
        _cy[2] = topY + 20.0f;

        _cx[3] = midX - spanX * 0.88f;
        _cy[3] = botY;
        _cx[4] = midX;
        _cy[4] = botY + 34.0f;
        _cx[5] = midX + spanX * 0.88f;
        _cy[5] = botY;

        _resumeW = Math.Clampf(w * 0.52f, 580.0f, 780.0f);
        _resumeX = (w - _resumeW) * 0.5f;
        _resumeY = h - 76.0f;
        _resumeH = 54.0f;
    }

    private int HitTestSubject(float lx, float ly)
    {
        float rHit = _emblemR + 24.0f;
        float r2 = rHit * rHit;
        int i = 0;
        while (i < 6)
        {
            float dx = lx - _cx[i];
            float dy = ly - _cy[i];
            if (dx * dx + dy * dy <= r2) { return i; }
            i = i + 1;
        }
        return -1;
    }

    private bool HitTestResume(float lx, float ly)
    {
        return lx >= _resumeX && lx <= _resumeX + _resumeW && ly >= _resumeY && ly <= _resumeY + _resumeH;
    }

    private bool HitTestPopover(float lx, float ly)
    {
        return _popVisible && lx >= _popX && lx <= _popX + _popW && ly >= _popY && ly <= _popY + _popH;
    }

    public override void OnMouseMove(MouseEventArgs e)
    {
        float w = this.ActualWidth;
        float h = this.ActualHeight;
        if (w < 200.0f || h < 200.0f) { return; }
        ComputeLayout(w, h);
        float lx = e.X - this.LayoutX;
        float ly = e.Y - this.LayoutY;

        int hit = HitTestSubject(lx, ly);
        if (hit < 0 && HitTestPopover(lx, ly)) { hit = HoveredIndex; }
        bool hitRes = HitTestResume(lx, ly);
        if (hit != HoveredIndex || hitRes != _hoverResume)
        {
            HoveredIndex = hit;
            _hoverResume = hitRes;
            InvalidateDraw();
        }
    }

    public override void OnMouseLeftButtonDown(MouseButtonEventArgs e)
    {
        float w = this.ActualWidth;
        float h = this.ActualHeight;
        if (w < 200.0f || h < 200.0f) { return; }
        ComputeLayout(w, h);
        float lx = e.X - this.LayoutX;
        float ly = e.Y - this.LayoutY;

        if (HitTestResume(lx, ly))
        {
            var rcb = OnResumeClicked;
            if (rcb != null) { rcb(); }
            e.Handled = true;
            return;
        }
        if (HitTestPopover(lx, ly) && HoveredIndex >= 0 && HoveredIndex <= 2)
        {
            var pcb = OnSubjectSelected;
            if (pcb != null) { pcb(HoveredIndex); }
            e.Handled = true;
            return;
        }
        int hit = HitTestSubject(lx, ly);
        if (hit >= 0)
        {
            HoveredIndex = hit;
            InvalidateDraw();
            var cb = OnSubjectSelected;
            if (cb != null) { cb(hit); }
            e.Handled = true;
        }
    }

    // VisualRenderAdapter ignores VerticalAlignment in DrawText; compute exact centered Y manually.
    private void DrawTextMid(DrawingContext dc, string text, float x, float y, float w, float h, string font, float size, uint col, HorizontalAlignment hAlign)
    {
        float ty = y + (h - size * 1.22f) * 0.5f;
        dc.DrawText(text, x, ty, w, h, font, size, col, hAlign, VerticalAlignment.Top);
    }

    // Smooth continuous MTSDF SVG arc (zero segmented DrawLine sawtooth!)
    private void DrawSmoothArc(DrawingContext dc, float cx, float cy, float r, float startDeg, float sweepDeg, uint col, float thick)
    {
        float sw = Math.Clampf(sweepDeg, 0.0f, 359.5f);
        if (sw < 1.5f) { return; }
        float sRad = startDeg * 0.01745329f;
        float eRad = (startDeg + sw) * 0.01745329f;
        float x0 = cx + r * Math.Cosf(sRad);
        float y0 = cy + r * Math.Sinf(sRad);
        float x1 = cx + r * Math.Cosf(eRad);
        float y1 = cy + r * Math.Sinf(eRad);

        // Compute exact tight bounding box across the arc (samples + endpoints)
        float minX = x0 < x1 ? x0 : x1;
        float maxX = x0 > x1 ? x0 : x1;
        float minY = y0 < y1 ? y0 : y1;
        float maxY = y0 > y1 ? y0 : y1;
        int k = 1;
        while (k < 16)
        {
            float a = sRad + (eRad - sRad) * ((float)k / 16.0f);
            float px = cx + r * Math.Cosf(a);
            float py = cy + r * Math.Sinf(a);
            if (px < minX) { minX = px; }
            if (px > maxX) { maxX = px; }
            if (py < minY) { minY = py; }
            if (py > maxY) { maxY = py; }
            k = k + 1;
        }
        int largeArc = sw > 180.0f ? 1 : 0;
        string d = "M " + x0 + " " + y0 + " A " + r + " " + r + " 0 " + largeArc + " 1 " + x1 + " " + y1;
        float pad = thick * 0.5f;
        float bw = (maxX - minX) + thick;
        float bh = (maxY - minY) + thick;
        dc.DrawPath(d, minX - pad, minY - pad, bw < thick ? thick : bw, bh < thick ? thick : bh, 0u, col, thick);
    }

    private uint SubjectColor(int idx)
    {
        if (idx == 0) { return ParseUtil.ParseColor("#FF24B5D8"); }
        if (idx == 1) { return ParseUtil.ParseColor("#FF1D9CB5"); }
        if (idx == 2) { return ParseUtil.ParseColor("#FF8C6CE4"); }
        if (idx == 3) { return ParseUtil.ParseColor("#FF24AD7A"); }
        if (idx == 4) { return ParseUtil.ParseColor("#FFEFA038"); }
        return ParseUtil.ParseColor("#FF5B76C8");
    }

    private uint SubjectRimHi(int idx)
    {
        if (idx == 0) { return ParseUtil.ParseColor("#FF1589A8"); }
        if (idx == 1) { return ParseUtil.ParseColor("#FF157A8E"); }
        if (idx == 2) { return ParseUtil.ParseColor("#FF6847C4"); }
        if (idx == 3) { return ParseUtil.ParseColor("#FF1A845C"); }
        if (idx == 4) { return ParseUtil.ParseColor("#FFC87518"); }
        return ParseUtil.ParseColor("#FF4359A8");
    }

    private string SubjectTitle(int idx)
    {
        if (idx == 0) { return "数学（苏科版）"; }
        if (idx == 1) { return "物理（苏科版）"; }
        if (idx == 2) { return "化学（沪教版）"; }
        if (idx == 3) { return "生物（苏科版）"; }
        if (idx == 4) { return "历史（统编版）"; }
        return "地理（人教版）";
    }

    private void DrawMiniBookIcon(DrawingContext dc, float x, float y, uint col)
    {
        dc.DrawPath("M 8 18 Q 30 12 50 22 Q 70 12 92 18 L 92 84 Q 70 78 50 88 Q 30 78 8 84 Z M 50 22 L 50 88", x, y, 16.0f, 14.0f, 0u, col, 1.4f);
    }

    private void DrawCheckIcon(DrawingContext dc, float x, float y, float size, uint col, float thick)
    {
        dc.DrawPath("M 14 54 L 40 80 L 88 24", x, y, size, size, 0u, col, thick);
    }

    private void DrawArrowRightIcon(DrawingContext dc, float x, float y, float size, uint col, float thick)
    {
        dc.DrawPath("M 10 50 L 86 50 M 56 20 L 88 50 L 56 80", x, y, size, size, 0u, col, thick);
    }

    private void DrawDashedLine(DrawingContext dc, float x0, float y0, float x1, float y1, uint col, float thick, int segs)
    {
        int i = 0;
        while (i < segs)
        {
            if (i % 2 == 0)
            {
                float t0 = (float)i / (float)segs;
                float t1 = (float)(i + 1) / (float)segs;
                dc.DrawLine(x0 + (x1 - x0) * t0, y0 + (y1 - y0) * t0, x0 + (x1 - x0) * t1, y0 + (y1 - y0) * t1, col, thick);
            }
            i = i + 1;
        }
    }

    private void DrawSubjectIcon(DrawingContext dc, int idx, float cx, float cy, float r, uint col, uint hi)
    {
        float s = r * 0.48f;
        if (idx == 0)
        {
            // Math: Smooth SVG parabola + crisp axes + arrowheads
            dc.DrawPath("M 8 78 L 92 78 M 50 90 L 50 10 M 42 20 L 50 10 L 58 20", cx - s, cy - s, s * 2.0f, s * 2.0f, 0u, hi, 2.0f);
            dc.DrawPath("M 16 18 Q 50 132 84 18", cx - s * 0.92f, cy - s * 0.78f, s * 1.84f, s * 1.56f, 0u, col, 4.2f);
            dc.DrawPath("M 16 18 Q 50 132 84 18", cx - s * 0.92f, cy - s * 0.78f, s * 1.84f, s * 1.56f, 0u, hi, 2.2f);
            dc.FillEllipse(cx, cy + s * 0.56f, 3.0f, 3.0f, hi);
            return;
        }
        if (idx == 1)
        {
            // Physics: 3 smooth rotated elliptical atom orbits + glowing nucleus + orbiting electrons
            dc.PushTransform(cx, cy, 1.0f, 1.0f, 0.0f);
            dc.StrokeEllipse(0.0f, 0.0f, s * 1.08f, s * 0.40f, ParseUtil.ParseColor("#5538E2FF"), 3.6f);
            dc.StrokeEllipse(0.0f, 0.0f, s * 1.08f, s * 0.40f, hi, 1.8f);
            dc.PopTransform();

            dc.PushTransform(cx, cy, 1.0f, 1.0f, 60.0f);
            dc.StrokeEllipse(0.0f, 0.0f, s * 1.08f, s * 0.40f, ParseUtil.ParseColor("#5538E2FF"), 3.6f);
            dc.StrokeEllipse(0.0f, 0.0f, s * 1.08f, s * 0.40f, hi, 1.8f);
            dc.PopTransform();

            dc.PushTransform(cx, cy, 1.0f, 1.0f, -60.0f);
            dc.StrokeEllipse(0.0f, 0.0f, s * 1.08f, s * 0.40f, ParseUtil.ParseColor("#5538E2FF"), 3.6f);
            dc.StrokeEllipse(0.0f, 0.0f, s * 1.08f, s * 0.40f, hi, 1.8f);
            dc.PopTransform();

            dc.FillEllipse(cx, cy, s * 0.34f, s * 0.34f, ParseUtil.ParseColor("#4438E2FF"));
            dc.FillEllipse(cx, cy, s * 0.18f, s * 0.18f, hi);
            float ea = _animTime * 1.2f;
            dc.FillEllipse(cx + s * 1.08f * Math.Cosf(ea), cy + s * 0.40f * Math.Sinf(ea), 3.2f, 3.2f, ParseUtil.ParseColor("#FFE8FCFF"));
            dc.FillEllipse(cx - s * 0.58f, cy - s * 0.45f, 3.0f, 3.0f, hi);
            dc.FillEllipse(cx + s * 0.54f, cy + s * 0.48f, 2.6f, 2.6f, hi);
            return;
        }
        if (idx == 2)
        {
            // Chemistry: Smooth Erlenmeyer flask + liquid + bubbles + molecule dot
            dc.DrawPath("M 36 12 L 64 12 L 60 18 L 60 40 L 84 82 Q 86 88 79 88 L 21 88 Q 14 88 16 82 L 40 40 L 40 18 Z",
                cx - s, cy - s, s * 2.0f, s * 2.0f, ParseUtil.ParseColor("#2CB26BFF"), hi, 2.1f);
            dc.DrawPath("M 29 62 L 71 62 L 82 82 Q 84 87 78 87 L 22 87 Q 16 87 18 82 Z",
                cx - s, cy - s, s * 2.0f, s * 2.0f, ParseUtil.ParseColor("#88B26BFF"), col, 1.0f);
            dc.FillEllipse(cx - s * 0.16f, cy + s * 0.50f, 3.0f, 3.0f, hi);
            dc.FillEllipse(cx + s * 0.16f, cy + s * 0.62f, 2.4f, 2.4f, hi);
            dc.DrawLine(cx + s * 0.42f, cy - s * 0.34f, cx + s * 0.78f, cy - s * 0.58f, hi, 1.6f);
            dc.FillEllipse(cx + s * 0.80f, cy - s * 0.60f, 4.0f, 4.0f, col);
            dc.StrokeEllipse(cx + s * 0.80f, cy - s * 0.60f, 4.0f, 4.0f, hi, 1.1f);
            return;
        }
        if (idx == 3)
        {
            // Biology: Smooth SVG diagonal DNA double helix (cubic S-curves!)
            dc.PushTransform(cx, cy, 1.0f, 1.0f, 34.0f);
            dc.DrawPath("M 22 6 C 84 28 84 42 50 50 C 16 58 16 72 78 94", -s * 0.90f, -s * 0.95f, s * 1.80f, s * 1.90f, 0u, hi, 2.5f);
            dc.DrawPath("M 78 6 C 16 28 16 42 50 50 C 84 58 84 72 22 94", -s * 0.90f, -s * 0.95f, s * 1.80f, s * 1.90f, 0u, col, 2.5f);
            dc.DrawPath("M 32 16 L 68 16 M 28 32 L 72 32 M 28 68 L 72 68 M 32 84 L 68 84", -s * 0.60f, -s * 0.78f, s * 1.20f, s * 1.56f, 0u, ParseUtil.ParseColor("#BB9AF7E3"), 1.6f);
            dc.PopTransform();
            return;
        }
        if (idx == 4)
        {
            // History: Ancient scroll with clean SVG strokes
            dc.StrokeRoundedRect(cx - s * 0.66f, cy - s * 0.76f, s * 1.32f, s * 1.52f, 4.0f, 4.0f, hi, 2.0f);
            dc.FillRoundedRect(cx - s * 0.62f, cy - s * 0.72f, s * 1.24f, s * 1.44f, 3.0f, 3.0f, ParseUtil.ParseColor("#2AFFB84D"));
            dc.FillRoundedRect(cx - s * 0.78f, cy - s * 0.82f, s * 0.22f, s * 0.14f, 3.0f, 3.0f, hi);
            dc.FillRoundedRect(cx + s * 0.56f, cy + s * 0.68f, s * 0.22f, s * 0.14f, 3.0f, 3.0f, hi);
            dc.DrawPath("M 18 28 L 82 28 M 18 52 L 82 52 M 18 76 L 62 76", cx - s * 0.44f, cy - s * 0.42f, s * 0.88f, s * 0.84f, 0u, hi, 1.8f);
            dc.FillEllipse(cx - s * 0.18f, cy + s * 0.02f, 3.0f, 3.0f, hi);
            dc.FillEllipse(cx + s * 0.20f, cy + s * 0.02f, 3.0f, 3.0f, hi);
            dc.FillEllipse(cx + s * 0.34f, cy - s * 0.44f, 4.2f, 4.2f, col);
            return;
        }
        // Geography: Globe + compass needle
        dc.FillEllipse(cx, cy, s * 0.86f, s * 0.86f, ParseUtil.ParseColor("#287A7DFF"));
        dc.StrokeEllipse(cx, cy, s * 0.88f, s * 0.88f, hi, 2.1f);
        dc.StrokeEllipse(cx, cy, s * 0.42f, s * 0.88f, ParseUtil.ParseColor("#AA9EA3FF"), 1.3f);
        dc.DrawLine(cx - s * 0.88f, cy, cx + s * 0.88f, cy, ParseUtil.ParseColor("#AA9EA3FF"), 1.3f);
        dc.DrawLine(cx - s * 0.76f, cy - s * 0.40f, cx + s * 0.76f, cy - s * 0.40f, ParseUtil.ParseColor("#779EA3FF"), 1.1f);
        dc.DrawLine(cx - s * 0.76f, cy + s * 0.40f, cx + s * 0.76f, cy + s * 0.40f, ParseUtil.ParseColor("#779EA3FF"), 1.1f);
        dc.DrawPath("M 50 18 L 60 50 L 50 82 L 40 50 Z", cx - s * 0.70f, cy - s * 0.70f, s * 1.40f, s * 1.40f, ParseUtil.ParseColor("#CC38E2FF"), hi, 1.3f);
    }

    private void DrawHoverPopover(DrawingContext dc, int idx, float w, float h)
    {
        float pw = 280.0f;
        float ph = (idx == 1 || idx == 2) ? 260.0f : 186.0f;
        float ex = _cx[idx];
        float ey = _cy[idx];

        bool placeLeft = (ex + _emblemR + pw + 44.0f > w);
        float px = placeLeft ? (ex - _emblemR - pw - 24.0f) : (ex + _emblemR + 24.0f);
        float py = Math.Clampf(ey - ph * 0.36f, 84.0f, h - ph - 94.0f);
        _popX = px; _popY = py; _popW = pw; _popH = ph; _popVisible = true;

        uint accent = SubjectColor(idx);
        uint trackBg = ParseUtil.ParseColor("#FFE8E1D4");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        uint muted = ParseUtil.ParseColor("#FF68707A");
        uint teal = ParseUtil.ParseColor("#FF157A8E");
        uint amber = ParseUtil.ParseColor("#FFC8721A");
        uint redSoft = ParseUtil.ParseColor("#FFB63B32");

        // Soft shadow + warm elevated paper card
        dc.FillRoundedRect(px + 2.0f, py + 7.0f, pw, ph, 14.0f, 14.0f, ParseUtil.ParseColor("#1A2C261F"));
        dc.FillRoundedRect(px, py, pw, ph, 14.0f, 14.0f, _glassCardGrad);
        dc.StrokeRoundedRect(px, py, pw, ph, 14.0f, 14.0f, ParseUtil.ParseColor("#FFD8D1C4"), 1.3f);
        dc.DrawLine(px + 18.0f, py + 1.2f, px + pw - 18.0f, py + 1.2f, ParseUtil.ParseColor("#88FFFFFF"), 1.0f);

        // Triangular speech-bubble notch
        float notchY = Math.Clampf(ey, py + 38.0f, py + ph - 38.0f);
        if (placeLeft)
        {
            dc.DrawPath("M 0 0 L 100 50 L 0 100 Z", px + pw - 1.0f, notchY - 9.0f, 12.0f, 18.0f, ParseUtil.ParseColor("#FFFEFDFB"), ParseUtil.ParseColor("#FFD8D1C4"), 1.3f);
            dc.DrawLine(px + pw - 0.5f, notchY - 7.5f, px + pw - 0.5f, notchY + 7.5f, ParseUtil.ParseColor("#FFFEFDFB"), 2.5f);
        }
        else
        {
            dc.DrawPath("M 100 0 L 0 50 L 100 100 Z", px - 11.0f, notchY - 9.0f, 12.0f, 18.0f, ParseUtil.ParseColor("#FFFEFDFB"), ParseUtil.ParseColor("#FFD8D1C4"), 1.3f);
            dc.DrawLine(px + 0.5f, notchY - 7.5f, px + 0.5f, notchY + 7.5f, ParseUtil.ParseColor("#FFFEFDFB"), 2.5f);
        }

        if (idx == 1)
        {
            int totalDone = PhysicsG8APassed + PhysicsG8BPassed + MathG8APassed + MathG8BPassed + ChemG9APassed + ChemG9BPassed;
        float allFrac = (float)totalDone / 114.0f;
            int pct = (int)((float)totalDone * 100.0f / 43.0f + 0.5f);

            DrawMiniBookIcon(dc, px + 16.0f, py + 16.0f, accent);
            DrawTextMid(dc, "物理 · 苏科版 (2024–2026修订)", px + 38.0f, py + 12.0f, pw - 52.0f, 22.0f, "Droid Sans Fallback", 12.6f, ink, HorizontalAlignment.Left);

            // Smooth continuous MTSDF SVG mastery ring aligned DEAD-CENTER inside StrokeEllipse track!
            float rCx = px + pw - 38.0f;
            float rCy = py + 60.0f;
            float rRing = 23.0f;
            float ringW = 4.4f;
            dc.StrokeEllipse(rCx, rCy, rRing, rRing, trackBg, ringW);
            if (totalDone > 0)
            {
                DrawSmoothArc(dc, rCx, rCy, rRing - ringW * 0.5f, -90.0f, 360.0f * ((float)totalDone / 43.0f), accent, ringW);
            }
            DrawTextMid(dc, pct + "%", rCx - rRing, rCy - 12.0f, rRing * 2.0f, 24.0f, "Consolas", 12.0f, ink, HorizontalAlignment.Center);

            dc.DrawLine(px + 16.0f, py + 41.0f, px + pw - 74.0f, py + 41.0f, ParseUtil.ParseColor("#33355470"), 1.0f);

            float barW = pw - 32.0f;
            // G8A bar
            DrawTextMid(dc, "八上", px + 16.0f, py + 84.0f, 80.0f, 18.0f, "Droid Sans Fallback", 12.0f, ink, HorizontalAlignment.Left);
            float g8aRight = PhysicsG8APassed >= 22 ? (px + pw - 34.0f) : (px + pw - 16.0f);
            DrawTextMid(dc, PhysicsG8APassed + "/22 节", g8aRight - 76.0f, py + 84.0f, 76.0f, 18.0f, "Droid Sans Fallback", 11.4f, PhysicsG8APassed >= 22 ? teal : accent, HorizontalAlignment.Right);
            if (PhysicsG8APassed >= 22) { DrawCheckIcon(dc, px + pw - 29.0f, py + 87.0f, 12.0f, teal, 1.8f); }
            dc.FillRoundedRect(px + 16.0f, py + 106.0f, barW, 5.5f, 2.75f, 2.75f, trackBg);
            if (PhysicsG8APassed > 0)
            {
                dc.FillRoundedRect(px + 16.0f, py + 106.0f, barW * ((float)PhysicsG8APassed / 22.0f), 5.5f, 2.75f, 2.75f, accent);
            }

            // G8B bar
            DrawTextMid(dc, "八下", px + 16.0f, py + 119.0f, 80.0f, 18.0f, "Droid Sans Fallback", 12.0f, ink, HorizontalAlignment.Left);
            float g8bRight = PhysicsG8BPassed >= 21 ? (px + pw - 34.0f) : (px + pw - 16.0f);
            DrawTextMid(dc, PhysicsG8BPassed + "/21 节", g8bRight - 76.0f, py + 119.0f, 76.0f, 18.0f, "Droid Sans Fallback", 11.4f, PhysicsG8BPassed >= 21 ? teal : amber, HorizontalAlignment.Right);
            if (PhysicsG8BPassed >= 21) { DrawCheckIcon(dc, px + pw - 29.0f, py + 122.0f, 12.0f, teal, 1.8f); }
            dc.FillRoundedRect(px + 16.0f, py + 141.0f, barW, 5.5f, 2.75f, 2.75f, trackBg);
            if (PhysicsG8BPassed > 0)
            {
                dc.FillRoundedRect(px + 16.0f, py + 141.0f, barW * ((float)PhysicsG8BPassed / 21.0f), 5.5f, 2.75f, 2.75f, accent);
            }

            // G9 Zhongkao Capstone bar
            DrawTextMid(dc, "中考压轴专题", px + 16.0f, py + 154.0f, 100.0f, 18.0f, "Droid Sans Fallback", 12.0f, ink, HorizontalAlignment.Left);
            DrawTextMid(dc, "8 专题已上线", px + pw - 92.0f, py + 154.0f, 76.0f, 18.0f, "Droid Sans Fallback", 11.2f, teal, HorizontalAlignment.Right);
            dc.FillRoundedRect(px + 16.0f, py + 175.0f, barW, 5.5f, 2.75f, 2.75f, teal);

            // Misconception badge row
            dc.DrawLine(px + 16.0f, py + 188.0f, px + pw - 16.0f, py + 188.0f, ParseUtil.ParseColor("#33355470"), 1.0f);
            if (PhysicsOpenTags > 0)
            {
                DrawTextMid(dc, "待攻克迷思：", px + 16.0f, py + 194.0f, 92.0f, 22.0f, "Droid Sans Fallback", 11.8f, amber, HorizontalAlignment.Left);
                dc.FillRoundedRect(px + 94.0f, py + 195.0f, 44.0f, 20.0f, 5.0f, 5.0f, ParseUtil.ParseColor("#44EF5350"));
                dc.StrokeRoundedRect(px + 94.0f, py + 195.0f, 44.0f, 20.0f, 5.0f, 5.0f, redSoft, 1.0f);
                DrawTextMid(dc, PhysicsOpenTags + " 项", px + 94.0f, py + 195.0f, 44.0f, 20.0f, "Droid Sans Fallback", 11.0f, ParseUtil.ParseColor("#FFFFB0A8"), HorizontalAlignment.Center);
                dc.DrawPath("M 20 10 L 80 10 L 80 90 L 50 70 L 20 90 Z", px + pw - 30.0f, py + 197.0f, 12.0f, 15.0f, ParseUtil.ParseColor("#CCEF6D6D"), ParseUtil.ParseColor("#FFFFC0B8"), 1.0f);
            }
            else
            {
                DrawTextMid(dc, "当前无待复盘迷思，继续保持！", px + 16.0f, py + 194.0f, pw - 32.0f, 22.0f, "Droid Sans Fallback", 11.6f, teal, HorizontalAlignment.Left);
            }

            // Glossy gradient cyan CTA button with centered text & crisp SVG arrow
            float btnY = py + ph - 44.0f;
            dc.FillRoundedRect(px + 14.0f, btnY, pw - 28.0f, 32.0f, 8.0f, 8.0f, _ctaGrad);
            dc.StrokeRoundedRect(px + 14.0f, btnY, pw - 28.0f, 32.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#AAFFFFFF"), 1.0f);
            DrawTextMid(dc, "打开物理课本架", px + 14.0f, btnY, pw - 52.0f, 32.0f, "Droid Sans Fallback", 13.0f, ParseUtil.ParseColor("#FFFFFFFF"), HorizontalAlignment.Center);
            DrawArrowRightIcon(dc, px + pw - 56.0f, btnY + 9.5f, 13.0f, ParseUtil.ParseColor("#FFFFFFFF"), 2.0f);
            return;
        }

        if (idx == 0)
        {
            int mathTotal = MathG8APassed + MathG8BPassed;
            int mathPct = (int)((float)mathTotal * 100.0f / 42.0f + 0.5f);
            DrawMiniBookIcon(dc, px + 16.0f, py + 16.0f, accent);
            DrawTextMid(dc, "数学 · 苏科版 (2024新课标 · 附人教)", px + 38.0f, py + 12.0f, pw - 52.0f, 22.0f, "Droid Sans Fallback", 12.0f, ink, HorizontalAlignment.Left);

            float rCx = px + pw - 38.0f;
            float rCy = py + 60.0f;
            float rRing = 23.0f;
            float ringW = 4.4f;
            dc.StrokeEllipse(rCx, rCy, rRing, rRing, trackBg, ringW);
            if (mathTotal > 0)
            {
                DrawSmoothArc(dc, rCx, rCy, rRing - ringW * 0.5f, -90.0f, 360.0f * ((float)mathTotal / 42.0f), accent, ringW);
            }
            DrawTextMid(dc, mathPct + "%", rCx - rRing, rCy - 12.0f, rRing * 2.0f, 24.0f, "Consolas", 12.0f, ink, HorizontalAlignment.Center);
            dc.DrawLine(px + 16.0f, py + 41.0f, px + pw - 74.0f, py + 41.0f, ParseUtil.ParseColor("#33355470"), 1.0f);

            float barW = pw - 32.0f;
            DrawTextMid(dc, "八上 (第1-5章)", px + 16.0f, py + 84.0f, 110.0f, 18.0f, "Droid Sans Fallback", 12.0f, ink, HorizontalAlignment.Left);
            DrawTextMid(dc, MathG8APassed + "/19 节", px + pw - 92.0f, py + 84.0f, 76.0f, 18.0f, "Droid Sans Fallback", 11.4f, MathG8APassed >= 19 ? teal : accent, HorizontalAlignment.Right);
            dc.FillRoundedRect(px + 16.0f, py + 106.0f, barW, 5.5f, 2.75f, 2.75f, trackBg);
            if (MathG8APassed > 0)
            {
                dc.FillRoundedRect(px + 16.0f, py + 106.0f, barW * ((float)MathG8APassed / 19.0f), 5.5f, 2.75f, 2.75f, accent);
            }

            DrawTextMid(dc, "八下 (第6-11章)", px + 16.0f, py + 122.0f, 114.0f, 18.0f, "Droid Sans Fallback", 12.0f, ink, HorizontalAlignment.Left);
            DrawTextMid(dc, MathG8BPassed + "/23 节", px + pw - 92.0f, py + 122.0f, 76.0f, 18.0f, "Droid Sans Fallback", 11.4f, MathG8BPassed >= 23 ? teal : amber, HorizontalAlignment.Right);
            dc.FillRoundedRect(px + 16.0f, py + 144.0f, barW, 5.5f, 2.75f, 2.75f, trackBg);
            if (MathG8BPassed > 0)
            {
                dc.FillRoundedRect(px + 16.0f, py + 144.0f, barW * ((float)MathG8BPassed / 23.0f), 5.5f, 2.75f, 2.75f, amber);
            }

            dc.DrawLine(px + 16.0f, py + 164.0f, px + pw - 16.0f, py + 164.0f, ParseUtil.ParseColor("#33355470"), 1.0f);
            DrawTextMid(dc, MathOpenTags > 0 ? ("待攻克数学迷思：" + MathOpenTags + " 项") : "初二 42 节 + 九年级中考压轴 8 项已上线！", px + 16.0f, py + 174.0f, pw - 32.0f, 22.0f, "Droid Sans Fallback", 11.4f, MathOpenTags > 0 ? amber : teal, HorizontalAlignment.Left);

            float btnY = py + ph - 44.0f;
            dc.FillRoundedRect(px + 14.0f, btnY, pw - 28.0f, 32.0f, 8.0f, 8.0f, _ctaGrad);
            dc.StrokeRoundedRect(px + 14.0f, btnY, pw - 28.0f, 32.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#AAFFFFFF"), 1.0f);
            DrawTextMid(dc, "打开数学课本架", px + 14.0f, btnY, pw - 52.0f, 32.0f, "Droid Sans Fallback", 13.0f, ParseUtil.ParseColor("#FFFFFFFF"), HorizontalAlignment.Center);
            DrawArrowRightIcon(dc, px + pw - 56.0f, btnY + 9.5f, 13.0f, ParseUtil.ParseColor("#FFFFFFFF"), 2.0f);
            return;
        }

        if (idx == 2)
        {
            int chemTotal = ChemG9APassed + ChemG9BPassed;
            int chemPct = (int)((float)chemTotal * 100.0f / 29.0f + 0.5f);
            DrawMiniBookIcon(dc, px + 16.0f, py + 16.0f, accent);
            DrawTextMid(dc, "化学 · 沪教版 (2024新课标 · 附人教)", px + 38.0f, py + 12.0f, pw - 52.0f, 22.0f, "Droid Sans Fallback", 12.0f, ink, HorizontalAlignment.Left);

            float rCx = px + pw - 38.0f;
            float rCy = py + 60.0f;
            float rRing = 23.0f;
            float ringW = 4.4f;
            dc.StrokeEllipse(rCx, rCy, rRing, rRing, trackBg, ringW);
            if (chemTotal > 0)
            {
                DrawSmoothArc(dc, rCx, rCy, rRing - ringW * 0.5f, -90.0f, 360.0f * ((float)chemTotal / 29.0f), accent, ringW);
            }
            DrawTextMid(dc, chemPct + "%", rCx - rRing, rCy - 12.0f, rRing * 2.0f, 24.0f, "Consolas", 12.0f, ink, HorizontalAlignment.Center);
            dc.DrawLine(px + 16.0f, py + 41.0f, px + pw - 74.0f, py + 41.0f, ParseUtil.ParseColor("#33355470"), 1.0f);

            float barW = pw - 32.0f;
            DrawTextMid(dc, "九上 (第1-5章)", px + 16.0f, py + 84.0f, 110.0f, 18.0f, "Droid Sans Fallback", 12.0f, ink, HorizontalAlignment.Left);
            DrawTextMid(dc, ChemG9APassed + "/16 节", px + pw - 92.0f, py + 84.0f, 76.0f, 18.0f, "Droid Sans Fallback", 11.4f, ChemG9APassed >= 16 ? teal : accent, HorizontalAlignment.Right);
            dc.FillRoundedRect(px + 16.0f, py + 106.0f, barW, 5.5f, 2.75f, 2.75f, trackBg);
            if (ChemG9APassed > 0)
            {
                dc.FillRoundedRect(px + 16.0f, py + 106.0f, barW * ((float)ChemG9APassed / 16.0f), 5.5f, 2.75f, 2.75f, accent);
            }

            DrawTextMid(dc, "九下 (第6-9章)", px + 16.0f, py + 122.0f, 110.0f, 18.0f, "Droid Sans Fallback", 12.0f, ink, HorizontalAlignment.Left);
            DrawTextMid(dc, ChemG9BPassed + "/13 节", px + pw - 92.0f, py + 122.0f, 76.0f, 18.0f, "Droid Sans Fallback", 11.4f, ChemG9BPassed >= 13 ? teal : amber, HorizontalAlignment.Right);
            dc.FillRoundedRect(px + 16.0f, py + 144.0f, barW, 5.5f, 2.75f, 2.75f, trackBg);
            if (ChemG9BPassed > 0)
            {
                dc.FillRoundedRect(px + 16.0f, py + 144.0f, barW * ((float)ChemG9BPassed / 13.0f), 5.5f, 2.75f, 2.75f, amber);
            }

            dc.DrawLine(px + 16.0f, py + 164.0f, px + pw - 16.0f, py + 164.0f, ParseUtil.ParseColor("#33355470"), 1.0f);
            DrawTextMid(dc, ChemOpenTags > 0 ? ("待攻克化学迷思：" + ChemOpenTags + " 项") : "九上/九下 29 节 + 中考压轴 8 专题已上线！", px + 16.0f, py + 174.0f, pw - 32.0f, 22.0f, "Droid Sans Fallback", 11.4f, ChemOpenTags > 0 ? amber : teal, HorizontalAlignment.Left);

            float btnY = py + ph - 44.0f;
            dc.FillRoundedRect(px + 14.0f, btnY, pw - 28.0f, 32.0f, 8.0f, 8.0f, _ctaGrad);
            dc.StrokeRoundedRect(px + 14.0f, btnY, pw - 28.0f, 32.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#AAFFFFFF"), 1.0f);
            DrawTextMid(dc, "打开化学课本架", px + 14.0f, btnY, pw - 52.0f, 32.0f, "Droid Sans Fallback", 13.0f, ParseUtil.ParseColor("#FFFFFFFF"), HorizontalAlignment.Center);
            DrawArrowRightIcon(dc, px + pw - 56.0f, btnY + 9.5f, 13.0f, ParseUtil.ParseColor("#FFFFFFFF"), 2.0f);
            return;
        }

        string subDesc = idx == 0 ? "苏科版六册 · 数与代数 / 图形与几何 / 函数图像"
            : (idx == 2 ? "沪教版九年级上下册 · 微粒构成 / 溶液 / 酸碱盐"
            : (idx == 3 ? "苏科版七八年级四册 · 细胞 / 生理 / 遗传与生态"
            : (idx == 4 ? "统编版六册通史 · 中国古近现代史 / 世界文明"
            : "人教版七八年级 · 地图 / 世界地理 / 中国与江苏乡土")));
        DrawTextMid(dc, SubjectTitle(idx), px + 16.0f, py + 14.0f, pw - 32.0f, 24.0f, "Droid Sans Fallback", 14.5f, accent, HorizontalAlignment.Left);
        DrawTextMid(dc, "江苏初中同步教材规划", px + 16.0f, py + 42.0f, pw - 32.0f, 20.0f, "Droid Sans Fallback", 11.8f, ink, HorizontalAlignment.Left);
        dc.DrawText(subDesc, px + 16.0f, py + 68.0f, pw - 32.0f, 36.0f, "Droid Sans Fallback", 11.2f, muted, HorizontalAlignment.Left, VerticalAlignment.Top);
        dc.FillRoundedRect(px + 16.0f, py + 114.0f, pw - 32.0f, 5.5f, 2.75f, 2.75f, trackBg);
        DrawTextMid(dc, "当前学习进度：0%（学科课本架即将开放）", px + 16.0f, py + 126.0f, pw - 32.0f, 20.0f, "Droid Sans Fallback", 11.0f, muted, HorizontalAlignment.Left);
        DrawTextMid(dc, "提示：请点击「数学 / 物理 / 化学」进入已上线课程", px + 16.0f, py + 152.0f, pw - 32.0f, 20.0f, "Droid Sans Fallback", 11.0f, teal, HorizontalAlignment.Left);
    }

    private void DrawConstellationDots(DrawingContext dc, float w, float h)
    {
        uint dotCol = ParseUtil.ParseColor("#88A9A091");
        uint lineCol = ParseUtil.ParseColor("#44C9C0B0");
        float lx0 = w * 0.09f; float ly0 = h * 0.25f;
        float lx1 = w * 0.14f; float ly1 = h * 0.16f;
        float lx2 = w * 0.06f; float ly2 = h * 0.56f;
        float lx3 = w * 0.11f; float ly3 = h * 0.77f;
        float lx4 = w * 0.19f; float ly4 = h * 0.73f;
        dc.DrawLine(lx0, ly0, lx1, ly1, lineCol, 1.0f);
        dc.DrawLine(lx0, ly0, _cx[0], _cy[0], lineCol, 1.0f);
        dc.DrawLine(lx2, ly2, lx3, ly3, lineCol, 1.0f);
        dc.DrawLine(lx3, ly3, lx4, ly4, lineCol, 1.0f);
        dc.DrawLine(lx2, ly2, _cx[3], _cy[3], lineCol, 1.0f);
        dc.FillEllipse(lx0, ly0, 2.2f, 2.2f, dotCol);
        dc.FillEllipse(lx1, ly1, 2.0f, 2.0f, dotCol);
        dc.FillEllipse(lx2, ly2, 2.0f, 2.0f, dotCol);
        dc.FillEllipse(lx3, ly3, 2.6f, 2.6f, dotCol);
        dc.FillEllipse(lx4, ly4, 2.0f, 2.0f, dotCol);

        float rx0 = w * 0.87f; float ry0 = h * 0.20f;
        float rx1 = w * 0.92f; float ry1 = h * 0.26f;
        float rx2 = w * 0.94f; float ry2 = h * 0.52f;
        float rx3 = w * 0.88f; float ry3 = h * 0.78f;
        float rx4 = w * 0.81f; float ry4 = h * 0.73f;
        dc.DrawLine(rx0, ry0, rx1, ry1, lineCol, 1.0f);
        dc.DrawLine(rx0, ry0, _cx[2], _cy[2], lineCol, 1.0f);
        dc.DrawLine(rx1, ry1, rx2, ry2, lineCol, 1.0f);
        dc.DrawLine(rx2, ry2, rx3, ry3, lineCol, 1.0f);
        dc.DrawLine(rx3, ry3, rx4, ry4, lineCol, 1.0f);
        dc.DrawLine(rx3, ry3, _cx[5], _cy[5], lineCol, 1.0f);
        dc.FillEllipse(rx0, ry0, 2.4f, 2.4f, dotCol);
        dc.FillEllipse(rx1, ry1, 2.0f, 2.0f, dotCol);
        dc.FillEllipse(rx2, ry2, 2.2f, 2.2f, dotCol);
        dc.FillEllipse(rx3, ry3, 2.6f, 2.6f, dotCol);
        dc.FillEllipse(rx4, ry4, 2.0f, 2.0f, dotCol);

        dc.FillEllipse(w * 0.34f, h * 0.22f, 2.0f, 2.0f, dotCol);
        dc.FillEllipse(w * 0.65f, h * 0.23f, 2.0f, 2.0f, dotCol);
        dc.DrawLine(w * 0.34f, h * 0.22f, _cx[1], _cy[1], lineCol, 1.0f);
        dc.DrawLine(w * 0.65f, h * 0.23f, _cx[1], _cy[1], lineCol, 1.0f);
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth;
        float h = this.ActualHeight;
        if (w < 200.0f || h < 200.0f) { return; }
        ComputeLayout(w, h);
        _popVisible = false;

        uint bg = ParseUtil.ParseColor("#FFF6F2E9");
        uint grid = ParseUtil.ParseColor("#FFECE6D9");
        uint orbit = ParseUtil.ParseColor("#55BFB7A7");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        uint muted = ParseUtil.ParseColor("#FF68707A");
        uint cyan = ParseUtil.ParseColor("#FF1D9CB5");
        uint track = ParseUtil.ParseColor("#FFE5DED1");

        // 1. Warm editorial paper background + soft ivory/pastel radial glow
        dc.FillRect(0.0f, 0.0f, w, h, bg);
        dc.FillRect(0.0f, 0.0f, w, h, _bgNebula);
        dc.FillRect(0.0f, 0.0f, w, h, _bgCenterGlow);

        float gx = 46.0f;
        while (gx < w) { dc.DrawLine(gx, 0.0f, gx, h, grid, 0.65f); gx = gx + 46.0f; }
        float gy = 46.0f;
        while (gy < h) { dc.DrawLine(0.0f, gy, w, gy, grid, 0.65f); gy = gy + 46.0f; }

        // 2. Subtle paper-sketch lattice + double orbital rings
        float midX = w * 0.50f;
        float midY = h * 0.49f;
        DrawConstellationDots(dc, w, h);
        dc.StrokeEllipse(midX, midY, w * 0.39f, h * 0.22f, orbit, 1.3f);
        dc.StrokeEllipse(midX, midY + 4.0f, w * 0.22f, h * 0.14f, ParseUtil.ParseColor("#38CFC7B8"), 1.0f);
        dc.DrawLine(_cx[0], _cy[0], _cx[1], _cy[1], orbit, 1.0f);
        dc.DrawLine(_cx[1], _cy[1], _cx[2], _cy[2], orbit, 1.0f);
        dc.DrawLine(_cx[0], _cy[0], _cx[4], _cy[4], ParseUtil.ParseColor("#3CC5BDAD"), 1.0f);
        dc.DrawLine(_cx[2], _cy[2], _cx[4], _cy[4], ParseUtil.ParseColor("#3CC5BDAD"), 1.0f);
        dc.DrawLine(_cx[1], _cy[1], _cx[3], _cy[3], ParseUtil.ParseColor("#35C5BDAD"), 1.0f);
        dc.DrawLine(_cx[1], _cy[1], _cx[5], _cy[5], ParseUtil.ParseColor("#35C5BDAD"), 1.0f);

        // 3. Six Layered Luminous Glass Subject Portals (RadialGradientBrush blooms + MTSDF arcs)
        float physFrac = (float)(PhysicsG8APassed + PhysicsG8BPassed) / 43.0f;
        int i = 0;
        while (i < 6)
        {
            float cx = _cx[i];
            float cy = _cy[i];
            bool isHover = (i == HoveredIndex);
            bool isHero = (i == 1);
            uint col = i >= 3 ? ParseUtil.ParseColor("#FF90969A") : SubjectColor(i);
            uint hi = i >= 3 ? ParseUtil.ParseColor("#FFB9BEC0") : SubjectRimHi(i);
            float pulse = (isHover || isHero) ? (Math.Sinf(_animTime * 2.4f + (float)i) * 3.0f) : 0.0f;
            float r = _emblemR + (isHero ? 5.0f : 0.0f) + (isHover ? 4.0f : 0.0f);

            // Smooth RadialGradientBrush ambient halo (zero banding!)
            float haloR = r + (isHero || isHover ? 48.0f : 38.0f) + pulse;
            dc.FillEllipse(cx, cy, haloR, haloR, _haloBrushes[i]);

            // Subtle twinkling sparkles around hero/hovered portal
            if (isHero || isHover)
            {
                float sp = _animTime * 0.9f + (float)i;
                dc.FillEllipse(cx - r * 0.96f, cy - r * 0.85f + Math.Sinf(sp) * 2.5f, 2.2f, 2.2f, hi);
                dc.FillEllipse(cx + r * 0.92f, cy - r * 0.92f + Math.Cosf(sp) * 2.5f, 1.8f, 1.8f, hi);
                dc.FillEllipse(cx - r * 1.15f, cy + r * 0.12f, 1.8f, 1.8f, col);
                dc.FillEllipse(cx + r * 1.12f, cy + r * 0.30f, 2.0f, 2.0f, hi);
            }

            // Smooth RadialGradientBrush glass interior disc
            dc.FillEllipse(cx, cy, r, r, _discBrushes[i]);

            // Layered concentric bezel rings + silky-smooth MTSDF specular arcs (dead-center on StrokeEllipse)
            float bezelW = isHover || isHero ? 5.0f : 4.0f;
            dc.StrokeEllipse(cx, cy, r + 12.0f, r + 12.0f, ParseUtil.ParseColor("#3322405A"), 1.2f);
            dc.StrokeEllipse(cx, cy, r + 6.5f, r + 6.5f, col, bezelW);
            DrawSmoothArc(dc, cx, cy, r + 6.5f - bezelW * 0.5f, -155.0f, 108.0f, hi, 2.2f);
            DrawSmoothArc(dc, cx, cy, r + 11.4f, -65.0f, 110.0f, col, 2.0f);
            dc.StrokeEllipse(cx, cy, r - 3.5f, r - 3.5f, ParseUtil.ParseColor("#88FFFFFF"), 1.1f);
            dc.StrokeEllipse(cx, cy, r - 8.5f, r - 8.5f, col, 1.3f);

            // Live smooth progress arc on Physics hero outer track
            if (isHero)
            {
                DrawSmoothArc(dc, cx, cy, r + 17.5f, -90.0f, 359.0f * (physFrac > 0.04f ? physFrac : 0.08f), hi, 2.4f);
            }

            DrawSubjectIcon(dc, i, cx, cy, r, col, hi);

            // Clean centered single-line label beneath paper medallion
            DrawTextMid(dc, SubjectTitle(i) + (i >= 3 ? " · 规划中" : ""), cx - 96.0f, cy + r + 18.0f, 192.0f, 24.0f, "Droid Sans Fallback", isHover || isHero ? 15.5f : 14.5f, isHero || isHover ? ink : ParseUtil.ParseColor("#FF464E56"), HorizontalAlignment.Center);

            i = i + 1;
        }

        // 4. Bottom Floating Resume Warm Paper Capsule (vertically centered!)
        int totalDone = PhysicsG8APassed + PhysicsG8BPassed + MathG8APassed + MathG8BPassed + ChemG9APassed + ChemG9BPassed;
        float allFrac = (float)totalDone / 114.0f;
        int pctAll = (int)(allFrac * 100.0f + 0.5f);
        dc.FillRoundedRect(_resumeX + 2.0f, _resumeY + 5.0f, _resumeW, _resumeH, 14.0f, 14.0f, ParseUtil.ParseColor("#1A2C261F"));
        dc.FillRoundedRect(_resumeX, _resumeY, _resumeW, _resumeH, 14.0f, 14.0f, _hoverResume ? ParseUtil.ParseColor("#FFFEFDFB") : ParseUtil.ParseColor("#F5FCFBF7"));
        dc.StrokeRoundedRect(_resumeX, _resumeY, _resumeW, _resumeH, 14.0f, 14.0f, _hoverResume ? cyan : ParseUtil.ParseColor("#FFD8D1C4"), _hoverResume ? 1.5f : 1.15f);

        DrawMiniBookIcon(dc, _resumeX + 22.0f, _resumeY + 20.0f, cyan);
        DrawTextMid(dc, "最近学习：" + RecentTitle, _resumeX + 46.0f, _resumeY, _resumeW - 310.0f, _resumeH, "Droid Sans Fallback", 14.0f, ink, HorizontalAlignment.Left);

        float pBarX = _resumeX + _resumeW - 252.0f;
        DrawTextMid(dc, "三科总进度 " + pctAll + "%", pBarX, _resumeY + 9.0f, 118.0f, 18.0f, "Droid Sans Fallback", 11.2f, muted, HorizontalAlignment.Left);
        dc.FillRoundedRect(pBarX, _resumeY + 31.0f, 110.0f, 6.0f, 3.0f, 3.0f, track);
        if (totalDone > 0)
        {
            dc.FillRoundedRect(pBarX, _resumeY + 31.0f, 110.0f * allFrac, 6.0f, 3.0f, 3.0f, cyan);
        }

        float btnX = _resumeX + _resumeW - 122.0f;
        float btnY = _resumeY + 11.0f;
        dc.FillRoundedRect(btnX, btnY, 106.0f, 32.0f, 8.0f, 8.0f, _ctaGrad);
        dc.StrokeRoundedRect(btnX, btnY, 106.0f, 32.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#AAFFFFFF"), 1.0f);
        dc.DrawPath("M 20 15 L 85 50 L 20 85 Z", btnX + 14.0f, btnY + 10.0f, 10.0f, 12.0f, ParseUtil.ParseColor("#FFFFFFFF"), ParseUtil.ParseColor("#FFFFFFFF"), 0.8f);
        DrawTextMid(dc, "继续学习", btnX + 26.0f, btnY, 72.0f, 32.0f, "Droid Sans Fallback", 13.0f, ParseUtil.ParseColor("#FFFFFFFF"), HorizontalAlignment.Center);

        if (HoveredIndex >= 0 && HoveredIndex < 6)
        {
            DrawHoverPopover(dc, HoveredIndex, w, h);
        }
    }
}
