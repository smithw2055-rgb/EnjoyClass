// @aero-asset guid=b4f71c82-5e39-4a12-9d60-3f8b2a71e504
module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Unified L2/L3 Course Bookshelf & 2.5D Hardcover Book-Open/Close Canvas.
// Renders:
//   - L2 (SHELF): Warm-paper editorial bookshelf grouped by Grade (八年级 / 九年级) and Zhongkao,
//     with tactile 2.5D hardcover textbooks (spines, page-edge stacks, bespoke vector motifs,
//     hover lift, minimalist mastery bars, locked G9 syllabus overlay, silk ribbon bookmark).
//   - Transition (OPENING / CLOSING, ~450ms): Smooth ease-out cubic lift to center spine + 2.5D
//     cover rotation around spine with dynamic crease/page shadow sweep.
//   - L3 (OPEN): Dimmed shelf backdrop + centered open hardcover double-page spread ready for
//     XAML chapter/section interactive content, plus subtle page-sweep flash on chapter/book switch.
public class CourseBookshelfCanvas : CustomDrawElement
{
    public Action<int> OnBookOpenStarted;
    public Action<int> OnBookOpened;
    public Action OnBookCloseStarted;
    public Action OnBookClosed;

    public int SubjectMode { get; private set; } = 0; // 0=Physics, 1=Chemistry, 2=Math
    public string SubjectTitle { get; private set; } = "物理";
    public string EditionBadge { get; private set; } = "苏科版";
    public int BookCount { get; private set; } = 0;
    public int ActiveBookIndex { get; private set; } = -1;
    public int HoveredBookIndex { get; private set; } = -1;
    public int AnimState { get; private set; } = 0; // 0=SHELF, 1=OPENING, 2=OPEN, 3=CLOSING, 4=FLIPPING

    public float OpenBookWidth { get; private set; } = 1080.0f;
    public float OpenBookHeight { get; private set; } = 640.0f;
    public float OpenBookX { get; private set; } = 0.0f;
    public float OpenBookY { get; private set; } = 0.0f;

    private string[] _groupLabel;
    private int[] _groupKind;
    private string[] _termBadge;
    private string[] _title;
    private string[] _subtitle;
    private int[] _motifKind;
    private int[] _accentKind;
    private int[] _passed;
    private int[] _total;
    private bool[] _locked;
    private bool[] _isZhongkao;
    private bool[] _hasBookmark;

    private float[] _bx;
    private float[] _by;
    private float[] _bw;
    private float[] _bh;
    private float[] _hoverAmt;

    private float _clock = 0.0f;
    private float _animT = 0.0f;
    private float _flipT = 0.0f;
    private float _pageFlash = 0.0f;

    private float _lastW = 0.0f;
    private float _lastH = 0.0f;

    private RadialGradientBrush _bgWarmGlow;
    private RadialGradientBrush _bgCoolGlow;
    private LinearGradientBrush _spineShade;
    private LinearGradientBrush _gutterLeft;
    private LinearGradientBrush _gutterRight;
    private LinearGradientBrush _pageEdgeR;
    private LinearGradientBrush _pageEdgeL;
    private LinearGradientBrush _goldCoverGrad;
    private LinearGradientBrush _goldSheen;
    private LinearGradientBrush _shelfLedgeGrad;

    public CourseBookshelfCanvas() : base()
    {
        this.Focusable = true;
        _groupLabel = new string[6];
        _groupKind = new int[6];
        _termBadge = new string[6];
        _title = new string[6];
        _subtitle = new string[6];
        _motifKind = new int[6];
        _accentKind = new int[6];
        _passed = new int[6];
        _total = new int[6];
        _locked = new bool[6];
        _isZhongkao = new bool[6];
        _hasBookmark = new bool[6];
        _bx = new float[6];
        _by = new float[6];
        _bw = new float[6];
        _bh = new float[6];
        _hoverAmt = new float[6];

        int i = 0;
        while (i < 6)
        {
            _groupLabel[i] = "";
            _termBadge[i] = "";
            _title[i] = "";
            _subtitle[i] = "";
            _hoverAmt[i] = 0.0f;
            i = i + 1;
        }
        InitBrushes();
    }

    private void InitBrushes()
    {
        _bgWarmGlow = new RadialGradientBrush(0.50f, 0.36f, 0.58f, 0.54f);
        _bgWarmGlow.AddStop(ParseUtil.ParseColor("#44EFE4CF"), 0.0f);
        _bgWarmGlow.AddStop(ParseUtil.ParseColor("#1AE7DEC9"), 0.58f);
        _bgWarmGlow.AddStop(ParseUtil.ParseColor("#00F6F2E9"), 1.0f);

        _bgCoolGlow = new RadialGradientBrush(0.50f, 0.72f, 0.48f, 0.38f);
        _bgCoolGlow.AddStop(ParseUtil.ParseColor("#20DCECEF"), 0.0f);
        _bgCoolGlow.AddStop(ParseUtil.ParseColor("#00F6F2E9"), 1.0f);

        _spineShade = new LinearGradientBrush(0.0f, 0.0f, 1.0f, 0.0f);
        _spineShade.AddStop(ParseUtil.ParseColor("#361A140E"), 0.0f);
        _spineShade.AddStop(ParseUtil.ParseColor("#18FFFFFF"), 0.35f);
        _spineShade.AddStop(ParseUtil.ParseColor("#00000000"), 0.65f);
        _spineShade.AddStop(ParseUtil.ParseColor("#2A1A140E"), 1.0f);

        _gutterLeft = new LinearGradientBrush(0.0f, 0.0f, 1.0f, 0.0f);
        _gutterLeft.AddStop(ParseUtil.ParseColor("#002A2218"), 0.0f);
        _gutterLeft.AddStop(ParseUtil.ParseColor("#122A2218"), 0.72f);
        _gutterLeft.AddStop(ParseUtil.ParseColor("#2C2A2218"), 1.0f);

        _gutterRight = new LinearGradientBrush(0.0f, 0.0f, 1.0f, 0.0f);
        _gutterRight.AddStop(ParseUtil.ParseColor("#2C2A2218"), 0.0f);
        _gutterRight.AddStop(ParseUtil.ParseColor("#122A2218"), 0.28f);
        _gutterRight.AddStop(ParseUtil.ParseColor("#002A2218"), 1.0f);

        _pageEdgeR = new LinearGradientBrush(0.0f, 0.0f, 1.0f, 0.0f);
        _pageEdgeR.AddStop(ParseUtil.ParseColor("#FFD8D0C0"), 0.0f);
        _pageEdgeR.AddStop(ParseUtil.ParseColor("#FFF4EFE4"), 0.50f);
        _pageEdgeR.AddStop(ParseUtil.ParseColor("#FFD1C8B7"), 1.0f);

        _pageEdgeL = new LinearGradientBrush(0.0f, 0.0f, 1.0f, 0.0f);
        _pageEdgeL.AddStop(ParseUtil.ParseColor("#FFD1C8B7"), 0.0f);
        _pageEdgeL.AddStop(ParseUtil.ParseColor("#FFF4EFE4"), 0.50f);
        _pageEdgeL.AddStop(ParseUtil.ParseColor("#FFD8D0C0"), 1.0f);

        _goldCoverGrad = new LinearGradientBrush(0.0f, 0.0f, 1.0f, 1.0f);
        _goldCoverGrad.AddStop(ParseUtil.ParseColor("#FFFDF5E3"), 0.0f);
        _goldCoverGrad.AddStop(ParseUtil.ParseColor("#FFF4E2BA"), 0.52f);
        _goldCoverGrad.AddStop(ParseUtil.ParseColor("#FFE8CCA0"), 1.0f);

        _goldSheen = new LinearGradientBrush(0.0f, 0.0f, 1.0f, 1.0f);
        _goldSheen.AddStop(ParseUtil.ParseColor("#00FFFFFF"), 0.0f);
        _goldSheen.AddStop(ParseUtil.ParseColor("#48FFFFFF"), 0.45f);
        _goldSheen.AddStop(ParseUtil.ParseColor("#00FFFFFF"), 1.0f);

        _shelfLedgeGrad = new LinearGradientBrush(0.0f, 0.0f, 0.0f, 1.0f);
        _shelfLedgeGrad.AddStop(ParseUtil.ParseColor("#FFDED4C2"), 0.0f);
        _shelfLedgeGrad.AddStop(ParseUtil.ParseColor("#FFCEC2AD"), 0.55f);
        _shelfLedgeGrad.AddStop(ParseUtil.ParseColor("#FFBDB09A"), 1.0f);
    }

