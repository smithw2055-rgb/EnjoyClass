module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Single-Subject Knowledge Tree Canvas strictly aligned with Jiangsu SuKe Edition Physics (18 Chapters across 4 Semesters).
// Lush organic 4-strand glowing botanical tree architecture with clear 4-state learning visuals:
//   0 = UNLEARNED   (dim slate disc, muted dashed hollow ring, subtle icon, no bright bloom unless selected)
//   1 = IN_PROGRESS (breathing radial bloom, glowing partial progress arc, amber status dot)
//   2 = MASTERED    (radiant full bloom, solid double ring, bright white icon, emerald ✓ checkmark badge)
//   3 = LOCKED (G9) (translucent slate disc, faint dashed outline, mini lock icon at top-right)
public class PhysicsKnowledgeTreeCanvas : CustomDrawElement
{
    public Action<int> OnChapterSelected; // 0..17 (Chapter 1..18)

    public int SelectedChapter { get; private set; } = 8; // Default Ch9 压强和浮力
    public int HoveredChapter { get; private set; } = -1;
    public int SemesterFilter { get; private set; } = 0;  // 0=All, 1=G8A, 2=G8B, 3=G9A, 4=G9B
    public bool AnimPlaying { get; private set; } = true;
    public float AnimSpeed { get; private set; } = 1.0f;
    public float Zoom { get; private set; } = 1.0f;
    public float GrowthProgress { get; private set; } = 1.0f;

    private float _clock = 0.0f;
    private int[] _nodeState;   // 0=Unlearned, 1=InProgress, 2=Mastered, 3=Locked
    private int[] _nodePassed;
    private int[] _nodeTotal;
    private float[] _nx;
    private float[] _ny;
    private float[] _sx;
    private float[] _sy;
    private float _nodeR = 29.0f;

    private RadialGradientBrush _treeNebula;
    private RadialGradientBrush _rootGlow;
    private RadialGradientBrush _trunkGlow;
    private RadialGradientBrush[] _semHalo;
    private RadialGradientBrush[] _semDisc;

    public PhysicsKnowledgeTreeCanvas() : base()
    {
        this.Focusable = true;
        _nodeState = new int[18];
        _nodePassed = new int[18];
        _nodeTotal = new int[18];
        _nx = new float[18];
        _ny = new float[18];
        _sx = new float[18];
        _sy = new float[18];

        int[] totals = new int[18];
        totals[0] = 4; totals[1] = 4; totals[2] = 5; totals[3] = 5; totals[4] = 4;
        totals[5] = 4; totals[6] = 4; totals[7] = 3; totals[8] = 5; totals[9] = 5;
        totals[10] = 5; totals[11] = 4; totals[12] = 4; totals[13] = 4;
        totals[14] = 4; totals[15] = 4; totals[16] = 3; totals[17] = 4;
        int i = 0;
        while (i < 18)
        {
            _nodeTotal[i] = totals[i];
            _nodePassed[i] = 0;
            _nodeState[i] = i >= 10 ? 3 : 0;
            i = i + 1;
        }
        InitTreeCoordinates();
        InitBrushes();
    }

    private void InitBrushes()
    {
        _treeNebula = new RadialGradientBrush(0.50f, 0.46f, 0.52f, 0.52f);
        _treeNebula.AddStop(ParseUtil.ParseColor("#3218486B"), 0.0f);
        _treeNebula.AddStop(ParseUtil.ParseColor("#16112E48"), 0.55f);
        _treeNebula.AddStop(ParseUtil.ParseColor("#0007131E"), 1.0f);

        _trunkGlow = new RadialGradientBrush(0.50f, 0.62f, 0.22f, 0.28f);
        _trunkGlow.AddStop(ParseUtil.ParseColor("#2E2898C0"), 0.0f);
        _trunkGlow.AddStop(ParseUtil.ParseColor("#0007131E"), 1.0f);

        _rootGlow = new RadialGradientBrush(0.50f, 0.80f, 0.24f, 0.16f);
        _rootGlow.AddStop(ParseUtil.ParseColor("#3A247CA0"), 0.0f);
        _rootGlow.AddStop(ParseUtil.ParseColor("#0007131E"), 1.0f);

        _semHalo = new RadialGradientBrush[4];
        _semDisc = new RadialGradientBrush[4];
        int s = 0;
        while (s < 4)
        {
            RadialGradientBrush hb = new RadialGradientBrush(0.50f, 0.50f, 0.50f, 0.50f);
            RadialGradientBrush db = new RadialGradientBrush(0.50f, 0.34f, 0.66f, 0.66f);
            if (s == 0)
            {
                hb.AddStop(ParseUtil.ParseColor("#7838D9F5"), 0.0f);
                hb.AddStop(ParseUtil.ParseColor("#3238D9F5"), 0.48f);
                hb.AddStop(ParseUtil.ParseColor("#0038D9F5"), 1.0f);
                db.AddStop(ParseUtil.ParseColor("#FF184D70"), 0.0f);
                db.AddStop(ParseUtil.ParseColor("#FF091E32"), 1.0f);
            }
            else if (s == 1)
            {
                hb.AddStop(ParseUtil.ParseColor("#78FFB84D"), 0.0f);
                hb.AddStop(ParseUtil.ParseColor("#34FFB84D"), 0.48f);
                hb.AddStop(ParseUtil.ParseColor("#00FFB84D"), 1.0f);
                db.AddStop(ParseUtil.ParseColor("#FF50381A"), 0.0f);
                db.AddStop(ParseUtil.ParseColor("#FF1E1409"), 1.0f);
            }
            else if (s == 2)
            {
                hb.AddStop(ParseUtil.ParseColor("#782BE0B8"), 0.0f);
                hb.AddStop(ParseUtil.ParseColor("#322BE0B8"), 0.48f);
                hb.AddStop(ParseUtil.ParseColor("#002BE0B8"), 1.0f);
                db.AddStop(ParseUtil.ParseColor("#FF134843"), 0.0f);
                db.AddStop(ParseUtil.ParseColor("#FF092023"), 1.0f);
            }
            else
            {
                hb.AddStop(ParseUtil.ParseColor("#78A876FF"), 0.0f);
                hb.AddStop(ParseUtil.ParseColor("#32A876FF"), 0.48f);
                hb.AddStop(ParseUtil.ParseColor("#00A876FF"), 1.0f);
                db.AddStop(ParseUtil.ParseColor("#FF382362"), 0.0f);
                db.AddStop(ParseUtil.ParseColor("#FF170E2E"), 1.0f);
            }
            _semHalo[s] = hb;
            _semDisc[s] = db;
            s = s + 1;
        }
    }

    public override string GetTypeName() { return "PhysicsKnowledgeTreeCanvas"; }

    private void InitTreeCoordinates()
    {
        // Upper-Left Canopy: G8A (Ch1..5, cyan-blue)
        _nx[0] = -0.53f; _ny[0] = 0.14f; // 声现象
        _nx[1] = -0.32f; _ny[1] = 0.09f; // 光现象
        _nx[2] = -0.12f; _ny[2] = 0.17f; // 折射与透镜
        _nx[3] = -0.74f; _ny[3] = 0.25f; // 物态变化
        _nx[4] = -0.45f; _ny[4] = 0.34f; // 物体的运动

        // Lower-Left Canopy: G8B (Ch6..10, amber-gold)
        _nx[5] = -0.68f; _ny[5] = 0.52f; // 物质属性
        _nx[6] = -0.44f; _ny[6] = 0.50f; // 力
        _nx[7] = -0.82f; _ny[7] = 0.66f; // 力与运动
        _nx[8] = -0.57f; _ny[8] = 0.75f; // 压强和浮力
        _nx[9] = -0.27f; _ny[9] = 0.73f; // 粒子到宇宙

        // Upper-Right Canopy: G9A (Ch11..14, emerald-teal)
        _nx[10] = 0.16f; _ny[10] = 0.13f; // 简单机械和功
        _nx[11] = 0.47f; _ny[11] = 0.09f; // 机械能和内能
        _nx[12] = 0.74f; _ny[12] = 0.21f; // 简单电路
        _nx[13] = 0.49f; _ny[13] = 0.34f; // 欧姆定律

        // Lower-Right Canopy: G9B (Ch15..18, violet-purple)
        _nx[14] = 0.55f; _ny[14] = 0.50f; // 电功和电热
        _nx[15] = 0.80f; _ny[15] = 0.59f; // 电和磁
        _nx[16] = 0.34f; _ny[16] = 0.72f; // 电磁波
        _nx[17] = 0.64f; _ny[17] = 0.75f; // 能源与可持续
    }

