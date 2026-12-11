module EnjoyClass.Ch3Optics;

import Aero.Native;
import Aero.UI;
import Aero.Physics.Kit;
import RealScript.Math;

// Interactive 2D Optical Bench with draggable candle (object u), draggable screen,
// 21-ray aperture bundle + 3 principal rays, half-lens black paper blocker, and virtual image extension.
public class OpticalBenchCanvas : CustomDrawElement
{
    public float FocalCm { get; set; } = 10.0f;
    public float ObjectDistCm { get; set; } = 24.0f;
    public float ScreenDistCm { get; set; } = 17.1f;
    public bool BlockUpperHalf { get; set; } = false;
    public Action<float> OnCandleDragged;
    public Action<float> OnScreenDragged;

    private int _dragTarget = 0; // 0=none, 1=candle, 2=screen
    private uint _colRaySoft = 0u;
    private uint _colRayBlocked = 0u;
    private uint _colRayPrincipal = 0u;
    private uint _colRayVirtual = 0u;
    private uint _colLensFill = 0u;
    private uint _colLensStroke = 0u;
    private uint _colFlameOuter = 0u;
    private uint _colFlameInner = 0u;
    private uint _colBlocker = 0u;
    private uint _colScreenCard = 0u;

    public OpticalBenchCanvas() : base()
    {
        this.Focusable = true;
        _colRaySoft = ParseUtil.ParseColor("#38EA580C");
        _colRayBlocked = ParseUtil.ParseColor("#4494A3B8");
        _colRayPrincipal = ParseUtil.ParseColor("#FFEA580C");
        _colRayVirtual = ParseUtil.ParseColor("#CC0D9488");
        _colLensFill = ParseUtil.ParseColor("#3338BDF8");
        _colLensStroke = ParseUtil.ParseColor("#FF0284C7");
        _colFlameOuter = ParseUtil.ParseColor("#FFEA580C");
        _colFlameInner = ParseUtil.ParseColor("#FFFACC15");
        _colBlocker = ParseUtil.ParseColor("#E80F172A");
        _colScreenCard = ParseUtil.ParseColor("#FF334155");
    }

    public override string GetTypeName()
    {
        return "OpticalBenchCanvas";
    }

    public void SetOpticsState(float fCm, float uCm, float screenCm, bool blockUpper)
    {
        FocalCm = fCm;
        ObjectDistCm = uCm;
        ScreenDistCm = screenCm;
        BlockUpperHalf = blockUpper;
        InvalidateDraw();
    }

    private float GetScalePxPerCm(float w)
    {
        // Optical bench spans -42 cm .. +42 cm around lens at x=0
        float usable = w - 64.0f;
        if (usable < 200.0f) { usable = 200.0f; }
        return usable / 84.0f;
    }

    private void HandlePointer(float localX, bool isDown)
    {
        float w = this.ActualWidth > 200.0f ? this.ActualWidth : 820.0f;
        float lensX = w * 0.5f;
        float pxPerCm = GetScalePxPerCm(w);
        float cmX = (localX - lensX) / pxPerCm;

        if (isDown)
        {
            float distCandle = Math.Absf(cmX - (-ObjectDistCm));
            float distScreen = Math.Absf(cmX - ScreenDistCm);
            if (cmX <= 0.0f || distCandle <= distScreen)
            {
                _dragTarget = 1;
            }
            else
            {
                _dragTarget = 2;
            }
        }

        if (_dragTarget == 1)
        {
            float newU = Math.Clampf(-cmX, 4.0f, 38.0f);
            ObjectDistCm = newU;
            InvalidateDraw();
            var cb = this.OnCandleDragged;
            if (cb != null) { cb(ObjectDistCm); }
        }
        else if (_dragTarget == 2)
        {
            float newS = Math.Clampf(cmX, 5.0f, 39.0f);
            ScreenDistCm = newS;
            InvalidateDraw();
            var cb = this.OnScreenDragged;
            if (cb != null) { cb(ScreenDistCm); }
        }
    }

    public override void OnMouseLeftButtonDown(MouseButtonEventArgs e)
    {
        this.Focus();
        HandlePointer(e.X - this.LayoutX, true);
        e.Handled = true;
    }

    public override void OnMouseMove(MouseEventArgs e)
    {
        if (_dragTarget == 0) { return; }
        HandlePointer(e.X - this.LayoutX, false);
        e.Handled = true;
    }