    public override string GetTypeName() { return "CourseBookshelfCanvas"; }

    public void ConfigureSubject(int subjectMode, string subjectTitle, string editionBadge, int count)
    {
        SubjectMode = subjectMode;
        SubjectTitle = subjectTitle != null ? subjectTitle : "";
        EditionBadge = editionBadge != null ? editionBadge : "";
        BookCount = count < 0 ? 0 : (count > 6 ? 6 : count);
        HoveredBookIndex = -1;
        InvalidateDraw();
    }

    public void SetBookSlot(
        int idx, int groupKind, string groupLabel, string termBadge,
        string title, string subtitle, int motifKind, int accentKind,
        int passed, int total, bool locked, bool isZhongkao, bool hasBookmark)
    {
        if (idx < 0 || idx >= 6) { return; }
        _groupKind[idx] = groupKind;
        _groupLabel[idx] = groupLabel != null ? groupLabel : "";
        _termBadge[idx] = termBadge != null ? termBadge : "";
        _title[idx] = title != null ? title : "";
        _subtitle[idx] = subtitle != null ? subtitle : "";
        _motifKind[idx] = motifKind;
        _accentKind[idx] = accentKind;
        _passed[idx] = passed < 0 ? 0 : passed;
        _total[idx] = total < 0 ? 0 : total;
        _locked[idx] = locked;
        _isZhongkao[idx] = isZhongkao;
        _hasBookmark[idx] = hasBookmark;
        InvalidateDraw();
    }

    public void ResetToShelf()
    {
        AnimState = 0;
        ActiveBookIndex = -1;
        _animT = 0.0f;
        _flipT = 0.0f;
        _pageFlash = 0.0f;
        HoveredBookIndex = -1;
        InvalidateDraw();
    }

    public void OpenBookAnimated(int idx)
    {
        if (idx < 0 || idx >= BookCount) { return; }
        ActiveBookIndex = idx;
        AnimState = 1;
        _animT = 0.0f;
        _pageFlash = 0.0f;
        HoveredBookIndex = -1;
        var cb = OnBookOpenStarted;
        if (cb != null) { cb(idx); }
        InvalidateDraw();
    }

    public void OpenBookInstant(int idx)
    {
        if (idx < 0 || idx >= BookCount) { return; }
        ActiveBookIndex = idx;
        AnimState = 2;
        _animT = 1.0f;
        _pageFlash = 0.0f;
        HoveredBookIndex = -1;
        var cb = OnBookOpened;
        if (cb != null) { cb(idx); }
        InvalidateDraw();
    }

    public void CloseBookAnimated()
    {
        if (AnimState != 2 && AnimState != 1 && AnimState != 4) { return; }
        AnimState = 3;
        _animT = 1.0f;
        var cb = OnBookCloseStarted;
        if (cb != null) { cb(); }
        InvalidateDraw();
    }

    public void SwitchBookWithFlip(int nextIdx)
    {
        if (nextIdx < 0 || nextIdx >= BookCount) { return; }
        ActiveBookIndex = nextIdx;
        AnimState = 4;
        _flipT = 0.0f;
        _pageFlash = 0.85f;
        InvalidateDraw();
    }

    public void TriggerChapterPageFlash()
    {
        _pageFlash = 1.0f;
        InvalidateDraw();
    }

    public void StepAnim(float dt)
    {
        float clampedDt = dt > 0.05f ? 0.05f : (dt < 0.0f ? 0.0f : dt);
        _clock = _clock + clampedDt;
        if (_clock > 628.3185f) { _clock = _clock - 628.3185f; }

        bool dirty = false;

        // Smooth hover lift interpolation
        int i = 0;
        while (i < BookCount)
        {
            float target = (AnimState == 0 && i == HoveredBookIndex) ? 1.0f : 0.0f;
            float diff = target - _hoverAmt[i];
            if (diff > 0.004f || diff < -0.004f)
            {
                _hoverAmt[i] = _hoverAmt[i] + diff * Math.Clampf(clampedDt * 12.0f, 0.0f, 1.0f);
                dirty = true;
            }
            else if (_hoverAmt[i] != target)
            {
                _hoverAmt[i] = target;
                dirty = true;
            }
            i = i + 1;
        }

        if (AnimState == 1)
        {
            _animT = _animT + clampedDt / 0.45f;
            if (_animT >= 1.0f)
            {
                _animT = 1.0f;
                AnimState = 2;
                var cb = OnBookOpened;
                if (cb != null) { cb(ActiveBookIndex); }
            }
            dirty = true;
        }
        else if (AnimState == 3)
        {
            _animT = _animT - clampedDt / 0.42f;
            if (_animT <= 0.0f)
            {
                _animT = 0.0f;
                AnimState = 0;
                ActiveBookIndex = -1;
                var cb = OnBookClosed;
                if (cb != null) { cb(); }
            }
            dirty = true;
        }
        else if (AnimState == 4)
        {
            _flipT = _flipT + clampedDt / 0.28f;
            if (_flipT >= 1.0f)
            {
                _flipT = 1.0f;
                AnimState = 2;
            }
            dirty = true;
        }

        if (_pageFlash > 0.001f)
        {
            _pageFlash = _pageFlash - clampedDt / 0.22f;
            if (_pageFlash < 0.0f) { _pageFlash = 0.0f; }
            dirty = true;
        }

        if (dirty) { InvalidateDraw(); }
    }

