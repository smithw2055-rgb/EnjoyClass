module EnjoyClass.Studio;

import Aero.Native;
import Aero.UI;
import Aero.Physics.Kit;
import RealScript.Math;

// ============================================================================
// Chapter 5 Canvas: Linear Motion Track with Free-Drag & AI Highlight Support
// ============================================================================
public class StudioMotionTrackCanvas : CustomDrawElement
{
    public float PositionM { get; set; } = 5.0f;
    public float VelocityMs { get; set; } = 0.0f;
    public float MaxTrackM { get; set; } = 25.0f;
    public float CurrentTimeSec { get; set; } = 0.0f;
    public bool FreeDragEnabled { get; set; } = false;
    public bool HighlightCart { get; set; } = false;
    public float PulseAlpha { get; set; } = 0.0f;
    public Action<float> OnCartDraggedM;

    private float[] _strobePositions;
    private int _strobeCount = 0;
    private bool _isDraggingCart = false;

    public StudioMotionTrackCanvas() : base()
    {
        this.Focusable = true;
        _strobePositions = new float[0];
        int i = 0;
        while (i < 12)
        {
            _strobePositions.Push(0.0f);
            i = i + 1;
        }
    }

    public override string GetTypeName()
    {
        return "StudioMotionTrackCanvas";
    }

    public void SetState(float tSec, float posM, float velMs, float[] strobes, int strobeCount, bool freeDrag)
    {
        CurrentTimeSec = tSec;
        PositionM = posM;
        VelocityMs = velMs;
        FreeDragEnabled = freeDrag;
        if (strobeCount > 12) { strobeCount = 12; }
        if (strobeCount < 0) { strobeCount = 0; }
        _strobeCount = strobeCount;
        int i = 0;
        while (i < strobeCount)
        {
            _strobePositions[i] = strobes[i];
            i = i + 1;
        }
        InvalidateDraw();
    }

    public void SetHighlight(bool active, float pulseAlpha)
    {
        HighlightCart = active;
        PulseAlpha = pulseAlpha;
        InvalidateDraw();
    }

    private void DragCartAtLocalX(float localX)
    {
        float w = this.ActualWidth > 200.0f ? this.ActualWidth : 860.0f;
        float padX = 44.0f;
        float railW = w - padX * 2.0f;
        if (railW <= 20.0f) { return; }
        float norm = Math.Clampf((localX - padX) / railW, 0.0f, 1.0f);
        float newPosM = norm * MaxTrackM;
        PositionM = newPosM;
        InvalidateDraw();
        var cb = this.OnCartDraggedM;
        if (cb != null) { cb(newPosM); }
    }

    public override void OnMouseLeftButtonDown(MouseButtonEventArgs e)
    {
        if (!FreeDragEnabled) { return; }
        _isDraggingCart = true;
        this.Focus();
        DragCartAtLocalX(e.X - this.LayoutX);
        e.Handled = true;
    }

    public override void OnMouseMove(MouseEventArgs e)
    {
        if (!_isDraggingCart || !FreeDragEnabled) { return; }
        DragCartAtLocalX(e.X - this.LayoutX);
        e.Handled = true;
    }

    public override void OnMouseLeftButtonUp(MouseButtonEventArgs e)
    {
        _isDraggingCart = false;
        e.Handled = true;
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth > 200.0f ? this.ActualWidth : 860.0f;
        float h = this.ActualHeight > 100.0f ? this.ActualHeight : 176.0f;
        float padX = 44.0f;
        float railY = h - 46.0f;
        float railW = w - padX * 2.0f;
        if (railW <= 20.0f) { return; }

        dc.FillRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, PhysicsThemeTokens.CardSurface());
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, PhysicsThemeTokens.GridLine(), 1.0f);

        string header = FreeDragEnabled
            ? "直线运动实验轨道（自由拖拽模式已开启：直接拖动蓝色小车逆向绘制 s-t 与 v-t 折线）"
            : "直线运动实验轨道（拖动下方任意图表可双向回放时刻 | 切到「自由拖拽建图」可直接拖小车）";
        dc.DrawText(header, 16.0f, 9.0f, w - 32.0f, 18.0f, "Droid Sans Fallback", 12.0f, PhysicsThemeTokens.AxisInk());

        dc.DrawLine(padX, railY, padX + railW, railY, PhysicsThemeTokens.AxisInk(), 2.5f);
        int tick = 0;
        while (tick <= 5)
        {
            float frac = tick * 0.2f;
            float tx = padX + railW * frac;
            dc.DrawLine(tx, railY, tx, railY + 9.0f, PhysicsThemeTokens.AxisInk(), 1.5f);
            string label = ("" + (tick * 5)) + " m";
            dc.DrawText(label, tx - 16.0f, railY + 12.0f, 36.0f, 16.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.AxisInk());
            tick = tick + 1;
        }

        int si = 0;
        while (si < _strobeCount)
        {
            float sn = Math.Clampf(_strobePositions[si] / MaxTrackM, 0.0f, 1.0f);
            float sx = padX + sn * railW;
            dc.StrokeRoundedRect(sx - 18.0f, railY - 28.0f, 36.0f, 20.0f, 4.0f, 4.0f, PhysicsThemeTokens.TealSecondary(), 1.2f);
            si = si + 1;
        }

        float normPos = Math.Clampf(PositionM / MaxTrackM, 0.0f, 1.0f);
        float cartX = padX + normPos * railW;

        if (HighlightCart)
        {
            float padHalo = 6.0f + PulseAlpha * 4.0f;
            dc.FillRoundedRect(cartX - 22.0f - padHalo, railY - 34.0f - padHalo, 44.0f + padHalo * 2.0f, 26.0f + padHalo * 2.0f, 8.0f, 8.0f, PhysicsThemeTokens.PulseOrangeFill());
            dc.StrokeRoundedRect(cartX - 22.0f - padHalo, railY - 34.0f - padHalo, 44.0f + padHalo * 2.0f, 26.0f + padHalo * 2.0f, 8.0f, 8.0f, PhysicsThemeTokens.PulseOrangeStroke(), 2.0f);
        }

        dc.FillRoundedRect(cartX - 22.0f, railY - 32.0f, 44.0f, 22.0f, 5.0f, 5.0f, PhysicsThemeTokens.CobaltPrimary());
        dc.FillEllipse(cartX - 12.0f, railY - 7.0f, 5.5f, 5.5f, PhysicsThemeTokens.TelemetrySurface());
        dc.FillEllipse(cartX + 12.0f, railY - 7.0f, 5.5f, 5.5f, PhysicsThemeTokens.TelemetrySurface());

        if (VelocityMs > 0.05f)
        {
            float arrowLen = Math.Clampf(VelocityMs * 22.0f, 14.0f, 130.0f);
            float ay = railY - 43.0f;
            dc.DrawLine(cartX, ay, cartX + arrowLen, ay, PhysicsThemeTokens.AmberAccent(), 3.0f);
            dc.DrawLine(cartX + arrowLen, ay, cartX + arrowLen - 8.0f, ay - 5.0f, PhysicsThemeTokens.AmberAccent(), 2.5f);
            dc.DrawLine(cartX + arrowLen, ay, cartX + arrowLen - 8.0f, ay + 5.0f, PhysicsThemeTokens.AmberAccent(), 2.5f);
        }
    }
}

// ============================================================================
// Chapter 3 Canvas: Convex Lens Optical Bench with AI Highlight Directives
// ============================================================================
public class StudioOpticalBenchCanvas : CustomDrawElement
{
    public float FocalCm { get; set; } = 10.0f;
    public float ObjectDistCm { get; set; } = 24.0f;
    public float ScreenDistCm { get; set; } = 17.1f;
    public bool BlockUpperHalf { get; set; } = false;
    public bool RayOverlayOn { get; set; } = true;
    public string ActiveHighlightId { get; set; } = "";
    public float PulseAlpha { get; set; } = 0.0f;
    public Action<float> OnCandleDragged;
    public Action<float> OnScreenDragged;

    private int _dragTarget = 0;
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

