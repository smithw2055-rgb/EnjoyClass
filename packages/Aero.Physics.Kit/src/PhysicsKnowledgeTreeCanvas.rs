module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Single-Subject Knowledge Tree Canvas strictly aligned with Jiangsu SuKe Edition Physics (18 Chapters across 4 Semesters).
// Visually distinguishes 4 node learning states:
//   0 = UNLEARNED   (dim slate card, dashed hollow ring, muted twig, "未学习")
//   1 = IN_PROGRESS (breathing tinted glow, partial progress arc, active fraction "2/5 节", flowing twig pulse)
//   2 = MASTERED    (radiant full glow halo, solid 360-deg mastery ring, emerald checkmark badge "✓", bright flowing branch)
//   3 = LOCKED      (translucent upcoming G9 chapter, faint dashed ring, lock mark, "待开放")
public class PhysicsKnowledgeTreeCanvas : CustomDrawElement
{
    public Action<int> OnChapterSelected; // 0..17 (Chapter 1..18)

    public int SelectedChapter { get; private set; } = 8; // Default Ch9 压强和浮力
    public int HoveredChapter { get; private set; } = -1;
    public int SemesterFilter { get; private set; } = 0;  // 0=All, 1=G8A, 2=G8B, 3=G9A, 4=G9B
    public bool AnimPlaying { get; private set; } = true;
    public float AnimSpeed { get; private set; } = 1.0f;
    public float Zoom { get; private set; } = 1.0f;
    public float GrowthProgress { get; private set; } = 1.0f; // 0..1 organic tree growth animation