    private float EaseOutCubic(float t)
    {
        float x = Math.Clampf(t, 0.0f, 1.0f);
        float inv = 1.0f - x;
        return 1.0f - inv * inv * inv;
    }

    private float EaseInOutCubic(float t)
    {
        float x = Math.Clampf(t, 0.0f, 1.0f);
        if (x < 0.5f) { return 4.0f * x * x * x; }
        float inv = -2.0f * x + 2.0f;
        return 1.0f - (inv * inv * inv) * 0.5f;
    }

    public void ComputeOpenRect(float w, float h)
    {
        OpenBookWidth = Math.Clampf(w - 196.0f, 840.0f, 1120.0f);
        OpenBookHeight = Math.Clampf(h - 90.0f, 510.0f, 668.0f);
        OpenBookX = (w - OpenBookWidth) * 0.5f;
        OpenBookY = (h - OpenBookHeight) * 0.5f - 4.0f;
    }

    private void ComputeShelfLayout(float w, float h)
    {
        if (BookCount <= 0) { return; }
        float bw = BookCount >= 5 ? 196.0f : (BookCount == 4 ? 212.0f : 232.0f);
        float bh = BookCount >= 5 ? 276.0f : (BookCount == 4 ? 298.0f : 322.0f);
        float maxRowW = w - 120.0f;
        float intraGap = BookCount >= 5 ? 22.0f : 28.0f;
        float groupGap = BookCount >= 5 ? 46.0f : 64.0f;

        // Compute natural total width
        float totalW = 0.0f;
        int i = 0;
        while (i < BookCount)
        {
            totalW = totalW + bw;
            if (i + 1 < BookCount)
            {
                totalW = totalW + (_groupKind[i + 1] != _groupKind[i] ? groupGap : intraGap);
            }
            i = i + 1;
        }
        if (totalW > maxRowW && totalW > 1.0f)
        {
            float s = maxRowW / totalW;
            bw = bw * s;
            bh = bh * s;
            intraGap = intraGap * s;
            groupGap = groupGap * s;
            totalW = maxRowW;
        }

        // Center vertically in space above the 82px bottom resume bar
        float availH = h - 90.0f;
        float shelfY = Math.Clampf(availH * 0.52f - bh * 0.42f + 22.0f, 166.0f, availH - bh - 34.0f);
        float curX = (w - totalW) * 0.5f;
        i = 0;
        while (i < BookCount)
        {
            _bx[i] = curX;
            _by[i] = shelfY;
            _bw[i] = bw;
            _bh[i] = bh;
            curX = curX + bw;
            if (i + 1 < BookCount)
            {
                curX = curX + (_groupKind[i + 1] != _groupKind[i] ? groupGap : intraGap);
            }
            i = i + 1;
        }
    }

    private int HitTestBook(float lx, float ly)
    {
        int i = 0;
        while (i < BookCount)
        {
            float lift = _hoverAmt[i] * 9.0f;
            if (lx >= _bx[i] - 4.0f && lx <= _bx[i] + _bw[i] + 10.0f &&
                ly >= _by[i] - lift - 4.0f && ly <= _by[i] - lift + _bh[i] + 8.0f)
            {
                return i;
            }
            i = i + 1;
        }
        return -1;
    }

    public override void OnMouseMove(MouseEventArgs e)
    {
        float w = this.ActualWidth;
        float h = this.ActualHeight;
        if (w < 200.0f || h < 200.0f) { return; }
        _lastW = w; _lastH = h;
        if (AnimState != 0) { return; }
        ComputeShelfLayout(w, h);
        float lx = e.X - this.LayoutX;
        float ly = e.Y - this.LayoutY;
        int hit = HitTestBook(lx, ly);
        if (hit != HoveredBookIndex)
        {
            HoveredBookIndex = hit;
            InvalidateDraw();
        }
    }

    public override void OnMouseLeftButtonDown(MouseButtonEventArgs e)
    {
        float w = this.ActualWidth;
        float h = this.ActualHeight;
        if (w < 200.0f || h < 200.0f) { return; }
        _lastW = w; _lastH = h;
        ComputeOpenRect(w, h);
        ComputeShelfLayout(w, h);
        float lx = e.X - this.LayoutX;
        float ly = e.Y - this.LayoutY;

        if (AnimState == 0)
        {
            int hit = HitTestBook(lx, ly);
            if (hit >= 0)
            {
                OpenBookAnimated(hit);
                e.Handled = true;
            }
            return;
        }
        if (AnimState == 2)
        {
            // Click strictly outside the open book (including prev/next edge tabs) closes book
            bool inside = lx >= OpenBookX - 74.0f && lx <= OpenBookX + OpenBookWidth + 74.0f &&
                          ly >= OpenBookY - 12.0f && ly <= OpenBookY + OpenBookHeight + 12.0f;
            if (!inside)
            {
                CloseBookAnimated();
                e.Handled = true;
            }
        }
    }

    private string HexChar(int v)
    {
        if (v <= 0) { return "0"; }
        if (v >= 15) { return "F"; }
        if (v < 10) { return "" + v; }
        if (v == 10) { return "A"; }
        if (v == 11) { return "B"; }
        if (v == 12) { return "C"; }
        if (v == 13) { return "D"; }
        return "E";
    }

    private uint ColorWithAlpha(int alpha, string rgbHex)
    {
        int a = alpha < 0 ? 0 : (alpha > 255 ? 255 : alpha);
        int hi = a / 16;
        int lo = a - hi * 16;
        return ParseUtil.ParseColor("#" + HexChar(hi) + HexChar(lo) + rgbHex);
    }

    private void DrawTextMid(DrawingContext dc, string text, float x, float y, float w, float h, string font, float size, uint col, HorizontalAlignment hAlign)
    {
        float ty = y + (h - size * 1.22f) * 0.5f;
        dc.DrawText(text, x, ty, w, h, font, size, col, hAlign, VerticalAlignment.Top);
    }

    private uint AccentPrimary(int kind)
    {
        if (kind == 0) { return ParseUtil.ParseColor("#FF1D9CB5"); } // Teal
        if (kind == 1) { return ParseUtil.ParseColor("#FFB86B1A"); } // Amber
        if (kind == 2) { return ParseUtil.ParseColor("#FF1A8A60"); } // Emerald
        if (kind == 3) { return ParseUtil.ParseColor("#FF6847C4"); } // Violet
        if (kind == 4) { return ParseUtil.ParseColor("#FFB87A1E"); } // Gold
        return ParseUtil.ParseColor("#FF1E82B0");                    // Cerulean
    }