    public override void OnMouseLeftButtonUp(MouseButtonEventArgs e)
    {
        _dragTarget = 0;
        e.Handled = true;
    }

    private void DrawDashedLine(DrawingContext dc, float x1, float y1, float x2, float y2, uint col, float width)
    {
        float dx = x2 - x1;
        float dy = y2 - y1;
        float dist = Math.Sqrtf(dx * dx + dy * dy);
        if (dist < 2.0f) { return; }
        int segs = (int)(dist / 10.0f);
        if (segs < 2) { segs = 2; }
        if (segs > 36) { segs = 36; }
        int i = 0;
        while (i < segs)
        {
            float t0 = (float)i / (float)segs;
            float t1 = ((float)i + 0.55f) / (float)segs;
            if (t1 > 1.0f) { t1 = 1.0f; }
            dc.DrawLine(x1 + dx * t0, y1 + dy * t0, x1 + dx * t1, y1 + dy * t1, col, width);
            i = i + 1;
        }
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth > 200.0f ? this.ActualWidth : 820.0f;
        float h = this.ActualHeight > 140.0f ? this.ActualHeight : 360.0f;
        float lensX = w * 0.5f;
        float axisY = h * 0.54f;
        float pxPerCm = GetScalePxPerCm(w);
        float lensHalfH = Math.Clampf(h * 0.34f, 68.0f, 128.0f);
        float candleH = Math.Clampf(h * 0.16f, 34.0f, 56.0f);

        // Card container
        dc.FillRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, PhysicsThemeTokens.CardSurface());
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, PhysicsThemeTokens.GridLine(), 1.0f);
        dc.DrawText("光具座动态光路追踪（直接左右拖动左侧蜡烛或右侧光屏，实时观察 21 条光束汇聚与遮挡效应）", 14.0f, 10.0f, w - 28.0f, 20.0f, "Droid Sans Fallback", 12.0f, PhysicsThemeTokens.AxisInk());

        // Principal optical axis
        dc.DrawLine(24.0f, axisY, w - 24.0f, axisY, PhysicsThemeTokens.AxisInk(), 1.5f);

        // Scale ruler at bottom
        float railY = h - 34.0f;
        dc.DrawLine(24.0f, railY, w - 24.0f, railY, PhysicsThemeTokens.GridLine(), 2.0f);
        int cm = -40;
        while (cm <= 40)
        {
            float tx = lensX + cm * pxPerCm;
            dc.DrawLine(tx, railY - 5.0f, tx, railY + 6.0f, PhysicsThemeTokens.AxisInk(), 1.2f);
            string lbl = ("" + (cm + 50)) + "cm";
            dc.DrawText(lbl, tx - 14.0f, railY + 8.0f, 34.0f, 15.0f, "Droid Sans Fallback", 10.0f, PhysicsThemeTokens.AxisInk());
            cm = cm + 10;
        }

        // Focal points F & 2F markers
        float fPx = FocalCm * pxPerCm;
        float[] marks = new float[0];
        marks.Push(-2.0f * fPx);
        marks.Push(-fPx);
        marks.Push(fPx);
        marks.Push(2.0f * fPx);
        int mi = 0;
        while (mi < 4)
        {
            float mx = lensX + marks[mi];
            dc.FillEllipse(mx, axisY, 4.0f, 4.0f, PhysicsThemeTokens.TealSecondary());
            string mLabel = (mi == 0 || mi == 3) ? "2F" : "F";
            dc.DrawText(mLabel, mx - 8.0f, axisY + 8.0f, 22.0f, 16.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.TealSecondary());
            mi = mi + 1;
        }

        // Object (candle) & image math: 1/u + 1/v = 1/f => v = u*f / (u - f)
        float objX = lensX - ObjectDistCm * pxPerCm;
        float tipY = axisY - candleH;
        float denom = ObjectDistCm - FocalCm;
        bool isAtFocus = Math.Absf(denom) < 0.25f;
        bool isReal = denom > 0.25f;
        float imgDistCm = isAtFocus ? 999.0f : (ObjectDistCm * FocalCm) / denom;
        float mag = isAtFocus ? 0.0f : (-imgDistCm / ObjectDistCm);
        float imgX = lensX + imgDistCm * pxPerCm;
        float imgTipY = axisY - candleH * mag;

        // 21-ray aperture bundle from candle tip through convex lens
        float screenX = lensX + ScreenDistCm * pxPerCm;
        int rayIdx = 0;
        int totalRays = 21;
        while (rayIdx < totalRays)
        {
            float frac = -0.88f + (1.76f * (float)rayIdx) / (float)(totalRays - 1);
            float hitY = axisY + frac * lensHalfH;
            bool isBlocked = BlockUpperHalf && (hitY < axisY);
            bool isPrincipal = (rayIdx == 10);

            if (isBlocked)
            {
                // Stopped at upper-half black paper blocker
                dc.DrawLine(objX, tipY, lensX - 6.0f, hitY, _colRayBlocked, 1.0f);
            }
            else
            {
                uint rCol = isPrincipal ? _colRayPrincipal : _colRaySoft;
                float rW = isPrincipal ? 2.0f : 1.15f;
                dc.DrawLine(objX, tipY, lensX, hitY, rCol, rW);

                if (isAtFocus)
                {
                    // Refracted parallel rays (slope = (axisY - tipY) / fPx = candleH / fPx)
                    float slope = candleH / fPx;
                    float endX = w - 26.0f;
                    float endY = hitY + slope * (endX - lensX);
                    dc.DrawLine(lensX, hitY, endX, endY, rCol, rW);
                }
                else if (isReal)
                {
                    // Refracted rays converge to real image point (imgX, imgTipY), clipped at screen or right edge
                    float targetX = screenX;
                    if (targetX < lensX + 12.0f) { targetX = lensX + 12.0f; }
                    float tScale = (targetX - lensX) / (imgX - lensX);
                    float endY = hitY + (imgTipY - hitY) * tScale;
                    dc.DrawLine(lensX, hitY, targetX, endY, rCol, rW);
                }
                else
                {
                    // Virtual image (u < f): diverging rays to right, dashed backward extension to virtual tip
                    float endX = w - 26.0f;
                    float slope = (hitY - imgTipY) / (lensX - imgX);
                    float endY = hitY + slope * (endX - lensX);
                    dc.DrawLine(lensX, hitY, endX, endY, rCol, rW);
                    if (rayIdx == 2 || rayIdx == 10 || rayIdx == 18)
                    {
                        DrawDashedLine(dc, lensX, hitY, imgX, imgTipY, _colRayVirtual, 1.3f);
                    }
                }
            }
            rayIdx = rayIdx + 1;
        }

        // Principal Ray #1 (parallel to axis -> through right F) if not blocked
        bool topBlocked = BlockUpperHalf && (tipY < axisY);
        if (!topBlocked)
        {
            dc.DrawLine(objX, tipY, lensX, tipY, _colRayPrincipal, 2.0f);
            if (isReal)
            {
                float tScale = (screenX - lensX) / (imgX - lensX);
                float endY = tipY + (imgTipY - tipY) * tScale;
                dc.DrawLine(lensX, tipY, screenX, endY, _colRayPrincipal, 2.0f);
            }
            else if (!isAtFocus)
            {
                float endX = w - 26.0f;
                float slope = (axisY - tipY) / fPx;
                dc.DrawLine(lensX, tipY, endX, tipY + slope * (endX - lensX), _colRayPrincipal, 2.0f);
                DrawDashedLine(dc, lensX, tipY, imgX, imgTipY, _colRayVirtual, 1.5f);
            }
        }

        // Convex lens body at center
        dc.FillEllipse(lensX, axisY, 11.0f, lensHalfH, _colLensFill);
        dc.StrokeEllipse(lensX, axisY, 11.0f, lensHalfH, _colLensStroke, 2.2f);
        dc.DrawText("凸透镜 O", lensX - 24.0f, axisY - lensHalfH - 20.0f, 64.0f, 16.0f, "Droid Sans Fallback", 11.0f, _colLensStroke);

        // Upper-half black paper blocker
        if (BlockUpperHalf)
        {
            dc.FillRoundedRect(lensX - 16.0f, axisY - lensHalfH - 4.0f, 14.0f, lensHalfH + 4.0f, 3.0f, 3.0f, _colBlocker);
            dc.DrawText("黑纸遮挡", lensX - 66.0f, axisY - lensHalfH + 6.0f, 52.0f, 16.0f, "Droid Sans Fallback", 10.0f, _colBlocker);
        }

        // Candle (object)
        dc.FillRoundedRect(objX - 6.0f, axisY - candleH + 14.0f, 12.0f, candleH - 14.0f, 3.0f, 3.0f, PhysicsThemeTokens.CobaltPrimary());
        dc.FillEllipse(objX, tipY + 7.0f, 5.5f, 9.0f, _colFlameOuter);
        dc.FillEllipse(objX, tipY + 9.0f, 2.8f, 4.5f, _colFlameInner);
        dc.DrawText("蜡烛 (拖动)", objX - 28.0f, axisY + 12.0f, 70.0f, 16.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.CobaltPrimary());

        // Real image marker at focal plane (when u > f) or Virtual image (when u < f)
        if (isReal && imgX > lensX + 10.0f && imgX < w - 20.0f)
        {
            float ih = Math.Clampf(Math.Absf(imgTipY - axisY), 10.0f, lensHalfH * 1.1f);
            dc.DrawLine(imgX, axisY, imgX, axisY + ih, PhysicsThemeTokens.AmberAccent(), 3.0f);
            dc.FillEllipse(imgX, axisY + ih, 4.5f, 4.5f, _colFlameOuter);
        }
        else if (!isAtFocus && !isReal && imgX > 20.0f && imgX < lensX - 8.0f)
        {
            float vh = Math.Clampf(axisY - imgTipY, 16.0f, lensHalfH * 1.15f);
            DrawDashedLine(dc, imgX, axisY, imgX, axisY - vh, PhysicsThemeTokens.TealSecondary(), 2.5f);
            dc.StrokeEllipse(imgX, axisY - vh + 6.0f, 6.0f, 9.0f, PhysicsThemeTokens.TealSecondary(), 1.8f);
            dc.DrawText("正立放大虚像", imgX - 34.0f, axisY - vh - 18.0f, 84.0f, 16.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.TealSecondary());
        }

        // Movable Screen on the right
        dc.FillRoundedRect(screenX - 4.0f, axisY - lensHalfH + 6.0f, 8.0f, (lensHalfH - 6.0f) * 2.0f, 3.0f, 3.0f, _colScreenCard);
        dc.DrawText("光屏 (拖动)", screenX - 28.0f, axisY + lensHalfH + 2.0f, 70.0f, 16.0f, "Droid Sans Fallback", 11.0f, _colScreenCard);
    }
}