    public StudioOpticalBenchCanvas() : base()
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
        return "StudioOpticalBenchCanvas";
    }

    public void SetOpticsState(float fCm, float uCm, float screenCm, bool blockUpper, bool rayOverlay)
    {
        FocalCm = fCm;
        ObjectDistCm = uCm;
        ScreenDistCm = screenCm;
        BlockUpperHalf = blockUpper;
        RayOverlayOn = rayOverlay;
        InvalidateDraw();
    }

    public void SetHighlight(string targetId, float pulseAlpha)
    {
        ActiveHighlightId = targetId;
        PulseAlpha = pulseAlpha;
        InvalidateDraw();
    }

    private float GetScalePxPerCm(float w)
    {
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
            _dragTarget = (cmX <= 0.0f || distCandle <= distScreen) ? 1 : 2;
        }

        if (_dragTarget == 1)
        {
            ObjectDistCm = Math.Clampf(-cmX, 4.0f, 38.0f);
            InvalidateDraw();
            var cb = this.OnCandleDragged;
            if (cb != null) { cb(ObjectDistCm); }
        }
        else if (_dragTarget == 2)
        {
            ScreenDistCm = Math.Clampf(cmX, 5.0f, 39.0f);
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

        dc.FillRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, PhysicsThemeTokens.CardSurface());
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, PhysicsThemeTokens.GridLine(), 1.0f);
        dc.DrawText("光具座动态光路追踪（拖动左侧蜡烛或右侧光屏，实时观察光束汇聚与遮挡效应）", 14.0f, 10.0f, w - 28.0f, 20.0f, "Droid Sans Fallback", 12.0f, PhysicsThemeTokens.AxisInk());

        dc.DrawLine(24.0f, axisY, w - 24.0f, axisY, PhysicsThemeTokens.AxisInk(), 1.5f);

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

        float objX = lensX - ObjectDistCm * pxPerCm;
        float tipY = axisY - candleH;
        float denom = ObjectDistCm - FocalCm;
        bool isAtFocus = Math.Absf(denom) < 0.25f;
        bool isReal = denom > 0.25f;
        float imgDistCm = isAtFocus ? 999.0f : (ObjectDistCm * FocalCm) / denom;
        float mag = isAtFocus ? 0.0f : (-imgDistCm / ObjectDistCm);
        float imgX = lensX + imgDistCm * pxPerCm;
        float imgTipY = axisY - candleH * mag;
        float screenX = lensX + ScreenDistCm * pxPerCm;

        bool hiLowerRays = (ActiveHighlightId == "lens_lower_rays");
        bool hiDiverging = (ActiveHighlightId == "lens_diverging_rays");
        bool hiMask = (ActiveHighlightId == "black_paper_mask");

        if (RayOverlayOn)
        {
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
                    dc.DrawLine(objX, tipY, lensX - 6.0f, hitY, _colRayBlocked, 1.0f);
                }
                else
                {
                    bool emphasizeLower = hiLowerRays && (hitY >= axisY);
                    uint rCol = (isPrincipal || emphasizeLower || hiDiverging) ? _colRayPrincipal : _colRaySoft;
                    float rW = isPrincipal ? 2.2f : ((emphasizeLower || hiDiverging) ? 1.8f : 1.15f);
                    dc.DrawLine(objX, tipY, lensX, hitY, rCol, rW);

                    if (isAtFocus)
                    {
                        float slope = candleH / fPx;
                        float endX = w - 26.0f;
                        dc.DrawLine(lensX, hitY, endX, hitY + slope * (endX - lensX), rCol, rW);
                    }
                    else if (isReal)
                    {
                        float targetX = screenX < lensX + 12.0f ? (lensX + 12.0f) : screenX;
                        float tScale = (targetX - lensX) / (imgX - lensX);
                        dc.DrawLine(lensX, hitY, targetX, hitY + (imgTipY - hitY) * tScale, rCol, rW);
                    }
                    else
                    {
                        float endX = w - 26.0f;
                        float slope = (hitY - imgTipY) / (lensX - imgX);
                        dc.DrawLine(lensX, hitY, endX, hitY + slope * (endX - lensX), rCol, rW);
                        if (rayIdx == 2 || rayIdx == 10 || rayIdx == 18)
                        {
                            DrawDashedLine(dc, lensX, hitY, imgX, imgTipY, _colRayVirtual, 1.4f);
                        }
                    }
                }
                rayIdx = rayIdx + 1;
            }
        }

        dc.FillEllipse(lensX, axisY, 11.0f, lensHalfH, _colLensFill);
        dc.StrokeEllipse(lensX, axisY, 11.0f, lensHalfH, _colLensStroke, 2.2f);
        dc.DrawText("凸透镜 O", lensX - 24.0f, axisY - lensHalfH - 20.0f, 64.0f, 16.0f, "Droid Sans Fallback", 11.0f, _colLensStroke);

        if (BlockUpperHalf)
        {
            dc.FillRoundedRect(lensX - 16.0f, axisY - lensHalfH - 4.0f, 14.0f, lensHalfH + 4.0f, 3.0f, 3.0f, _colBlocker);
            if (hiMask)
            {
                dc.StrokeRoundedRect(lensX - 20.0f, axisY - lensHalfH - 8.0f, 22.0f, lensHalfH + 12.0f, 5.0f, 5.0f, PhysicsThemeTokens.PulseBlueStroke(), 2.2f);
            }
            dc.DrawText("黑纸遮挡", lensX - 66.0f, axisY - lensHalfH + 6.0f, 52.0f, 16.0f, "Droid Sans Fallback", 10.0f, _colBlocker);
        }

        dc.FillRoundedRect(objX - 6.0f, axisY - candleH + 14.0f, 12.0f, candleH - 14.0f, 3.0f, 3.0f, PhysicsThemeTokens.CobaltPrimary());
        dc.FillEllipse(objX, tipY + 7.0f, 5.5f, 9.0f, _colFlameOuter);
        dc.FillEllipse(objX, tipY + 9.0f, 2.8f, 4.5f, _colFlameInner);
        dc.DrawText("蜡烛 (拖动)", objX - 28.0f, axisY + 12.0f, 70.0f, 16.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.CobaltPrimary());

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

        dc.FillRoundedRect(screenX - 4.0f, axisY - lensHalfH + 6.0f, 8.0f, (lensHalfH - 6.0f) * 2.0f, 3.0f, 3.0f, _colScreenCard);
        dc.DrawText("光屏 (拖动)", screenX - 28.0f, axisY + lensHalfH + 2.0f, 70.0f, 16.0f, "Droid Sans Fallback", 11.0f, _colScreenCard);
    }
}

public class StudioScreenPreviewCanvas : CustomDrawElement
{
    public bool HasRealImage { get; set; } = true;
    public float Magnification { get; set; } = -0.71f;
    public float BlurRadiusPx { get; set; } = 0.0f;
    public bool IsHalfBlocked { get; set; } = false;
    public bool HighlightBrightness { get; set; } = false;

    private uint _colScreenBg = 0u;
    private uint _colFlameSharp = 0u;
    private uint _colFlameDim = 0u;
    private uint _colBodySharp = 0u;
    private uint _colBodyDim = 0u;
    private uint _colBlurHalo = 0u;

    public StudioScreenPreviewCanvas() : base()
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
        return "StudioScreenPreviewCanvas";
    }

    public void SetPreview(bool hasReal, float mag, float blurPx, bool halfBlocked, bool highlightBrightness)
    {
        HasRealImage = hasReal;
        Magnification = mag;
        BlurRadiusPx = blurPx;
        IsHalfBlocked = halfBlocked;
        HighlightBrightness = highlightBrightness;
        InvalidateDraw();
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth > 120.0f ? this.ActualWidth : 250.0f;
        float h = this.ActualHeight > 100.0f ? this.ActualHeight : 164.0f;

        dc.FillRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, _colScreenBg);
        uint borderCol = HighlightBrightness ? PhysicsThemeTokens.PulseOrangeStroke() : PhysicsThemeTokens.GridLine();
        float borderW = HighlightBrightness ? 2.5f : 1.0f;
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, borderCol, borderW);

        string header = IsHalfBlocked ? "光屏实景（像完整 | 亮度 50%）" : "光屏实景（亮度 100%）";
        dc.DrawText(header, 12.0f, 8.0f, w - 24.0f, 18.0f, "Droid Sans Fallback", 11.0f, ParseUtil.ParseColor("#FF94A3B8"));

        float cx = w * 0.5f;
        float cy = h * 0.54f;

        if (!HasRealImage)
        {
            dc.DrawText("光屏无实像", cx - 34.0f, cy - 12.0f, 90.0f, 18.0f, "Droid Sans Fallback", 13.0f, ParseUtil.ParseColor("#FF38BDF8"));
            dc.DrawText("u < f 折射光线发散成虚像", cx - 74.0f, cy + 12.0f, 160.0f, 16.0f, "Droid Sans Fallback", 11.0f, ParseUtil.ParseColor("#FF94A3B8"));
            return;
        }

        float scale = Math.Clampf(Math.Absf(Magnification), 0.35f, 2.0f);
        float bodyH = 26.0f * scale;
        float bodyW = 8.0f * scale;
        float flameR = 6.0f * scale;
        float blur = Math.Clampf(BlurRadiusPx, 0.0f, 26.0f);

        if (blur > 1.5f)
        {
            dc.FillEllipse(cx, cy + bodyH * 0.5f, flameR + blur, flameR + blur * 1.15f, _colBlurHalo);
            dc.FillEllipse(cx, cy + bodyH * 0.5f, flameR + blur * 0.55f, flameR + blur * 0.65f, _colBlurHalo);
        }

        uint bCol = IsHalfBlocked ? _colBodyDim : _colBodySharp;
        uint fCol = IsHalfBlocked ? _colFlameDim : _colFlameSharp;
        dc.FillRoundedRect(cx - (bodyW + blur * 0.35f) * 0.5f, cy - bodyH * 0.45f, bodyW + blur * 0.35f, bodyH, 3.0f, 3.0f, bCol);
        dc.FillEllipse(cx, cy + bodyH * 0.58f, flameR + blur * 0.35f, flameR * 1.45f + blur * 0.35f, fCol);

        string sharpTxt = blur < 2.0f ? "清晰对焦" : "离焦模糊（拖动光屏对焦）";
        dc.DrawText(sharpTxt, 12.0f, h - 22.0f, w - 24.0f, 16.0f, "Droid Sans Fallback", 11.0f, ParseUtil.ParseColor("#FFE2E8F0"));
    }
}

// ============================================================================
// Chapter 1 Canvases: Acoustic Source & Dual-Trace Oscilloscope
// ============================================================================
public class StudioSoundSourceCanvas : CustomDrawElement
{
    public float FreqHz { get; set; } = 440.0f;
    public float AmpNorm { get; set; } = 0.6f;
    public float PhaseRad { get; set; } = 0.0f;
    public int TimbreKind { get; set; } = 0;

    private uint _colFork = 0u;
    private uint _colAirDense = 0u;
    private uint _colAirSparse = 0u;

    public StudioSoundSourceCanvas() : base()
    {
        _colFork = ParseUtil.ParseColor("#FF1D4ED8");
        _colAirDense = ParseUtil.ParseColor("#FF0D9488");
        _colAirSparse = ParseUtil.ParseColor("#400D9488");
    }

    public override string GetTypeName()
    {
        return "StudioSoundSourceCanvas";
    }