    public void SetChapterProgress(int chIdx, int state, int passed, int total)
    {
        if (chIdx < 0 || chIdx >= 18) { return; }
        _nodeState[chIdx] = state;
        _nodePassed[chIdx] = passed;
        if (total > 0) { _nodeTotal[chIdx] = total; }
        InvalidateDraw();
    }

    public int GetChapterState(int chIdx)
    {
        if (chIdx < 0 || chIdx >= 18) { return 3; }
        return _nodeState[chIdx];
    }

    public void SelectChapter(int chIdx)
    {
        if (chIdx < 0 || chIdx >= 18) { return; }
        SelectedChapter = chIdx;
        InvalidateDraw();
    }

    public void SetSemesterFilter(int filter)
    {
        SemesterFilter = filter < 0 ? 0 : (filter > 4 ? 4 : filter);
        InvalidateDraw();
    }

    public void ReplayGrowth()
    {
        GrowthProgress = 0.02f;
        AnimPlaying = true;
        InvalidateDraw();
    }

    public void TogglePlay()
    {
        AnimPlaying = !AnimPlaying;
        if (AnimPlaying && GrowthProgress >= 0.999f) { GrowthProgress = 0.02f; }
        InvalidateDraw();
    }

    public void CycleSpeed()
    {
        if (AnimSpeed < 1.25f) { AnimSpeed = 1.5f; }
        else if (AnimSpeed < 1.75f) { AnimSpeed = 2.0f; }
        else { AnimSpeed = 1.0f; }
        InvalidateDraw();
    }

    public void AdjustZoom(float delta)
    {
        Zoom = Math.Clampf(Zoom + delta, 0.80f, 1.30f);
        InvalidateDraw();
    }

    public void ResetZoom()
    {
        Zoom = 1.0f;
        InvalidateDraw();
    }

    public void StepAnim(float dt)
    {
        if (!AnimPlaying) { return; }
        _clock = _clock + dt * AnimSpeed;
        if (_clock > 628.3185f) { _clock = _clock - 628.3185f; }
        if (GrowthProgress < 1.0f)
        {
            GrowthProgress = Math.Clampf(GrowthProgress + dt * 0.45f * AnimSpeed, 0.0f, 1.0f);
        }
        InvalidateDraw();
    }

    private int ChapterSemester(int chIdx)
    {
        if (chIdx < 5) { return 1; }
        if (chIdx < 10) { return 2; }
        if (chIdx < 14) { return 3; }
        return 4;
    }

    private uint SemesterAccent(int sem)
    {
        if (sem == 1) { return ParseUtil.ParseColor("#FF38D9F5"); }
        if (sem == 2) { return ParseUtil.ParseColor("#FFFFB84D"); }
        if (sem == 3) { return ParseUtil.ParseColor("#FF2BE0B8"); }
        return ParseUtil.ParseColor("#FFA876FF");
    }

    private uint SemesterOuterHalo(int sem)
    {
        if (sem == 1) { return ParseUtil.ParseColor("#1B38D9F5"); }
        if (sem == 2) { return ParseUtil.ParseColor("#1BFFB84D"); }
        if (sem == 3) { return ParseUtil.ParseColor("#1B2BE0B8"); }
        return ParseUtil.ParseColor("#1BA876FF");
    }

    private uint SemesterSoftGlow(int sem)
    {
        if (sem == 1) { return ParseUtil.ParseColor("#3838D9F5"); }
        if (sem == 2) { return ParseUtil.ParseColor("#38FFB84D"); }
        if (sem == 3) { return ParseUtil.ParseColor("#362BE0B8"); }
        return ParseUtil.ParseColor("#36A876FF");
    }

    private uint SemesterMidGlow(int sem)
    {
        if (sem == 1) { return ParseUtil.ParseColor("#7838D9F5"); }
        if (sem == 2) { return ParseUtil.ParseColor("#78FFB84D"); }
        if (sem == 3) { return ParseUtil.ParseColor("#742BE0B8"); }
        return ParseUtil.ParseColor("#74A876FF");
    }

    private uint SemesterCore(int sem)
    {
        if (sem == 1) { return ParseUtil.ParseColor("#FFD8FAFF"); }
        if (sem == 2) { return ParseUtil.ParseColor("#FFFFECC0"); }
        if (sem == 3) { return ParseUtil.ParseColor("#FFC6FFF0"); }
        return ParseUtil.ParseColor("#FFE8DAFF");
    }

    public static string ChapterShortName(int chIdx)
    {
        if (chIdx == 0) { return "声现象"; }
        if (chIdx == 1) { return "光现象"; }
        if (chIdx == 2) { return "折射与透镜"; }
        if (chIdx == 3) { return "物态变化"; }
        if (chIdx == 4) { return "物体的运动"; }
        if (chIdx == 5) { return "物质属性"; }
        if (chIdx == 6) { return "力"; }
        if (chIdx == 7) { return "力与运动"; }
        if (chIdx == 8) { return "压强和浮力"; }
        if (chIdx == 9) { return "粒子到宇宙"; }
        if (chIdx == 10) { return "简单机械和功"; }
        if (chIdx == 11) { return "机械能和内能"; }
        if (chIdx == 12) { return "简单电路"; }
        if (chIdx == 13) { return "欧姆定律"; }
        if (chIdx == 14) { return "电功和电热"; }
        if (chIdx == 15) { return "电和磁"; }
        if (chIdx == 16) { return "电磁波"; }
        return "能源与可持续";
    }

    private void ComputeScreenCoords(float w, float h)
    {
        float cx = w * 0.50f;
        float cy = h * 0.485f;
        float halfW = (w * 0.465f) * Zoom;
        float spanH = (h * 0.855f) * Zoom;
        float topY = cy - spanH * 0.50f;
        _nodeR = Math.Clampf(Math.Sqrtf(w * h) * 0.0365f * Zoom, 24.0f, 33.0f);

        int i = 0;
        while (i < 18)
        {
            _sx[i] = cx + _nx[i] * halfW;
            _sy[i] = topY + _ny[i] * spanH;
            i = i + 1;
        }
    }

    private int HitTestNode(float lx, float ly)
    {
        float rHit = _nodeR + 12.0f;
        float r2 = rHit * rHit;
        int i = 0;
        while (i < 18)
        {
            float dx = lx - _sx[i];
            float dy = ly - _sy[i];
            if (dx * dx + dy * dy <= r2) { return i; }
            i = i + 1;
        }
        return -1;
    }

    public override void OnMouseMove(MouseEventArgs e)
    {
        float w = this.ActualWidth;
        float h = this.ActualHeight;
        if (w < 200.0f || h < 200.0f) { return; }
        ComputeScreenCoords(w, h);
        int hit = HitTestNode(e.X - this.LayoutX, e.Y - this.LayoutY);
        if (hit != HoveredChapter)
        {
            HoveredChapter = hit;
            InvalidateDraw();
        }
    }

    public override void OnMouseLeftButtonDown(MouseButtonEventArgs e)
    {
        float w = this.ActualWidth;
        float h = this.ActualHeight;
        if (w < 200.0f || h < 200.0f) { return; }
        ComputeScreenCoords(w, h);
        int hit = HitTestNode(e.X - this.LayoutX, e.Y - this.LayoutY);
        if (hit >= 0)
        {
            SelectedChapter = hit;
            InvalidateDraw();
            var cb = OnChapterSelected;
            if (cb != null) { cb(hit); }
            e.Handled = true;
        }
    }

    private void DrawTextMid(DrawingContext dc, string text, float x, float y, float w, float h, string font, float size, uint col, HorizontalAlignment hAlign)
    {
        float ty = y + (h - size * 1.22f) * 0.5f;
        dc.DrawText(text, x, ty, w, h, font, size, col, hAlign, VerticalAlignment.Top);
    }

    private float EvalCubicX(float x0, float c1x, float c2x, float x1, float t)
    {
        float u = 1.0f - t;
        return u * u * u * x0 + 3.0f * u * u * t * c1x + 3.0f * u * t * t * c2x + t * t * t * x1;
    }

    private float EvalCubicY(float y0, float c1y, float c2y, float y1, float t)
    {
        float u = 1.0f - t;
        return u * u * u * y0 + 3.0f * u * u * t * c1y + 3.0f * u * t * t * c2y + t * t * t * y1;
    }

    private float EvalCubicDX(float x0, float c1x, float c2x, float x1, float t)
    {
        float u = 1.0f - t;
        return 3.0f * u * u * (c1x - x0) + 6.0f * u * t * (c2x - c1x) + 3.0f * t * t * (x1 - c2x);
    }