// Live Screen Image Preview showing brightness (100% vs 50% when half-blocked) & defocus blur!
public class ScreenPreviewCanvas : CustomDrawElement
{
    public bool HasRealImage { get; set; } = true;
    public float Magnification { get; set; } = -0.71f;
    public float BlurRadiusPx { get; set; } = 0.0f;
    public bool IsHalfBlocked { get; set; } = false;

    private uint _colScreenBg = 0u;
    private uint _colFlameSharp = 0u;
    private uint _colFlameDim = 0u;
    private uint _colBodySharp = 0u;
    private uint _colBodyDim = 0u;
    private uint _colBlurHalo = 0u;

    public ScreenPreviewCanvas() : base()
    {
        _colScreenBg = ParseUtil.ParseColor("#FF0F172A");
        _colFlameSharp = ParseUtil.ParseColor("#FFF97316");
        _colFlameDim = ParseUtil.ParseColor("#80F97316");
        _colBodySharp = ParseUtil.ParseColor("#FF60A5FA");
        _colBodyDim = ParseUtil.ParseColor("#8060A5FA");
        _colBlurHalo = ParseUtil.ParseColor("#30F97316");
    }

    public override string GetTypeName()
    {
        return "ScreenPreviewCanvas";
    }

    public void SetPreview(bool hasReal, float mag, float blurPx, bool halfBlocked)
    {
        HasRealImage = hasReal;
        Magnification = mag;
        BlurRadiusPx = blurPx;
        IsHalfBlocked = halfBlocked;
        InvalidateDraw();
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth > 120.0f ? this.ActualWidth : 250.0f;
        float h = this.ActualHeight > 100.0f ? this.ActualHeight : 170.0f;

        dc.FillRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, _colScreenBg);
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, PhysicsThemeTokens.GridLine(), 1.0f);

        string header = IsHalfBlocked ? "光屏实景（像完整 | 亮度 50%）" : "光屏实景（亮度 100%）";
        dc.DrawText(header, 12.0f, 8.0f, w - 24.0f, 18.0f, "Droid Sans Fallback", 11.0f, ParseUtil.ParseColor("#FF94A3B8"));

        float cx = w * 0.5f;
        float cy = h * 0.54f;

        if (!HasRealImage)
        {
            dc.DrawText("光屏无实像", cx - 34.0f, cy - 12.0f, 90.0f, 18.0f, "Droid Sans Fallback", 13.0f, ParseUtil.ParseColor("#FF38BDF8"));
            dc.DrawText("请从光屏侧透过透镜看虚像", cx - 78.0f, cy + 12.0f, 170.0f, 16.0f, "Droid Sans Fallback", 11.0f, ParseUtil.ParseColor("#FF94A3B8"));
            return;
        }

        // Inverted real candle image on screen (scaled by |mag|, softened by defocus blur)
        float scale = Math.Clampf(Math.Absf(Magnification), 0.35f, 2.0f);
        float bodyH = 26.0f * scale;
        float bodyW = 8.0f * scale;
        float flameR = 6.0f * scale;
        float blur = Math.Clampf(BlurRadiusPx, 0.0f, 26.0f);

        // Defocus circle-of-confusion halos
        if (blur > 1.5f)
        {
            dc.FillEllipse(cx, cy + bodyH * 0.5f, flameR + blur, flameR + blur * 1.15f, _colBlurHalo);
            dc.FillEllipse(cx, cy + bodyH * 0.5f, flameR + blur * 0.55f, flameR + blur * 0.65f, _colBlurHalo);
        }

        uint bCol = IsHalfBlocked ? _colBodyDim : _colBodySharp;
        uint fCol = IsHalfBlocked ? _colFlameDim : _colFlameSharp;

        // Inverted candle: body above flame pointing downward
        dc.FillRoundedRect(cx - (bodyW + blur * 0.35f) * 0.5f, cy - bodyH * 0.45f, bodyW + blur * 0.35f, bodyH, 3.0f, 3.0f, bCol);
        dc.FillEllipse(cx, cy + bodyH * 0.58f, flameR + blur * 0.35f, flameR * 1.45f + blur * 0.35f, fCol);

        string sharpTxt = blur < 2.0f ? "清晰对焦" : "离焦模糊（拖动光屏对焦）";
        dc.DrawText(sharpTxt, 12.0f, h - 22.0f, w - 24.0f, 16.0f, "Droid Sans Fallback", 11.0f, ParseUtil.ParseColor("#FFE2E8F0"));
    }
}