    public void SetWaveState(float freqHz, float ampNorm, float phaseRad, int timbre)
    {
        FreqHz = freqHz;
        AmpNorm = ampNorm;
        PhaseRad = phaseRad;
        TimbreKind = timbre;
        InvalidateDraw();
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth > 200.0f ? this.ActualWidth : 820.0f;
        float h = this.ActualHeight > 80.0f ? this.ActualHeight : 156.0f;

        dc.FillRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, PhysicsThemeTokens.CardSurface());
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, PhysicsThemeTokens.GridLine(), 1.0f);
        dc.DrawText("声源振动与空气疏密纵波传播（频率决定波峰疏密，振幅决定摆幅与疏密对比度）", 14.0f, 8.0f, w - 28.0f, 18.0f, "Droid Sans Fallback", 12.0f, PhysicsThemeTokens.AxisInk());

        float forkX = 82.0f;
        float cy = h * 0.57f;
        float vibOffset = Math.Sinf(PhaseRad * 2.0f) * (AmpNorm * 9.0f);

        dc.DrawLine(forkX, cy + 16.0f, forkX, cy + 44.0f, _colFork, 5.0f);
        dc.FillRoundedRect(forkX - 18.0f, cy + 42.0f, 36.0f, 8.0f, 3.0f, 3.0f, PhysicsThemeTokens.TelemetrySurface());
        dc.DrawLine(forkX - 14.0f, cy + 16.0f, forkX - 14.0f - vibOffset, cy - 34.0f, _colFork, 4.5f);
        dc.DrawLine(forkX + 14.0f, cy + 16.0f, forkX + 14.0f + vibOffset, cy - 34.0f, _colFork, 4.5f);
        dc.DrawLine(forkX - 14.0f, cy + 16.0f, forkX + 14.0f, cy + 16.0f, _colFork, 4.5f);

        float startX = 148.0f;
        float spanW = w - startX - 24.0f;
        if (spanW < 60.0f) { return; }

        int cols = 42;
        float kCycles = (FreqHz / 220.0f) * 2.2f;
        float twoPi = 6.2831853f;
        int c = 0;
        while (c < cols)
        {
            float u = (float)c / (float)(cols - 1);
            float baseX = startX + u * spanW;
            float wave = Math.Sinf(u * kCycles * twoPi - PhaseRad);
            float px = baseX + wave * (AmpNorm * 9.5f);
            float density = 0.5f + 0.5f * Math.Sinf(u * kCycles * twoPi - PhaseRad + 1.57f);
            uint pCol = density > 0.55f ? _colAirDense : _colAirSparse;
            float r = 2.6f + density * 1.4f;

            int row = 0;
            while (row < 4)
            {
                float py = (cy - 28.0f) + (float)row * 18.0f;
                dc.FillEllipse(px, py, r, r, pCol);
                row = row + 1;
            }
            c = c + 1;
        }
    }
}

public class StudioOscilloscopeCanvas : CustomDrawElement
{
    public float FreqHz { get; set; } = 440.0f;
    public float AmpNorm { get; set; } = 0.6f;
    public float PhaseRad { get; set; } = 0.0f;
    public int TimbreKind { get; set; } = 0;
    public string ActiveHighlightId { get; set; } = "";
    public Action<float> OnScopeClickedFreq;

    private uint _colScopeBg = 0u;
    private uint _colScopeGrid = 0u;
    private uint _colScopeAxis = 0u;
    private uint _colActiveWave = 0u;
    private uint _colRefWave = 0u;
    private uint _colTextMuted = 0u;

    public StudioOscilloscopeCanvas() : base()
    {
        this.Focusable = true;
        _colScopeBg = ParseUtil.ParseColor("#FF0F172A");
        _colScopeGrid = ParseUtil.ParseColor("#FF1E293B");
        _colScopeAxis = ParseUtil.ParseColor("#FF475569");
        _colActiveWave = ParseUtil.ParseColor("#FF38BDF8");
        _colRefWave = ParseUtil.ParseColor("#99F59E0B");
        _colTextMuted = ParseUtil.ParseColor("#FF94A3B8");
    }

    public override string GetTypeName()
    {
        return "StudioOscilloscopeCanvas";
    }

    public void SetWaveState(float freqHz, float ampNorm, float phaseRad, int timbre, string highlightId)
    {
        FreqHz = freqHz;
        AmpNorm = ampNorm;
        PhaseRad = phaseRad;
        TimbreKind = timbre;
        ActiveHighlightId = highlightId;
        InvalidateDraw();
    }

    public override void OnMouseLeftButtonDown(MouseButtonEventArgs e)
    {
        this.Focus();
        float w = this.ActualWidth > 160.0f ? this.ActualWidth : 820.0f;
        float padL = 48.0f;
        float padR = 20.0f;
        float innerW = w - padL - padR;
        if (innerW > 20.0f)
        {
            float normX = Math.Clampf((e.X - this.LayoutX - padL) / innerW, 0.0f, 1.0f);
            float targetFreq = 150.0f + normX * 850.0f;
            var cb = this.OnScopeClickedFreq;
            if (cb != null) { cb(targetFreq); }
        }
        e.Handled = true;
    }

    private float EvalTimbre(float theta, int timbre)
    {
        if (timbre == 0) { return Math.Sinf(theta); }
        if (timbre == 1)
        {
            return 0.78f * Math.Sinf(theta) + 0.28f * Math.Sinf(2.0f * theta) + 0.10f * Math.Sinf(3.0f * theta);
        }
        return 0.65f * Math.Sinf(theta) - 0.32f * Math.Sinf(2.0f * theta) + 0.21f * Math.Sinf(3.0f * theta) - 0.14f * Math.Sinf(4.0f * theta);
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth > 160.0f ? this.ActualWidth : 820.0f;
        float h = this.ActualHeight > 100.0f ? this.ActualHeight : 280.0f;
        float padL = 48.0f;
        float padR = 20.0f;
        float padT = 30.0f;
        float padB = 26.0f;
        float innerW = w - padL - padR;
        float innerH = h - padT - padB;
        if (innerW <= 20.0f || innerH <= 20.0f) { return; }

        dc.FillRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, _colScopeBg);
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, PhysicsThemeTokens.AxisInk(), 1.0f);

        dc.DrawText("双通道示波器（10 ms 时间窗口 | 蓝波: 实时波形 | 橙波: 440Hz 50% 参考基准）", padL, 8.0f, innerW - 20.0f, 18.0f, "Droid Sans Fallback", 12.0f, _colTextMuted);

        int gx = 1;
        while (gx < 10)
        {
            float x = padL + innerW * ((float)gx * 0.1f);
            dc.DrawLine(x, padT, x, padT + innerH, _colScopeGrid, 1.0f);
            gx = gx + 1;
        }
        int gy = 1;
        while (gy < 6)
        {
            float y = padT + innerH * ((float)gy / 6.0f);
            dc.DrawLine(padL, y, padL + innerW, y, _colScopeGrid, 1.0f);
            gy = gy + 1;
        }

        float midY = padT + innerH * 0.5f;
        float maxAmpPx = innerH * 0.42f;
        dc.DrawLine(padL, midY, padL + innerW, midY, _colScopeAxis, 1.2f);
        dc.DrawLine(padL, padT, padL, padT + innerH, _colScopeAxis, 1.2f);
        dc.DrawText("+A", 14.0f, padT + 2.0f, 28.0f, 16.0f, "Droid Sans Fallback", 11.0f, _colTextMuted);
        dc.DrawText("0", 22.0f, midY - 8.0f, 20.0f, 16.0f, "Droid Sans Fallback", 11.0f, _colTextMuted);
        dc.DrawText("-A", 14.0f, padT + innerH - 16.0f, 28.0f, 16.0f, "Droid Sans Fallback", 11.0f, _colTextMuted);

        float twoPi = 6.2831853f;
        float windowSec = 0.010f;
        int samples = 160;

        float prevRx = padL;
        float prevRy = midY - Math.Sinf(-PhaseRad) * (maxAmpPx * 0.5f);
        int i = 1;
        while (i <= samples)
        {
            float u = (float)i / (float)samples;
            float rx = padL + u * innerW;
            float theta = twoPi * 440.0f * (u * windowSec) - PhaseRad;
            float ry = midY - Math.Sinf(theta) * (maxAmpPx * 0.5f);
            if (i % 2 == 1)
            {
                dc.DrawLine(prevRx, prevRy, rx, ry, _colRefWave, 1.5f);
            }
            prevRx = rx;
            prevRy = ry;
            i = i + 1;
        }

        float prevX = padL;
        float prevY = midY - EvalTimbre(-PhaseRad, TimbreKind) * (maxAmpPx * AmpNorm);
        int s = 1;
        while (s <= samples)
        {
            float u = (float)s / (float)samples;
            float x = padL + u * innerW;
            float theta = twoPi * FreqHz * (u * windowSec) - PhaseRad;
            float y = midY - EvalTimbre(theta, TimbreKind) * (maxAmpPx * AmpNorm);
            dc.DrawLine(prevX, prevY, x, y, _colActiveWave, 2.5f);
            prevX = x;
            prevY = y;
            s = s + 1;
        }

        // AI UiHighlightDirective markers: blue peak dots or orange amplitude ruler
        if (ActiveHighlightId == "channelB_blue_peaks")
        {
            float periodSec = 1.0f / FreqHz;
            float tPeak = periodSec * 0.25f;
            while (tPeak < windowSec)
            {
                float px = padL + (tPeak / windowSec) * innerW;
                float py = midY - (maxAmpPx * AmpNorm);
                dc.FillEllipse(px, py, 5.0f, 5.0f, _colActiveWave);
                dc.StrokeEllipse(px, py, 8.0f, 8.0f, PhysicsThemeTokens.CardSurface(), 1.5f);
                tPeak = tPeak + periodSec;
            }
        }
        else if (ActiveHighlightId == "channelA_amp_arrow")
        {
            float ax = padL + innerW * 0.18f;
            float topY = midY - maxAmpPx * AmpNorm;
            dc.DrawLine(ax, midY, ax, topY, PhysicsThemeTokens.PulseOrangeStroke(), 3.0f);
            dc.FillEllipse(ax, topY, 5.0f, 5.0f, PhysicsThemeTokens.PulseOrangeStroke());
            dc.DrawText("振幅 A", ax + 8.0f, (midY + topY) * 0.5f - 8.0f, 56.0f, 16.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.PulseOrangeStroke());
        }
    }
}