    private float EvalCubicDY(float y0, float c1y, float c2y, float y1, float t)
    {
        float u = 1.0f - t;
        return 3.0f * u * u * (c1y - y0) + 6.0f * u * t * (c2y - c1y) + 3.0f * t * t * (y1 - c2y);
    }

    private void DrawTaperedRibbon(DrawingContext dc, float x0, float y0, float c1x, float c1y, float c2x, float c2y, float x1, float y1, float w0, float w1, uint fillCol)
    {
        int steps = 16;
        float[] lx = new float[17];
        float[] ly = new float[17];
        float[] rx = new float[17];
        float[] ry = new float[17];
        float minX = 99999.0f;
        float maxX = -99999.0f;
        float minY = 99999.0f;
        float maxY = -99999.0f;

        int i = 0;
        while (i <= steps)
        {
            float t = (float)i / (float)steps;
            float px = EvalCubicX(x0, c1x, c2x, x1, t);
            float py = EvalCubicY(y0, c1y, c2y, y1, t);
            float dx = EvalCubicDX(x0, c1x, c2x, x1, t);
            float dy = EvalCubicDY(y0, c1y, c2y, y1, t);
            float len = Math.Sqrtf(dx * dx + dy * dy);
            float nx = len > 0.001f ? (-dy / len) : 0.0f;
            float ny = len > 0.001f ? (dx / len) : 1.0f;
            float hw = (w0 + (w1 - w0) * (t * 0.85f + t * t * 0.15f)) * 0.5f;
            float ax = px + nx * hw;
            float ay = py + ny * hw;
            float bx = px - nx * hw;
            float by = py - ny * hw;
            lx[i] = ax; ly[i] = ay;
            rx[i] = bx; ry[i] = by;
            if (ax < minX) { minX = ax; }
            if (ax > maxX) { maxX = ax; }
            if (bx < minX) { minX = bx; }
            if (bx > maxX) { maxX = bx; }
            if (ay < minY) { minY = ay; }
            if (ay > maxY) { maxY = ay; }
            if (by < minY) { minY = by; }
            if (by > maxY) { maxY = by; }
            i = i + 1;
        }

        string d = "M " + lx[0] + " " + ly[0];
        int j = 1;
        while (j <= steps)
        {
            d = d + " L " + lx[j] + " " + ly[j];
            j = j + 1;
        }
        int k = steps;
        while (k >= 0)
        {
            d = d + " L " + rx[k] + " " + ry[k];
            k = k - 1;
        }
        d = d + " Z";
        float bw = maxX - minX;
        float bh = maxY - minY;
        dc.DrawPath(d, minX, minY, bw < 1.0f ? 1.0f : bw, bh < 1.0f ? 1.0f : bh, fillCol, 0u, 0.0f);
    }

    private void DrawTaperedOrganicBeam(DrawingContext dc, float x0, float y0, float c1x, float c1y, float c2x, float c2y, float x1, float y1, float w0, float w1, int sem, bool dimmed)
    {
        if (dimmed)
        {
            DrawTaperedRibbon(dc, x0, y0, c1x, c1y, c2x, c2y, x1, y1, w0 * 0.42f, w1 * 0.42f, ParseUtil.ParseColor("#22486078"));
            return;
        }
        DrawTaperedRibbon(dc, x0, y0, c1x, c1y, c2x, c2y, x1, y1, w0 * 4.2f, w1 * 3.8f, SemesterOuterHalo(sem));
        DrawTaperedRibbon(dc, x0, y0, c1x, c1y, c2x, c2y, x1, y1, w0 * 2.6f, w1 * 2.3f, SemesterOuterHalo(sem));
        DrawTaperedRibbon(dc, x0, y0, c1x, c1y, c2x, c2y, x1, y1, w0 * 1.65f, w1 * 1.50f, SemesterSoftGlow(sem));
        DrawTaperedRibbon(dc, x0, y0, c1x, c1y, c2x, c2y, x1, y1, w0 * 1.05f, w1 * 1.00f, SemesterMidGlow(sem));
        DrawTaperedRibbon(dc, x0, y0, c1x, c1y, c2x, c2y, x1, y1, w0 * 0.62f, w1 * 0.60f, SemesterAccent(sem));
        DrawTaperedRibbon(dc, x0, y0, c1x, c1y, c2x, c2y, x1, y1, w0 * 0.28f, w1 * 0.28f, SemesterCore(sem));
    }

    private void DrawBranchTwig(DrawingContext dc, float px0, float py0, float pc1x, float pc1y, float pc2x, float pc2y, float px1, float py1, float tStart, float txEnd, float tyEnd, float wBase, float wTip, int sem, bool dimmed)
    {
        float sx = EvalCubicX(px0, pc1x, pc2x, px1, tStart);
        float sy = EvalCubicY(py0, pc1y, pc2y, py1, tStart);
        float dx = EvalCubicDX(px0, pc1x, pc2x, px1, tStart);
        float dy = EvalCubicDY(py0, pc1y, pc2y, py1, tStart);
        float tLen = Math.Sqrtf(dx * dx + dy * dy);
        float ux = tLen > 0.001f ? (dx / tLen) : 0.0f;
        float uy = tLen > 0.001f ? (dy / tLen) : -1.0f;
        float dist = Math.Sqrtf((txEnd - sx) * (txEnd - sx) + (tyEnd - sy) * (tyEnd - sy));
        float c1x = sx + ux * dist * 0.34f;
        float c1y = sy + uy * dist * 0.34f;
        float c2x = sx + (txEnd - sx) * 0.68f;
        float c2y = sy + (tyEnd - sy) * 0.72f;
        DrawTaperedOrganicBeam(dc, sx, sy, c1x, c1y, c2x, c2y, txEnd, tyEnd, wBase, wTip, sem, dimmed);
    }

    private void DrawCurveParticle(DrawingContext dc, float x0, float y0, float c1x, float c1y, float c2x, float c2y, float x1, float y1, float t, uint glow, uint core, float r)
    {
        float tt = Math.Clampf(t, 0.0f, 1.0f);
        float u = 1.0f - tt;
        float px = u * u * u * x0 + 3.0f * u * u * tt * c1x + 3.0f * u * tt * tt * c2x + tt * tt * tt * x1;
        float py = u * u * u * y0 + 3.0f * u * u * tt * c1y + 3.0f * u * tt * tt * c2y + tt * tt * tt * y1;
        dc.FillEllipse(px, py, r * 2.4f, r * 2.4f, glow);
        dc.FillEllipse(px, py, r, r, core);
    }