[Observable]
public partial class MainWindow : Window
{
    public string TelemetryReadout { get; set; } = "f = 10.0 cm | u = 24.0 cm | v = 17.1 cm";
    public string BlockButtonLabel { get; set; } = "遮挡上半透镜";
    public string ImageRegimeText { get; set; } = "成像性质：倒立、缩小、实像（照相机原理）";
    public string ImageDetailText { get; set; } = "当前物距 u > 2f，像距 f < v < 2f。拖动光屏至 v = 17.1 cm 可获得最锐利烛焰像。";
    public string MisconceptionBadge { get; set; } = "标签：M_LENS_HALF_BLOCK | 状态：UNSEEN";
    public string TutorMessage { get; set; } = "先完成上方盲猜预测，再点击「遮挡上半透镜」或拖动蜡烛跨越 2f / f 观察光束汇聚变化。";
    public string SnapshotPreview { get; set; } = "{\"chapter\":3,\"u_cm\":24.0,\"v_cm\":17.1,\"f_cm\":10.0,\"blocked\":false}";

    private float _fCm = 10.0f;
    private float _uCm = 24.0f;
    private float _screenCm = 17.1f;
    private bool _blockUpper = false;
    private int _tagStatus = 0; // 0=UNSEEN, 1=ACTIVE, 2=RESOLVED
    private int _socraticTier = 1;