// ============================================================================
// Unified Studio MainWindow: Course Map + Standardized InquiryLabShell
// ============================================================================
[Observable]
public partial class MainWindow : Window
{
    public string TelemetryReadout { get; set; } = "八年级上册 | 5 章课程总览";
    public string OverallMasteryText { get; set; } = "已消解迷思：0 / 3 章节实验";
    public string MapStatusCh1 { get; set; } = "当前状态：UNSEEN | 待盲猜诊断";
    public string MapStatusCh3 { get; set; } = "当前状态：UNSEEN | 待盲猜诊断";
    public string MapStatusCh5 { get; set; } = "当前状态：UNSEEN | 待盲猜诊断";

    public string MisconceptionBadge { get; set; } = "标签：M_MOTION_GRAPH_CONFUSE | 状态：UNSEEN";
    public string PredictionPromptText { get; set; } = "";
    public string PredOptionALabel { get; set; } = "选项 A";
    public string PredOptionBLabel { get; set; } = "选项 B";
    public string TutorMessage { get; set; } = "";
    public string QuickChip0Label { get; set; } = "";
    public string QuickChip1Label { get; set; } = "";
    public string QuickChip2Label { get; set; } = "";
    public string PresetActionLabel { get; set; } = "预设操作";
    public string SnapshotPreview { get; set; } = "{}";

    public string Ch5PlayLabel { get; set; } = "播放";
    public string Ch3BlockLabel { get; set; } = "遮挡上半透镜";
    public string Ch3RayOverlayLabel { get; set; } = "隐藏光路";
    public string Ch3RegimeText { get; set; } = "成像性质：倒立、缩小、实像（照相机原理）";
    public string Ch3DetailText { get; set; } = "";
    public string Ch1PlayLabel { get; set; } = "暂停振动";
    public string Ch1WaveFeatureText { get; set; } = "";

    private int _activeRoute = 0; // 0=CourseMap, 1=Ch1, 3=Ch3, 5=Ch5
    private bool _reverseErrorMode = false;

    private InquiryLabState _stateCh1;
    private InquiryLabState _stateCh3;
    private InquiryLabState _stateCh5;

    // Chapter 5 state
    private int _ch5Mode = 0; // 0=Stationary, 1=Uniform, 2=Accel, 3=FreeDrag, 4=StopSegment(0-2s uniform, 2-5s stop, 5-10s fast)
    private float _ch5TSec = 0.0f;
    private float _ch5TMax = 10.0f;
    private bool _ch5Playing = false;
    private float[] _ch5Ts;
    private float[] _ch5Ss;
    private float[] _ch5Vs;
    private float[] _ch5Strobes;

    // Chapter 3 state
    private float _ch3FCm = 10.0f;
    private float _ch3UCm = 24.0f;
    private float _ch3ScreenCm = 17.1f;
    private bool _ch3BlockUpper = false;
    private bool _ch3RayOverlay = true;

    // Chapter 1 state
    private float _ch1FreqHz = 440.0f;
    private float _ch1AmpNorm = 0.60f;
    private int _ch1Timbre = 0;
    private float _ch1PhaseRad = 0.0f;
    private bool _ch1Playing = true;

    public MainWindow()
    {
        this.InitializeComponent();
        this.DataContext = this;
        InitStates();
        InitCh5Arrays();
        ConfigureCh5Charts();
        WireNavigationEvents();
        WireCh5Events();
        WireCh3Events();
        WireCh1Events();
        WireTutorEvents();
        ApplyCh5Mode(0);
        SyncCh3(true);
        SyncCh1();
        SwitchRoute(0);
    }

    private void InitStates()
    {
        _stateCh1 = new InquiryLabState();
        _stateCh1.ChapterId = 1;
        _stateCh1.ExperimentId = 1;
        _stateCh1.LabCode = "Ch1_Sound_Oscilloscope";
        _stateCh1.ActiveMisconceptionTag = "M_SOUND_PITCH_LOUDNESS";
        _stateCh1.TutorMessage = "先完成上方盲猜预测，再调节频率(音调)与振幅(响度)，观察蓝色波峰疏密与橙色高度的变化。";
        _stateCh1.SetChips("频率越高波峰越密", "振幅越大波峰越高", "帮我对比音调与响度");
        _stateCh1.SetPresetAction(true, "保持 440Hz，增大振幅试试", "ch1_boost_amp");

        _stateCh3 = new InquiryLabState();
        _stateCh3.ChapterId = 3;
        _stateCh3.ExperimentId = 2;
        _stateCh3.LabCode = "Ch3_Optics_ConvexLens";
        _stateCh3.ActiveMisconceptionTag = "M_LENS_HALF_BLOCK";
        _stateCh3.TutorMessage = "先锁定你的盲猜预测，再点击「遮挡上半透镜」观察 21 条光束穿过下半镜汇聚到同一像点的过程。";
        _stateCh3.SetChips("像依然完整但变暗了", "像好像少了一半", "高亮下半透镜汇聚光束");
        _stateCh3.SetPresetAction(true, "一键遮挡上半透镜", "ch3_toggle_block");

        _stateCh5 = new InquiryLabState();
        _stateCh5.ChapterId = 5;
        _stateCh5.ExperimentId = 1;
        _stateCh5.LabCode = "Ch5_Motion_DualGraph";
        _stateCh5.ActiveMisconceptionTag = "M_MOTION_GRAPH_CONFUSE";
        _stateCh5.TutorMessage = "先完成盲猜预测，再切换「静止 / 匀速 / 三段走走停停」或直接拖动画布，对比 s-t 与 v-t 水平线。";
        _stateCh5.SetChips("s-t水平线说明没动", "v-t水平线说明匀速", "高亮双图纵轴对比");
        _stateCh5.SetPresetAction(true, "切到三段走走停停 (2s-5s静止)", "ch5_stop_segment");
    }

    private InquiryLabState ActiveState()
    {
        if (_activeRoute == 1) { return _stateCh1; }
        if (_activeRoute == 3) { return _stateCh3; }
        return _stateCh5;
    }

    private void InitCh5Arrays()
    {
        _ch5Ts = new float[0];
        _ch5Ss = new float[0];
        _ch5Vs = new float[0];
        _ch5Strobes = new float[0];
        int i = 0;
        while (i < 101)
        {
            _ch5Ts.Push(i * 0.1f);
            _ch5Ss.Push(0.0f);
            _ch5Vs.Push(0.0f);
            i = i + 1;
        }
        int s = 0;
        while (s < 12)
        {
            _ch5Strobes.Push(0.0f);
            s = s + 1;
        }
    }

    private void ConfigureCh5Charts()
    {
        if (this.ChartST != null)
        {
            this.ChartST.Title = "路程-时间图像 (s-t) | 钴蓝";
            this.ChartST.XAxisLabel = "t / s";
            this.ChartST.YAxisLabel = "s / m";
            this.ChartST.MinX = 0.0f;
            this.ChartST.MaxX = _ch5TMax;
            this.ChartST.MinY = 0.0f;
            this.ChartST.MaxY = 25.0f;
            this.ChartST.SeriesColorRgba = PhysicsThemeTokens.CobaltPrimary();
            this.ChartST.OnCursorScrubbed = (float scrubbedT) => {
                _ch5Playing = false;
                Ch5PlayLabel = "播放";
                SyncCh5AtTime(scrubbedT);
            };
        }
        if (this.ChartVT != null)
        {
            this.ChartVT.Title = "速度-时间图像 (v-t) | 琥珀橙";
            this.ChartVT.XAxisLabel = "t / s";
            this.ChartVT.YAxisLabel = "v (m/s)";
            this.ChartVT.MinX = 0.0f;
            this.ChartVT.MaxX = _ch5TMax;
            this.ChartVT.MinY = 0.0f;
            this.ChartVT.MaxY = 6.0f;
            this.ChartVT.SeriesColorRgba = PhysicsThemeTokens.AmberAccent();
            this.ChartVT.OnCursorScrubbed = (float scrubbedT) => {
                _ch5Playing = false;
                Ch5PlayLabel = "播放";
                SyncCh5AtTime(scrubbedT);
            };
        }
    }

    private void WireNavigationEvents()
    {
        if (this.BtnNavMap != null) { this.BtnNavMap.Click += (object s, RoutedEventArgs e) => { SwitchRoute(0); }; }
        if (this.BtnNavCh1 != null) { this.BtnNavCh1.Click += (object s, RoutedEventArgs e) => { SwitchRoute(1); }; }
        if (this.BtnNavCh3 != null) { this.BtnNavCh3.Click += (object s, RoutedEventArgs e) => { SwitchRoute(3); }; }
        if (this.BtnNavCh5 != null) { this.BtnNavCh5.Click += (object s, RoutedEventArgs e) => { SwitchRoute(5); }; }

        if (this.BtnLaunchCh1 != null) { this.BtnLaunchCh1.Click += (object s, RoutedEventArgs e) => { SwitchRoute(1); }; }
        if (this.BtnLaunchCh3 != null) { this.BtnLaunchCh3.Click += (object s, RoutedEventArgs e) => { SwitchRoute(3); }; }
        if (this.BtnLaunchCh5 != null) { this.BtnLaunchCh5.Click += (object s, RoutedEventArgs e) => { SwitchRoute(5); }; }
    }