    private uint AccentDeep(int kind)
    {
        if (kind == 0) { return ParseUtil.ParseColor("#FF146E82"); }
        if (kind == 1) { return ParseUtil.ParseColor("#FF8C4B0C"); }
        if (kind == 2) { return ParseUtil.ParseColor("#FF136446"); }
        if (kind == 3) { return ParseUtil.ParseColor("#FF4A3194"); }
        if (kind == 4) { return ParseUtil.ParseColor("#FF8B5812"); }
        return ParseUtil.ParseColor("#FF155E82");
    }

    private uint AccentTint(int kind)
    {
        if (kind == 0) { return ParseUtil.ParseColor("#FFE4F4F7"); }
        if (kind == 1) { return ParseUtil.ParseColor("#FFFBF0E1"); }
        if (kind == 2) { return ParseUtil.ParseColor("#FFE6F6EE"); }
        if (kind == 3) { return ParseUtil.ParseColor("#FFF1ECFA"); }
        if (kind == 4) { return ParseUtil.ParseColor("#FFFBF0D5"); }
        return ParseUtil.ParseColor("#FFE6F2FA");
    }

    private uint CoverBase(int kind, bool isGold)
    {
        if (isGold) { return ParseUtil.ParseColor("#FFF8E8C2"); }
        if (kind == 0) { return ParseUtil.ParseColor("#FFFCFDFD"); }
        if (kind == 1) { return ParseUtil.ParseColor("#FFFDFBF6"); }
        if (kind == 2) { return ParseUtil.ParseColor("#FFF8FCFA"); }
        if (kind == 3) { return ParseUtil.ParseColor("#FFFAF8FD"); }
        return ParseUtil.ParseColor("#FFF8FBFD");
    }

    private void DrawBookMotif(DrawingContext dc, int motif, float cx, float cy, float size, uint col, uint deep, uint tint)
    {
        float r = size * 0.50f;
        // Soft circular vignette plate behind illustration
        dc.FillEllipse(cx, cy, r * 1.12f, r * 1.12f, tint);
        dc.StrokeEllipse(cx, cy, r * 1.12f, r * 1.12f, ParseUtil.ParseColor("#44A89C8A"), 1.0f);

        // Inset inner drawing box so every motif sits comfortably inside the circular frame
        float inSize = size * 0.72f;
        float ir = inSize * 0.50f;
        float x = cx - ir;
        float y = cy - ir;
        if (motif == 0)
        {
            // Physics G8A: Prism refraction + sine sound wave
            dc.DrawPath("M 50 18 L 80 74 L 20 74 Z", x, y, inSize, inSize, ParseUtil.ParseColor("#66FFFFFF"), deep, 2.0f);
            dc.DrawLine(x + inSize * 0.06f, y + inSize * 0.54f, x + inSize * 0.35f, y + inSize * 0.48f, ParseUtil.ParseColor("#FFB86B1A"), 2.1f);
            dc.DrawLine(x + inSize * 0.65f, y + inSize * 0.47f, x + inSize * 0.94f, y + inSize * 0.40f, col, 2.0f);
            dc.DrawLine(x + inSize * 0.66f, y + inSize * 0.51f, x + inSize * 0.94f, y + inSize * 0.56f, ParseUtil.ParseColor("#FF6847C4"), 1.8f);
            dc.DrawPath("M 14 86 Q 32 76 50 86 T 86 86", x, y, inSize, inSize, 0u, col, 1.8f);
            return;
        }
        if (motif == 1)
        {
            // Physics G8B: Buoyancy beaker + lever arrow
            dc.DrawPath("M 26 26 L 74 26 L 72 78 Q 72 84 65 84 L 35 84 Q 28 84 28 78 Z", x, y, inSize, inSize, ParseUtil.ParseColor("#55FFFFFF"), deep, 2.0f);
            dc.DrawPath("M 28 50 L 72 50 L 71 78 Q 71 83 65 83 L 35 83 Q 29 83 29 78 Z", x, y, inSize, inSize, ParseUtil.ParseColor("#441D9CB5"), col, 1.0f);
            dc.FillRoundedRect(x + inSize * 0.40f, y + inSize * 0.42f, inSize * 0.20f, inSize * 0.20f, 3.0f, 3.0f, col);
            dc.DrawPath("M 50 40 L 50 14 M 42 22 L 50 14 L 58 22", x, y, inSize, inSize, 0u, deep, 2.1f);
            return;
        }
        if (motif == 2)
        {
            // Physics G9A: Pulley wheel + circuit schematic
            dc.StrokeEllipse(cx - ir * 0.28f, cy - ir * 0.08f, ir * 0.34f, ir * 0.34f, deep, 2.0f);
            dc.FillEllipse(cx - ir * 0.28f, cy - ir * 0.08f, 3.2f, 3.2f, col);
            dc.DrawLine(cx - ir * 0.62f, cy - ir * 0.08f, cx - ir * 0.62f, cy + ir * 0.50f, deep, 1.8f);
            dc.DrawLine(cx + ir * 0.06f, cy - ir * 0.08f, cx + ir * 0.06f, cy + ir * 0.38f, deep, 1.8f);
            dc.FillRoundedRect(cx + ir * 0.26f, cy - ir * 0.22f, ir * 0.40f, ir * 0.26f, 4.0f, 4.0f, ParseUtil.ParseColor("#441A8A60"));
            dc.StrokeRoundedRect(cx + ir * 0.26f, cy - ir * 0.22f, ir * 0.40f, ir * 0.26f, 4.0f, 4.0f, col, 1.8f);
            dc.DrawLine(cx + ir * 0.46f, cy - ir * 0.48f, cx + ir * 0.46f, cy - ir * 0.22f, col, 1.6f);
            dc.DrawLine(cx + ir * 0.46f, cy + ir * 0.04f, cx + ir * 0.46f, cy + ir * 0.38f, col, 1.6f);
            return;
        }
        if (motif == 3)
        {
            // Physics G9B: Magnet U + EM wave
            dc.DrawPath("M 26 24 L 26 58 Q 26 82 50 82 Q 74 82 74 58 L 74 24", x, y, inSize, inSize, 0u, deep, 4.8f);
            dc.DrawPath("M 26 24 L 26 38 M 74 24 L 74 38", x, y, inSize, inSize, 0u, col, 4.8f);
            dc.DrawPath("M 36 30 Q 50 10 64 30", x, y, inSize, inSize, 0u, col, 1.6f);
            dc.DrawPath("M 38 42 Q 50 28 62 42", x, y, inSize, inSize, 0u, col, 1.4f);
            return;
        }
        if (motif == 4)
        {
            // Physics Zhongkao: Gold crest + orbital atom
            dc.StrokeEllipse(cx, cy, ir * 0.72f, ir * 0.72f, col, 2.0f);
            dc.PushTransform(cx, cy, 1.0f, 1.0f, 0.0f);
            dc.StrokeEllipse(0.0f, 0.0f, ir * 0.56f, ir * 0.22f, deep, 1.7f);
            dc.PopTransform();
            dc.PushTransform(cx, cy, 1.0f, 1.0f, 60.0f);
            dc.StrokeEllipse(0.0f, 0.0f, ir * 0.56f, ir * 0.22f, deep, 1.7f);
            dc.PopTransform();
            dc.PushTransform(cx, cy, 1.0f, 1.0f, -60.0f);
            dc.StrokeEllipse(0.0f, 0.0f, ir * 0.56f, ir * 0.22f, deep, 1.7f);
            dc.PopTransform();
            dc.FillEllipse(cx, cy, 4.2f, 4.2f, col);
            dc.DrawPath("M 50 6 L 54 16 L 64 16 L 56 22 L 59 32 L 50 26 L 41 32 L 44 22 L 36 16 L 46 16 Z", cx - ir * 0.26f, y + ir * 0.02f, ir * 0.52f, ir * 0.52f, col, deep, 0.8f);
            return;
        }
        if (motif == 5)
        {
            // Chem G9A: Erlenmeyer flask + molecule
            dc.DrawPath("M 38 16 L 62 16 L 59 22 L 59 42 L 80 80 Q 82 86 75 86 L 25 86 Q 18 86 20 80 L 41 42 L 41 22 Z", x, y, size, size, ParseUtil.ParseColor("#66FFFFFF"), deep, 2.0f);
            dc.DrawPath("M 30 62 L 70 62 L 79 80 Q 80 85 74 85 L 26 85 Q 20 85 21 80 Z", x, y, size, size, ParseUtil.ParseColor("#556847C4"), col, 1.0f);
            dc.FillEllipse(cx - r * 0.14f, cy + r * 0.44f, 3.0f, 3.0f, deep);
            dc.FillEllipse(cx + r * 0.16f, cy + r * 0.56f, 2.2f, 2.2f, deep);
            dc.DrawLine(cx + r * 0.36f, cy - r * 0.28f, cx + r * 0.66f, cy - r * 0.48f, deep, 1.6f);
            dc.FillEllipse(cx + r * 0.68f, cy - r * 0.50f, 4.2f, 4.2f, col);
            return;
        }
        if (motif == 6)
        {
            // Chem G9B: Beaker + pH titration S-curve
            dc.DrawPath("M 20 20 L 20 82 L 84 82", x, y, size, size, 0u, deep, 2.0f);
            dc.DrawPath("M 24 72 C 42 72 48 66 52 50 C 56 34 62 28 80 28", x, y, size, size, 0u, col, 2.6f);
            dc.FillEllipse(cx + r * 0.04f, cy, 4.0f, 4.0f, ParseUtil.ParseColor("#FFB86B1A"));
            dc.DrawLine(x + size * 0.20f, cy, x + size * 0.80f, cy, ParseUtil.ParseColor("#661D9CB5"), 1.2f);
            return;
        }
        if (motif == 7)
        {
            // Chem Zhongkao: Gold benzene hexagon ring + crest
            dc.DrawPath("M 50 18 L 78 34 L 78 66 L 50 82 L 22 66 L 22 34 Z", x, y, size, size, ParseUtil.ParseColor("#44F4E2BA"), deep, 2.4f);
            dc.StrokeEllipse(cx, cy, r * 0.38f, r * 0.38f, col, 2.0f);
            dc.FillEllipse(x + size * 0.50f, y + size * 0.18f, 3.8f, 3.8f, col);
            dc.FillEllipse(x + size * 0.78f, y + size * 0.34f, 3.8f, 3.8f, col);
            dc.FillEllipse(x + size * 0.22f, y + size * 0.66f, 3.8f, 3.8f, col);
            return;
        }
        if (motif == 8)
        {
            // Math G8A: Coordinate axes + triangle + linear graph
            dc.DrawPath("M 16 78 L 86 78 M 24 86 L 24 16", x, y, size, size, 0u, deep, 1.8f);
            dc.DrawPath("M 26 74 L 54 28 L 78 74 Z", x, y, size, size, ParseUtil.ParseColor("#3A1D9CB5"), col, 2.2f);
            dc.DrawLine(x + size * 0.18f, y + size * 0.66f, x + size * 0.84f, y + size * 0.26f, ParseUtil.ParseColor("#FFB86B1A"), 2.0f);
            return;
        }
        if (motif == 9)
        {
            // Math G8B: Parallelogram + hyperbola
            dc.DrawPath("M 22 72 L 38 36 L 82 36 L 66 72 Z", x, y, size, size, ParseUtil.ParseColor("#366847C4"), deep, 2.0f);
            dc.DrawPath("M 18 22 Q 26 62 78 68", x, y, size, size, 0u, col, 2.3f);
            dc.FillEllipse(cx + r * 0.20f, cy - r * 0.10f, 3.0f, 3.0f, col);
            return;
        }
        // motif == 10: Math Zhongkao — Gold parabola + circumcircle crest
        dc.StrokeEllipse(cx, cy, r * 0.72f, r * 0.72f, col, 2.0f);
        dc.DrawPath("M 20 26 Q 50 96 80 26", x, y, size, size, 0u, deep, 2.6f);
        dc.DrawLine(x + size * 0.18f, y + size * 0.62f, x + size * 0.82f, y + size * 0.62f, col, 1.5f);
        dc.FillEllipse(cx, cy + r * 0.22f, 4.0f, 4.0f, col);
    }