    private void DrawSmoothArc(DrawingContext dc, float cx, float cy, float r, float frac, uint col, float thick)
    {
        float sw = Math.Clampf(frac * 360.0f, 0.0f, 359.5f);
        if (sw < 1.5f) { return; }
        float sRad = -1.5707963f;
        float eRad = sRad + sw * 0.01745329f;
        float x0 = cx + r * Math.Cosf(sRad);
        float y0 = cy + r * Math.Sinf(sRad);
        float x1 = cx + r * Math.Cosf(eRad);
        float y1 = cy + r * Math.Sinf(eRad);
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

    private void DrawDashedCircle(DrawingContext dc, float cx, float cy, float r, uint col, float thick)
    {
        int segs = 14;
        int i = 0;
        while (i < segs)
        {
            float a0 = 6.2831853f * ((float)i / (float)segs);
            float a1 = a0 + 6.2831853f * (0.58f / (float)segs);
            float x0 = cx + r * Math.Cosf(a0);
            float y0 = cy + r * Math.Sinf(a0);
            float x1 = cx + r * Math.Cosf(a1);
            float y1 = cy + r * Math.Sinf(a1);
            float minX = x0 < x1 ? x0 : x1;
            float maxX = x0 > x1 ? x0 : x1;
            float minY = y0 < y1 ? y0 : y1;
            float maxY = y0 > y1 ? y0 : y1;
            string d = "M " + x0 + " " + y0 + " A " + r + " " + r + " 0 0 1 " + x1 + " " + y1;
            float pad = thick * 0.5f;
            float bw = (maxX - minX) + thick;
            float bh = (maxY - minY) + thick;
            dc.DrawPath(d, minX - pad, minY - pad, bw < thick ? thick : bw, bh < thick ? thick : bh, 0u, col, thick);
            i = i + 1;
        }
    }

    private void DrawDashedQuad(DrawingContext dc, float x0, float y0, float cx, float cy, float x1, float y1, uint col, float thick, int segs)
    {
        int i = 0;
        while (i < segs)
        {
            if (i % 2 == 0)
            {
                float t0 = (float)i / (float)segs;
                float t1 = (float)(i + 1) / (float)segs;
                float u0 = 1.0f - t0;
                float u1 = 1.0f - t1;
                float px0 = u0 * u0 * x0 + 2.0f * u0 * t0 * cx + t0 * t0 * x1;
                float py0 = u0 * u0 * y0 + 2.0f * u0 * t0 * cy + t0 * t0 * y1;
                float px1 = u1 * u1 * x0 + 2.0f * u1 * t1 * cx + t1 * t1 * x1;
                float py1 = u1 * u1 * y0 + 2.0f * u1 * t1 * cy + t1 * t1 * y1;
                dc.DrawLine(px0, py0, px1, py1, col, thick);
            }
            i = i + 1;
        }
    }

    private void DrawChapterIcon(DrawingContext dc, int chIdx, float cx, float cy, float r, uint col, uint accent)
    {
        float s = r * 0.48f;
        if (chIdx == 0)
        {
            dc.DrawPath("M 10 38 L 10 62 M 23 24 L 23 76 M 36 10 L 36 90 M 64 14 L 64 86 M 77 28 L 77 72 M 90 40 L 90 60", cx - s * 0.90f, cy - s * 0.85f, s * 1.80f, s * 1.70f, 0u, col, 2.1f);
            dc.DrawLine(cx, cy - s * 0.68f, cx, cy + s * 0.68f, accent, 2.2f);
            return;
        }
        if (chIdx == 1)
        {
            dc.DrawLine(cx - s * 1.02f, cy + s * 0.12f, cx - s * 0.34f, cy - s * 0.12f, col, 1.8f);
            dc.DrawLine(cx + s * 0.30f, cy - s * 0.14f, cx + s * 1.02f, cy - s * 0.34f, ParseUtil.ParseColor("#FFFF7B72"), 1.6f);
            dc.DrawLine(cx + s * 0.34f, cy - s * 0.02f, cx + s * 1.02f, cy - s * 0.04f, ParseUtil.ParseColor("#FF4CE0B3"), 1.6f);
            dc.DrawLine(cx + s * 0.38f, cy + s * 0.10f, cx + s * 1.02f, cy + s * 0.26f, accent, 1.6f);
            dc.DrawPath("M 50 10 L 88 86 L 12 86 Z", cx - s * 0.82f, cy - s * 0.82f, s * 1.64f, s * 1.64f, ParseUtil.ParseColor("#3338D9F5"), col, 2.0f);
            return;
        }
        if (chIdx == 2)
        {
            dc.DrawLine(cx - s * 1.02f, cy, cx + s * 1.02f, cy, ParseUtil.ParseColor("#AAFFFFFF"), 1.2f);
            dc.FillEllipse(cx, cy, s * 0.34f, s * 0.90f, ParseUtil.ParseColor("#3338D9F5"));
            dc.StrokeEllipse(cx, cy, s * 0.34f, s * 0.90f, col, 2.0f);
            dc.FillEllipse(cx - s * 0.72f, cy, 2.4f, 2.4f, accent);
            dc.FillEllipse(cx + s * 0.72f, cy, 2.4f, 2.4f, accent);
            return;
        }
        if (chIdx == 3)
        {
            dc.StrokeRoundedRect(cx - s * 0.22f, cy - s * 0.88f, s * 0.44f, s * 1.32f, 5.0f, 5.0f, col, 1.8f);
            dc.FillEllipse(cx, cy + s * 0.56f, s * 0.38f, s * 0.38f, ParseUtil.ParseColor("#FFFF5C6C"));
            dc.DrawLine(cx, cy - s * 0.32f, cx, cy + s * 0.52f, ParseUtil.ParseColor("#FFFF5C6C"), 3.2f);
            dc.DrawPath("M 10 15 L 70 15 M 10 50 L 70 50 M 10 85 L 70 85", cx + s * 0.28f, cy - s * 0.56f, s * 0.34f, s * 0.68f, 0u, col, 1.3f);
            return;
        }
        if (chIdx == 4)
        {
            dc.DrawPath("M 8 24 L 46 24 M 4 50 L 58 50 M 12 76 L 44 76", cx - s * 0.98f, cy - s * 0.46f, s * 1.04f, s * 0.92f, 0u, accent, 1.8f);
            dc.DrawPath("M 20 12 L 90 50 L 20 88 L 36 50 Z", cx + s * 0.04f, cy - s * 0.56f, s * 0.92f, s * 1.12f, col, col, 1.0f);
            return;
        }
        if (chIdx == 5)
        {
            dc.DrawPath("M 10 26 L 90 26 M 50 10 L 50 86 M 26 86 L 74 86", cx - s * 0.88f, cy - s * 0.72f, s * 1.76f, s * 1.54f, 0u, col, 2.2f);
            dc.DrawPath("M 18 28 L 6 62 L 30 62 Z M 82 28 L 70 62 L 94 62 Z", cx - s * 0.96f, cy - s * 0.36f, s * 1.92f, s * 0.76f, 0u, accent, 1.4f);
            return;
        }
        if (chIdx == 6)
        {
            dc.StrokeEllipse(cx, cy - s * 0.80f, s * 0.20f, s * 0.16f, col, 1.5f);
            dc.StrokeRoundedRect(cx - s * 0.36f, cy - s * 0.64f, s * 0.72f, s * 1.18f, 4.0f, 4.0f, col, 1.8f);
            dc.DrawLine(cx, cy - s * 0.42f, cx, cy + s * 0.32f, accent, 1.8f);
            dc.DrawLine(cx - s * 0.18f, cy + s * 0.08f, cx + s * 0.18f, cy + s * 0.08f, ParseUtil.ParseColor("#FFFF5C6C"), 2.0f);
            dc.DrawLine(cx, cy + s * 0.54f, cx, cy + s * 0.82f, col, 1.8f);
            dc.StrokeEllipse(cx, cy + s * 0.88f, s * 0.16f, s * 0.16f, col, 1.5f);
            return;
        }
        if (chIdx == 7)
        {
            dc.DrawPath("M 10 86 L 90 86 L 90 22 Z", cx - s * 0.92f, cy - s * 0.70f, s * 1.84f, s * 1.56f, ParseUtil.ParseColor("#33FFB84D"), col, 2.0f);
            dc.PushTransform(cx + s * 0.02f, cy - s * 0.08f, 1.0f, 1.0f, -35.0f);
            dc.FillRoundedRect(-s * 0.26f, -s * 0.20f, s * 0.52f, s * 0.38f, 2.0f, 2.0f, col);
            dc.PopTransform();
            return;
        }
        if (chIdx == 8)
        {
            dc.StrokeRoundedRect(cx - s * 0.78f, cy - s * 0.72f, s * 1.56f, s * 1.48f, 4.0f, 4.0f, col, 1.8f);
            dc.FillRoundedRect(cx - s * 0.72f, cy - s * 0.02f, s * 1.44f, s * 0.72f, 2.0f, 2.0f, ParseUtil.ParseColor("#773898E8"));
            dc.DrawLine(cx - s * 0.72f, cy - s * 0.02f, cx + s * 0.72f, cy - s * 0.02f, ParseUtil.ParseColor("#FF80E4FF"), 1.8f);
            dc.FillRoundedRect(cx - s * 0.26f, cy - s * 0.22f, s * 0.52f, s * 0.42f, 3.0f, 3.0f, accent);
            dc.DrawPath("M 50 92 L 50 14 M 26 38 L 50 14 L 74 38", cx - s * 0.48f, cy - s * 0.60f, s * 0.96f, s * 1.12f, 0u, col, 2.0f);
            return;
        }
        if (chIdx == 9)
        {
            dc.PushTransform(cx, cy, 1.0f, 1.0f, 28.0f);
            dc.StrokeEllipse(0.0f, 0.0f, s * 0.98f, s * 0.36f, col, 1.6f);
            dc.PopTransform();
            dc.PushTransform(cx, cy, 1.0f, 1.0f, -28.0f);
            dc.StrokeEllipse(0.0f, 0.0f, s * 0.98f, s * 0.36f, accent, 1.6f);
            dc.PopTransform();
            dc.FillEllipse(cx, cy, s * 0.24f, s * 0.24f, col);
            dc.FillEllipse(cx + s * 0.72f, cy - s * 0.42f, 2.6f, 2.6f, accent);
            return;
        }
        if (chIdx == 10)
        {
            dc.DrawPath("M 50 45 L 72 88 L 28 88 Z", cx - s * 0.50f, cy - s * 0.20f, s * 1.0f, s * 1.02f, ParseUtil.ParseColor("#332BE0B8"), col, 1.8f);
            dc.DrawLine(cx - s * 0.92f, cy + s * 0.14f, cx + s * 0.92f, cy - s * 0.28f, col, 2.4f);
            dc.FillEllipse(cx - s * 0.68f, cy - s * 0.10f, 4.5f, 4.5f, accent);
            dc.FillEllipse(cx + s * 0.68f, cy - s * 0.46f, 3.8f, 3.8f, col);
            return;
        }
        if (chIdx == 11)
        {
            dc.StrokeEllipse(cx - s * 0.18f, cy + s * 0.10f, s * 0.56f, s * 0.56f, col, 2.2f);
            dc.FillEllipse(cx - s * 0.18f, cy + s * 0.10f, s * 0.20f, s * 0.20f, accent);
            dc.FillEllipse(cx + s * 0.46f, cy - s * 0.34f, s * 0.30f, s * 0.38f, ParseUtil.ParseColor("#FFFF7A45"));
            return;
        }
        if (chIdx == 12)
        {
            dc.FillEllipse(cx, cy - s * 0.18f, s * 0.52f, s * 0.52f, ParseUtil.ParseColor("#44FFE46B"));
            dc.StrokeEllipse(cx, cy - s * 0.18f, s * 0.52f, s * 0.52f, ParseUtil.ParseColor("#FFFFE57F"), 1.9f);
            dc.FillRoundedRect(cx - s * 0.24f, cy + s * 0.34f, s * 0.48f, s * 0.34f, 2.0f, 2.0f, col);
            dc.DrawLine(cx - s * 0.18f, cy + s * 0.78f, cx + s * 0.18f, cy + s * 0.78f, col, 1.8f);
            return;
        }
        if (chIdx == 13)
        {
            dc.StrokeEllipse(cx, cy - s * 0.12f, s * 0.68f, s * 0.68f, col, 1.8f);
            dc.DrawLine(cx, cy + s * 0.08f, cx + s * 0.36f, cy - s * 0.38f, accent, 2.0f);
            dc.DrawLine(cx - s * 0.52f, cy + s * 0.72f, cx + s * 0.52f, cy + s * 0.72f, col, 1.8f);
            return;
        }
        if (chIdx == 14)
        {
            dc.StrokeRoundedRect(cx - s * 0.76f, cy - s * 0.68f, s * 1.52f, s * 1.36f, 4.0f, 4.0f, col, 1.8f);
            dc.FillRoundedRect(cx - s * 0.52f, cy - s * 0.40f, s * 1.04f, s * 0.50f, 2.0f, 2.0f, ParseUtil.ParseColor("#4438D9F5"));
            dc.DrawLine(cx - s * 0.36f, cy + s * 0.40f, cx + s * 0.36f, cy + s * 0.40f, accent, 2.0f);
            return;
        }
        if (chIdx == 15)
        {
            dc.PushTransform(cx, cy, 1.0f, 1.0f, 30.0f);
            dc.DrawPath("M 20 14 L 20 56 A 30 30 0 0 0 80 56 L 80 14", -s * 0.80f, -s * 0.74f, s * 1.60f, s * 1.56f, 0u, col, 3.6f);
            dc.FillRect(-s * 0.62f, -s * 0.64f, s * 0.28f, s * 0.34f, ParseUtil.ParseColor("#FFFF5C6C"));
            dc.FillRect(s * 0.34f, -s * 0.64f, s * 0.28f, s * 0.34f, ParseUtil.ParseColor("#FF3B82F6"));
            dc.PopTransform();
            return;
        }
        if (chIdx == 16)
        {
            dc.DrawPath("M 50 32 L 24 90 M 50 32 L 76 90 M 35 66 L 65 66 M 41 50 L 59 50", cx - s * 0.86f, cy - s * 0.84f, s * 1.72f, s * 1.72f, 0u, col, 1.8f);
            dc.FillEllipse(cx, cy - s * 0.34f, 3.2f, 3.2f, accent);
            dc.DrawPath("M 28 18 A 32 32 0 0 0 28 56 M 72 18 A 32 32 0 0 1 72 56", cx - s * 0.90f, cy - s * 0.90f, s * 1.80f, s * 1.32f, 0u, accent, 1.5f);
            dc.DrawPath("M 16 10 A 48 48 0 0 0 16 64 M 84 10 A 48 48 0 0 1 84 64", cx - s * 1.02f, cy - s * 0.98f, s * 2.04f, s * 1.48f, 0u, ParseUtil.ParseColor("#88A876FF"), 1.3f);
            return;
        }
        dc.StrokeEllipse(cx - s * 0.14f, cy + s * 0.10f, s * 0.64f, s * 0.64f, col, 1.8f);
        dc.FillEllipse(cx - s * 0.14f, cy + s * 0.10f, s * 0.60f, s * 0.60f, ParseUtil.ParseColor("#332BE0B8"));
        dc.DrawPath("M 24 84 Q 18 28 84 16 Q 76 76 24 84 Z M 26 82 Q 52 54 78 24", cx + s * 0.06f, cy - s * 0.80f, s * 0.90f, s * 0.92f, ParseUtil.ParseColor("#CC3FE088"), ParseUtil.ParseColor("#FFA8FFCD"), 1.2f);
    }

    private void DrawMiniLock(DrawingContext dc, float bx, float by)
    {
        dc.FillEllipse(bx, by, 8.5f, 8.5f, ParseUtil.ParseColor("#FF1A2D40"));
        dc.StrokeEllipse(bx, by, 8.5f, 8.5f, ParseUtil.ParseColor("#FF4A647E"), 1.1f);
        dc.StrokeEllipse(bx, by - 2.2f, 2.8f, 2.8f, ParseUtil.ParseColor("#FF8DA6BE"), 1.3f);
        dc.FillRoundedRect(bx - 4.0f, by - 0.5f, 8.0f, 5.5f, 1.5f, 1.5f, ParseUtil.ParseColor("#FF8DA6BE"));
    }

    private void DrawCrosshairRuler(DrawingContext dc, float w, float h)
    {
        float mx = w * 0.50f;
        float my = h * 0.50f;
        uint tickCol = ParseUtil.ParseColor("#30537694");
        dc.DrawLine(mx, 0.0f, mx, h, ParseUtil.ParseColor("#16537694"), 1.0f);
        dc.DrawLine(0.0f, my, w, my, ParseUtil.ParseColor("#16537694"), 1.0f);
        float y = 24.0f;
        while (y < h - 40.0f) { dc.DrawLine(mx - 4.0f, y, mx + 4.0f, y, tickCol, 1.0f); y = y + 22.0f; }
        float x = 24.0f;
        while (x < w - 24.0f) { dc.DrawLine(x, my - 4.0f, x, my + 4.0f, tickCol, 1.0f); x = x + 22.0f; }
    }

    private void DrawAmbientStars(DrawingContext dc, float w, float h)
    {
        uint d = ParseUtil.ParseColor("#447AA8CC");
        uint f = ParseUtil.ParseColor("#267AA8CC");
        dc.FillEllipse(w * 0.09f, h * 0.14f, 1.8f, 1.8f, d);
        dc.FillEllipse(w * 0.18f, h * 0.44f, 1.5f, 1.5f, f);
        dc.FillEllipse(w * 0.08f, h * 0.78f, 1.8f, 1.8f, f);
        dc.FillEllipse(w * 0.28f, h * 0.84f, 1.5f, 1.5f, d);
        dc.FillEllipse(w * 0.74f, h * 0.85f, 1.5f, 1.5f, d);
        dc.FillEllipse(w * 0.90f, h * 0.12f, 1.8f, 1.8f, d);
        dc.FillEllipse(w * 0.94f, h * 0.44f, 1.5f, 1.5f, f);
        dc.FillEllipse(w * 0.89f, h * 0.80f, 1.8f, 1.8f, f);
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth;
        float h = this.ActualHeight;
        if (w < 200.0f || h < 200.0f) { return; }
        ComputeScreenCoords(w, h);

        uint bg = ParseUtil.ParseColor("#FF07131E");
        uint grid = ParseUtil.ParseColor("#FF0E1F30");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");
        uint muted = ParseUtil.ParseColor("#FF95AFC6");
        uint emerald = ParseUtil.ParseColor("#FF2BE0B8");
        uint cyan = ParseUtil.ParseColor("#FF38D9F5");
        uint amber = ParseUtil.ParseColor("#FFFFB84D");

        // 1. Seamless infinite blueprint background
        dc.FillRect(0.0f, 0.0f, w, h, bg);
        dc.FillRect(0.0f, 0.0f, w, h, _treeNebula);
        dc.FillRect(0.0f, 0.0f, w, h, _trunkGlow);
        dc.FillRect(0.0f, 0.0f, w, h, _rootGlow);

        float gx = 42.0f;
        while (gx < w) { dc.DrawLine(gx, 0.0f, gx, h, grid, 0.65f); gx = gx + 42.0f; }
        float gy = 42.0f;
        while (gy < h) { dc.DrawLine(0.0f, gy, w, gy, grid, 0.65f); gy = gy + 42.0f; }
        DrawCrosshairRuler(dc, w, h);
        DrawAmbientStars(dc, w, h);

        // 2. Unified Luminous Tapered Botanical Trunk + Sweeping Roots + Tangential Limbs
        float tx = w * 0.50f;
        float rootY = h * 0.855f;

        bool d1 = (SemesterFilter != 0 && SemesterFilter != 1);
        bool d2 = (SemesterFilter != 0 && SemesterFilter != 2);
        bool d3 = (SemesterFilter != 0 && SemesterFilter != 3);
        bool d4 = (SemesterFilter != 0 && SemesterFilter != 4);

        dc.FillRect(tx - 64.0f, h * 0.34f, 128.0f, h * 0.56f, _trunkGlow);

        DrawTaperedOrganicBeam(dc, tx - 5.0f, rootY - 38.0f, tx - 14.0f, rootY - 8.0f, tx - 44.0f, rootY + 6.0f, tx - 108.0f, rootY + 26.0f, 9.0f, 0.4f, 1, d1);
        DrawTaperedOrganicBeam(dc, tx - 2.0f, rootY - 36.0f, tx - 8.0f, rootY - 4.0f, tx - 26.0f, rootY + 12.0f, tx - 62.0f, rootY + 32.0f, 8.5f, 0.4f, 2, d2);
        DrawTaperedOrganicBeam(dc, tx + 2.0f, rootY - 36.0f, tx + 8.0f, rootY - 4.0f, tx + 26.0f, rootY + 12.0f, tx + 62.0f, rootY + 32.0f, 8.5f, 0.4f, 3, d3);
        DrawTaperedOrganicBeam(dc, tx + 5.0f, rootY - 38.0f, tx + 14.0f, rootY - 8.0f, tx + 44.0f, rootY + 6.0f, tx + 108.0f, rootY + 26.0f, 9.0f, 0.4f, 4, d4);

        // G8A (Cyan-Blue)
        float a0x = tx - 5.0f; float a0y = rootY - 30.0f;
        float ac1x = tx - 6.0f; float ac1y = h * 0.56f;
        float ac2x = tx - w * 0.08f * Zoom; float ac2y = h * 0.40f;
        float a1x = _sx[0]; float a1y = _sy[0];
        DrawTaperedOrganicBeam(dc, a0x, a0y, ac1x, ac1y, ac2x, ac2y, a1x, a1y, 11.0f, 2.6f, 1, d1);
        DrawBranchTwig(dc, a0x, a0y, ac1x, ac1y, ac2x, ac2y, a1x, a1y, 0.48f, _sx[2], _sy[2], 4.8f, 2.2f, 1, d1);
        DrawBranchTwig(dc, a0x, a0y, ac1x, ac1y, ac2x, ac2y, a1x, a1y, 0.58f, _sx[4], _sy[4], 4.8f, 2.2f, 1, d1);
        DrawBranchTwig(dc, a0x, a0y, ac1x, ac1y, ac2x, ac2y, a1x, a1y, 0.72f, _sx[1], _sy[1], 4.4f, 2.2f, 1, d1);
        DrawBranchTwig(dc, a0x, a0y, ac1x, ac1y, ac2x, ac2y, a1x, a1y, 0.82f, _sx[3], _sy[3], 4.2f, 2.2f, 1, d1);

        // G8B (Amber-Gold)
        float b0x = tx - 9.0f; float b0y = rootY - 28.0f;
        float bc1x = tx - 10.0f; float bc1y = h * 0.64f;
        float bc2x = tx - 56.0f; float bc2y = h * 0.58f;
        float b1x = _sx[7]; float b1y = _sy[7];
        DrawTaperedOrganicBeam(dc, b0x, b0y, bc1x, bc1y, bc2x, bc2y, b1x, b1y, 10.5f, 2.6f, 2, d2);
        DrawBranchTwig(dc, b0x, b0y, bc1x, bc1y, bc2x, bc2y, b1x, b1y, 0.34f, _sx[9], _sy[9], 4.8f, 2.2f, 2, d2);
        DrawBranchTwig(dc, b0x, b0y, bc1x, bc1y, bc2x, bc2y, b1x, b1y, 0.48f, _sx[8], _sy[8], 5.6f, 3.0f, 2, d2);
        DrawBranchTwig(dc, b0x, b0y, bc1x, bc1y, bc2x, bc2y, b1x, b1y, 0.62f, _sx[6], _sy[6], 4.6f, 2.2f, 2, d2);
        DrawBranchTwig(dc, b0x, b0y, bc1x, bc1y, bc2x, bc2y, b1x, b1y, 0.76f, _sx[5], _sy[5], 4.2f, 2.2f, 2, d2);

        // G9A (Emerald-Mint)
        float c0x = tx + 5.0f; float c0y = rootY - 30.0f;
        float cc1x = tx + 6.0f; float cc1y = h * 0.56f;
        float cc2x = tx + w * 0.08f * Zoom; float cc2y = h * 0.40f;
        float c1x = _sx[12]; float c1y = _sy[12];
        DrawTaperedOrganicBeam(dc, c0x, c0y, cc1x, cc1y, cc2x, cc2y, c1x, c1y, 10.5f, 2.4f, 3, d3);
        DrawBranchTwig(dc, c0x, c0y, cc1x, cc1y, cc2x, cc2y, c1x, c1y, 0.48f, _sx[10], _sy[10], 4.6f, 2.0f, 3, d3);
        DrawBranchTwig(dc, c0x, c0y, cc1x, cc1y, cc2x, cc2y, c1x, c1y, 0.64f, _sx[11], _sy[11], 4.4f, 2.0f, 3, d3);
        DrawBranchTwig(dc, c0x, c0y, cc1x, cc1y, cc2x, cc2y, c1x, c1y, 0.76f, _sx[13], _sy[13], 4.0f, 2.0f, 3, d3);

        // G9B (Violet-Purple)
        float e0x = tx + 9.0f; float e0y = rootY - 28.0f;
        float ec1x = tx + 10.0f; float ec1y = h * 0.64f;
        float ec2x = tx + 56.0f; float ec2y = h * 0.58f;
        float e1x = _sx[15]; float e1y = _sy[15];
        DrawTaperedOrganicBeam(dc, e0x, e0y, ec1x, ec1y, ec2x, ec2y, e1x, e1y, 10.0f, 2.4f, 4, d4);
        DrawBranchTwig(dc, e0x, e0y, ec1x, ec1y, ec2x, ec2y, e1x, e1y, 0.34f, _sx[16], _sy[16], 4.6f, 2.0f, 4, d4);
        DrawBranchTwig(dc, e0x, e0y, ec1x, ec1y, ec2x, ec2y, e1x, e1y, 0.46f, _sx[14], _sy[14], 4.2f, 2.0f, 4, d4);
        DrawBranchTwig(dc, e0x, e0y, ec1x, ec1y, ec2x, ec2y, e1x, e1y, 0.58f, _sx[17], _sy[17], 4.2f, 2.0f, 4, d4);

        // Flowing light particles on active/mastered main limbs
        if (!d1 && (_nodeState[0] == 1 || _nodeState[0] == 2 || _nodeState[1] == 1 || _nodeState[1] == 2))
        {
            float ph1 = _clock * 0.45f;
            float pf1 = ph1 - (float)((int)ph1);
            DrawCurveParticle(dc, a0x, a0y, ac1x, ac1y, ac2x, ac2y, a1x, a1y, pf1, SemesterMidGlow(1), ink, 3.2f);
        }
        if (!d2 && (_nodeState[8] == 1 || _nodeState[8] == 2 || _nodeState[5] == 1 || _nodeState[5] == 2))
        {
            float ph2 = _clock * 0.32f + 0.4f;
            float pf2 = ph2 - (float)((int)ph2);
            DrawCurveParticle(dc, b0x, b0y, bc1x, bc1y, bc2x, bc2y, b1x, b1y, pf2, SemesterMidGlow(2), ink, 2.8f);
        }

        // Semester labels tucked in open air clear of nodes
        DrawTextMid(dc, "八年级上册", tx - 122.0f, h * 0.415f, 92.0f, 22.0f, "Droid Sans Fallback", 12.2f, d1 ? ParseUtil.ParseColor("#555A748C") : SemesterCore(1), HorizontalAlignment.Center);
        DrawTextMid(dc, "八年级下册", tx - 118.0f, h * 0.515f, 92.0f, 22.0f, "Droid Sans Fallback", 12.2f, d2 ? ParseUtil.ParseColor("#555A748C") : SemesterCore(2), HorizontalAlignment.Center);
        DrawTextMid(dc, "九年级上册", tx + 34.0f, h * 0.415f, 92.0f, 22.0f, "Droid Sans Fallback", 12.2f, d3 ? ParseUtil.ParseColor("#555A748C") : SemesterCore(3), HorizontalAlignment.Center);
        DrawTextMid(dc, "九年级下册", tx + 26.0f, h * 0.515f, 92.0f, 22.0f, "Droid Sans Fallback", 12.2f, d4 ? ParseUtil.ParseColor("#555A748C") : SemesterCore(4), HorizontalAlignment.Center);

        // 3. Delicate Cross-Chapter Prerequisite Dashed Links
        if (SemesterFilter == 0)
        {
            uint faintLink = ParseUtil.ParseColor("#447AA8C8");
            DrawDashedQuad(dc, _sx[0], _sy[0], (_sx[0] + _sx[3]) * 0.5f, _sy[0] - 12.0f, _sx[3], _sy[3], faintLink, 1.0f, 16);
            DrawDashedQuad(dc, _sx[1], _sy[1], (_sx[1] + _sx[2]) * 0.5f, _sy[1] - 18.0f, _sx[2], _sy[2], faintLink, 1.0f, 14);
            DrawDashedQuad(dc, _sx[12], _sy[12], (_sx[12] + _sx[13]) * 0.5f + 22.0f, (_sy[12] + _sy[13]) * 0.5f, _sx[13], _sy[13], faintLink, 1.0f, 14);
            DrawDashedQuad(dc, _sx[12], _sy[12], (_sx[12] + _sx[15]) * 0.5f + 26.0f, (_sy[12] + _sy[15]) * 0.5f, _sx[15], _sy[15], faintLink, 1.0f, 20);
        }

        // 4. Glowing Cyan Dashed Connector Curve from Selected Node straight to Right Inspector Card edge
        if (SelectedChapter >= 0 && SelectedChapter < 18)
        {
            float sx0 = _sx[SelectedChapter];
            float sy0 = _sy[SelectedChapter];
            float endY = h * 0.42f;
            DrawDashedQuad(dc, sx0 + _nodeR, sy0 - 4.0f, w * 0.58f, h * 0.44f, w - 4.0f, endY, ParseUtil.ParseColor("#4838D9F5"), 4.2f, 34);
            DrawDashedQuad(dc, sx0 + _nodeR, sy0 - 4.0f, w * 0.58f, h * 0.44f, w - 4.0f, endY, ParseUtil.ParseColor("#E0A6F4FF"), 1.6f, 34);
            dc.FillEllipse(w - 4.0f, endY, 7.0f, 7.0f, ParseUtil.ParseColor("#6638E2FF"));
            dc.FillEllipse(w - 4.0f, endY, 3.5f, 3.5f, ParseUtil.ParseColor("#FFE8FCFF"));
        }

        // 5. Render All 18 Chapter Nodes with Distinct 4-State Visuals
        float nodeScale = Math.Clampf((GrowthProgress - 0.30f) / 0.70f, 0.20f, 1.0f);
        int n = 0;
        while (n < 18)
        {
            int sem = ChapterSemester(n);
            bool dimmed = (SemesterFilter != 0 && SemesterFilter != sem);
            bool isSel = (n == SelectedChapter);
            bool isHov = (n == HoveredChapter);
            int st = _nodeState[n];
            uint accent = SemesterAccent(sem);
            uint core = SemesterCore(sem);
            float cx = _sx[n];
            float cy = _sy[n];
            float r = _nodeR * nodeScale + (isSel ? 4.0f : (isHov ? 2.5f : 0.0f));

            if (dimmed)
            {
                dc.FillEllipse(cx, cy, r, r, ParseUtil.ParseColor("#990B1622"));
                dc.StrokeEllipse(cx, cy, r, r, ParseUtil.ParseColor("#383A526A"), 1.0f);
                DrawTextMid(dc, ChapterShortName(n), cx - 52.0f, cy + r + 5.0f, 104.0f, 20.0f, "Droid Sans Fallback", 10.8f, ParseUtil.ParseColor("#447088A0"), HorizontalAlignment.Center);
            }
            else
            {
                float pulse = isSel ? (Math.Sinf(_clock * 3.8f) * 3.5f) : (st == 1 ? Math.Sinf(_clock * 2.5f + (float)n) * 2.2f : 0.0f);

                // Glow halo ONLY for Mastered (2), In-Progress (1), or actively Selected/Hovered
                if (st == 2 || st == 1 || isSel || isHov)
                {
                    float haloR = r + (isSel || st == 2 ? 32.0f : 22.0f) + pulse;
                    dc.FillEllipse(cx, cy, haloR, haloR, _semHalo[sem - 1]);
                }

                // Disc interior strictly differentiated by state
                if (st == 2 || st == 1)
                {
                    dc.FillEllipse(cx, cy, r, r, _semDisc[sem - 1]);
                }
                else if (st == 0)
                {
                    dc.FillEllipse(cx, cy, r, r, isSel ? ParseUtil.ParseColor("#FF142A3E") : ParseUtil.ParseColor("#EE0E1B2A"));
                }
                else
                {
                    dc.FillEllipse(cx, cy, r, r, ParseUtil.ParseColor("#B80A1520"));
                }

                // State-specific ring treatment
                if (st == 2)
                {
                    // MASTERED: radiant solid accent ring + emerald outer ring
                    dc.StrokeEllipse(cx, cy, r, r, accent, 3.0f);
                    dc.StrokeEllipse(cx, cy, r + 4.5f, r + 4.5f, emerald, 2.0f);
                }
                else if (st == 1)
                {
                    // IN PROGRESS: dark track + smooth glowing progress arc
                    dc.StrokeEllipse(cx, cy, r + 3.0f, r + 3.0f, ParseUtil.ParseColor("#FF28435C"), 3.2f);
                    float frac = _nodeTotal[n] > 0 ? ((float)_nodePassed[n] / (float)_nodeTotal[n]) : 0.25f;
                    if (frac < 0.24f) { frac = 0.24f; }
                    DrawSmoothArc(dc, cx, cy, r + 1.4f, frac, amber, 3.4f);
                }
                else if (st == 0)
                {
                    // UNLEARNED: dim dashed hollow ring (unmistakably unlearned)
                    DrawDashedCircle(dc, cx, cy, r + 1.0f, isSel ? core : ParseUtil.ParseColor("#AA5E7B96"), isSel ? 2.2f : 1.5f);
                }
                else
                {
                    // LOCKED (G9 upcoming): faint dashed slate outline
                    DrawDashedCircle(dc, cx, cy, r + 1.0f, isSel ? accent : ParseUtil.ParseColor("#6648637D"), 1.3f);
                }

                if (isSel)
                {
                    dc.StrokeEllipse(cx, cy, r + 8.0f, r + 8.0f, ParseUtil.ParseColor("#E0FFFFFF"), 1.8f);
                }

                uint iconCol = (st == 2 || st == 1 || isSel) ? ink
                    : (st == 0 ? ParseUtil.ParseColor("#BB7D9AB5") : ParseUtil.ParseColor("#88607B96"));
                uint iconAcc = (st == 2 || st == 1 || isSel) ? accent : ParseUtil.ParseColor("#9964829E");
                DrawChapterIcon(dc, n, cx, cy, r, iconCol, iconAcc);

                // Corner status badge (top-right): ✓ Mastered, amber dot InProgress, mini lock Locked
                float bx = cx + r * 0.72f;
                float by = cy - r * 0.72f;
                if (st == 2)
                {
                    dc.FillEllipse(bx, by, 9.0f, 9.0f, emerald);
                    dc.DrawPath("M 16 54 L 40 78 L 86 24", bx - 5.5f, by - 5.5f, 11.0f, 11.0f, 0u, ParseUtil.ParseColor("#FF061B29"), 2.1f);
                }
                else if (st == 1)
                {
                    dc.FillEllipse(bx, by, 7.5f, 7.5f, amber);
                    dc.FillEllipse(bx, by, 3.0f, 3.0f, ParseUtil.ParseColor("#FF0B1623"));
                }
                else if (st == 3)
                {
                    DrawMiniLock(dc, bx, by);
                }

                uint lblCol = (isSel || st == 2 || st == 1) ? ink
                    : (st == 0 ? muted : ParseUtil.ParseColor("#AA6F88A0"));
                DrawTextMid(dc, ChapterShortName(n), cx - 56.0f, cy + r + 5.0f, 112.0f, 22.0f, "Droid Sans Fallback", isSel ? 13.0f : 12.0f, lblCol, HorizontalAlignment.Center);
            }
            n = n + 1;
        }

        // 6. Clean Centered Trunk Root Title
        DrawTextMid(dc, "苏科版初中物理", tx - 110.0f, rootY + 14.0f, 220.0f, 30.0f, "Droid Sans Fallback", 20.0f, ink, HorizontalAlignment.Center);

        // 7. Bottom Centered 4-State + Link Legend Pill
        float lw = 432.0f;
        float lx = (w - lw) * 0.5f;
        float ly = h - 38.0f;
        float cyLeg = ly + 14.0f;
        dc.FillRoundedRect(lx, ly, lw, 28.0f, 14.0f, 14.0f, ParseUtil.ParseColor("#DD0E1E2E"));
        dc.StrokeRoundedRect(lx, ly, lw, 28.0f, 14.0f, 14.0f, ParseUtil.ParseColor("#FF25405A"), 1.0f);

        DrawDashedCircle(dc, lx + 24.0f, cyLeg, 5.2f, ParseUtil.ParseColor("#FF7A96B0"), 1.4f);
        DrawTextMid(dc, "未学习", lx + 35.0f, ly, 46.0f, 28.0f, "Droid Sans Fallback", 11.2f, muted, HorizontalAlignment.Left);

        dc.StrokeEllipse(lx + 96.0f, cyLeg, 5.2f, 5.2f, amber, 2.0f);
        DrawTextMid(dc, "学习中", lx + 107.0f, ly, 46.0f, 28.0f, "Droid Sans Fallback", 11.2f, amber, HorizontalAlignment.Left);

        dc.FillEllipse(lx + 168.0f, cyLeg, 5.8f, 5.8f, emerald);
        DrawTextMid(dc, "已掌握", lx + 179.0f, ly, 46.0f, 28.0f, "Droid Sans Fallback", 11.2f, emerald, HorizontalAlignment.Left);

        DrawDashedCircle(dc, lx + 242.0f, cyLeg, 5.0f, ParseUtil.ParseColor("#FF4A647E"), 1.2f);
        DrawTextMid(dc, "待开放(九年级)", lx + 253.0f, ly, 86.0f, 28.0f, "Droid Sans Fallback", 11.0f, ParseUtil.ParseColor("#FF7B93AC"), HorizontalAlignment.Left);

        dc.DrawLine(lx + 344.0f, cyLeg, lx + 354.0f, cyLeg, ParseUtil.ParseColor("#AA8DA6BE"), 1.6f);
        dc.DrawLine(lx + 358.0f, cyLeg, lx + 368.0f, cyLeg, ParseUtil.ParseColor("#AA8DA6BE"), 1.6f);
        DrawTextMid(dc, "前置链路", lx + 374.0f, ly, 54.0f, 28.0f, "Droid Sans Fallback", 11.0f, muted, HorizontalAlignment.Left);
    }
}

// Large luminous circular mastery gauge — silky-smooth MTSDF SVG arc + RadialGradientBrush bloom!
public class ChapterMasteryGauge : CustomDrawElement
{
    public int Percent { get; private set; } = 0;
    public int AccentKind { get; private set; } = 2;