    private void SwitchRoute(int route)
    {
        _activeRoute = route;
        _reverseErrorMode = false;

        if (this.PanelCourseMap != null)
        {
            this.PanelCourseMap.Visibility = (route == 0) ? Visibility.Visible : Visibility.Collapsed;
        }
        if (this.PanelWorkbench != null)
        {
            this.PanelWorkbench.Visibility = (route != 0) ? Visibility.Visible : Visibility.Collapsed;
        }

        if (this.ToolbarCh1 != null) { this.ToolbarCh1.Visibility = (route == 1) ? Visibility.Visible : Visibility.Collapsed; }
        if (this.ToolbarCh3 != null) { this.ToolbarCh3.Visibility = (route == 3) ? Visibility.Visible : Visibility.Collapsed; }
        if (this.ToolbarCh5 != null) { this.ToolbarCh5.Visibility = (route == 5) ? Visibility.Visible : Visibility.Collapsed; }

        if (this.LabViewCh1 != null) { this.LabViewCh1.Visibility = (route == 1) ? Visibility.Visible : Visibility.Collapsed; }
        if (this.LabViewCh3 != null) { this.LabViewCh3.Visibility = (route == 3) ? Visibility.Visible : Visibility.Collapsed; }
        if (this.LabViewCh5 != null) { this.LabViewCh5.Visibility = (route == 5) ? Visibility.Visible : Visibility.Collapsed; }

        if (route == 0)
        {
            RefreshCourseMapSummary();
            TelemetryReadout = "八年级上册 | 5 章课程总览";
            BindingEngine.Flush();
            return;
        }

        if (route == 1)
        {
            PredictionPromptText = "用力敲击同一把音叉使声音变响，示波器波形会发生什么变化？";
            PredOptionALabel = "波峰变密 (频率变高)";
            PredOptionBLabel = "波峰变高 (振幅变大)";
            SyncCh1();
        }
        else if (route == 3)
        {
            PredictionPromptText = "用黑纸遮住凸透镜上半部分后，光屏上的烛焰像会怎么变？";
            PredOptionALabel = "只剩半截像";
            PredOptionBLabel = "像仍完整但变暗";
            SyncCh3(false);
        }
        else if (route == 5)
        {
            PredictionPromptText = "当 s-t 图像是一条平行于时间轴的水平线时，小车正在做什么运动？";
            PredOptionALabel = "匀速直线运动";
            PredOptionBLabel = "静止不动";
            SyncCh5AtTime(_ch5TSec);
        }

        SyncSidebarFromActiveState();
    }

    private void RefreshCourseMapSummary()
    {
        int resolved = 0;
        if (_stateCh1.MisconceptionStatus == "RESOLVED") { resolved = resolved + 1; }
        if (_stateCh3.MisconceptionStatus == "RESOLVED") { resolved = resolved + 1; }
        if (_stateCh5.MisconceptionStatus == "RESOLVED") { resolved = resolved + 1; }
        OverallMasteryText = "已消解迷思：" + ("" + resolved) + " / 3 章节实验";
        MapStatusCh1 = "当前状态：" + _stateCh1.MisconceptionStatus + " | 探究阶数：第 " + ("" + (_stateCh1.StageIndex + 1)) + " 阶";
        MapStatusCh3 = "当前状态：" + _stateCh3.MisconceptionStatus + " | 探究阶数：第 " + ("" + (_stateCh3.StageIndex + 1)) + " 阶";
        MapStatusCh5 = "当前状态：" + _stateCh5.MisconceptionStatus + " | 探究阶数：第 " + ("" + (_stateCh5.StageIndex + 1)) + " 阶";
    }

    private void SyncSidebarFromActiveState()
    {
        InquiryLabState st = ActiveState();
        MisconceptionBadge = "标签：" + st.ActiveMisconceptionTag + " | 状态：" + st.MisconceptionStatus + " (第 " + ("" + st.SocraticTier) + " 阶)";
        TutorMessage = st.TutorMessage;
        QuickChip0Label = st.QuickChip0;
        QuickChip1Label = st.QuickChip1;
        QuickChip2Label = st.QuickChip2;
        PresetActionLabel = (st.PresetAction != null && st.PresetAction.Enabled) ? st.PresetAction.ButtonLabel : "一键反例实验";
        SnapshotPreview = st.SnapshotJson;

        if (this.StageStepper != null)
        {
            this.StageStepper.SetProgress(st.StageIndex, st.MisconceptionStatus, st.LabCode);
        }
        ApplyHighlightToCanvases();
        BindingEngine.Flush();
    }

    private void ApplyHighlightToCanvases()
    {
        InquiryLabState st = ActiveState();
        string hiId = st.ActiveHighlight != null ? st.ActiveHighlight.TargetElementId : "";
        float alpha = st.GetHighlightPulseAlpha(hiId);

        if (_activeRoute == 5)
        {
            bool hiStY = (hiId == "st_y_axis");
            bool hiVtY = (hiId == "vt_y_axis");
            bool hiCursor = (hiId == "time_cursor");
            bool hiStopBand = (hiId == "stop_segment_highlight");
            bool hiCart = (hiId == "motion_track_cart");

            if (this.ChartST != null)
            {
                this.ChartST.SetHighlightFlags(hiStY, hiCursor, hiStopBand, 2.0f, 5.0f, "2s-5s 静止水平段", alpha);
            }
            if (this.ChartVT != null)
            {
                this.ChartVT.SetHighlightFlags(hiVtY, hiCursor, hiStopBand, 2.0f, 5.0f, "2s-5s v=0", alpha);
            }
            if (this.TrackCanvas != null)
            {
                this.TrackCanvas.SetHighlight(hiCart, alpha);
            }
        }
        else if (_activeRoute == 3)
        {
            if (this.BenchCanvas != null)
            {
                this.BenchCanvas.SetHighlight(hiId, alpha);
            }
            if (this.ScreenPreview != null)
            {
                bool isReal = (_ch3UCm - _ch3FCm) > 0.25f;
                float vCm = Math.Absf(_ch3UCm - _ch3FCm) < 0.25f ? 999.0f : (_ch3UCm * _ch3FCm) / (_ch3UCm - _ch3FCm);
                float mag = -vCm / _ch3UCm;
                float blur = isReal ? Math.Absf(_ch3ScreenCm - vCm) * 2.2f : 0.0f;
                this.ScreenPreview.SetPreview(isReal, mag, blur, _ch3BlockUpper, hiId == "screen_preview_brightness");
            }
        }
        else if (_activeRoute == 1)
        {
            if (this.ScopeCanvas != null)
            {
                this.ScopeCanvas.SetWaveState(_ch1FreqHz, _ch1AmpNorm, _ch1PhaseRad, _ch1Timbre, hiId);
            }
        }
    }

    // ========================================================================
    // Shared AI Tutor & Dual-Gate Verification Wiring
    // ========================================================================
    private void WireTutorEvents()
    {
        if (this.BtnPredOptionA != null)
        {
            this.BtnPredOptionA.Click += (object s, RoutedEventArgs e) => { HandleBlindPrediction(true); };
        }
        if (this.BtnPredOptionB != null)
        {
            this.BtnPredOptionB.Click += (object s, RoutedEventArgs e) => { HandleBlindPrediction(false); };
        }
        if (this.BtnChip0 != null)
        {
            this.BtnChip0.Click += (object s, RoutedEventArgs e) => { HandleQuickChip(0); };
        }
        if (this.BtnChip1 != null)
        {
            this.BtnChip1.Click += (object s, RoutedEventArgs e) => { HandleQuickChip(1); };
        }
        if (this.BtnChip2 != null)
        {
            this.BtnChip2.Click += (object s, RoutedEventArgs e) => { HandleQuickChip(2); };
        }
        if (this.BtnPresetAction != null)
        {
            this.BtnPresetAction.Click += (object s, RoutedEventArgs e) => { ExecuteSuggestedPreset(); };
        }
        if (this.BtnReverseError != null)
        {
            this.BtnReverseError.Click += (object s, RoutedEventArgs e) => { TriggerReverseErrorMode(); };
        }
        if (this.BtnVerifyResolved != null)
        {
            this.BtnVerifyResolved.Click += (object s, RoutedEventArgs e) => { TryCompleteDualGateVerification(); };
        }
    }

    private void HandleBlindPrediction(bool choseMisconceptionOptionA)
    {
        InquiryLabState st = ActiveState();
        // Immutable lock-in once locked (aligns with PhysicsSnapshot::LockPrediction)
        if (st.PredictionLocked)
        {
            st.TutorMessage = "初始预测已锁存（" + st.LockedPredictionId + "）不可修改，请直接动手操作左侧实验台验证你的猜想！";
            SyncSidebarFromActiveState();
            return;
        }

        st.PredictionLocked = true;
        st.StageIndex = 1;

        if (choseMisconceptionOptionA)
        {
            st.LockedPredictionId = "pred_option_a_misconception";
            st.MisconceptionStatus = "ACTIVE";
            st.SocraticTier = 1;
            st.StuckTurns = 0;

            if (_activeRoute == 5)
            {
                st.TutorMessage = "【一阶|现象定位】你预测 s-t 水平线是匀速。点一下「三段走走停停」，盯住闪烁的 2s-5s 橙色区间：小车位置变了吗？";
                st.SetHighlight("stop_segment_highlight", "pulse_orange", 3.5f);
                st.SetChips("小车停在5m位置没变", "速度表盘指在0", "直接切到三段走走停停");
            }
            else if (_activeRoute == 3)
            {
                st.TutorMessage = "【一阶|现象定位】你预测像会缺一半。点击「遮挡上半透镜」，盯住右下角闪烁的光屏实景：烛焰像少了一截吗？";
                st.SetHighlight("screen_preview_brightness", "pulse_orange", 3.5f);
                st.SetChips("像还是完整的但变暗了", "像好像少了一半", "帮我遮挡上半透镜");
            }
            else if (_activeRoute == 1)
            {
                st.TutorMessage = "【一阶|现象定位】你预测用力敲音叉波峰会变密。保持 440Hz 不变，点「振幅 +15%」对比橙色参考波：蓝色波峰是变密了还是变高了？";
                st.SetHighlight("channelA_amp_arrow", "pulse_orange", 3.5f);
                st.SetChips("波峰上下变高了", "波峰变密了", "一键增大振幅试试");
            }
        }
        else
        {
            st.LockedPredictionId = "pred_option_b_intuitive_correct";
            st.MisconceptionStatus = "VERIFYING";
            st.StageIndex = 2;
            st.SocraticTier = 2;
            st.TutorMessage = "直觉很敏锐！现在动手操作左侧实验台，触发一次可视化反证观察（完成后点击「完成双门禁验收」存档）。";
            if (_activeRoute == 5) { st.SetHighlight("st_y_axis", "pulse_blue", 3.0f); }
            if (_activeRoute == 3) { st.SetHighlight("lens_lower_rays", "pulse_orange", 3.0f); }
            if (_activeRoute == 1) { st.SetHighlight("channelB_blue_peaks", "pulse_blue", 3.0f); }
        }

        RefreshActiveSnapshotJson();
        SyncSidebarFromActiveState();
    }

