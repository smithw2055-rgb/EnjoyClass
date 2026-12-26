module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// App Home Page: Jiangsu Junior High Multi-Subject Portal with Live Hover Progress Popover.
// Displays 6 Jiangsu curriculum subject emblems (Math, Physics, Chemistry, Biology, History, Geography)
// in a clean constellation. Hovering any subject reveals a floating progress popover card;
// clicking Physics enters the dedicated SuKe Physics Knowledge Tree.
public class SubjectPortalCanvas : CustomDrawElement
{
    public Action<int> OnSubjectSelected; // 0=Math, 1=Physics, 2=Chem, 3=Bio, 4=History, 5=Geo
    public Action OnResumeClicked;

    public int PhysicsG8APassed { get; set; } = 0;   // 0..22
    public int PhysicsG8BPassed { get; set; } = 0;   // 0..21
    public int PhysicsOpenTags { get; set; } = 0;    // active/relapsed count
    public string RecentTitle { get; set; } = "八上 第一章 声现象";
    public int HoveredIndex { get; private set; } = -1;

    private float _animTime = 0.0f;
    private float[] _cx;
    private float[] _cy;
    private float _emblemR = 54.0f;
    private float _resumeX = 0.0f;
    private float _resumeY = 0.0f;
    private float _resumeW = 0.0f;
    private float _resumeH = 48.0f;
    private bool _hoverResume = false;

    public SubjectPortalCanvas() : base()
    {
        this.Focusable = true;
        _cx = new float[6];
        _cy = new float[6];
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
        float spanX = Math.Clampf(w * 0.27f, 220.0f, 360.0f);
        float topY = h * 0.34f;
        float botY = h * 0.68f;
        _emblemR = Math.Clampf(h * 0.088f, 44.0f, 60.0f);

        // Top row: Math (0), Physics (1, slightly elevated focal hero), Chemistry (2)
        _cx[0] = midX - spanX;
        _cy[0] = topY + 12.0f;
        _cx[1] = midX;
        _cy[1] = topY - 12.0f;
        _cx[2] = midX + spanX;
        _cy[2] = topY + 12.0f;

        // Bottom row: Biology (3), History (4), Geography (5)
        _cx[3] = midX - spanX * 0.92f;
        _cy[3] = botY;
        _cx[4] = midX;
        _cy[4] = botY + 18.0f;
        _cx[5] = midX + spanX * 0.92f;
        _cy[5] = botY;

        _resumeW = Math.Clampf(w * 0.56f, 520.0f, 760.0f);
        _resumeX = (w - _resumeW) * 0.5f;
        _resumeY = h - 66.0f;
        _resumeH = 48.0f;
    }