    private RadialGradientBrush _bloomCyan;
    private RadialGradientBrush _bloomMint;
    private RadialGradientBrush _bloomViolet;

    public ChapterMasteryGauge() : base()
    {
        _bloomCyan = new RadialGradientBrush(0.50f, 0.50f, 0.50f, 0.50f);
        _bloomCyan.AddStop(ParseUtil.ParseColor("#3638E2FF"), 0.0f);
        _bloomCyan.AddStop(ParseUtil.ParseColor("#0038E2FF"), 1.0f);
        _bloomMint = new RadialGradientBrush(0.50f, 0.50f, 0.50f, 0.50f);
        _bloomMint.AddStop(ParseUtil.ParseColor("#362BE0B8"), 0.0f);
        _bloomMint.AddStop(ParseUtil.ParseColor("#002BE0B8"), 1.0f);
        _bloomViolet = new RadialGradientBrush(0.50f, 0.50f, 0.50f, 0.50f);
        _bloomViolet.AddStop(ParseUtil.ParseColor("#36A876FF"), 0.0f);
        _bloomViolet.AddStop(ParseUtil.ParseColor("#00A876FF"), 1.0f);
    }

    public void SetValue(int percent, int accentKind)
    {
        Percent = percent < 0 ? 0 : (percent > 100 ? 100 : percent);
        AccentKind = accentKind;
        InvalidateDraw();
    }