    private void HandleQuickChip(int chipIndex)
    {
        InquiryLabState st = ActiveState();
        if (st.MisconceptionStatus == "UNSEEN")
        {
            st.MisconceptionStatus = "ACTIVE";
        }
        if (st.StageIndex < 2)
        {
            st.StageIndex = 2;
        }

        if (_activeRoute == 5)
        {
            if (chipIndex == 2)
            {
                st.SetHighlight("st_y_axis", "pulse_blue", 3.5f);
                st.TutorMessage = "【二阶|纵轴锚定】已为你高亮 s-t 图纵轴（路程 s）。切到「匀速 (2 m/s)」对比：s-t 是斜直线，哪张图才是水平线？";
                st.SocraticTier = 2;
                st.SetChips("v-t图水平线表示匀速", "s-t图水平线表示静止", "我已看懂双图区别");
            }
            else if (chipIndex == 0)
            {
                st.SocraticTier = 3;
                st.StageIndex = 3;
                st.MisconceptionStatus = "VERIFYING";
                st.SetHighlight("vt_y_axis", "pulse_orange", 3.5f);
                st.TutorMessage = "【三阶|迁移确认】抓准了！s-t 水平线 = 位置不变（静止），v-t 非零水平线 = 速度不变（匀速）。点击「完成双门禁验收」沉淀档案！";
            }
            else
            {
                st.StuckTurns = st.StuckTurns + 1;
                st.SetHighlight("vt_y_axis", "pulse_orange", 4.0f);
                st.TutorMessage = "盯住闪烁的 v-t 纵轴：当小车以 2 m/s 匀速行驶时，v-t 图画出的水平线代表速度恒定不变。";
            }
        }
        else if (_activeRoute == 3)
        {
            if (chipIndex == 1)
            {
                st.StuckTurns = st.StuckTurns + 1;
                st.SetHighlight("lens_lower_rays", "pulse_orange", 4.0f);
                st.TutorMessage = "再看闪烁的下半透镜光束：烛焰尖端发出的光线穿过下半块玻璃后，依然汇聚到同一个像点！";
            }
            else
            {
                st.SocraticTier = 3;
                st.StageIndex = 3;
                st.MisconceptionStatus = "VERIFYING";
                st.SetHighlight("lens_lower_rays", "pulse_orange", 3.5f);
                st.TutorMessage = "【三阶|规律归纳】局部遮挡只减少进光量（亮度减半），下半透镜仍把完整光束汇聚成完整烛焰像！点击「完成双门禁验收」存档。";
            }
        }
        else if (_activeRoute == 1)
        {
            if (chipIndex == 1)
            {
                st.StuckTurns = st.StuckTurns + 1;
                st.SetHighlight("channelB_blue_peaks", "pulse_blue", 4.0f);
                st.TutorMessage = "点击顶部「高音 880 Hz」对比闪烁的蓝色波峰：频率越高波峰越密（音调高），振幅越大波峰越高（响度大）。";
            }
            else
            {
                st.SocraticTier = 3;
                st.StageIndex = 3;
                st.MisconceptionStatus = "VERIFYING";
                st.SetHighlight("channelB_blue_peaks", "pulse_blue", 3.5f);
                st.TutorMessage = "【三阶|三要素闭环】音调看频率（疏密），响度看振幅（高低），音色看波形轮廓！点击「完成双门禁验收」存档。";
            }
        }

        RefreshActiveSnapshotJson();
        SyncSidebarFromActiveState();
    }

    private void ExecuteSuggestedPreset()
    {
        InquiryLabState st = ActiveState();
        if (st.PresetAction == null || !st.PresetAction.Enabled) { return; }

        if (_activeRoute == 5)
        {
            ApplyCh5Mode(4);
            st.SetHighlight("stop_segment_highlight", "pulse_orange", 3.5f);
            st.TutorMessage = "已切到三段走走停停（0-2s 匀速、2-5s 静止、5-10s 加速），观察 2s-5s 橙色高亮区两张图的区别！";
        }
        else if (_activeRoute == 3)
        {
            _ch3BlockUpper = true;
            _ch3RayOverlay = true;
            Ch3BlockLabel = "撤去黑纸遮挡";
            Ch3RayOverlayLabel = "隐藏光路";
            SyncCh3(false);
            st.SetHighlight("lens_lower_rays", "pulse_orange", 3.5f);
            st.TutorMessage = "已遮挡上半透镜并开启光路透视，数一数穿过下半镜的光线是否仍汇聚成完整像？";
        }
        else if (_activeRoute == 1)
        {
            _ch1FreqHz = 440.0f;
            _ch1AmpNorm = 0.90f;
            SyncCh1();
            st.SetHighlight("channelA_amp_arrow", "pulse_orange", 3.5f);
            st.TutorMessage = "已保持 440 Hz 不变并将振幅拉升至 90%，对比橙色 50% 参考波，波峰间距变了吗？";
        }

        RefreshActiveSnapshotJson();
        SyncSidebarFromActiveState();
    }

    private void TriggerReverseErrorMode()
    {
        _reverseErrorMode = !_reverseErrorMode;
        InquiryLabState st = ActiveState();
        st.StageIndex = 3;
        st.SocraticTier = 3;

        if (!_reverseErrorMode)
        {
            st.TutorMessage = "已退出反向纠错模式，你可以继续自由操作实验台。";
            SyncSidebarFromActiveState();
            return;
        }

        if (_activeRoute == 5)
        {
            st.TutorMessage = "【AI 扮错挑战】我觉得只要图像是水平直线，小车就一定在匀速行驶！你能用 s-t 和 v-t 双图找出我的漏洞吗？";
            st.SetHighlight("st_y_axis", "pulse_blue", 4.0f);
            st.SetChips("先看纵轴是 s 还是 v", "s-t水平线其实在静止", "点击完成双门禁验收");
        }
        else if (_activeRoute == 3)
        {
            st.TutorMessage = "【AI 扮错挑战】黑纸挡住了上半块凸透镜，上半截烛焰的光全没了，光屏上的像肯定缺一半！你能用光路反驳我吗？";
            st.SetHighlight("lens_lower_rays", "pulse_orange", 4.0f);
            st.SetChips("下半镜仍汇聚完整光束", "像完整但亮度减半", "点击完成双门禁验收");
        }
        else if (_activeRoute == 1)
        {
            st.TutorMessage = "【AI 扮错挑战】声音越尖肯定是因为振幅越大，你看波形拉高了声音不就更尖吗？你能用双通道波形反驳我吗？";
            st.SetHighlight("channelB_blue_peaks", "pulse_blue", 4.0f);
            st.SetChips("尖细看蓝色波峰疏密", "高低只决定响度大小", "点击完成双门禁验收");
        }

        SyncSidebarFromActiveState();
    }

    private void TryCompleteDualGateVerification()
    {
        InquiryLabState st = ActiveState();
        // Dual-gate check: requires visual observation gate achieved in current lab
        bool visualGateOk = false;
        if (_activeRoute == 5)
        {
            visualGateOk = (_ch5Mode == 1 || _ch5Mode == 3 || _ch5Mode == 4);
        }
        else if (_activeRoute == 3)
        {
            visualGateOk = (_ch3BlockUpper && _ch3RayOverlay);
        }
        else if (_activeRoute == 1)
        {
            visualGateOk = (_ch1FreqHz != 440.0f || _ch1AmpNorm != 0.60f);
        }

        if (!visualGateOk)
        {
            st.TutorMessage = "【双门禁拦截】尚未完成必需的可视化反证观察动作！请先按上方提示操作实验台（如切换运动模式 / 遮挡半镜并看光路 / 调节频幅）后再验收。";
            SyncSidebarFromActiveState();
            return;
        }

        st.MisconceptionStatus = "RESOLVED";
        st.StageIndex = 3;
        st.ClearHighlight();
        st.TutorMessage = "双门禁验收通过！迷思标签 " + st.ActiveMisconceptionTag + " 已转入 RESOLVED 并同步至课程地图档案。";
        RefreshActiveSnapshotJson();
        RefreshCourseMapSummary();
        SyncSidebarFromActiveState();
    }