    private int HitTestSubject(float lx, float ly)
    {
        float rHit = _emblemR + 18.0f;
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

    public override void OnMouseMove(MouseEventArgs e)
    {
        float w = this.ActualWidth;
        float h = this.ActualHeight;
        if (w < 200.0f || h < 200.0f) { return; }
        ComputeLayout(w, h);
        float lx = e.X - this.LayoutX;
        float ly = e.Y - this.LayoutY;
        int hit = HitTestSubject(lx, ly);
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

    private uint SubjectColor(int idx)
    {
        if (idx == 0) { return ParseUtil.ParseColor("#FF3B82F6"); } // Math: Cobalt
        if (idx == 1) { return ParseUtil.ParseColor("#FF38D9F5"); } // Physics: Cyan
        if (idx == 2) { return ParseUtil.ParseColor("#FFA855F7"); } // Chemistry: Violet
        if (idx == 3) { return ParseUtil.ParseColor("#FF2DD4BF"); } // Biology: Emerald
        if (idx == 4) { return ParseUtil.ParseColor("#FFFFB65E"); } // History: Amber
        return ParseUtil.ParseColor("#FF818CF8");                  // Geography: Indigo
    }

    private uint SubjectGlowColor(int idx)
    {
        if (idx == 0) { return ParseUtil.ParseColor("#243B82F6"); }
        if (idx == 1) { return ParseUtil.ParseColor("#2E38D9F5"); }
        if (idx == 2) { return ParseUtil.ParseColor("#24A855F7"); }
        if (idx == 3) { return ParseUtil.ParseColor("#242DD4BF"); }
        if (idx == 4) { return ParseUtil.ParseColor("#24FFB65E"); }
        return ParseUtil.ParseColor("#24818CF8");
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

    private void DrawArc(DrawingContext dc, float cx, float cy, float r, float frac, uint col, float thick)
    {
        float clamped = Math.Clampf(frac, 0.0f, 1.0f);
        if (clamped <= 0.005f) { return; }
        int steps = (int)(44.0f * clamped);
        if (steps < 2) { steps = 2; }
        float startA = -1.5707963f;
        float sweep = clamped * 6.2831853f;
        float px = cx + r * Math.Cosf(startA);
        float py = cy + r * Math.Sinf(startA);
        int i = 1;
        while (i <= steps)
        {
            float a = startA + sweep * ((float)i / (float)steps);
            float nx = cx + r * Math.Cosf(a);
            float ny = cy + r * Math.Sinf(a);
            dc.DrawLine(px, py, nx, ny, col, thick);
            px = nx;
            py = ny;
            i = i + 1;
        }
    }

    private void DrawSubjectIcon(DrawingContext dc, int idx, float cx, float cy, float r, uint col)
    {
        float s = r * 0.44f;
        if (idx == 0)
        {
            // Math: Coordinate axes + parabola curve
            dc.DrawLine(cx - s, cy + s * 0.7f, cx + s, cy + s * 0.7f, col, 1.8f);
            dc.DrawLine(cx, cy + s * 0.9f, cx, cy - s * 0.9f, col, 1.8f);
            float prevX = cx - s * 0.8f;
            float prevY = cy - s * 0.7f;
            int k = 1;
            while (k <= 8)
            {
                float u = -1.0f + 2.0f * ((float)k / 8.0f);
                float nx = cx + u * s * 0.8f;
                float ny = cy + s * 0.65f - u * u * s * 1.35f;
                dc.DrawLine(prevX, prevY, nx, ny, col, 2.2f);
                prevX = nx;
                prevY = ny;
                k = k + 1;
            }
            return;
        }
        if (idx == 1)
        {
            // Physics: Atom orbits + glowing nucleus
            dc.StrokeEllipse(cx, cy, s * 1.05f, s * 0.42f, col, 1.8f);
            dc.StrokeEllipse(cx, cy, s * 0.42f, s * 1.05f, col, 1.8f);
            dc.FillEllipse(cx, cy, s * 0.24f, s * 0.24f, col);
            dc.FillEllipse(cx + s * 0.82f, cy - s * 0.22f, 3.0f, 3.0f, ParseUtil.ParseColor("#FFFFB65E"));
            return;
        }
        if (idx == 2)
        {
            // Chemistry: Erlenmeyer flask + bubble dots
            dc.DrawLine(cx - s * 0.28f, cy - s * 0.85f, cx + s * 0.28f, cy - s * 0.85f, col, 2.0f);
            dc.DrawLine(cx - s * 0.22f, cy - s * 0.85f, cx - s * 0.22f, cy - s * 0.25f, col, 1.8f);
            dc.DrawLine(cx + s * 0.22f, cy - s * 0.85f, cx + s * 0.22f, cy - s * 0.25f, col, 1.8f);
            dc.DrawLine(cx - s * 0.22f, cy - s * 0.25f, cx - s * 0.82f, cy + s * 0.82f, col, 1.8f);
            dc.DrawLine(cx + s * 0.22f, cy - s * 0.25f, cx + s * 0.82f, cy + s * 0.82f, col, 1.8f);
            dc.DrawLine(cx - s * 0.82f, cy + s * 0.82f, cx + s * 0.82f, cy + s * 0.82f, col, 2.0f);
            dc.FillEllipse(cx - s * 0.18f, cy + s * 0.42f, 3.0f, 3.0f, col);
            dc.FillEllipse(cx + s * 0.22f, cy + s * 0.54f, 2.5f, 2.5f, col);
            return;
        }
        if (idx == 3)
        {
            // Biology: Double helix strands
            int k = 0;
            while (k < 6)
            {
                float y0 = cy - s * 0.85f + (float)k * (s * 0.34f);
                float dx = Math.Sinf((float)k * 1.15f) * s * 0.58f;
                dc.DrawLine(cx - dx, y0, cx + dx, y0, col, 1.4f);
                dc.FillEllipse(cx - dx, y0, 2.8f, 2.8f, col);
                dc.FillEllipse(cx + dx, y0, 2.8f, 2.8f, col);
                k = k + 1;
            }
            return;
        }
        if (idx == 4)
        {
            // History: Scroll + timeline bar
            dc.StrokeRoundedRect(cx - s * 0.72f, cy - s * 0.78f, s * 1.44f, s * 1.56f, 4.0f, 4.0f, col, 1.8f);
            dc.DrawLine(cx - s * 0.42f, cy - s * 0.30f, cx + s * 0.42f, cy - s * 0.30f, col, 1.6f);
            dc.DrawLine(cx - s * 0.42f, cy + s * 0.08f, cx + s * 0.42f, cy + s * 0.08f, col, 1.6f);
            dc.DrawLine(cx - s * 0.42f, cy + s * 0.44f, cx + s * 0.22f, cy + s * 0.44f, col, 1.6f);
            return;
        }
        // Geography: Compass globe
        dc.StrokeEllipse(cx, cy, s * 0.88f, s * 0.88f, col, 1.8f);
        dc.StrokeEllipse(cx, cy, s * 0.40f, s * 0.88f, col, 1.2f);
        dc.DrawLine(cx - s * 0.88f, cy, cx + s * 0.88f, cy, col, 1.2f);
        dc.DrawLine(cx - s * 0.32f, cy + s * 0.32f, cx + s * 0.42f, cy - s * 0.42f, ParseUtil.ParseColor("#FF38D9F5"), 2.2f);
    }

    private void DrawHoverPopover(DrawingContext dc, int idx, float w, float h)
    {
        float pw = 296.0f;
        float ph = idx == 1 ? 236.0f : 178.0f;
        float ex = _cx[idx];
        float ey = _cy[idx];

        // Position beside the hovered emblem; flip left for right-column emblems
        bool placeLeft = (ex + _emblemR + pw + 28.0f > w);
        float px = placeLeft ? (ex - _emblemR - pw - 22.0f) : (ex + _emblemR + 22.0f);
        float py = Math.Clampf(ey - ph * 0.42f, 52.0f, h - ph - 82.0f);

        uint accent = SubjectColor(idx);
        uint cardBg = ParseUtil.ParseColor("#F0112233");
        uint trackBg = ParseUtil.ParseColor("#FF1D3248");
        uint ink = ParseUtil.ParseColor("#FFE8F4FC");
        uint muted = ParseUtil.ParseColor("#FF9DB1C6");
        uint teal = ParseUtil.ParseColor("#FF4CDCC9");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");

        // Drop halo + card body
        dc.FillRoundedRect(px + 3.0f, py + 5.0f, pw, ph, 12.0f, 12.0f, ParseUtil.ParseColor("#88040A12"));
        dc.FillRoundedRect(px, py, pw, ph, 12.0f, 12.0f, cardBg);
        dc.StrokeRoundedRect(px, py, pw, ph, 12.0f, 12.0f, accent, 1.6f);

        // Connector line from emblem to popover
        float anchorX = placeLeft ? (px + pw) : px;
        float edgeX = placeLeft ? (ex - _emblemR - 4.0f) : (ex + _emblemR + 4.0f);
        dc.DrawLine(edgeX, ey, anchorX, Math.Clampf(ey, py + 24.0f, py + ph - 24.0f), accent, 1.8f);

        if (idx == 1)
        {
            int totalDone = PhysicsG8APassed + PhysicsG8BPassed;
            int pct = (int)((float)totalDone * 100.0f / 43.0f + 0.5f);
            dc.DrawText("物理 · 苏科版 (2024-2026修订)", px + 14.0f, py + 12.0f, pw - 86.0f, 20.0f, "Droid Sans Fallback", 13.0f, ink);

            // Top-right mini mastery ring
            float rCx = px + pw - 34.0f;
            float rCy = py + 38.0f;
            dc.StrokeEllipse(rCx, rCy, 22.0f, 22.0f, trackBg, 4.0f);
            DrawArc(dc, rCx, rCy, 22.0f, (float)totalDone / 43.0f, accent, 4.2f);
            dc.DrawText(pct + "%", rCx - 14.0f, rCy - 7.0f, 34.0f, 16.0f, "Droid Sans Fallback", 11.0f, accent);

            // G8A bar
            float barW = pw - 28.0f;
            dc.DrawText("八上 (1-5章)", px + 14.0f, py + 56.0f, 120.0f, 17.0f, "Droid Sans Fallback", 11.5f, muted);
            dc.DrawText(PhysicsG8APassed + " / 22 节", px + pw - 92.0f, py + 56.0f, 78.0f, 17.0f, "Droid Sans Fallback", 11.5f, accent);
            dc.FillRoundedRect(px + 14.0f, py + 76.0f, barW, 7.0f, 3.5f, 3.5f, trackBg);
            if (PhysicsG8APassed > 0)
            {
                dc.FillRoundedRect(px + 14.0f, py + 76.0f, barW * ((float)PhysicsG8APassed / 22.0f), 7.0f, 3.5f, 3.5f, accent);
            }

            // G8B bar
            dc.DrawText("八下 (6-10章)", px + 14.0f, py + 94.0f, 120.0f, 17.0f, "Droid Sans Fallback", 11.5f, muted);
            dc.DrawText(PhysicsG8BPassed + " / 21 节", px + pw - 92.0f, py + 94.0f, 78.0f, 17.0f, "Droid Sans Fallback", 11.5f, amber);
            dc.FillRoundedRect(px + 14.0f, py + 114.0f, barW, 7.0f, 3.5f, 3.5f, trackBg);
            if (PhysicsG8BPassed > 0)
            {
                dc.FillRoundedRect(px + 14.0f, py + 114.0f, barW * ((float)PhysicsG8BPassed / 21.0f), 7.0f, 3.5f, 3.5f, amber);
            }

            // G9 bar
            dc.DrawText("九上 / 九下 (11-18章)", px + 14.0f, py + 132.0f, 160.0f, 17.0f, "Droid Sans Fallback", 11.5f, muted);
            dc.DrawText("待探索", px + pw - 62.0f, py + 132.0f, 48.0f, 17.0f, "Droid Sans Fallback", 11.0f, muted);
            dc.FillRoundedRect(px + 14.0f, py + 152.0f, barW, 6.0f, 3.0f, 3.0f, trackBg);

            // Misconception counter
            string mcTxt = PhysicsOpenTags > 0 ? ("待攻克迷思：" + PhysicsOpenTags + " 项") : "当前无待复盘迷思，继续保持！";
            dc.DrawText(mcTxt, px + 14.0f, py + 168.0f, pw - 28.0f, 18.0f, "Droid Sans Fallback", 11.5f, PhysicsOpenTags > 0 ? amber : teal);

            // CTA pill
            dc.FillRoundedRect(px + 14.0f, py + ph - 40.0f, pw - 28.0f, 28.0f, 7.0f, 7.0f, ParseUtil.ParseColor("#FF195872"));
            dc.StrokeRoundedRect(px + 14.0f, py + ph - 40.0f, pw - 28.0f, 28.0f, 7.0f, 7.0f, accent, 1.2f);
            dc.DrawText("点击进入苏科版物理知识树 →", px + 56.0f, py + ph - 34.0f, pw - 80.0f, 18.0f, "Droid Sans Fallback", 12.5f, ink);
            return;
        }

        // Other Jiangsu junior high subjects (planned curriculum preview)
        string subDesc = idx == 0 ? "苏科版六册 · 数与代数 / 图形与几何 / 函数图像"
            : (idx == 2 ? "沪教版九年级上下册 · 微粒构成 / 溶液 / 酸碱盐"
            : (idx == 3 ? "苏科版七八年级四册 · 细胞 / 生理 / 遗传与生态"
            : (idx == 4 ? "统编版六册通史 · 中国古近现代史 / 世界文明"
            : "人教版七八年级 · 地图 / 世界地理 / 中国与江苏乡土")));
        dc.DrawText(SubjectTitle(idx), px + 14.0f, py + 14.0f, pw - 28.0f, 20.0f, "Droid Sans Fallback", 14.0f, accent);
        dc.DrawText("江苏初中同步教材规划", px + 14.0f, py + 40.0f, pw - 28.0f, 17.0f, "Droid Sans Fallback", 11.5f, ink);
        dc.DrawText(subDesc, px + 14.0f, py + 64.0f, pw - 28.0f, 36.0f, "Droid Sans Fallback", 11.5f, muted);
        dc.FillRoundedRect(px + 14.0f, py + 108.0f, pw - 28.0f, 6.0f, 3.0f, 3.0f, trackBg);
        dc.DrawText("当前学习进度：0%（学科知识树即将开放）", px + 14.0f, py + 122.0f, pw - 28.0f, 18.0f, "Droid Sans Fallback", 11.0f, muted);
        dc.DrawText("提示：请点击中央「物理」进入已上线知识树", px + 14.0f, py + 148.0f, pw - 28.0f, 18.0f, "Droid Sans Fallback", 11.0f, ParseUtil.ParseColor("#FF38D9F5"));
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth;
        float h = this.ActualHeight;
        if (w < 200.0f || h < 200.0f) { return; }
        ComputeLayout(w, h);

        uint bg = ParseUtil.ParseColor("#FF0B1623");
        uint grid = ParseUtil.ParseColor("#FF132436");
        uint orbit = ParseUtil.ParseColor("#FF1D344B");
        uint ink = ParseUtil.ParseColor("#FFE8F4FC");
        uint muted = ParseUtil.ParseColor("#FF8FA6BC");
        uint cyan = ParseUtil.ParseColor("#FF38D9F5");
        uint track = ParseUtil.ParseColor("#FF1A2F44");

        // 1. Blueprint background
        dc.FillRoundedRect(0.0f, 0.0f, w, h, 0.0f, 0.0f, bg);
        float gx = 48.0f;
        while (gx < w)
        {
            dc.DrawLine(gx, 0.0f, gx, h, grid, 0.7f);
            gx = gx + 48.0f;
        }
        float gy = 48.0f;
        while (gy < h)
        {
            dc.DrawLine(0.0f, gy, w, gy, grid, 0.7f);
            gy = gy + 48.0f;
        }

        // Top subtitle banner
        dc.DrawText("江苏初中全学科研学入口 · 指向任意学科查看实时学习进度，点击进入单科知识树", 28.0f, 16.0f, w - 56.0f, 22.0f, "Droid Sans Fallback", 13.0f, muted);

        // 2. Subtle constellation orbital ellipses & inter-subject lattice lines
        float midX = w * 0.50f;
        float midY = h * 0.50f;
        dc.StrokeEllipse(midX, midY, w * 0.36f, h * 0.25f, orbit, 1.2f);
        dc.StrokeEllipse(midX, midY, w * 0.23f, h * 0.16f, ParseUtil.ParseColor("#661D344B"), 1.0f);
        dc.DrawLine(_cx[0], _cy[0], _cx[1], _cy[1], orbit, 1.0f);
        dc.DrawLine(_cx[1], _cy[1], _cx[2], _cy[2], orbit, 1.0f);
        dc.DrawLine(_cx[1], _cy[1], _cx[3], _cy[3], orbit, 1.0f);
        dc.DrawLine(_cx[1], _cy[1], _cx[4], _cy[4], orbit, 1.0f);
        dc.DrawLine(_cx[1], _cy[1], _cx[5], _cy[5], orbit, 1.0f);

        // 3. Six Subject Portals
        float physFrac = (float)(PhysicsG8APassed + PhysicsG8BPassed) / 43.0f;
        int i = 0;
        while (i < 6)
        {
            float cx = _cx[i];
            float cy = _cy[i];
            bool isHover = (i == HoveredIndex);
            bool isActiveSubj = (i == 1);
            uint col = SubjectColor(i);
            float pulse = (isHover || isActiveSubj) ? (Math.Sinf(_animTime * 2.6f + (float)i) * 3.0f) : 0.0f;
            float r = _emblemR + (isHover ? 5.0f : 0.0f);

            // Outer ambient glow
            if (isHover || isActiveSubj)
            {
                dc.FillEllipse(cx, cy, r + 18.0f + pulse, r + 18.0f + pulse, SubjectGlowColor(i));
            }
            // Core disc & track ring
            dc.FillEllipse(cx, cy, r, r, isActiveSubj ? ParseUtil.ParseColor("#FF12283D") : ParseUtil.ParseColor("#FF101E2E"));
            dc.StrokeEllipse(cx, cy, r + 7.0f, r + 7.0f, track, 4.0f);
            dc.StrokeEllipse(cx, cy, r, r, isHover ? col : (isActiveSubj ? col : ParseUtil.ParseColor("#88466480")), isHover ? 2.6f : 1.8f);

            // Mastery progress arc (live for Physics; subtle preview ring for planned subjects)
            if (isActiveSubj)
            {
                DrawArc(dc, cx, cy, r + 7.0f, physFrac > 0.02f ? physFrac : 0.06f, col, 4.5f);
            }
            else
            {
                dc.StrokeEllipse(cx, cy, r + 7.0f, r + 7.0f, ParseUtil.ParseColor("#44354E68"), 1.5f);
            }

            // Icon inside emblem
            DrawSubjectIcon(dc, i, cx, cy, r, isActiveSubj || isHover ? col : ParseUtil.ParseColor("#AA8DA6BF"));

            // Label & status tag below emblem
            string title = SubjectTitle(i);
            dc.DrawText(title, cx - 72.0f, cy + r + 16.0f, 144.0f, 20.0f, "Droid Sans Fallback", isHover || isActiveSubj ? 14.0f : 13.0f, isActiveSubj || isHover ? ink : muted);
            if (isActiveSubj)
            {
                int pct = (int)(physFrac * 100.0f + 0.5f);
                dc.DrawText("已上线 · 已学 " + (PhysicsG8APassed + PhysicsG8BPassed) + "/43 节 (" + pct + "%)", cx - 96.0f, cy + r + 38.0f, 192.0f, 18.0f, "Droid Sans Fallback", 11.2f, cyan);
            }
            else
            {
                dc.DrawText("江苏教材 · 规划中", cx - 64.0f, cy + r + 38.0f, 128.0f, 18.0f, "Droid Sans Fallback", 11.0f, ParseUtil.ParseColor("#FF637B94"));
            }
            i = i + 1;
        }

        // 4. Bottom floating resume bar
        dc.FillRoundedRect(_resumeX, _resumeY, _resumeW, _resumeH, 10.0f, 10.0f, _hoverResume ? ParseUtil.ParseColor("#FF183148") : ParseUtil.ParseColor("#FF122334"));
        dc.StrokeRoundedRect(_resumeX, _resumeY, _resumeW, _resumeH, 10.0f, 10.0f, _hoverResume ? cyan : ParseUtil.ParseColor("#FF2A445E"), _hoverResume ? 1.6f : 1.0f);
        dc.DrawText("最近学习：" + RecentTitle, _resumeX + 18.0f, _resumeY + 14.0f, _resumeW - 250.0f, 20.0f, "Droid Sans Fallback", 13.0f, ink);

        float pBarX = _resumeX + _resumeW - 236.0f;
        dc.DrawText("物理进度", pBarX, _resumeY + 9.0f, 64.0f, 15.0f, "Droid Sans Fallback", 10.5f, muted);
        dc.FillRoundedRect(pBarX, _resumeY + 27.0f, 104.0f, 6.0f, 3.0f, 3.0f, track);
        if (physFrac > 0.0f)
        {
            dc.FillRoundedRect(pBarX, _resumeY + 27.0f, 104.0f * physFrac, 6.0f, 3.0f, 3.0f, cyan);
        }

        float btnX = _resumeX + _resumeW - 116.0f;
        dc.FillRoundedRect(btnX, _resumeY + 9.0f, 102.0f, 30.0f, 7.0f, 7.0f, ParseUtil.ParseColor("#FF1A607D"));
        dc.StrokeRoundedRect(btnX, _resumeY + 9.0f, 102.0f, 30.0f, 7.0f, 7.0f, cyan, 1.2f);
        dc.DrawText("继续学习 →", btnX + 16.0f, _resumeY + 15.0f, 80.0f, 18.0f, "Droid Sans Fallback", 12.0f, ink);

        // 5. Floating Hover Popover Card (rendered last on top)
        if (HoveredIndex >= 0 && HoveredIndex < 6)
        {
            DrawHoverPopover(dc, HoveredIndex, w, h);
        }
    }
}