    public override string GetTypeName() { return "ChapterMasteryGauge"; }

    private void DrawSmoothArc(DrawingContext dc, float cx, float cy, float r, float frac, uint col, float thick)
    {
        float sw = Math.Clampf(frac * 360.0f, 0.0f, 359.5f);
        if (sw < 1.5f) { return; }
        float sRad = -1.5707963f;
        float eRad = sRad + sw * 0.01745329f;
        float x0 = cx + r * Math.Cosf(sRad);
        float y0 = cy + r * Math.Sinf(sRad);
        float x1 = cx + r * Math.Cosf(eRad);
        float y1 = cy + r * Math.Sinf(eRad);
        float minX = x0 < x1 ? x0 : x1;
        float maxX = x0 > x1 ? x0 : x1;
        float minY = y0 < y1 ? y0 : y1;
        float maxY = y0 > y1 ? y0 : y1;
        int k = 1;
        while (k < 20)
        {
            float a = sRad + (eRad - sRad) * ((float)k / 20.0f);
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

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth;
        float h = this.ActualHeight;
        if (w < 60.0f || h < 60.0f) { return; }
        float cx = w * 0.50f;
        float cy = h * 0.50f;
        float r = Math.Minf(w, h) * 0.39f;

        uint accent = AccentKind == 3 ? ParseUtil.ParseColor("#FF2BE0B8")
            : (AccentKind == 4 ? ParseUtil.ParseColor("#FFA876FF") : ParseUtil.ParseColor("#FF38E2FF"));
        uint soft = AccentKind == 3 ? ParseUtil.ParseColor("#332BE0B8")
            : (AccentKind == 4 ? ParseUtil.ParseColor("#33A876FF") : ParseUtil.ParseColor("#3338E2FF"));
        RadialGradientBrush bloom = AccentKind == 3 ? _bloomMint : (AccentKind == 4 ? _bloomViolet : _bloomCyan);
        uint track = ParseUtil.ParseColor("#FF1A334A");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");
        uint muted = ParseUtil.ParseColor("#FF95AFC6");

        dc.FillEllipse(cx, cy, r + 18.0f, r + 18.0f, bloom);
        float trackW = 10.5f;
        float rCenter = r - trackW * 0.5f;
        dc.StrokeEllipse(cx, cy, r, r, track, trackW);

        float frac = (float)Percent / 100.0f;
        if (Percent >= 100)
        {
            dc.StrokeEllipse(cx, cy, r + 2.5f, r + 2.5f, soft, 16.0f);
            dc.StrokeEllipse(cx, cy, r, r, accent, trackW);
        }
        else if (frac > 0.005f)
        {
            DrawSmoothArc(dc, cx, cy, rCenter, frac, soft, 16.0f);
            DrawSmoothArc(dc, cx, cy, rCenter, frac, accent, trackW);
        }

        dc.DrawText(Percent + "%", cx - r, cy - 22.0f, r * 2.0f, 34.0f, "Consolas", 28.0f, ink, HorizontalAlignment.Center, VerticalAlignment.Top);
        dc.DrawText("掌握度", cx - r, cy + 14.0f, r * 2.0f, 20.0f, "Droid Sans Fallback", 12.0f, muted, HorizontalAlignment.Center, VerticalAlignment.Top);
    }
}