    // ========================================================================
    // Chapter 5 Logic (Motion Dual Graph + Free Drag)
    // ========================================================================
    private void WireCh5Events()
    {
        if (this.BtnCh5Stationary != null) { this.BtnCh5Stationary.Click += (object s, RoutedEventArgs e) => { ApplyCh5Mode(0); }; }
        if (this.BtnCh5Uniform != null) { this.BtnCh5Uniform.Click += (object s, RoutedEventArgs e) => { ApplyCh5Mode(1); }; }
        if (this.BtnCh5Accel != null) { this.BtnCh5Accel.Click += (object s, RoutedEventArgs e) => { ApplyCh5Mode(2); }; }
        if (this.BtnCh5FreeDrag != null) { this.BtnCh5FreeDrag.Click += (object s, RoutedEventArgs e) => { ApplyCh5Mode(3); }; }
        if (this.BtnCh5StopSegment != null) { this.BtnCh5StopSegment.Click += (object s, RoutedEventArgs e) => { ApplyCh5Mode(4); }; }

        if (this.BtnCh5PlayPause != null)
        {
            this.BtnCh5PlayPause.Click += (object s, RoutedEventArgs e) => {
                _ch5Playing = !_ch5Playing;
                Ch5PlayLabel = _ch5Playing ? "暂停" : "播放";
                BindingEngine.Flush();
            };
        }
        if (this.BtnCh5Reset != null)
        {
            this.BtnCh5Reset.Click += (object s, RoutedEventArgs e) => {
                _ch5Playing = false;
                Ch5PlayLabel = "播放";
                SyncCh5AtTime(0.0f);
            };
        }
        if (this.TrackCanvas != null)
        {
            this.TrackCanvas.OnCartDraggedM = (float newPosM) => {
                if (_ch5Mode != 3) { return; }
                int idx = (int)(_ch5TSec * 10.0f + 0.5f);
                if (idx < 0) { idx = 0; }
                if (idx > 100) { idx = 100; }
                float prevS = idx > 0 ? _ch5Ss[idx - 1] : newPosM;
                float instV = Math.Clampf(Math.Absf(newPosM - prevS) / 0.1f, 0.0f, 6.0f);
                int k = idx;
                while (k < 101)
                {
                    _ch5Ss[k] = newPosM;
                    _ch5Vs[k] = (k == idx) ? instV : 0.0f;
                    k = k + 1;
                }
                if (this.ChartST != null) { this.ChartST.SetSamples(_ch5Ts, _ch5Ss, 101); }
                if (this.ChartVT != null) { this.ChartVT.SetSamples(_ch5Ts, _ch5Vs, 101); }
                SyncCh5AtTime(_ch5TSec);
            };
        }
    }

    private float EvalCh5S(float t)
    {
        if (_ch5Mode == 0) { return 5.0f; }
        if (_ch5Mode == 1) { return 2.0f * t; }
        if (_ch5Mode == 2) { return 0.25f * t * t; }
        if (_ch5Mode == 4)
        {
            if (t <= 2.0f) { return 2.5f * t; }
            if (t <= 5.0f) { return 5.0f; }
            return 5.0f + 4.0f * (t - 5.0f);
        }
        if (this.ChartST != null) { return this.ChartST.SampleYAtX(t); }
        return 5.0f;
    }

    private float EvalCh5V(float t)
    {
        if (_ch5Mode == 0) { return 0.0f; }
        if (_ch5Mode == 1) { return 2.0f; }
        if (_ch5Mode == 2) { return 0.5f * t; }
        if (_ch5Mode == 4)
        {
            if (t <= 2.0f) { return 2.5f; }
            if (t <= 5.0f) { return 0.0f; }
            return 4.0f;
        }
        if (this.ChartVT != null) { return this.ChartVT.SampleYAtX(t); }
        return 0.0f;
    }

    private void ApplyCh5Mode(int mode)
    {
        _ch5Mode = mode;
        if (mode != 3)
        {
            int i = 0;
            while (i < 101)
            {
                float t = _ch5Ts[i];
                _ch5Ss[i] = EvalCh5S(t);
                _ch5Vs[i] = EvalCh5V(t);
                i = i + 1;
            }
            if (this.ChartST != null) { this.ChartST.SetSamples(_ch5Ts, _ch5Ss, 101); }
            if (this.ChartVT != null) { this.ChartVT.SetSamples(_ch5Ts, _ch5Vs, 101); }
        }
        if (_stateCh5 != null && _stateCh5.StageIndex < 2 && mode != 0)
        {
            _stateCh5.StageIndex = 2;
        }
        SyncCh5AtTime(_ch5TSec);
        if (_activeRoute == 5) { SyncSidebarFromActiveState(); }
    }

    private void SyncCh5AtTime(float tSec)
    {
        _ch5TSec = Math.Clampf(tSec, 0.0f, _ch5TMax);
        float sVal = EvalCh5S(_ch5TSec);
        float vVal = EvalCh5V(_ch5TSec);

        int strobeCount = 0;
        float st = 0.0f;
        while (st <= _ch5TSec && strobeCount < 11)
        {
            _ch5Strobes[strobeCount] = EvalCh5S(st);
            strobeCount = strobeCount + 1;
            st = st + 1.0f;
        }

        if (this.TrackCanvas != null)
        {
            this.TrackCanvas.SetState(_ch5TSec, sVal, vVal, _ch5Strobes, strobeCount, _ch5Mode == 3);
        }
        if (this.ChartST != null) { this.ChartST.SetCursor(_ch5TSec, sVal); }
        if (this.ChartVT != null) { this.ChartVT.SetCursor(_ch5TSec, vVal); }

        if (_activeRoute == 5)
        {
            TelemetryReadout = "Ch5 运动学 | t = " + Fmt1(_ch5TSec) + " s | s = " + Fmt1(sVal) + " m | v = " + Fmt1(vVal) + " m/s";
        }
        RefreshActiveSnapshotJson();
        if (_activeRoute == 5)
        {
            SnapshotPreview = _stateCh5.SnapshotJson;
        }
        BindingEngine.Flush();
    }

    // ========================================================================
    // Chapter 3 Logic (Convex Lens Optics)
    // ========================================================================
    private void WireCh3Events()
    {
        if (this.BenchCanvas != null)
        {
            this.BenchCanvas.OnCandleDragged = (float newU) => { _ch3UCm = newU; SyncCh3(false); };
            this.BenchCanvas.OnScreenDragged = (float newS) => { _ch3ScreenCm = newS; SyncCh3(false); };
        }
        if (this.BtnCh3Far != null) { this.BtnCh3Far.Click += (object s, RoutedEventArgs e) => { _ch3UCm = 26.0f; SyncCh3(true); }; }
        if (this.BtnCh3At2F != null) { this.BtnCh3At2F.Click += (object s, RoutedEventArgs e) => { _ch3UCm = _ch3FCm * 2.0f; SyncCh3(true); }; }
        if (this.BtnCh3Mid != null) { this.BtnCh3Mid.Click += (object s, RoutedEventArgs e) => { _ch3UCm = _ch3FCm * 1.5f; SyncCh3(true); }; }
        if (this.BtnCh3Virtual != null) { this.BtnCh3Virtual.Click += (object s, RoutedEventArgs e) => { _ch3UCm = _ch3FCm * 0.65f; SyncCh3(false); }; }
        if (this.BtnCh3ToggleBlock != null)
        {
            this.BtnCh3ToggleBlock.Click += (object s, RoutedEventArgs e) => {
                _ch3BlockUpper = !_ch3BlockUpper;
                Ch3BlockLabel = _ch3BlockUpper ? "撤去黑纸遮挡" : "遮挡上半透镜";
                SyncCh3(false);
                if (_activeRoute == 3) { SyncSidebarFromActiveState(); }
            };
        }
        if (this.BtnCh3ToggleRays != null)
        {
            this.BtnCh3ToggleRays.Click += (object s, RoutedEventArgs e) => {
                _ch3RayOverlay = !_ch3RayOverlay;
                Ch3RayOverlayLabel = _ch3RayOverlay ? "隐藏光路" : "光路透视";
                SyncCh3(false);
                if (_activeRoute == 3) { SyncSidebarFromActiveState(); }
            };
        }
        if (this.BtnCh3AutoFocus != null) { this.BtnCh3AutoFocus.Click += (object s, RoutedEventArgs e) => { SyncCh3(true); }; }
        if (this.BtnCh3F8 != null) { this.BtnCh3F8.Click += (object s, RoutedEventArgs e) => { _ch3FCm = 8.0f; SyncCh3(true); }; }
        if (this.BtnCh3F10 != null) { this.BtnCh3F10.Click += (object s, RoutedEventArgs e) => { _ch3FCm = 10.0f; SyncCh3(true); }; }
        if (this.BtnCh3F12 != null) { this.BtnCh3F12.Click += (object s, RoutedEventArgs e) => { _ch3FCm = 12.0f; SyncCh3(true); }; }
    }