    private float _clock = 0.0f;
    private int[] _nodeState;   // 0=Unlearned, 1=InProgress, 2=Mastered, 3=Locked
    private int[] _nodePassed;  // passed sections count
    private int[] _nodeTotal;   // total sections count
    private float[] _nx;        // normalized layout X in [-1..+1]
    private float[] _ny;        // normalized layout Y in [0..1] (0=top, 1=bottom)
    private float[] _sx;        // last rendered screen X
    private float[] _sy;        // last rendered screen Y
    private float _nodeR = 26.0f;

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
        totals[0] = 4; totals[1] = 4; totals[2] = 5; totals[3] = 5; totals[4] = 4; // G8A (Ch1..5)
        totals[5] = 4; totals[6] = 4; totals[7] = 3; totals[8] = 5; totals[9] = 5; // G8B (Ch6..10)
        totals[10] = 5; totals[11] = 4; totals[12] = 4; totals[13] = 4;            // G9A (Ch11..14)
        totals[14] = 4; totals[15] = 4; totals[16] = 3; totals[17] = 4;            // G9B (Ch15..18)
        int i = 0;
        while (i < 18)
        {
            _nodeTotal[i] = totals[i];
            _nodePassed[i] = 0;
            _nodeState[i] = i >= 10 ? 3 : 0;
            i = i + 1;
        }
        InitTreeCoordinates();
    }

    public override string GetTypeName() { return "PhysicsKnowledgeTreeCanvas"; }

    private void InitTreeCoordinates()
    {
        // Upper-Left Canopy: G8A (Ch1..5, cyan)
        _nx[0] = -0.58f; _ny[0] = 0.21f; // Ch1 声现象
        _nx[1] = -0.34f; _ny[1] = 0.14f; // Ch2 光现象
        _nx[2] = -0.14f; _ny[2] = 0.23f; // Ch3 折射与透镜
        _nx[3] = -0.74f; _ny[3] = 0.34f; // Ch4 物态变化
        _nx[4] = -0.45f; _ny[4] = 0.40f; // Ch5 物体的运动

        // Lower-Left Canopy: G8B (Ch6..10, amber)
        _nx[5] = -0.70f; _ny[5] = 0.56f; // Ch6 物质属性
        _nx[6] = -0.44f; _ny[6] = 0.57f; // Ch7 力
        _nx[7] = -0.82f; _ny[7] = 0.72f; // Ch8 力与运动
        _nx[8] = -0.56f; _ny[8] = 0.78f; // Ch9 压强和浮力
        _nx[9] = -0.28f; _ny[9] = 0.76f; // Ch10 粒子到宇宙

        // Upper-Right Canopy: G9A (Ch11..14, emerald)
        _nx[10] = 0.18f; _ny[10] = 0.19f; // Ch11 简单机械和功
        _nx[11] = 0.46f; _ny[11] = 0.15f; // Ch12 机械能和内能
        _nx[12] = 0.72f; _ny[12] = 0.28f; // Ch13 简单电路
        _nx[13] = 0.48f; _ny[13] = 0.39f; // Ch14 欧姆定律

        // Lower-Right Canopy: G9B (Ch15..18, violet)
        _nx[14] = 0.54f; _ny[14] = 0.56f; // Ch15 电功和电热
        _nx[15] = 0.80f; _ny[15] = 0.63f; // Ch16 电和磁
        _nx[16] = 0.36f; _ny[16] = 0.75f; // Ch17 电磁波
        _nx[17] = 0.66f; _ny[17] = 0.79f; // Ch18 能源与可持续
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
        if (AnimPlaying && GrowthProgress >= 0.999f)
        {
            GrowthProgress = 0.02f;
        }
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
        if (sem == 1) { return ParseUtil.ParseColor("#FF38D9F5"); } // G8A: Cyan
        if (sem == 2) { return ParseUtil.ParseColor("#FFFFB65E"); } // G8B: Amber
        if (sem == 3) { return ParseUtil.ParseColor("#FF2DD4BF"); } // G9A: Emerald
        return ParseUtil.ParseColor("#FFA855F7");                  // G9B: Violet
    }

    private uint SemesterGlow(int sem)
    {
        if (sem == 1) { return ParseUtil.ParseColor("#3638D9F5"); }
        if (sem == 2) { return ParseUtil.ParseColor("#36FFB65E"); }
        if (sem == 3) { return ParseUtil.ParseColor("#302DD4BF"); }
        return ParseUtil.ParseColor("#30A855F7");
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
        float cy = h * 0.50f;
        float halfW = (w * 0.44f) * Zoom;
        float spanH = (h * 0.84f) * Zoom;
        float topY = cy - spanH * 0.50f;
        _nodeR = Math.Clampf(Math.Sqrtf(w * h) * 0.036f * Zoom, 20.0f, 30.0f);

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
        float rHit = _nodeR + 10.0f;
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

    private void DrawQuadCurve(DrawingContext dc, float x0, float y0, float cx, float cy, float x1, float y1, float maxT, uint col, float thick, bool dashed)
    {
        if (maxT <= 0.01f) { return; }
        int segs = 18;
        float prevX = x0;
        float prevY = y0;
        int i = 1;
        while (i <= segs)
        {
            float t = maxT * ((float)i / (float)segs);
            float u = 1.0f - t;
            float nx = u * u * x0 + 2.0f * u * t * cx + t * t * x1;
            float ny = u * u * y0 + 2.0f * u * t * cy + t * t * y1;
            if (!dashed || (i % 2 == 1))
            {
                dc.DrawLine(prevX, prevY, nx, ny, col, thick);
            }
            prevX = nx;
            prevY = ny;
            i = i + 1;
        }
    }

    private void DrawCurveParticle(DrawingContext dc, float x0, float y0, float cx, float cy, float x1, float y1, float t, uint col, float r)
    {
        float tt = Math.Clampf(t, 0.0f, 1.0f);
        float u = 1.0f - tt;
        float px = u * u * x0 + 2.0f * u * tt * cx + tt * tt * x1;
        float py = u * u * y0 + 2.0f * u * tt * cy + tt * tt * y1;
        dc.FillEllipse(px, py, r, r, col);
    }

    private void DrawDashedCircle(DrawingContext dc, float cx, float cy, float r, uint col, float thick)
    {
        int segs = 24;
        int i = 0;
        while (i < segs)
        {
            if (i % 2 == 0)
            {
                float a0 = 6.2831853f * ((float)i / (float)segs);
                float a1 = 6.2831853f * ((float)(i + 1) / (float)segs);
                dc.DrawLine(cx + r * Math.Cosf(a0), cy + r * Math.Sinf(a0), cx + r * Math.Cosf(a1), cy + r * Math.Sinf(a1), col, thick);
            }
            i = i + 1;
        }
    }

    private void DrawArc(DrawingContext dc, float cx, float cy, float r, float frac, uint col, float thick)
    {
        float clamped = Math.Clampf(frac, 0.0f, 1.0f);
        if (clamped <= 0.01f) { return; }
        int steps = (int)(36.0f * clamped);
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

    private void DrawChapterIcon(DrawingContext dc, int chIdx, float cx, float cy, float r, uint col)
    {
        float s = r * 0.45f;
        if (chIdx == 0)
        {
            // Sound wave bars
            dc.DrawLine(cx - s * 0.7f, cy - s * 0.3f, cx - s * 0.7f, cy + s * 0.3f, col, 2.0f);
            dc.DrawLine(cx - s * 0.35f, cy - s * 0.75f, cx - s * 0.35f, cy + s * 0.75f, col, 2.0f);
            dc.DrawLine(cx, cy - s * 0.95f, cx, cy + s * 0.95f, col, 2.2f);
            dc.DrawLine(cx + s * 0.35f, cy - s * 0.65f, cx + s * 0.35f, cy + s * 0.65f, col, 2.0f);
            dc.DrawLine(cx + s * 0.7f, cy - s * 0.3f, cx + s * 0.7f, cy + s * 0.3f, col, 2.0f);
            return;
        }
        if (chIdx == 1)
        {
            // Prism triangle
            dc.DrawLine(cx, cy - s * 0.85f, cx - s * 0.85f, cy + s * 0.75f, col, 1.8f);
            dc.DrawLine(cx - s * 0.85f, cy + s * 0.75f, cx + s * 0.85f, cy + s * 0.75f, col, 1.8f);
            dc.DrawLine(cx + s * 0.85f, cy + s * 0.75f, cx, cy - s * 0.85f, col, 1.8f);
            return;
        }
        if (chIdx == 2)
        {
            // Convex lens + axis
            dc.DrawLine(cx - s * 0.95f, cy, cx + s * 0.95f, cy, col, 1.2f);
            dc.StrokeEllipse(cx, cy, s * 0.35f, s * 0.90f, col, 2.0f);
            return;
        }
        if (chIdx == 3)
        {
            // Thermometer
            dc.DrawLine(cx, cy - s * 0.85f, cx, cy + s * 0.45f, col, 3.0f);
            dc.FillEllipse(cx, cy + s * 0.58f, s * 0.34f, s * 0.34f, col);
            return;
        }
        if (chIdx == 4)
        {
            // Velocity arrow
            dc.DrawLine(cx - s * 0.85f, cy, cx + s * 0.80f, cy, col, 2.2f);
            dc.DrawLine(cx + s * 0.80f, cy, cx + s * 0.30f, cy - s * 0.45f, col, 2.0f);
            dc.DrawLine(cx + s * 0.80f, cy, cx + s * 0.30f, cy + s * 0.45f, col, 2.0f);
            return;
        }
        if (chIdx == 5)
        {
            // Balance beam
            dc.DrawLine(cx - s * 0.85f, cy - s * 0.25f, cx + s * 0.85f, cy - s * 0.25f, col, 2.0f);
            dc.DrawLine(cx, cy - s * 0.25f, cx, cy + s * 0.75f, col, 2.0f);
            dc.DrawLine(cx - s * 0.55f, cy + s * 0.75f, cx + s * 0.55f, cy + s * 0.75f, col, 2.2f);
            return;
        }
        if (chIdx == 6)
        {
            // Spring dynamometer
            dc.StrokeRoundedRect(cx - s * 0.42f, cy - s * 0.85f, s * 0.84f, s * 1.40f, 3.0f, 3.0f, col, 1.7f);
            dc.DrawLine(cx, cy - s * 0.50f, cx, cy + s * 0.90f, col, 1.8f);
            return;
        }
        if (chIdx == 7)
        {
            // Inclined ramp + block
            dc.DrawLine(cx - s * 0.85f, cy + s * 0.72f, cx + s * 0.85f, cy + s * 0.72f, col, 1.8f);
            dc.DrawLine(cx - s * 0.85f, cy + s * 0.72f, cx + s * 0.75f, cy - s * 0.55f, col, 2.0f);
            dc.FillRoundedRect(cx - s * 0.20f, cy - s * 0.35f, s * 0.46f, s * 0.34f, 2.0f, 2.0f, col);
            return;
        }
        if (chIdx == 8)
        {
            // Buoyancy beaker + waterline + upward arrow
            dc.StrokeRoundedRect(cx - s * 0.75f, cy - s * 0.70f, s * 1.50f, s * 1.45f, 3.0f, 3.0f, col, 1.7f);
            dc.DrawLine(cx - s * 0.70f, cy + s * 0.05f, cx + s * 0.70f, cy + s * 0.05f, col, 1.6f);
            dc.DrawLine(cx, cy + s * 0.50f, cx, cy - s * 0.38f, col, 2.2f);
            return;
        }
        if (chIdx == 9)
        {
            // Atom nucleus + ring
            dc.StrokeEllipse(cx, cy, s * 0.92f, s * 0.42f, col, 1.6f);
            dc.StrokeEllipse(cx, cy, s * 0.42f, s * 0.92f, col, 1.6f);
            dc.FillEllipse(cx, cy, s * 0.24f, s * 0.24f, col);
            return;
        }
        // G9 chapters (10..17): clean minimalist symbols
        if (chIdx == 10) { dc.DrawLine(cx - s * 0.85f, cy + s * 0.25f, cx + s * 0.85f, cy - s * 0.25f, col, 2.0f); dc.FillEllipse(cx, cy + s * 0.45f, s * 0.25f, s * 0.25f, col); return; }
        if (chIdx == 11) { dc.StrokeEllipse(cx, cy, s * 0.65f, s * 0.65f, col, 2.0f); dc.FillEllipse(cx, cy, s * 0.22f, s * 0.22f, col); return; }
        if (chIdx == 12) { dc.StrokeEllipse(cx, cy - s * 0.12f, s * 0.55f, s * 0.55f, col, 1.8f); dc.DrawLine(cx - s * 0.25f, cy + s * 0.62f, cx + s * 0.25f, cy + s * 0.62f, col, 2.2f); return; }
        if (chIdx == 13) { dc.StrokeRoundedRect(cx - s * 0.72f, cy - s * 0.38f, s * 1.44f, s * 0.76f, 3.0f, 3.0f, col, 1.8f); dc.DrawLine(cx - s * 0.95f, cy, cx - s * 0.72f, cy, col, 1.8f); dc.DrawLine(cx + s * 0.72f, cy, cx + s * 0.95f, cy, col, 1.8f); return; }
        if (chIdx == 14) { dc.DrawLine(cx + s * 0.15f, cy - s * 0.82f, cx - s * 0.35f, cy + s * 0.05f, col, 2.2f); dc.DrawLine(cx - s * 0.35f, cy + s * 0.05f, cx + s * 0.35f, cy + s * 0.05f, col, 2.2f); dc.DrawLine(cx + s * 0.35f, cy + s * 0.05f, cx - s * 0.15f, cy + s * 0.82f, col, 2.2f); return; }
        if (chIdx == 15) { dc.StrokeRoundedRect(cx - s * 0.60f, cy - s * 0.65f, s * 1.20f, s * 1.30f, 6.0f, 6.0f, col, 2.2f); return; }
        if (chIdx == 16) { dc.DrawLine(cx, cy + s * 0.75f, cx, cy - s * 0.45f, col, 2.0f); dc.StrokeEllipse(cx, cy - s * 0.35f, s * 0.55f, s * 0.32f, col, 1.4f); return; }
        dc.StrokeEllipse(cx, cy, s * 0.75f, s * 0.75f, col, 1.8f);
        dc.DrawLine(cx, cy + s * 0.55f, cx, cy - s * 0.45f, col, 1.8f);
    }

    private void DrawPrereqLink(DrawingContext dc, int fromCh, int toCh, uint col)
    {
        float x0 = _sx[fromCh];
        float y0 = _sy[fromCh];
        float x1 = _sx[toCh];
        float y1 = _sy[toCh];
        float mx = (x0 + x1) * 0.5f;
        float my = (y0 + y1) * 0.5f - 26.0f;
        DrawQuadCurve(dc, x0, y0, mx, my, x1, y1, 1.0f, col, 1.6f, true);
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth;
        float h = this.ActualHeight;
        if (w < 200.0f || h < 200.0f) { return; }
        ComputeScreenCoords(w, h);

        uint bg = ParseUtil.ParseColor("#FF0B1623");
        uint grid = ParseUtil.ParseColor("#FF132436");
        uint ink = ParseUtil.ParseColor("#FFE8F4FC");
        uint muted = ParseUtil.ParseColor("#FF8EA5BC");
        uint dim = ParseUtil.ParseColor("#FF3B5066");
        uint emerald = ParseUtil.ParseColor("#FF2DD4BF");
        uint cyan = ParseUtil.ParseColor("#FF38D9F5");
        uint amber = ParseUtil.ParseColor("#FFFFB65E");

        // 1. Blueprint grid background
        dc.FillRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, bg);
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, ParseUtil.ParseColor("#FF1F3449"), 1.0f);
        float gx = 44.0f;
        while (gx < w)
        {
            dc.DrawLine(gx, 0.0f, gx, h, grid, 0.65f);
            gx = gx + 44.0f;
        }
        float gy = 44.0f;
        while (gy < h)
        {
            dc.DrawLine(0.0f, gy, w, gy, grid, 0.65f);
            gy = gy + 44.0f;
        }

        // 2. Trunk & 4 Organic Semester Limbs
        float trunkX = w * 0.50f;
        float rootY = h * 0.89f;
        float splitLowY = h * 0.68f;
        float splitHighY = h * 0.44f;

        float trunkT = Math.Clampf(GrowthProgress / 0.35f, 0.0f, 1.0f);
        float limbT = Math.Clampf((GrowthProgress - 0.18f) / 0.40f, 0.0f, 1.0f);
        float twigT = Math.Clampf((GrowthProgress - 0.42f) / 0.45f, 0.0f, 1.0f);
        float nodeScale = Math.Clampf((GrowthProgress - 0.62f) / 0.38f, 0.0f, 1.0f);

        // Multi-strand glowing roots & central trunk
        DrawQuadCurve(dc, trunkX - 42.0f, rootY + 14.0f, trunkX - 10.0f, rootY - 12.0f, trunkX - 5.0f, splitHighY, trunkT, ParseUtil.ParseColor("#9938D9F5"), 3.6f, false);
        DrawQuadCurve(dc, trunkX - 18.0f, rootY + 16.0f, trunkX - 4.0f, rootY - 14.0f, trunkX - 2.0f, splitLowY, trunkT, ParseUtil.ParseColor("#99FFB65E"), 3.4f, false);
        DrawQuadCurve(dc, trunkX + 18.0f, rootY + 16.0f, trunkX + 4.0f, rootY - 14.0f, trunkX + 2.0f, splitHighY, trunkT, ParseUtil.ParseColor("#882DD4BF"), 3.2f, false);
        DrawQuadCurve(dc, trunkX + 42.0f, rootY + 14.0f, trunkX + 10.0f, rootY - 12.0f, trunkX + 5.0f, splitLowY, trunkT, ParseUtil.ParseColor("#88A855F7"), 3.2f, false);

        // 4 Semester Canopy Anchor Hubs
        float[] hubX = new float[4];
        float[] hubY = new float[4];
        hubX[0] = trunkX - w * 0.16f * Zoom; hubY[0] = h * 0.34f; // G8A
        hubX[1] = trunkX - w * 0.19f * Zoom; hubY[1] = h * 0.64f; // G8B
        hubX[2] = trunkX + w * 0.17f * Zoom; hubY[2] = h * 0.34f; // G9A
        hubX[3] = trunkX + w * 0.18f * Zoom; hubY[3] = h * 0.64f; // G9B

        string[] semNames = "八年级上册|八年级下册|九年级上册|九年级下册".Split("|");
        int sIdx = 0;
        while (sIdx < 4)
        {
            int semId = sIdx + 1;
            bool dimmedSem = (SemesterFilter != 0 && SemesterFilter != semId);
            uint limbCol = dimmedSem ? ParseUtil.ParseColor("#333B5066") : SemesterAccent(semId);
            float baseY = (sIdx == 0 || sIdx == 2) ? splitHighY : splitLowY;
            float midCx = (trunkX + hubX[sIdx]) * 0.5f;
            float midCy = (baseY + hubY[sIdx]) * 0.5f + ((sIdx == 0 || sIdx == 2) ? -14.0f : 14.0f);
            DrawQuadCurve(dc, trunkX, baseY, midCx, midCy, hubX[sIdx], hubY[sIdx], limbT, limbCol, dimmedSem ? 1.8f : 3.4f, false);
            if (limbT > 0.7f)
            {
                dc.DrawText(semNames[sIdx], hubX[sIdx] - 32.0f, hubY[sIdx] - 10.0f, 84.0f, 18.0f, "Droid Sans Fallback", 11.5f, limbCol);
            }
            sIdx = sIdx + 1;
        }

        // 3. Chapter Twigs (bright & flowing for learned/in-progress; dim for unlearned/locked)
        int i = 0;
        while (i < 18)
        {
            int sem = ChapterSemester(i);
            bool dimmed = (SemesterFilter != 0 && SemesterFilter != sem);
            int st = _nodeState[i];
            float hx = hubX[sem - 1];
            float hy = hubY[sem - 1];
            float tx = _sx[i];
            float ty = _sy[i];
            float ctrlX = (hx + tx) * 0.5f;
            float ctrlY = (hy + ty) * 0.5f - 10.0f;

            uint twigCol = ParseUtil.ParseColor("#3A3B5066");
            float twigW = 1.6f;
            if (!dimmed)
            {
                if (st == 2) { twigCol = SemesterAccent(sem); twigW = 2.8f; }
                else if (st == 1) { twigCol = SemesterAccent(sem); twigW = 2.2f; }
                else if (st == 0) { twigCol = ParseUtil.ParseColor("#6656728C"); twigW = 1.6f; }
                else { twigCol = ParseUtil.ParseColor("#403B5066"); twigW = 1.3f; }
            }
            DrawQuadCurve(dc, hx, hy, ctrlX, ctrlY, tx, ty, twigT, twigCol, twigW, st == 3);

            // Flowing light particle along mastered/in-progress branches
            if (!dimmed && twigT >= 0.99f && (st == 1 || st == 2))
            {
                float speedMul = st == 2 ? 0.55f : 0.30f;
                float phase = (_clock * speedMul + (float)i * 0.17f);
                float pFrac = phase - (float)((int)phase);
                DrawCurveParticle(dc, hx, hy, ctrlX, ctrlY, tx, ty, pFrac, st == 2 ? ink : SemesterAccent(sem), st == 2 ? 3.2f : 2.5f);
            }
            i = i + 1;
        }

        // 4. In-Subject Prerequisite Dashed Links for the Selected Chapter
        if (nodeScale > 0.85f)
        {
            uint linkCol = ParseUtil.ParseColor("#AA53DFED");
            if (SelectedChapter == 2) { DrawPrereqLink(dc, 1, 2, linkCol); }
            else if (SelectedChapter == 5) { DrawPrereqLink(dc, 3, 5, linkCol); DrawPrereqLink(dc, 4, 5, linkCol); }
            else if (SelectedChapter == 7) { DrawPrereqLink(dc, 4, 7, linkCol); DrawPrereqLink(dc, 6, 7, linkCol); }
            else if (SelectedChapter == 8) { DrawPrereqLink(dc, 5, 8, linkCol); DrawPrereqLink(dc, 6, 8, linkCol); DrawPrereqLink(dc, 7, 8, linkCol); }
            else if (SelectedChapter == 10) { DrawPrereqLink(dc, 6, 10, linkCol); DrawPrereqLink(dc, 7, 10, linkCol); }
            else if (SelectedChapter == 11) { DrawPrereqLink(dc, 3, 11, linkCol); DrawPrereqLink(dc, 10, 11, linkCol); }
            else if (SelectedChapter == 12) { DrawPrereqLink(dc, 9, 12, linkCol); }
            else if (SelectedChapter == 13) { DrawPrereqLink(dc, 12, 13, linkCol); }
            else if (SelectedChapter == 14) { DrawPrereqLink(dc, 13, 14, linkCol); }
            else if (SelectedChapter == 15) { DrawPrereqLink(dc, 12, 15, linkCol); }
        }

        // 5. Render All 18 Chapter Nodes with Distinct 4-State Styling
        if (nodeScale > 0.05f)
        {
            int n = 0;
            while (n < 18)
            {
                int sem = ChapterSemester(n);
                bool dimmed = (SemesterFilter != 0 && SemesterFilter != sem);
                bool isSel = (n == SelectedChapter);
                bool isHov = (n == HoveredChapter);
                int st = _nodeState[n];
                uint accent = SemesterAccent(sem);
                float cx = _sx[n];
                float cy = _sy[n];
                float r = _nodeR * nodeScale + (isSel ? 3.5f : (isHov ? 2.0f : 0.0f));

                if (dimmed)
                {
                    dc.FillEllipse(cx, cy, r, r, ParseUtil.ParseColor("#AA0E1824"));
                    dc.StrokeEllipse(cx, cy, r, r, ParseUtil.ParseColor("#44354E68"), 1.0f);
                }
                else
                {
                    // Outer halo for Mastered / In-Progress / Selected
                    if (st == 2 || isSel)
                    {
                        float pulse = isSel ? (Math.Sinf(_clock * 4.0f) * 3.0f) : 0.0f;
                        dc.FillEllipse(cx, cy, r + 11.0f + pulse, r + 11.0f + pulse, SemesterGlow(sem));
                    }
                    else if (st == 1)
                    {
                        float breath = Math.Sinf(_clock * 2.5f + (float)n) * 2.5f;
                        dc.FillEllipse(cx, cy, r + 7.0f + breath, r + 7.0f + breath, SemesterGlow(sem));
                    }

                    // Core node fill
                    uint coreFill = st == 2 ? ParseUtil.ParseColor("#FF15324A")
                        : (st == 1 ? ParseUtil.ParseColor("#FF14283D")
                        : (st == 0 ? ParseUtil.ParseColor("#FF101C2A") : ParseUtil.ParseColor("#B80D1722")));
                    dc.FillEllipse(cx, cy, r, r, coreFill);

                    // State-specific ring treatment
                    if (st == 2)
                    {
                        // MASTERED: full solid radiant ring + outer double halo ring
                        dc.StrokeEllipse(cx, cy, r, r, accent, isSel ? 3.0f : 2.4f);
                        dc.StrokeEllipse(cx, cy, r + 4.5f, r + 4.5f, emerald, 1.8f);
                    }
                    else if (st == 1)
                    {
                        // IN PROGRESS: dim track + partial progress arc proportional to sections passed
                        dc.StrokeEllipse(cx, cy, r, r, ParseUtil.ParseColor("#FF2A4259"), 2.0f);
                        float frac = _nodeTotal[n] > 0 ? ((float)_nodePassed[n] / (float)_nodeTotal[n]) : 0.25f;
                        if (frac < 0.22f) { frac = 0.22f; }
                        DrawArc(dc, cx, cy, r + 3.5f, frac, accent, 3.0f);
                    }
                    else if (st == 0)
                    {
                        // UNLEARNED: dashed hollow muted ring (distinct from learned!)
                        DrawDashedCircle(dc, cx, cy, r, isSel ? accent : ParseUtil.ParseColor("#FF4D6680"), isSel ? 2.2f : 1.5f);
                    }
                    else
                    {
                        // LOCKED (G9 upcoming): faint dashed slate outline
                        DrawDashedCircle(dc, cx, cy, r, isSel ? accent : ParseUtil.ParseColor("#FF2E4257"), 1.2f);
                    }

                    // Selected white crisp highlight ring
                    if (isSel)
                    {
                        dc.StrokeEllipse(cx, cy, r + 7.5f, r + 7.5f, ink, 1.5f);
                    }

                    // Vector icon tinted by state
                    uint iconCol = st == 2 ? ink : (st == 1 ? accent : (st == 0 ? ParseUtil.ParseColor("#FF68829C") : ParseUtil.ParseColor("#FF42586E")));
                    DrawChapterIcon(dc, n, cx, cy, r, iconCol);

                    // Corner status badge (top-right): ✓ for Mastered, ◐ dot for In-Progress, lock for Locked
                    if (st == 2)
                    {
                        float bx = cx + r * 0.72f;
                        float by = cy - r * 0.72f;
                        dc.FillEllipse(bx, by, 8.5f, 8.5f, emerald);
                        dc.DrawText("✓", bx - 5.0f, by - 7.5f, 14.0f, 14.0f, "Droid Sans Fallback", 10.5f, ParseUtil.ParseColor("#FF08141E"));
                    }
                    else if (st == 1)
                    {
                        float bx = cx + r * 0.72f;
                        float by = cy - r * 0.72f;
                        dc.FillEllipse(bx, by, 7.5f, 7.5f, amber);
                        dc.FillEllipse(bx, by, 3.2f, 3.2f, ParseUtil.ParseColor("#FF0B1623"));
                    }
                    else if (st == 3)
                    {
                        float bx = cx + r * 0.74f;
                        float by = cy - r * 0.74f;
                        dc.FillRoundedRect(bx - 5.0f, by - 2.0f, 10.0f, 8.0f, 2.0f, 2.0f, ParseUtil.ParseColor("#FF384D63"));
                        dc.StrokeEllipse(bx, by - 3.5f, 3.5f, 3.5f, ParseUtil.ParseColor("#FF587088"), 1.3f);
                    }

                    // Chapter title + state/progress caption beneath node
                    uint lblCol = st == 2 ? ink : (st == 1 ? ink : (st == 0 ? muted : ParseUtil.ParseColor("#FF5E748B")));
                    dc.DrawText(ChapterShortName(n), cx - 44.0f, cy + r + 5.0f, 88.0f, 17.0f, "Droid Sans Fallback", isSel ? 12.0f : 11.2f, lblCol);

                    string stText = st == 2 ? ("已掌握 " + _nodePassed[n] + "/" + _nodeTotal[n])
                        : (st == 1 ? ("学习中 " + _nodePassed[n] + "/" + _nodeTotal[n])
                        : (st == 0 ? "未学习" : "待开放"));
                    uint stCol = st == 2 ? emerald : (st == 1 ? amber : dim);
                    dc.DrawText(stText, cx - 40.0f, cy + r + 21.0f, 80.0f, 15.0f, "Droid Sans Fallback", 9.8f, stCol);
                }
                n = n + 1;
            }
        }

        // 6. Trunk Root Title Badge
        dc.FillRoundedRect(trunkX - 78.0f, rootY + 12.0f, 156.0f, 28.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#DD102234"));
        dc.StrokeRoundedRect(trunkX - 78.0f, rootY + 12.0f, 156.0f, 28.0f, 8.0f, 8.0f, cyan, 1.2f);
        dc.DrawText("苏科版初中物理", trunkX - 54.0f, rootY + 17.0f, 118.0f, 18.0f, "Droid Sans Fallback", 14.0f, ink);

        // 7. Bottom-Left 4-State Visual Legend Pill
        float lx = 14.0f;
        float ly = h - 36.0f;
        dc.FillRoundedRect(lx, ly, 386.0f, 26.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#D8102030"));
        dc.StrokeRoundedRect(lx, ly, 386.0f, 26.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FF253C54"), 1.0f);
        DrawDashedCircle(dc, lx + 16.0f, ly + 13.0f, 5.5f, ParseUtil.ParseColor("#FF68829C"), 1.4f);
        dc.DrawText("未学习", lx + 26.0f, ly + 6.0f, 46.0f, 16.0f, "Droid Sans Fallback", 10.5f, muted);
        dc.StrokeEllipse(lx + 86.0f, ly + 13.0f, 5.5f, 5.5f, amber, 2.0f);
        dc.DrawText("学习中", lx + 96.0f, ly + 6.0f, 46.0f, 16.0f, "Droid Sans Fallback", 10.5f, amber);
        dc.FillEllipse(lx + 158.0f, ly + 13.0f, 6.0f, 6.0f, emerald);
        dc.DrawText("已掌握 ✓", lx + 168.0f, ly + 6.0f, 56.0f, 16.0f, "Droid Sans Fallback", 10.5f, emerald);
        DrawDashedCircle(dc, lx + 240.0f, ly + 13.0f, 5.5f, ParseUtil.ParseColor("#FF384D63"), 1.2f);
        dc.DrawText("待开放(九年级)", lx + 250.0f, ly + 6.0f, 128.0f, 16.0f, "Droid Sans Fallback", 10.5f, ParseUtil.ParseColor("#FF657D94"));
    }
}