    private void DrawClosedBook(DrawingContext dc, int idx, float x, float y, float w, float h, float lift, bool isAnimatingCover, float alphaScale)
    {
        int accent = _accentKind[idx];
        bool isGold = _isZhongkao[idx];
        bool isLocked = _locked[idx];
        uint col = AccentPrimary(accent);
        uint deep = AccentDeep(accent);
        uint tint = AccentTint(accent);
        uint baseFill = CoverBase(accent, isGold);

        float by = y - lift;
        float spineW = Math.Clampf(w * 0.095f, 14.0f, 22.0f);
        float edgeW = isAnimatingCover ? 2.0f : 7.0f;

        // Soft layered shadow (deeper when lifted/hovering)
        if (!isAnimatingCover)
        {
            dc.FillRoundedRect(x + 5.0f + lift * 0.3f, by + 10.0f + lift * 0.6f, w + edgeW, h + 5.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#202A2218"));
            dc.FillRoundedRect(x + 2.0f, by + 4.0f + lift * 0.3f, w + edgeW, h + 2.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#182A2218"));
        }

        // Cream page-edge stack on right & bottom
        if (!isAnimatingCover)
        {
            dc.FillRoundedRect(x + 6.0f, by + 5.0f, w + edgeW - 3.0f, h, 8.0f, 8.0f, ParseUtil.ParseColor("#FFD8D0C0"));
            dc.FillRoundedRect(x + 4.0f, by + 2.0f, w + edgeW - 2.0f, h, 8.0f, 8.0f, _pageEdgeR);
            dc.StrokeRoundedRect(x + 4.0f, by + 2.0f, w + edgeW - 2.0f, h, 8.0f, 8.0f, ParseUtil.ParseColor("#FFC8BFAF"), 0.8f);
            // Tiny ruled page-line hints
            dc.DrawLine(x + w + 2.5f, by + 10.0f, x + w + 2.5f, by + h - 8.0f, ParseUtil.ParseColor("#66B5AC9B"), 0.8f);
            dc.DrawLine(x + w + 4.5f, by + 12.0f, x + w + 4.5f, by + h - 10.0f, ParseUtil.ParseColor("#44B5AC9B"), 0.8f);
        }

        // Main hardcover body
        if (isGold)
        {
            dc.FillRoundedRect(x, by, w, h, 9.0f, 9.0f, _goldCoverGrad);
            dc.FillRoundedRect(x, by, w, h, 9.0f, 9.0f, _goldSheen);
        }
        else
        {
            dc.FillRoundedRect(x, by, w, h, 9.0f, 9.0f, baseFill);
        }

        // 3D Spine band on left
        dc.FillRoundedRect(x, by, spineW, h, 8.0f, 8.0f, isLocked ? ParseUtil.ParseColor("#FF9EA4AD") : deep);
        dc.FillRect(x + spineW - 5.0f, by + 1.0f, 5.0f, h - 2.0f, isLocked ? ParseUtil.ParseColor("#FF9EA4AD") : deep);
        dc.FillRect(x, by, spineW, h, _spineShade);
        dc.DrawLine(x + spineW + 2.0f, by + 4.0f, x + spineW + 2.0f, by + h - 4.0f, ParseUtil.ParseColor("#332A2218"), 1.0f);

        // Outer hardcover border
        uint borderCol = (lift > 0.5f && !isLocked) ? col : (isGold ? ParseUtil.ParseColor("#FFCC9B42") : (isLocked ? ParseUtil.ParseColor("#FFC8C6C0") : ParseUtil.ParseColor("#FFD4CCBC")));
        dc.StrokeRoundedRect(x, by, w, h, 9.0f, 9.0f, borderCol, lift > 0.5f ? 1.8f : 1.2f);

        // Inner editorial foil border frame
        float padX = spineW + 10.0f;
        float innerW = w - padX - 10.0f;
        if (innerW > 46.0f)
        {
            dc.StrokeRoundedRect(x + padX, by + 12.0f, innerW, h - 24.0f, 5.0f, 5.0f,
                isGold ? ParseUtil.ParseColor("#99B87A1E") : ParseUtil.ParseColor("#358C8070"), 1.0f);

            // Top term badge pill
            float badgeW = Math.Minf(innerW - 16.0f, 76.0f);
            float badgeX = x + padX + 8.0f;
            float badgeY = by + 20.0f;
            dc.FillRoundedRect(badgeX, badgeY, badgeW, 20.0f, 10.0f, 10.0f, isLocked ? ParseUtil.ParseColor("#FFE8E6E1") : (isGold ? ParseUtil.ParseColor("#FF8B5812") : col));
            DrawTextMid(dc, _termBadge[idx], badgeX, badgeY, badgeW, 20.0f, "Droid Sans Fallback", 10.5f,
                isLocked ? ParseUtil.ParseColor("#FF68707A") : ParseUtil.ParseColor("#FFFFFFFF"), HorizontalAlignment.Center);

            // Bespoke vector cover motif centered in upper-mid zone
            float motifSize = Math.Minf(innerW * 0.68f, h * 0.34f);
            if (motifSize > 24.0f)
            {
                DrawBookMotif(dc, _motifKind[idx], x + padX + innerW * 0.5f, by + h * 0.41f, motifSize,
                    isLocked ? ParseUtil.ParseColor("#FF8A9199") : col,
                    isLocked ? ParseUtil.ParseColor("#FF7A828B") : deep,
                    isLocked ? ParseUtil.ParseColor("#FFECEBE6") : tint);
            }

            // Bold cover title & subtle subtitle
            float titleY = by + h * 0.64f;
            DrawTextMid(dc, _title[idx], x + padX + 4.0f, titleY, innerW - 8.0f, 26.0f, "Droid Sans Fallback",
                Math.Clampf(w * 0.082f, 13.0f, 17.5f),
                isLocked ? ParseUtil.ParseColor("#FF626A73") : (isGold ? ParseUtil.ParseColor("#FF683E0A") : ParseUtil.ParseColor("#FF1F252B")),
                HorizontalAlignment.Center);
            DrawTextMid(dc, _subtitle[idx], x + padX + 4.0f, titleY + 24.0f, innerW - 8.0f, 18.0f, "Droid Sans Fallback",
                10.5f, isLocked ? ParseUtil.ParseColor("#FF8A9098") : ParseUtil.ParseColor("#FF68707A"), HorizontalAlignment.Center);

            // Bottom minimalist mastery progress bar / status pill
            float pBarY = by + h - 30.0f;
            float pBarW = innerW - 22.0f;
            float pBarX = x + padX + 11.0f;
            if (isLocked)
            {
                dc.FillRoundedRect(pBarX, pBarY - 6.0f, pBarW, 20.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FFEAE7DF"));
                DrawTextMid(dc, "规划中 · 可览大纲", pBarX, pBarY - 6.0f, pBarW, 20.0f, "Droid Sans Fallback", 9.8f, ParseUtil.ParseColor("#FF68707A"), HorizontalAlignment.Center);
            }
            else if (isGold)
            {
                dc.FillRoundedRect(pBarX, pBarY - 6.0f, pBarW, 20.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#38B87A1E"));
                DrawTextMid(dc, "★ " + _total[idx] + " 大专题", pBarX, pBarY - 6.0f, pBarW, 20.0f, "Droid Sans Fallback", 10.2f, ParseUtil.ParseColor("#FF7A4B0C"), HorizontalAlignment.Center);
            }
            else
            {
                int tot = _total[idx] > 0 ? _total[idx] : 1;
                float frac = Math.Clampf((float)_passed[idx] / (float)tot, 0.0f, 1.0f);
                DrawTextMid(dc, _passed[idx] + "/" + _total[idx] + " 节", pBarX, pBarY - 17.0f, pBarW, 14.0f, "Droid Sans Fallback", 9.8f, deep, HorizontalAlignment.Right);
                dc.FillRoundedRect(pBarX, pBarY, pBarW, 5.5f, 2.75f, 2.75f, ParseUtil.ParseColor("#FFE5DED1"));
                if (_passed[idx] > 0)
                {
                    dc.FillRoundedRect(pBarX, pBarY, Math.Maxf(6.0f, pBarW * frac), 5.5f, 2.75f, 2.75f, col);
                }
            }
        }

        // Silk ribbon bookmark hanging from top-right edge for last-read book
        if (_hasBookmark[idx] && !isLocked && w > 80.0f)
        {
            float rx = x + w - 34.0f;
            float ry = by - 2.0f;
            dc.DrawPath("M 0 0 L 100 0 L 100 100 L 50 76 L 0 100 Z", rx, ry, 16.0f, 34.0f,
                isGold ? ParseUtil.ParseColor("#FFB63B32") : ParseUtil.ParseColor("#FFCA4A3E"),
                ParseUtil.ParseColor("#886E221A"), 0.9f);
        }

        // Soft translucent frost veil on locked G9 planned books
        if (isLocked && alphaScale > 0.5f)
        {
            dc.FillRoundedRect(x, by, w, h, 9.0f, 9.0f, ParseUtil.ParseColor("#42F6F2E9"));
        }
    }

    private void DrawShelfBackgroundAndLedge(DrawingContext dc, float w, float h)
    {
        // Warm paper background + editorial grid + subtle radial blooms
        dc.FillRect(0.0f, 0.0f, w, h, ParseUtil.ParseColor("#FFF6F2E9"));
        dc.FillRect(0.0f, 0.0f, w, h, _bgWarmGlow);
        dc.FillRect(0.0f, 0.0f, w, h, _bgCoolGlow);

        uint grid = ParseUtil.ParseColor("#FFECE6D9");
        float gx = 48.0f;
        while (gx < w) { dc.DrawLine(gx, 0.0f, gx, h, grid, 0.65f); gx = gx + 48.0f; }
        float gy = 48.0f;
        while (gy < h) { dc.DrawLine(0.0f, gy, w, gy, grid, 0.65f); gy = gy + 48.0f; }

        if (BookCount <= 0) { return; }

        // Subtle editorial subject header above the shelf
        float topY = _by[0] - 110.0f;
        if (topY < 18.0f) { topY = 18.0f; }
        DrawTextMid(dc, SubjectTitle + "课本架", 60.0f, topY, w - 120.0f, 32.0f, "Droid Sans Fallback", 24.0f, ParseUtil.ParseColor("#FF1F252B"), HorizontalAlignment.Center);
        DrawTextMid(dc, EditionBadge + " · 点击任意课本翻开双页目录与互动工作台", 60.0f, topY + 32.0f, w - 120.0f, 20.0f, "Droid Sans Fallback", 12.5f, ParseUtil.ParseColor("#FF68707A"), HorizontalAlignment.Center);

        // Group headers above contiguous grade/topic clusters
        int i = 0;
        while (i < BookCount)
        {
            int gStart = i;
            int gKind = _groupKind[i];
            while (i + 1 < BookCount && _groupKind[i + 1] == gKind) { i = i + 1; }
            float gx0 = _bx[gStart];
            float gx1 = _bx[i] + _bw[i] + 7.0f;
            float gyHdr = _by[gStart] - 32.0f;
            uint gCol = gKind == 2 ? ParseUtil.ParseColor("#FF8B5812") : (gKind == 1 ? ParseUtil.ParseColor("#FF52606C") : ParseUtil.ParseColor("#FF157A8E"));
            DrawTextMid(dc, _groupLabel[gStart], gx0, gyHdr, gx1 - gx0, 18.0f, "Droid Sans Fallback", 12.0f, gCol, HorizontalAlignment.Left);
            dc.DrawLine(gx0, gyHdr + 21.0f, gx1, gyHdr + 21.0f, gKind == 2 ? ParseUtil.ParseColor("#77C99B42") : ParseUtil.ParseColor("#55C8C0B0"), 1.2f);
            i = i + 1;
        }

        // Tactile warm-linen wooden shelf ledge underneath all books (suppressed while book is open)
        if (AnimState == 0)
        {
            float ledgeX = _bx[0] - 38.0f;
            float ledgeW = (_bx[BookCount - 1] + _bw[BookCount - 1] + 44.0f) - ledgeX;
            float ledgeY = _by[0] + _bh[0] + 6.0f;
            dc.FillRoundedRect(ledgeX + 2.0f, ledgeY + 12.0f, ledgeW, 12.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#182A2218"));
            dc.FillRoundedRect(ledgeX, ledgeY, ledgeW, 13.0f, 4.0f, 4.0f, _shelfLedgeGrad);
            dc.DrawLine(ledgeX + 6.0f, ledgeY + 1.0f, ledgeX + ledgeW - 6.0f, ledgeY + 1.0f, ParseUtil.ParseColor("#88FFFFFF"), 1.0f);
        }

        // Draw closed books on shelf (skip active book if opening/closing/open)
        i = 0;
        while (i < BookCount)
        {
            if (i != ActiveBookIndex || AnimState == 0)
            {
                DrawClosedBook(dc, i, _bx[i], _by[i], _bw[i], _bh[i], _hoverAmt[i] * 9.0f, false, 1.0f);
            }
            i = i + 1;
        }
    }

    private void DrawOpenBookFrame(DrawingContext dc, int idx, float ox, float oy, float ow, float oh)
    {
        bool isGold = _isZhongkao[idx];
        int accent = _accentKind[idx];
        uint coverCol = isGold ? ParseUtil.ParseColor("#FFB87A1E") : AccentDeep(accent);
        float spineX = ox + ow * 0.5f;

        // Deep warm ambient desk shadow
        dc.FillRoundedRect(ox + 4.0f, oy + 14.0f, ow, oh, 14.0f, 14.0f, ParseUtil.ParseColor("#2E231C14"));
        dc.FillRoundedRect(ox + 1.0f, oy + 6.0f, ow, oh, 14.0f, 14.0f, ParseUtil.ParseColor("#1C231C14"));

        // Hardcover outer binding boards
        dc.FillRoundedRect(ox, oy, ow, oh, 12.0f, 12.0f, coverCol);
        dc.StrokeRoundedRect(ox, oy, ow, oh, 12.0f, 12.0f, ParseUtil.ParseColor("#55FFFFFF"), 1.0f);

        // Left & right stacked paper edges
        float pPadX = 14.0f;
        float pPadY = 12.0f;
        float px = ox + pPadX;
        float py = oy + pPadY;
        float pw = ow - pPadX * 2.0f;
        float ph = oh - pPadY * 2.0f;

        dc.FillRoundedRect(px - 4.0f, py + 2.0f, 10.0f, ph - 2.0f, 4.0f, 4.0f, _pageEdgeL);
        dc.FillRoundedRect(px + pw - 6.0f, py + 2.0f, 10.0f, ph - 2.0f, 4.0f, 4.0f, _pageEdgeR);

        // Crisp twin warm-paper pages
        dc.FillRoundedRect(px, py, pw, ph, 6.0f, 6.0f, ParseUtil.ParseColor("#FFFEFDFB"));
        dc.StrokeRoundedRect(px, py, pw, ph, 6.0f, 6.0f, ParseUtil.ParseColor("#FFDED7C8"), 1.0f);

        // Soft paper gutter shadow down center spine
        dc.FillRect(spineX - 24.0f, py + 1.0f, 24.0f, ph - 2.0f, _gutterLeft);
        dc.FillRect(spineX, py + 1.0f, 24.0f, ph - 2.0f, _gutterRight);
        dc.DrawLine(spineX, py, spineX, py + ph, ParseUtil.ParseColor("#3A2A2218"), 1.2f);

        // Subtle silk ribbon tail peeking at top of spine
        dc.DrawPath("M 0 0 L 100 0 L 100 100 L 50 72 L 0 100 Z", spineX - 7.0f, oy - 3.0f, 14.0f, 26.0f,
            isGold ? ParseUtil.ParseColor("#FFB63B32") : ParseUtil.ParseColor("#FFCA4A3E"),
            ParseUtil.ParseColor("#776E221A"), 0.8f);

        // Decorative page bottom edge rule
        dc.DrawLine(px + 28.0f, py + ph - 14.0f, spineX - 28.0f, py + ph - 14.0f, ParseUtil.ParseColor("#44C8C0B0"), 0.8f);
        dc.DrawLine(spineX + 28.0f, py + ph - 14.0f, px + pw - 28.0f, py + ph - 14.0f, ParseUtil.ParseColor("#44C8C0B0"), 0.8f);

        // Subtle page-sweep flash shadow when flipping books or switching chapters
        if (_pageFlash > 0.005f)
        {
            float fx = spineX + (1.0f - _pageFlash) * (pw * 0.45f);
            float fw = 36.0f + _pageFlash * 60.0f;
            int a = (int)(_pageFlash * 52.0f);
            if (a > 0)
            {
                uint flashCol = ColorWithAlpha(a, "2A2218");
                dc.FillRect(fx, py + 1.0f, Math.Minf(fw, px + pw - fx), ph - 2.0f, flashCol);
            }
        }
    }

    private void DrawOpeningClosingAnim(DrawingContext dc, float w, float h)
    {
        int idx = ActiveBookIndex;
        if (idx < 0 || idx >= BookCount) { return; }

        float t = Math.Clampf(_animT, 0.0f, 1.0f);
        float dim = EaseOutCubic(t);
        int scrimA = (int)(dim * 88.0f);
        dc.FillRect(0.0f, 0.0f, w, h, ColorWithAlpha(scrimA, "2A241C"));

        float spineX = OpenBookX + OpenBookWidth * 0.5f;
        float halfW = OpenBookWidth * 0.5f;
        float sx = _bx[idx];
        float sy = _by[idx];
        float sw = _bw[idx];
        float sh = _bh[idx];

        // Phase 1 (0.00..0.44): lift & travel closed book to center right-half target
        float moveP = EaseInOutCubic(Math.Clampf(t / 0.44f, 0.0f, 1.0f));
        float cx = sx + (spineX - sx) * moveP;
        float cy = sy + (OpenBookY - sy) * moveP;
        float cw = sw + (halfW - sw) * moveP;
        float ch = sh + (OpenBookHeight - sh) * moveP;

        // Phase 2 (0.28..1.00): 2.5D cover rotation around spineX
        float flipP = EaseOutCubic(Math.Clampf((t - 0.28f) / 0.72f, 0.0f, 1.0f));
        float theta = 3.1415926f * flipP;
        float c = Math.Cosf(theta);
        float s = Math.Sinf(theta);

        bool isGold = _isZhongkao[idx];
        uint coverCol = isGold ? ParseUtil.ParseColor("#FFB87A1E") : AccentDeep(_accentKind[idx]);

        if (flipP > 0.001f)
        {
            // Exposed right half open page underneath rotating cover
            dc.FillRoundedRect(spineX + 2.0f, OpenBookY + 12.0f, halfW, OpenBookHeight, 12.0f, 12.0f, ParseUtil.ParseColor("#2A231C14"));
            dc.FillRoundedRect(spineX, OpenBookY, halfW, OpenBookHeight, 10.0f, 10.0f, coverCol);
            dc.FillRoundedRect(spineX, OpenBookY + 12.0f, halfW - 14.0f, OpenBookHeight - 24.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FFFEFDFB"));
            dc.FillRect(spineX, OpenBookY + 13.0f, 22.0f, OpenBookHeight - 26.0f, _gutterRight);
            // Dynamic shadow cast by lifting front cover onto right page
            int shA = (int)(s * 54.0f);
            if (shA > 0)
            {
                dc.FillRect(spineX, OpenBookY + 12.0f, Math.Maxf(18.0f, halfW * s * 0.42f), OpenBookHeight - 24.0f, ColorWithAlpha(shA, "221B12"));
            }
        }

        if (c >= 0.0f)
        {
            // Front cover rotating away from reader (hinged at spineX)
            float fw = Math.Maxf(2.0f, cw * c);
            float liftY = -12.0f * s;
            DrawClosedBook(dc, idx, cx, cy + liftY, fw, ch, 0.0f, true, 1.0f);
        }
        else
        {
            // Flipped left page settling leftward from spineX
            float lw = Math.Maxf(2.0f, halfW * (-c));
            float lx = spineX - lw;
            float liftY = -10.0f * s;
            dc.FillRoundedRect(lx + 2.0f, OpenBookY + 10.0f + liftY, lw, OpenBookHeight, 10.0f, 10.0f, ParseUtil.ParseColor("#26231C14"));
            dc.FillRoundedRect(lx, OpenBookY + liftY, lw, OpenBookHeight, 10.0f, 10.0f, coverCol);
            if (lw > 18.0f)
            {
                dc.FillRoundedRect(lx + 14.0f, OpenBookY + 12.0f + liftY, lw - 14.0f, OpenBookHeight - 24.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FFFEFDFB"));
                float gw = Math.Minf(24.0f, lw - 14.0f);
                dc.FillRect(spineX - gw, OpenBookY + 13.0f + liftY, gw, OpenBookHeight - 26.0f, _gutterLeft);
            }
            dc.DrawLine(spineX, OpenBookY + 12.0f, spineX, OpenBookY + OpenBookHeight - 12.0f, ParseUtil.ParseColor("#3A2A2218"), 1.2f);
        }
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth;
        float h = this.ActualHeight;
        if (w < 200.0f || h < 200.0f) { return; }
        _lastW = w; _lastH = h;
        ComputeOpenRect(w, h);
        ComputeShelfLayout(w, h);

        DrawShelfBackgroundAndLedge(dc, w, h);

        if (AnimState == 1 || AnimState == 3)
        {
            DrawOpeningClosingAnim(dc, w, h);
            return;
        }
        if (AnimState == 2 || AnimState == 4)
        {
            if (ActiveBookIndex >= 0 && ActiveBookIndex < BookCount)
            {
                dc.FillRect(0.0f, 0.0f, w, h, ParseUtil.ParseColor("#582A241C"));
                DrawOpenBookFrame(dc, ActiveBookIndex, OpenBookX, OpenBookY, OpenBookWidth, OpenBookHeight);
            }
        }
    }
}