    private void SyncCh3(bool autoFocus)
    {
        float denom = _ch3UCm - _ch3FCm;
        bool isAtFocus = Math.Absf(denom) < 0.25f;
        bool isReal = denom > 0.25f;
        float vCm = isAtFocus ? 999.0f : (_ch3UCm * _ch3FCm) / denom;
        float mag = isAtFocus ? 0.0f : (-vCm / _ch3UCm);

        if (autoFocus && isReal)
        {
            _ch3ScreenCm = Math.Clampf(vCm, 6.0f, 39.0f);
        }
        float blurPx = isReal ? (Math.Absf(_ch3ScreenCm - vCm) * 2.2f) : 0.0f;

        if (this.BenchCanvas != null)
        {
            this.BenchCanvas.SetOpticsState(_ch3FCm, _ch3UCm, _ch3ScreenCm, _ch3BlockUpper, _ch3RayOverlay);
        }
        if (this.ScreenPreview != null)
        {
            bool hiBright = _stateCh3 != null && _stateCh3.IsHighlightActive("screen_preview_brightness");
            this.ScreenPreview.SetPreview(isReal, mag, blurPx, _ch3BlockUpper, hiBright);
        }

        if (isAtFocus)
        {
            Ch3RegimeText = "成像性质：u = f 平行光射出，不成像（探照灯原理）";
            Ch3DetailText = "蜡烛位于焦点处，折射光线互相平行，光屏上无法成像。";
        }
        else if (isReal)
        {
            if (_ch3UCm > _ch3FCm * 2.0f + 0.4f)
            {
                Ch3RegimeText = "成像性质：倒立、缩小、实像（照相机原理）";
                Ch3DetailText = "u > 2f，像距在 f 与 2f 之间。到达像点光线：" + (_ch3BlockUpper ? "10/20 条（亮度 50%）" : "20/20 条（亮度 100%）") + "。";
            }
            else if (Math.Absf(_ch3UCm - _ch3FCm * 2.0f) <= 0.4f)
            {
                Ch3RegimeText = "成像性质：倒立、等大、实像（测焦距临界点）";
                Ch3DetailText = "u = 2f 时 v = 2f，像与物等大，可用于测量凸透镜焦距。";
            }
            else
            {
                Ch3RegimeText = "成像性质：倒立、放大、实像（投影仪原理）";
                Ch3DetailText = "f < u < 2f，像距 v > 2f，放大倍数 |" + Fmt1(mag) + "| 倍。";
            }
        }
        else
        {
            Ch3RegimeText = "成像性质：正立、放大、虚像（放大镜原理）";
            Ch3DetailText = "u < f 时折射光线发散，光屏承接不到实像，反向延长线汇聚成虚像。";
        }

        if (_activeRoute == 3)
        {
            TelemetryReadout = "Ch3 光学 | f = " + Fmt1(_ch3FCm) + " cm | u = " + Fmt1(_ch3UCm) + " cm | v = " + (isAtFocus ? "无穷远" : (Fmt1(vCm) + " cm"));
        }
        RefreshActiveSnapshotJson();
        if (_activeRoute == 3) { SnapshotPreview = _stateCh3.SnapshotJson; }
        BindingEngine.Flush();
    }

    // ========================================================================
    // Chapter 1 Logic (Acoustics Oscilloscope)
    // ========================================================================
    private void WireCh1Events()
    {
        if (this.ScopeCanvas != null)
        {
            this.ScopeCanvas.OnScopeClickedFreq = (float targetFreq) => {
                int rounded = ((int)((targetFreq + 5.0f) / 10.0f)) * 10;
                _ch1FreqHz = Math.Clampf((float)rounded, 150.0f, 1000.0f);
                SyncCh1();
            };
        }
        if (this.BtnCh1Low != null) { this.BtnCh1Low.Click += (object s, RoutedEventArgs e) => { _ch1FreqHz = 220.0f; SyncCh1(); }; }
        if (this.BtnCh1Mid != null) { this.BtnCh1Mid.Click += (object s, RoutedEventArgs e) => { _ch1FreqHz = 440.0f; SyncCh1(); }; }
        if (this.BtnCh1High != null) { this.BtnCh1High.Click += (object s, RoutedEventArgs e) => { _ch1FreqHz = 880.0f; SyncCh1(); }; }
        if (this.BtnCh1AmpDown != null) { this.BtnCh1AmpDown.Click += (object s, RoutedEventArgs e) => { _ch1AmpNorm = Math.Clampf(_ch1AmpNorm - 0.15f, 0.15f, 1.0f); SyncCh1(); }; }
        if (this.BtnCh1AmpUp != null) { this.BtnCh1AmpUp.Click += (object s, RoutedEventArgs e) => { _ch1AmpNorm = Math.Clampf(_ch1AmpNorm + 0.15f, 0.15f, 1.0f); SyncCh1(); }; }
        if (this.BtnCh1TimbreSine != null) { this.BtnCh1TimbreSine.Click += (object s, RoutedEventArgs e) => { _ch1Timbre = 0; SyncCh1(); }; }
        if (this.BtnCh1TimbreFlute != null) { this.BtnCh1TimbreFlute.Click += (object s, RoutedEventArgs e) => { _ch1Timbre = 1; SyncCh1(); }; }
        if (this.BtnCh1TimbreViolin != null) { this.BtnCh1TimbreViolin.Click += (object s, RoutedEventArgs e) => { _ch1Timbre = 2; SyncCh1(); }; }
        if (this.BtnCh1PlayPause != null)
        {
            this.BtnCh1PlayPause.Click += (object s, RoutedEventArgs e) => {
                _ch1Playing = !_ch1Playing;
                Ch1PlayLabel = _ch1Playing ? "暂停振动" : "继续振动";
                SyncCh1();
            };
        }
    }

    private void SyncCh1()
    {
        string hiId = (_stateCh1 != null && _stateCh1.ActiveHighlight != null) ? _stateCh1.ActiveHighlight.TargetElementId : "";
        if (this.SourceCanvas != null) { this.SourceCanvas.SetWaveState(_ch1FreqHz, _ch1AmpNorm, _ch1PhaseRad, _ch1Timbre); }
        if (this.ScopeCanvas != null) { this.ScopeCanvas.SetWaveState(_ch1FreqHz, _ch1AmpNorm, _ch1PhaseRad, _ch1Timbre, hiId); }

        int freqInt = (int)(_ch1FreqHz + 0.5f);
        int ampPct = (int)(_ch1AmpNorm * 100.0f + 0.5f);
        float cyclesIn10Ms = _ch1FreqHz * 0.010f;
        string timbreCn = _ch1Timbre == 0 ? "音叉(纯音正弦波)" : (_ch1Timbre == 1 ? "长笛(奇偶泛音叠加)" : "小提琴(丰富锯齿泛音)");
        Ch1WaveFeatureText = "音色: " + timbreCn + " | 10 ms 窗口内包含 " + Fmt1(cyclesIn10Ms) + " 个完整周期（频率决定音调，振幅决定响度）";

        if (_activeRoute == 1)
        {
            TelemetryReadout = "Ch1 声学 | f = " + ("" + freqInt) + " Hz | A = " + ("" + ampPct) + "%";
        }
        RefreshActiveSnapshotJson();
        if (_activeRoute == 1) { SnapshotPreview = _stateCh1.SnapshotJson; }
        BindingEngine.Flush();
    }

    private void RefreshActiveSnapshotJson()
    {
        if (_stateCh5 != null)
        {
            float sVal = EvalCh5S(_ch5TSec);
            float vVal = EvalCh5V(_ch5TSec);
            string modeStr = _ch5Mode == 0 ? "stationary" : (_ch5Mode == 1 ? "uniform_linear" : (_ch5Mode == 2 ? "uniform_accel" : (_ch5Mode == 3 ? "free_drag" : "stop_segment")));
            _stateCh5.SnapshotJson = "{\"schema_version\":\"2.0.0\",\"chapter_id\":\"g8a_ch05\",\"lab_id\":\"ch05_dual_graph\",\"stage\":" + ("" + (_stateCh5.StageIndex + 1)) + ",\"state\":\"" + _stateCh5.MisconceptionStatus + "\",\"domain_state\":{\"mode\":\"" + modeStr + "\",\"t_s\":" + Fmt1(_ch5TSec) + ",\"s_m\":" + Fmt1(sVal) + ",\"v_ms\":" + Fmt1(vVal) + "}}";
        }
        if (_stateCh3 != null)
        {
            string blkStr = _ch3BlockUpper ? "top_half" : "none";
            string raysStr = _ch3BlockUpper ? "10" : "20";
            _stateCh3.SnapshotJson = "{\"schema_version\":\"2.0.0\",\"chapter_id\":\"g8a_ch03\",\"lab_id\":\"ch03_convex_lens\",\"stage\":" + ("" + (_stateCh3.StageIndex + 1)) + ",\"state\":\"" + _stateCh3.MisconceptionStatus + "\",\"domain_state\":{\"f_cm\":" + Fmt1(_ch3FCm) + ",\"u_cm\":" + Fmt1(_ch3UCm) + ",\"block_mask\":\"" + blkStr + "\",\"rays_reaching_image\":" + raysStr + ",\"image_completeness\":1.0}}";
        }
        if (_stateCh1 != null)
        {
            int freqInt = (int)(_ch1FreqHz + 0.5f);
            int ampPct = (int)(_ch1AmpNorm * 100.0f + 0.5f);
            _stateCh1.SnapshotJson = "{\"schema_version\":\"2.0.0\",\"chapter_id\":\"g8a_ch01\",\"lab_id\":\"ch01_oscilloscope\",\"stage\":" + ("" + (_stateCh1.StageIndex + 1)) + ",\"state\":\"" + _stateCh1.MisconceptionStatus + "\",\"domain_state\":{\"freq_hz\":" + ("" + freqInt) + ",\"amp_pct\":" + ("" + ampPct) + "}}";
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

    public void StepGame(float dt)
    {
        if (_activeRoute == 0) { return; }

        InquiryLabState st = ActiveState();
        if (st.StepHighlight(dt))
        {
            ApplyHighlightToCanvases();
        }

        if (_activeRoute == 5 && _ch5Playing)
        {
            float nextT = _ch5TSec + dt;
            if (nextT >= _ch5TMax)
            {
                nextT = _ch5TMax;
                _ch5Playing = false;
                Ch5PlayLabel = "播放";
            }
            SyncCh5AtTime(nextT);
        }
        else if (_activeRoute == 1 && _ch1Playing)
        {
            _ch1PhaseRad = _ch1PhaseRad + dt * (_ch1FreqHz / 440.0f) * 10.5f;
            if (_ch1PhaseRad > 628.3185f) { _ch1PhaseRad = _ch1PhaseRad - 628.3185f; }
            if (this.SourceCanvas != null) { this.SourceCanvas.SetWaveState(_ch1FreqHz, _ch1AmpNorm, _ch1PhaseRad, _ch1Timbre); }
            string hiId = (st.ActiveHighlight != null) ? st.ActiveHighlight.TargetElementId : "";
            if (this.ScopeCanvas != null) { this.ScopeCanvas.SetWaveState(_ch1FreqHz, _ch1AmpNorm, _ch1PhaseRad, _ch1Timbre, hiId); }
        }
    }
}

public MainWindow CreateMainWindow()
{
    return new MainWindow();
}