    public MainWindow()
    {
        this.InitializeComponent();
        this.DataContext = this;
        WireEvents();
        SyncOptics(true);
    }

    private void WireEvents()
    {
        if (this.BenchCanvas != null)
        {
            this.BenchCanvas.OnCandleDragged = (float newU) => {
                _uCm = newU;
                SyncOptics(false);
            };
            this.BenchCanvas.OnScreenDragged = (float newScreen) => {
                _screenCm = newScreen;
                SyncOptics(false);
            };
        }

        if (this.BtnPresetFar != null) { this.BtnPresetFar.Click += (object s, RoutedEventArgs e) => { _uCm = 26.0f; SyncOptics(true); }; }
        if (this.BtnPreset2F != null) { this.BtnPreset2F.Click += (object s, RoutedEventArgs e) => { _uCm = _fCm * 2.0f; SyncOptics(true); }; }
        if (this.BtnPresetMid != null) { this.BtnPresetMid.Click += (object s, RoutedEventArgs e) => { _uCm = _fCm * 1.5f; SyncOptics(true); }; }
        if (this.BtnPresetVirtual != null) { this.BtnPresetVirtual.Click += (object s, RoutedEventArgs e) => { _uCm = _fCm * 0.65f; SyncOptics(false); }; }

        if (this.BtnToggleBlock != null)
        {
            this.BtnToggleBlock.Click += (object s, RoutedEventArgs e) => {
                _blockUpper = !_blockUpper;
                BlockButtonLabel = _blockUpper ? "撤去黑纸遮挡" : "遮挡上半透镜";
                SyncOptics(false);
            };
        }
        if (this.BtnAutoFocus != null)
        {
            this.BtnAutoFocus.Click += (object s, RoutedEventArgs e) => { SyncOptics(true); };
        }

        if (this.BtnF8 != null) { this.BtnF8.Click += (object s, RoutedEventArgs e) => { _fCm = 8.0f; SyncOptics(true); }; }
        if (this.BtnF10 != null) { this.BtnF10.Click += (object s, RoutedEventArgs e) => { _fCm = 10.0f; SyncOptics(true); }; }
        if (this.BtnF12 != null) { this.BtnF12.Click += (object s, RoutedEventArgs e) => { _fCm = 12.0f; SyncOptics(true); }; }

        if (this.BtnGuessHalf != null)
        {
            this.BtnGuessHalf.Click += (object s, RoutedEventArgs e) => {
                _tagStatus = 1;
                _socraticTier = 1;
                UpdateTutorUi();
            };
        }
        if (this.BtnGuessDimFull != null)
        {
            this.BtnGuessDimFull.Click += (object s, RoutedEventArgs e) => {
                _tagStatus = 2;
                MisconceptionBadge = "标签：M_LENS_HALF_BLOCK | 状态：RESOLVED";
                TutorMessage = "预测准确！烛焰每一点发出的光会照亮整个透镜，遮挡上半部后下半部仍能把完整光束汇聚成完整像，只是总光通量减半而变暗。";
                BindingEngine.Flush();
            };
        }
        if (this.BtnNextHint != null)
        {
            this.BtnNextHint.Click += (object s, RoutedEventArgs e) => {
                if (_tagStatus == 0) { _tagStatus = 1; }
                if (_socraticTier < 3) { _socraticTier = _socraticTier + 1; }
                UpdateTutorUi();
            };
        }
        if (this.BtnVerifyResolved != null)
        {
            this.BtnVerifyResolved.Click += (object s, RoutedEventArgs e) => {
                _tagStatus = 2;
                MisconceptionBadge = "标签：M_LENS_HALF_BLOCK | 状态：RESOLVED";
                TutorMessage = "闭环消解完成：透镜成像由物体每一点发出的多条光线共同汇聚而成，局部遮挡只减少进光量（变暗），不会切掉一半像！";
                BindingEngine.Flush();
            };
        }
    }

