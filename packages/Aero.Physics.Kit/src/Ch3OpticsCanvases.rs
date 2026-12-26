module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import Aero.UI.Motion;
import RealScript.Math;

// ============================================================================
// Chapter 3 Canvas: Convex Lens Optical Bench with AI Highlight Directives
// ============================================================================
public class StudioOpticalBenchCanvas : CustomDrawElement
{
    private BenchMaterials _materials = new BenchMaterials();
    public MotionView Device;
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
        _colLensStroke = ParseUtil.ParseColor("#FFB1DCEB");
        _colFlameOuter = ParseUtil.ParseColor("#FFEA580C");
        _colFlameInner = ParseUtil.ParseColor("#FFFACC15");
        _colBlocker = ParseUtil.ParseColor("#E80F172A");
        _colScreenCard = ParseUtil.ParseColor("#FFA2BACF");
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

        BenchSurface.Draw(dc, w, h);
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, PhysicsThemeTokens.GridLine(), 1.0f);
        dc.DrawText("光具座动态光路追踪（拖动左侧蜡烛或右侧光屏，实时观察光束汇聚与遮挡效应）", 14.0f, 10.0f, w - 28.0f, 20.0f, "Droid Sans Fallback", 12.0f, PhysicsThemeTokens.AxisInk());

        dc.DrawLine(24.0f, axisY, w - 24.0f, axisY, PhysicsThemeTokens.AxisInk(), 1.5f);

        float railY = h - 34.0f;
        BenchSurface.Rail(dc, 24.0f, railY - 12.0f, w - 48.0f);
        int mark = -40;
        while (mark <= 40)
        {
            float px = lensX + (float)mark * pxPerCm;
            dc.DrawLine(px, railY, px, railY + (mark % 5 == 0 ? 9.0f : 4.0f), PhysicsThemeTokens.AxisInk(), 1.0f);
            mark = mark + 1;
        }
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
        bool isAtFocus = Math.Absf(denom) < 0.05f;
        bool isReal = denom >= 0.05f;
        float imgDistCm = isAtFocus ? 999.0f : (ObjectDistCm * FocalCm) / denom;
        float mag = isAtFocus ? 0.0f : (-imgDistCm / ObjectDistCm);
        float imgX = lensX + imgDistCm * pxPerCm;
        float imgTipY = axisY - candleH * mag;
        float screenX = lensX + ScreenDistCm * pxPerCm;
        BenchSurface.Mount(dc, objX, tipY + 65.0f, railY - 12.0f);
        BenchSurface.Mount(dc, lensX, axisY + lensHalfH, railY - 12.0f);
        BenchSurface.Mount(dc, screenX, axisY + lensHalfH - 6.0f, railY - 12.0f);
        // Matte ground-glass plate in an upright frame. Its left projected
        // edge is the unchanged optical plane and the right edge shows depth.
        float plateW = Math.Clampf(w - screenX - 8.0f, 18.0f, 52.0f);
        _materials.Screen(dc, screenX - 3.0f, axisY - lensHalfH + 6.0f, plateW, (lensHalfH - 6.0f) * 2.0f);
        dc.DrawLine(screenX + plateW - 5.0f, axisY - lensHalfH + 13.0f, screenX + plateW - 5.0f, axisY + lensHalfH - 10.0f, ParseUtil.ParseColor("#E2657B89"), 2.0f);
        _materials.Metal(dc, screenX + plateW * 0.27f, axisY - lensHalfH + 8.0f, 12.0f, 7.0f, 1.5f);
        _materials.Metal(dc, screenX + plateW * 0.27f, axisY + lensHalfH - 15.0f, 12.0f, 7.0f, 1.5f);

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

        _materials.LensHolder(dc, lensX, axisY, lensHalfH);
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

        if (Device == null || !Device.IsSourceLoaded)
        {
            dc.FillRoundedRect(objX - 6.0f, axisY - candleH + 14.0f, 12.0f, candleH - 14.0f, 3.0f, 3.0f, PhysicsThemeTokens.CobaltPrimary());
            dc.FillEllipse(objX, tipY + 7.0f, 5.5f, 9.0f, _colFlameOuter);
            dc.FillEllipse(objX, tipY + 9.0f, 2.8f, 4.5f, _colFlameInner);
        }
        dc.DrawText("蜡烛 (拖动)", objX - 28.0f, tipY - 24.0f, 70.0f, 16.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.CobaltPrimary());

        if (isReal && Math.Absf(ScreenDistCm - imgDistCm) <= 0.8f)
        {
            float imageH = Math.Clampf(Math.Absf(candleH * mag), 10.0f, lensHalfH * 0.58f);
            float faceX = screenX + plateW * 0.41f;
            uint wax = BlockUpperHalf ? ParseUtil.ParseColor("#6F9A663F") : ParseUtil.ParseColor("#B6AD733C");
            uint flame = BlockUpperHalf ? ParseUtil.ParseColor("#7EE89639") : ParseUtil.ParseColor("#E9FF9D36");
            dc.FillRoundedRect(faceX - 3.1f, axisY + 3.0f, 6.2f, imageH - 3.0f, 1.4f, 1.4f, wax);
            dc.FillEllipse(faceX, axisY + imageH + 4.0f, 3.7f, 6.0f, flame);
        }
        else if (!isAtFocus && !isReal && imgX > 20.0f && imgX < lensX - 8.0f)
        {
            float vh = Math.Clampf(axisY - imgTipY, 16.0f, lensHalfH * 1.15f);
            DrawDashedLine(dc, imgX, axisY, imgX, axisY - vh, PhysicsThemeTokens.TealSecondary(), 2.5f);
            dc.StrokeEllipse(imgX, axisY - vh + 6.0f, 6.0f, 9.0f, PhysicsThemeTokens.TealSecondary(), 1.8f);
            dc.DrawText("正立放大虚像", imgX - 34.0f, axisY - vh - 18.0f, 84.0f, 16.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.TealSecondary());
        }

        dc.DrawLine(screenX, axisY - lensHalfH + 6.0f, screenX, axisY + lensHalfH - 6.0f, ParseUtil.ParseColor("#FFFCF8E7"), 2.0f);
        dc.DrawText("光屏 (拖动)", screenX - 28.0f, axisY - lensHalfH - 16.0f, 70.0f, 16.0f, "Droid Sans Fallback", 11.0f, _colScreenCard);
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

    private bool _atFocalPlane = false;
    public void SetPreview(bool hasReal, float mag, float blurPx, bool halfBlocked, bool highlightBrightness, bool atFocalPlane)
    {
        HasRealImage = hasReal;
        _atFocalPlane = atFocalPlane;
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

        string header = !HasRealImage ? "光屏观察" : (IsHalfBlocked ? "光屏实景（像完整 | 亮度 50%）" : "光屏实景（亮度 100%）");
        dc.DrawText(header, 12.0f, 8.0f, w - 24.0f, 18.0f, "Droid Sans Fallback", 11.0f, ParseUtil.ParseColor("#FF94A3B8"));

        float cx = w * 0.5f;
        float cy = h * 0.54f;

        if (!HasRealImage)
        {
            dc.DrawText("光屏无实像", cx - 34.0f, cy - 12.0f, 90.0f, 18.0f, "Droid Sans Fallback", 13.0f, ParseUtil.ParseColor("#FF38BDF8"));
            dc.DrawText(_atFocalPlane ? "u = f 出射光近似平行" : "u < f 折射光线发散成虚像", cx - 74.0f, cy + 12.0f, 160.0f, 16.0f, "Droid Sans Fallback", 11.0f, ParseUtil.ParseColor("#FF94A3B8"));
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