    private string Fmt1(float v)
    {
        bool neg = v < 0.0f;
        float av = neg ? -v : v;
        int scaled = (int)(av * 10.0f + 0.5f);
        int whole = scaled / 10;
        int frac = scaled - whole * 10;
        string s = ("" + whole) + "." + ("" + frac);
        return neg ? ("-" + s) : s;
    }

    private void SyncOptics(bool autoFocusScreen)
    {
        float denom = _uCm - _fCm;
        bool isAtFocus = Math.Absf(denom) < 0.25f;
        bool isReal = denom > 0.25f;
        float vCm = isAtFocus ? 999.0f : (_uCm * _fCm) / denom;
        float mag = isAtFocus ? 0.0f : (-vCm / _uCm);

        if (autoFocusScreen && isReal)
        {
            _screenCm = Math.Clampf(vCm, 6.0f, 39.0f);
        }

        float blurPx = 0.0f;
        if (isReal)
        {
            blurPx = Math.Absf(_screenCm - vCm) * 2.2f;
        }

        if (this.BenchCanvas != null)
        {
            this.BenchCanvas.SetOpticsState(_fCm, _uCm, _screenCm, _blockUpper);
        }
        if (this.ScreenPreview != null)
        {
            this.ScreenPreview.SetPreview(isReal, mag, blurPx, _blockUpper);
        }

        if (isAtFocus)
        {
            TelemetryReadout = "f = " + Fmt1(_fCm) + " cm | u = " + Fmt1(_uCm) + " cm | v = 无穷远";
            ImageRegimeText = "成像性质：u = f 平行光射出，不成像（探照灯原理）";
            ImageDetailText = "蜡烛位于焦点处，折射光线互相平行，无法在光屏上汇聚成像。";
        }
        else if (isReal)
        {
            TelemetryReadout = "f = " + Fmt1(_fCm) + " cm | u = " + Fmt1(_uCm) + " cm | v = " + Fmt1(vCm) + " cm";
            if (_uCm > _fCm * 2.0f + 0.4f)
            {
                ImageRegimeText = "成像性质：倒立、缩小、实像（照相机原理）";
                ImageDetailText = "u > 2f，像距在 f 与 2f 之间。当前光屏在 " + Fmt1(_screenCm) + " cm，离焦差 " + Fmt1(Math.Absf(_screenCm - vCm)) + " cm。";
            }
            else if (Math.Absf(_uCm - _fCm * 2.0f) <= 0.4f)
            {
                ImageRegimeText = "成像性质：倒立、等大、实像（测焦距临界点）";
                ImageDetailText = "u = 2f 时 v = 2f，像与物等大，这是实验测量凸透镜焦距的经典位置。";
            }
            else
            {
                ImageRegimeText = "成像性质：倒立、放大、实像（投影仪原理）";
                ImageDetailText = "f < u < 2f，像距 v > 2f。当前放大倍数 |" + Fmt1(mag) + "| 倍，试着拖动光屏对焦。";
            }
        }
        else
        {
            TelemetryReadout = "f = " + Fmt1(_fCm) + " cm | u = " + Fmt1(_uCm) + " cm | 虚像 v = " + Fmt1(vCm) + " cm";
            ImageRegimeText = "成像性质：正立、放大、虚像（放大镜原理）";
            ImageDetailText = "u < f 时折射光线发散，光屏承接不到实像；反向延长线在同侧汇聚成正立放大虚像。";
        }

        string blkStr = _blockUpper ? "true" : "false";
        string realStr = isReal ? "true" : "false";
        SnapshotPreview = "{\"chapter\":3,\"f_cm\":" + Fmt1(_fCm) + ",\"u_cm\":" + Fmt1(_uCm) + ",\"v_cm\":" + Fmt1(isAtFocus ? 0.0f : vCm) + ",\"real\":" + realStr + ",\"blocked\":" + blkStr + ",\"screen_cm\":" + Fmt1(_screenCm) + "}";
        BindingEngine.Flush();
    }

    private void UpdateTutorUi()
    {
        MisconceptionBadge = "标签：M_LENS_HALF_BLOCK | 状态：ACTIVE（第 " + ("" + _socraticTier) + " 阶）";
        if (_socraticTier == 1)
        {
            TutorMessage = "【一阶|现象定位】点击顶部「遮挡上半透镜」，观察右下角光屏实景：烛焰像少了一半吗？还是只是变暗了？";
        }
        else if (_socraticTier == 2)
        {
            TutorMessage = "【二阶|光路追踪】看左侧光具座上 21 条光束：烛焰尖端发出的光线，哪些被黑纸挡住了？穿过下半透镜的光线最后汇聚在哪里？";
        }
        else
        {
            TutorMessage = "【三阶|规律归纳】物体上任意一点都向整个透镜发射无数条光线。遮挡上半部后，下半部仍能把完整光束汇聚成完整的像，仅进光量减半。";
        }
        BindingEngine.Flush();
    }
}

public MainWindow CreateMainWindow()
{
    return new MainWindow();
}
