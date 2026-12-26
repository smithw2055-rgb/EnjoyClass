module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// ============================================================================
// Chapter 2 Canvas: Light Phenomena (Plane Mirror / Reflection / Pinhole)
// ============================================================================
public class StudioLightPhenomenaCanvas : CustomDrawElement
{
    private BenchMaterials _materials = new BenchMaterials();
    public int SubMode { get; set; } = 0; // 0=PlaneMirror, 1=Reflection, 2=Pinhole
    public float MirrorUCm { get; set; } = 80.0f;
    public float ReflectSurfaceDeg { get; set; } = 30.0f;
    public float MirrorRotDeg { get; set; } = 0.0f;
    public float PinholeApertureMm { get; set; } = 2.0f;
    public int PinholeShape { get; set; } = 1; // 0=circle, 1=triangle, 2=square
    public bool ShadowCompare { get; set; } = false;
    public bool PaperFolded { get; set; } = false;
    public float AnimTime { get; set; } = 0.0f;
    public string ActiveHighlightId { get; set; } = "";
    public Action<float> OnMirrorUCmDragged;

    private bool _dragging = false;
    private uint _colMirror = 0u;
    private uint _colVirtual = 0u;
    private uint _colCone = 0u;
    private uint _colDarkShadow = 0u;

    public StudioLightPhenomenaCanvas() : base()
    {
        this.Focusable = true;
        _colMirror = ParseUtil.ParseColor("#FF0284C7");
        _colVirtual = ParseUtil.ParseColor("#CC0D9488");
        _colCone = ParseUtil.ParseColor("#66EA580C");
        _colDarkShadow = ParseUtil.ParseColor("#CC0F172A");
    }

    public override string GetTypeName()
    {
        return "StudioLightPhenomenaCanvas";
    }

    public void SetCh2State(int subMode, float mirrorUCm, float surfDeg, float rotDeg, float apMm, int shape, bool shadowCmp, string hiId)
    {
        SubMode = subMode;
        MirrorUCm = mirrorUCm;
        ReflectSurfaceDeg = surfDeg;
        MirrorRotDeg = rotDeg;
        PinholeApertureMm = apMm;
        PinholeShape = shape;
        ShadowCompare = shadowCmp;
        ActiveHighlightId = hiId;
        InvalidateDraw();
    }

    public void SetAnimTime(float animTime)
    {
        AnimTime = animTime;
        InvalidateDraw();
    }

    private float Frac01(float x)
    {
        float y = x - (float)((int)x);
        if (y < 0.0f) { y = y + 1.0f; }
        return y;
    }

    private void DrawLightPulse(DrawingContext dc, float x1, float y1, float x2, float y2, float tNorm, uint col, float r)
    {
        float px = x1 + (x2 - x1) * tNorm;
        float py = y1 + (y2 - y1) * tNorm;
        float env = Math.Sinf(tNorm * 3.14159f);
        if (env < 0.05f) { return; }
        dc.PushOpacity(env * 0.45f);
        dc.FillEllipse(px, py, r * 2.2f, r * 2.2f, col);
        dc.PopOpacity();
        dc.PushOpacity(Math.Clampf(env * 1.1f, 0.0f, 1.0f));
        dc.FillEllipse(px, py, r, r, ParseUtil.ParseColor("#FFFFFFFF"));
        dc.PopOpacity();
    }

    private void DragMirrorFromLocalX(float localX)
    {
        if (SubMode != 0) { return; }
        float w = this.ActualWidth > 200.0f ? this.ActualWidth : 820.0f;
        float mirrorX = w * 0.50f;
        float spanPx = mirrorX - 56.0f;
        if (spanPx < 40.0f) { return; }
        float distNorm = Math.Clampf((mirrorX - localX) / spanPx, 0.125f, 1.0f);
        float newU = distNorm * 320.0f;
        MirrorUCm = newU;
        InvalidateDraw();
        var cb = this.OnMirrorUCmDragged;
        if (cb != null) { cb(newU); }
    }

    public override void OnMouseLeftButtonDown(MouseButtonEventArgs e)
    {
        if (SubMode == 0)
        {
            _dragging = true;
            this.Focus();
            DragMirrorFromLocalX(e.X - this.LayoutX);
            e.Handled = true;
        }
    }

    public override void OnMouseMove(MouseEventArgs e)
    {
        if (_dragging && SubMode == 0)
        {
            DragMirrorFromLocalX(e.X - this.LayoutX);
            e.Handled = true;
        }
    }

    public override void OnMouseLeftButtonUp(MouseButtonEventArgs e)
    {
        _dragging = false;
        e.Handled = true;
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth > 200.0f ? this.ActualWidth : 820.0f;
        float h = this.ActualHeight > 160.0f ? this.ActualHeight : 440.0f;

        BenchSurface.DrawBlueprint(dc, w, h);

        if (SubMode == 0)
        {
            RenderPlaneMirror(dc, w, h);
        }
        else if (SubMode == 1)
        {
            RenderReflectionProtractor(dc, w, h);
        }
        else
        {
            RenderPinholeShadow(dc, w, h);
        }
    }

    private void RenderPlaneMirror(DrawingContext dc, float w, float h)
    {
        dc.DrawText("双视角平面镜成像沙箱（在镜前左右拖动人物：观察上方像高恒等 160 cm 与下方人眼视角变化）", 14.0f, 10.0f, w - 28.0f, 20.0f, "Droid Sans Fallback", 12.0f, PhysicsThemeTokens.AxisInk());

        float midY = h * 0.52f;
        float mirrorX = w * 0.50f;
        float spanPx = mirrorX - 56.0f;
        float frac = Math.Clampf(MirrorUCm / 320.0f, 0.125f, 1.0f);
        float dx = frac * spanPx;
        float objX = mirrorX - dx;
        float imgX = mirrorX + dx;

        // Top half: Symmetric Ruler View
        float floorY = midY - 24.0f;
        float personH = 92.0f;
        dc.DrawLine(28.0f, floorY, w - 28.0f, floorY, PhysicsThemeTokens.GridLine(), 1.5f);
        _materials.Metal(dc, mirrorX - 19.0f, floorY + 1.0f, 38.0f, 8.0f, 2.5f);
        _materials.GlassFace(dc, mirrorX - 7.5f, 51.0f, 15.0f, floorY - 51.0f, 3.0f);
        dc.DrawLine(mirrorX, 50.0f, mirrorX, floorY, _colMirror, 1.5f);
        dc.DrawText("平面镜 (90度)", mirrorX - 38.0f, 36.0f, 86.0f, 16.0f, "Droid Sans Fallback", 11.0f, _colMirror);

        // Object (cobalt)
        dc.FillRoundedRect(objX - 10.0f, floorY - personH, 20.0f, personH, 4.0f, 4.0f, PhysicsThemeTokens.CobaltPrimary());
        dc.FillEllipse(objX, floorY - personH - 10.0f, 9.0f, 9.0f, PhysicsThemeTokens.CobaltPrimary());
        dc.DrawText("人 (物高 160cm)", objX - 42.0f, floorY + 4.0f, 96.0f, 16.0f, "Droid Sans Fallback", 10.5f, PhysicsThemeTokens.CobaltPrimary());

        // Symmetric virtual image (teal dashed outline, IDENTICAL height!)
        dc.StrokeRoundedRect(imgX - 10.0f, floorY - personH, 20.0f, personH, 4.0f, 4.0f, _colVirtual, 2.2f);
        dc.StrokeEllipse(imgX, floorY - personH - 10.0f, 9.0f, 9.0f, _colVirtual, 2.0f);
        dc.DrawText("虚像 (像高 160cm)", imgX - 46.0f, floorY + 4.0f, 108.0f, 16.0f, "Droid Sans Fallback", 10.5f, _colVirtual);

        // Height ruler bar next to virtual image
        float rulerX = imgX + 24.0f;
        uint rulerCol = (ActiveHighlightId == "mirror_ruler_height") ? PhysicsThemeTokens.PulseOrangeStroke() : PhysicsThemeTokens.TealSecondary();
        float rulerW = (ActiveHighlightId == "mirror_ruler_height") ? 3.2f : 1.8f;
        dc.DrawLine(rulerX, floorY - personH - 18.0f, rulerX, floorY, rulerCol, rulerW);
        dc.DrawLine(rulerX - 5.0f, floorY - personH - 18.0f, rulerX + 5.0f, floorY - personH - 18.0f, rulerCol, rulerW);
        dc.DrawLine(rulerX - 5.0f, floorY, rulerX + 5.0f, floorY, rulerCol, rulerW);
        dc.DrawText("标尺 160cm", rulerX + 6.0f, floorY - personH * 0.55f, 76.0f, 16.0f, "Droid Sans Fallback", 10.5f, rulerCol);

        // Equal distance ticks u = v + animated light reflection pulse at eye height
        float eyeLevelY = floorY - personH - 10.0f;
        dc.DrawLine(objX, floorY - 12.0f, imgX, floorY - 12.0f, PhysicsThemeTokens.SlateMuted(), 1.2f);
        DrawLightPulse(dc, objX, eyeLevelY, mirrorX, eyeLevelY, Frac01(AnimTime * 0.85f), PhysicsThemeTokens.CobaltPrimary(), 3.2f);
        DrawLightPulse(dc, mirrorX, eyeLevelY, objX, eyeLevelY, Frac01(AnimTime * 0.85f + 0.50f), PhysicsThemeTokens.TealSecondary(), 3.0f);

        // Divider
        dc.DrawLine(20.0f, midY + 12.0f, w - 20.0f, midY + 12.0f, PhysicsThemeTokens.GridLine(), 1.0f);

        // Bottom half: Eye Visual Angle Cone
        float eyeY = midY + (h - midY) * 0.55f;
        float eyeX = 86.0f;
        float imgDistPx = 110.0f + frac * (w - 220.0f);
        float farImgX = eyeX + imgDistPx;
        float halfH = 44.0f;

        uint coneCol = (ActiveHighlightId == "eye_visual_angle_cone") ? PhysicsThemeTokens.PulseOrangeStroke() : PhysicsThemeTokens.AmberAccent();
        float coneW = (ActiveHighlightId == "eye_visual_angle_cone") ? 3.0f : 1.8f;
        dc.DrawLine(eyeX, eyeY, farImgX, eyeY - halfH, coneCol, coneW);
        dc.DrawLine(eyeX, eyeY, farImgX, eyeY + halfH, coneCol, coneW);
        DrawLightPulse(dc, farImgX, eyeY - halfH, eyeX, eyeY, Frac01(AnimTime * 0.72f), coneCol, 2.8f);
        DrawLightPulse(dc, farImgX, eyeY + halfH, eyeX, eyeY, Frac01(AnimTime * 0.72f + 0.50f), coneCol, 2.8f);
        dc.DrawLine(farImgX, eyeY - halfH, farImgX, eyeY + halfH, _colVirtual, 3.0f);
        dc.FillEllipse(eyeX, eyeY, 10.0f, 10.0f, PhysicsThemeTokens.CobaltPrimary());
        dc.DrawText("人眼视角锥（距像总距离 u + v 越大，进入眼球张角越小）", 16.0f, midY + 20.0f, w - 32.0f, 18.0f, "Droid Sans Fallback", 11.5f, PhysicsThemeTokens.AxisInk());
    }

    private void RenderReflectionProtractor(DrawingContext dc, float w, float h)
    {
        dc.DrawText("光的反射  ·  以法线为 0°，左右对称读数。固定入射方向，转动镜面观察反射光线。", 14.0f, 10.0f, w - 28.0f, 20.0f, "Droid Sans Fallback", 12.0f, PhysicsThemeTokens.AxisInk());

        float cx = w * 0.50f;
        float cy = h * 0.61f;
        float rProtractor = Math.Clampf(h * 0.45f, 104.0f, 216.0f);
        float degToRad = 0.01745329f;

        // Mirror plane rotated by MirrorRotDeg
        float rotRad = MirrorRotDeg * degToRad;
        float tangentX = Math.Cosf(rotRad);
        float tangentY = Math.Sinf(rotRad);
        // A single acrylic silhouette avoids repeated translucent overlaps.
        uint rim = ParseUtil.ParseColor("#C9D2E7F4");
        string plate = "M 0 100 C 0 44.772 44.772 0 100 0 C 155.228 0 200 44.772 200 100 Z";
        dc.PushTransform(cx, cy, 1.0f, 1.0f, MirrorRotDeg);
        dc.DrawPath(plate, -rProtractor, -rProtractor, 2.0f * rProtractor, rProtractor,
            ParseUtil.ParseColor("#525A88A3"), ParseUtil.ParseColor("#80BDD6E4"), 1.0f);
        dc.PopTransform();
        BenchSurface.Mount(dc, cx, cy, cy + 78.0f);
        BenchSurface.Rail(dc, cx - rProtractor - 40.0f, cy + 78.0f, 2.0f * rProtractor + 80.0f);
        float prevX = cx - tangentX * rProtractor;
        float prevY = cy - tangentY * rProtractor;
        int degree = -90;
        while (degree <= 90)
        {
            float a = rotRad + (float)degree * degToRad;
            float ux = Math.Sinf(a);
            float uy = -Math.Cosf(a);
            bool major = degree % 10 == 0;
            float len = major ? 14.0f : (degree % 5 == 0 ? 9.0f : 4.0f);
            float edgeX = cx + ux * rProtractor;
            float edgeY = cy + uy * rProtractor;
            dc.DrawLine(prevX, prevY, edgeX, edgeY, rim, 2.0f);
            prevX = edgeX;
            prevY = edgeY;
            float inner = rProtractor - len;
            dc.DrawLine(cx + ux * inner, cy + uy * inner, cx + ux * rProtractor, cy + uy * rProtractor, major ? PhysicsThemeTokens.AxisInk() : rim, 1.0f);
            if (major && degree != 0 && degree != -90 && degree != 90)
            {
                float labelR = rProtractor - 26.0f;
                dc.DrawText("" + (degree < 0 ? -degree : degree), cx + ux * labelR - 7.0f, cy + uy * labelR - 7.0f, 22.0f, 16.0f, "Droid Sans Fallback", 10.0f, PhysicsThemeTokens.AxisInk());
            }
            degree = degree + 1;
        }
        float mx = Math.Cosf(rotRad) * (rProtractor + 30.0f);
        float my = Math.Sinf(rotRad) * (rProtractor + 30.0f);
        dc.DrawLine(cx - mx, cy - my + 9.0f, cx + mx, cy + my + 9.0f, ParseUtil.ParseColor("#FF536978"), 13.0f);
        dc.DrawLine(cx - mx, cy - my + 4.0f, cx + mx, cy + my + 4.0f, ParseUtil.ParseColor("#FFA6BFCB"), 6.0f);
        dc.DrawLine(cx - mx, cy - my, cx + mx, cy + my, ParseUtil.ParseColor("#FFE1FBFF"), 2.5f);
        BenchSurface.Bolt(dc, cx, cy + 9.0f);

        // Normal axis (perpendicular to mirror, 0 deg reference)
        float nx = Math.Sinf(rotRad) * (rProtractor + 16.0f);
        float ny = -Math.Cosf(rotRad) * (rProtractor + 16.0f);
        uint normalCol = (ActiveHighlightId == "normal_zero_axis") ? PhysicsThemeTokens.PulseOrangeStroke() : PhysicsThemeTokens.CobaltPrimary();
        float normalW = (ActiveHighlightId == "normal_zero_axis") ? 3.5f : 2.0f;
        dc.DrawLine(cx, cy, cx + nx, cy + ny, normalCol, normalW);
        dc.DrawText("法线 0度基准", cx + nx - 34.0f, cy + ny - 20.0f, 92.0f, 16.0f, "Droid Sans Fallback", 11.0f, normalCol);

        // Incident ray: base angle from original normal = 90 - ReflectSurfaceDeg
        float baseIncDeg = 90.0f - ReflectSurfaceDeg;
        float incWorldRad = (-90.0f - baseIncDeg) * degToRad;
        float ix = cx + Math.Cosf(incWorldRad) * (rProtractor + 10.0f);
        float iy = cy + Math.Sinf(incWorldRad) * (rProtractor + 10.0f);

        float dx = Math.Cosf(incWorldRad);
        float dy = Math.Sinf(incWorldRad);
        dc.DrawLine(ix, iy, ix + dx * 75.0f, iy + dy * 75.0f, ParseUtil.ParseColor("#FF354957"), 24.0f);
        dc.DrawLine(ix, iy, ix + dx * 75.0f, iy + dy * 75.0f, ParseUtil.ParseColor("#FF93ABBD"), 19.0f);
        dc.DrawLine(ix - dy * 5.0f, iy + dx * 5.0f, ix + dx * 75.0f - dy * 5.0f, iy + dy * 75.0f + dx * 5.0f, ParseUtil.ParseColor("#FFD8EBF5"), 4.0f);
        int band = 0;
        while (band < 6)
        {
            float offset = 48.0f + 4.0f * (float)band;
            float bx = ix + dx * offset;
            float by = iy + dy * offset;
            dc.DrawLine(bx - dy * 11.0f, by + dx * 11.0f, bx + dy * 11.0f, by - dx * 11.0f, ParseUtil.ParseColor("#FF273B48"), 2.5f);
            band = band + 1;
        }
        // Rotating emitter carrier: all parts share the same optical zero.
        float sx = ix + dx * 59.0f;
        float sy = iy + dy * 59.0f;
        dc.DrawLine(sx - dy * 34.0f, sy + dx * 34.0f, sx + dy * 26.0f, sy - dx * 26.0f, ParseUtil.ParseColor("#FF415569"), 11.0f);
        dc.DrawLine(sx - dy * 34.0f, sy + dx * 34.0f, sx + dy * 26.0f, sy - dx * 26.0f, ParseUtil.ParseColor("#FF8EA8BA"), 5.0f);
        dc.DrawLine(sx - dy * 23.0f, sy + dx * 23.0f, sx + dy * 15.0f, sy - dx * 15.0f, ParseUtil.ParseColor("#FF283D51"), 1.8f);
        BenchSurface.Bolt(dc, sx - dy * 27.0f, sy + dx * 27.0f);
        BenchSurface.Bolt(dc, sx + dy * 19.0f, sy - dx * 19.0f);
        dc.FillEllipse(ix, iy, 9.5f, 9.5f, ParseUtil.ParseColor("#FF344956"));
        _materials.Flame(dc, ix, iy, 0.66f);
        dc.DrawLine(ix, iy, cx, cy, ParseUtil.ParseColor("#16FF5645"), 13.0f);
        dc.DrawLine(ix, iy, cx, cy, ParseUtil.ParseColor("#90FF6455"), 4.4f);
        dc.DrawLine(ix, iy, cx, cy, ParseUtil.ParseColor("#FFFFDDD4"), 1.25f);
        DrawLightPulse(dc, ix, iy, cx, cy, Frac01(AnimTime * 1.15f), ParseUtil.ParseColor("#FFFF6455"), 3.2f);
        dc.DrawText("入射光线", ix - 24.0f + dy * 34.0f, iy - 7.0f - dx * 34.0f, 72.0f, 16.0f, "Droid Sans Fallback", 11.0f, ParseUtil.ParseColor("#FFFF9889"));

        // Reflected ray: rotated by +2*MirrorRotDeg from symmetric baseline
        float effInc = Math.Clampf(baseIncDeg + MirrorRotDeg, 0.0f, 89.0f);
        float refWorldRad = (-90.0f + effInc + MirrorRotDeg) * degToRad;
        float rx = cx + Math.Cosf(refWorldRad) * (rProtractor + 10.0f);
        float ry = cy + Math.Sinf(refWorldRad) * (rProtractor + 10.0f);
        // Paper is a detector, not a mirror. Folding it never changes the
        // incident ray or the direction predicted by the reflection law.
        float wingW = rProtractor * 0.38f;
        float wingY = cy - rProtractor * 0.64f;
        if (PaperFolded)
        {
            dc.PushTransform(cx, cy, 1.0f, 1.0f, MirrorRotDeg);
            dc.DrawPath("M 0 0 L 64 43 L 64 100 L 0 100 Z", 4.0f, wingY - cy, wingW, cy - wingY,
                ParseUtil.ParseColor("#B946596A"), ParseUtil.ParseColor("#BDACC4CE"), 1.4f);
            dc.PopTransform();
            // Faint dashed reflected ray still exists in air off the folded paperboard
            dc.DrawLine(cx, cy, rx, ry, ParseUtil.ParseColor("#44FFA34F"), 1.6f);
            dc.DrawText("右纸板折离 · 板上无光迹", cx + 15.0f, wingY - 23.0f, 167.0f, 20.0f, "Droid Sans Fallback", 11.5f, PhysicsThemeTokens.AxisInk());
        }
        else
        {
            dc.DrawText("右纸板展开 · 可见反射光迹", cx + 15.0f, wingY - 23.0f, 174.0f, 20.0f, "Droid Sans Fallback", 11.5f, PhysicsThemeTokens.AxisInk());
            dc.DrawLine(cx, cy, rx, ry, ParseUtil.ParseColor("#34FF983D"), 10.0f);
            dc.DrawLine(cx, cy, rx, ry, ParseUtil.ParseColor("#A8FFA34F"), 4.5f);
            dc.DrawLine(cx, cy, rx, ry, ParseUtil.ParseColor("#FFFFDEC1"), 1.25f);
            dc.DrawText("反射光线", rx - 20.0f, ry - 18.0f, 72.0f, 16.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.AmberAccent());
        }
    }

    private void RenderPinholeShadow(DrawingContext dc, float w, float h)
    {
        dc.DrawText("小孔成像孔径渐变与影子对比（1-8mm 成清晰倒立像与孔形无关 | 拉大至 40mm 糊成孔形亮斑）", 14.0f, 10.0f, w - 28.0f, 20.0f, "Droid Sans Fallback", 12.0f, PhysicsThemeTokens.AxisInk());

        float axisY = h * 0.56f;
        float candleX = w * 0.16f;
        float boardX = w * 0.46f;
        float screenX = w * 0.80f;
        float candleH = 68.0f;

        // Candle
        _materials.Metal(dc, candleX - 19.0f, axisY - 2.0f, 38.0f, 10.0f, 3.0f);
        _materials.Wood(dc, candleX - 8.0f, axisY - candleH + 16.0f, 16.0f, candleH - 16.0f);
        dc.FillRoundedRect(candleX - 6.0f, axisY - candleH + 17.0f, 12.0f, candleH - 19.0f, 2.0f, 2.0f, ParseUtil.ParseColor("#B8FFF1C8"));
        dc.DrawLine(candleX, axisY - candleH + 9.0f, candleX, axisY - candleH + 19.0f, ParseUtil.ParseColor("#FF453127"), 1.8f);
        float flScale = 1.0f + Math.Sinf(AnimTime * 10.5f) * 0.08f;
        _materials.Flame(dc, candleX, axisY - candleH + 8.0f, flScale);
        dc.DrawText("发光烛焰", candleX - 24.0f, axisY + 14.0f, 68.0f, 16.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.CobaltPrimary());

        if (ShadowCompare)
        {
            // Opaque disc blocking light -> tangent rays from flame tip (candleX, tipY) graze disc edges to screen!
            float tipY = axisY - candleH + 8.0f;
            float discTopY = axisY - 46.0f;
            float discBotY = axisY + 22.0f;
            float kRatio = (screenX - candleX) / (boardX - candleX);
            float shadowTopY = tipY + (discTopY - tipY) * kRatio;
            float shadowBotY = tipY + (discBotY - tipY) * kRatio;
            dc.FillEllipse(boardX, axisY - 12.0f, 15.5f, 35.5f, ParseUtil.ParseColor("#AA64748B"));
            dc.FillEllipse(boardX, axisY - 12.0f, 14.0f, 34.0f, ParseUtil.ParseColor("#EB060B14"));
            dc.DrawText("不透明挡板", boardX - 30.0f, axisY + 30.0f, 76.0f, 16.0f, "Droid Sans Fallback", 10.5f, PhysicsThemeTokens.AxisInk());
            dc.DrawLine(candleX, tipY, screenX, shadowTopY, _colCone, 1.6f);
            dc.DrawLine(candleX, tipY, screenX, shadowBotY, _colCone, 1.6f);
            DrawLightPulse(dc, candleX, tipY, boardX, discTopY, Frac01(AnimTime * 0.90f), PhysicsThemeTokens.AmberAccent(), 2.8f);
            DrawLightPulse(dc, candleX, tipY, boardX, discBotY, Frac01(AnimTime * 0.90f + 0.4f), PhysicsThemeTokens.AmberAccent(), 2.8f);
            _materials.Screen(dc, screenX - 5.0f, axisY - 96.0f, 21.0f, 192.0f);
            dc.FillEllipse(screenX + 46.0f, axisY - 6.0f, 37.5f, 53.5f, ParseUtil.ParseColor("#66475569"));
            dc.FillEllipse(screenX + 46.0f, axisY - 6.0f, 36.0f, 52.0f, ParseUtil.ParseColor("#F004070D"));
            dc.DrawText("影子 = 光线被挡住的暗区", screenX - 54.0f, axisY + 106.0f, 160.0f, 16.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.AmberAccent());
            return;
        }

        // Pinhole barrier with variable opening
        float gapHalf = Math.Clampf(PinholeApertureMm * 0.85f, 3.0f, 44.0f);
        _materials.Metal(dc, boardX - 7.0f, axisY - 110.0f, 14.0f, 110.0f - gapHalf, 2.0f);
        _materials.Metal(dc, boardX - 7.0f, axisY + gapHalf, 14.0f, 110.0f - gapHalf, 2.0f);
        dc.DrawLine(boardX + 4.0f, axisY - 106.0f, boardX + 4.0f, axisY - gapHalf - 1.0f, ParseUtil.ParseColor("#FF142131"), 6.0f);
        dc.DrawLine(boardX + 4.0f, axisY + gapHalf + 1.0f, boardX + 4.0f, axisY + 106.0f, ParseUtil.ParseColor("#FF142131"), 6.0f);
        string shapeStr = PinholeShape == 0 ? "圆形孔" : (PinholeShape == 1 ? "三角形孔" : "方形孔");
        dc.DrawText(shapeStr, boardX - 24.0f, axisY + 114.0f, 70.0f, 16.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.AxisInk());

        // The physical board is side-on; a face-on inspection inset shows
        // the selected aperture without moving the plate or the screen.
        float insetX = boardX;
        float insetY = axisY - 155.0f;
        _materials.Metal(dc, insetX - 27.0f, insetY - 26.0f, 54.0f, 49.0f, 4.0f);
        dc.FillRoundedRect(insetX - 22.0f, insetY - 22.0f, 44.0f, 42.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#FF172838"));
        float opening = Math.Clampf(PinholeApertureMm * 0.26f, 4.0f, 15.0f);
        uint faceLight = ParseUtil.ParseColor("#FFCF9961");
        if (PinholeShape == 0)
        {
            dc.FillEllipse(insetX, insetY, opening, opening, faceLight);
        }
        else if (PinholeShape == 1)
        {
            dc.DrawPath("M 50 0 L 100 100 L 0 100 Z", insetX - opening, insetY - opening, opening * 2.0f, opening * 2.0f,
                faceLight, 0u, 0.0f);
        }
        else
        {
            dc.FillRoundedRect(insetX - opening, insetY - opening, opening * 2.0f, opening * 2.0f, 0.0f, 0.0f, faceLight);
        }
        dc.DrawText("孔板正视（放大）", insetX - 47.0f, insetY - 46.0f, 104.0f, 16.0f, "Droid Sans Fallback", 10.0f, PhysicsThemeTokens.AxisInk());

        // Crossing straight rays passing EXACTLY through pinhole center (boardX, axisY)
        float tipY0 = axisY - candleH + 8.0f;
        float baseY0 = axisY + 34.0f;
        float kPin = (screenX - boardX) / (boardX - candleX);
        float imgTipScrY = axisY + (axisY - tipY0) * kPin;
        float imgBaseScrY = axisY + (axisY - baseY0) * kPin;
        dc.DrawLine(candleX, tipY0, screenX, imgTipScrY, PhysicsThemeTokens.AmberAccent(), 1.8f);
        dc.DrawLine(candleX, baseY0, screenX, imgBaseScrY, PhysicsThemeTokens.CobaltPrimary(), 1.8f);
        int pr = 0;
        while (pr < 3)
        {
            float pt = Frac01(AnimTime * 0.72f + (float)pr * 0.333f);
            DrawLightPulse(dc, candleX, tipY0, screenX, imgTipScrY, pt, PhysicsThemeTokens.AmberAccent(), 3.0f);
            DrawLightPulse(dc, candleX, baseY0, screenX, imgBaseScrY, Frac01(pt + 0.16f), PhysicsThemeTokens.CobaltPrimary(), 3.0f);
            pr = pr + 1;
        }

        // Screen + resulting image / spot
        _materials.Screen(dc, screenX - 5.0f, axisY - 104.0f, 21.0f, 208.0f);
        float px = screenX + 48.0f;
        dc.FillRoundedRect(px - 37.0f, axisY - 61.0f, 74.0f, 121.0f, 5.0f, 5.0f, ParseUtil.ParseColor("#D5162637"));
        dc.StrokeRoundedRect(px - 37.0f, axisY - 61.0f, 74.0f, 121.0f, 5.0f, 5.0f, ParseUtil.ParseColor("#7F95B6C9"), 1.1f);
        dc.DrawText("光屏正视", px - 24.0f, axisY - 79.0f, 65.0f, 16.0f, "Droid Sans Fallback", 10.5f, PhysicsThemeTokens.AxisInk());
        if (PinholeApertureMm <= 8.0f)
        {
            // Sharp inverted flame independent of aperture shape
            dc.FillRoundedRect(px - 6.0f, axisY - 46.0f, 12.0f, 48.0f, 3.0f, 3.0f, PhysicsThemeTokens.CobaltPrimary());
            dc.FillEllipse(px, axisY + 12.0f, 7.0f, 11.0f, PhysicsThemeTokens.AmberAccent());
            dc.DrawText("清晰倒立实像", px - 36.0f, axisY + 34.0f, 88.0f, 16.0f, "Droid Sans Fallback", 10.5f, PhysicsThemeTokens.TealSecondary());
        }
        else
        {
            // Spot scales monotonically with aperture diameter; 8..25 mm transitions into blurred patch
            float spotR = Math.Clampf(12.0f + (PinholeApertureMm - 8.0f) * 0.72f, 12.0f, 34.0f);
            uint spotFill = PinholeApertureMm < 25.0f ? ParseUtil.ParseColor("#55EA580C") : _colCone;
            if (PinholeShape == 0)
            {
                dc.FillEllipse(px, axisY, spotR, spotR, spotFill);
            }
            else if (PinholeShape == 2)
            {
                dc.FillRoundedRect(px - spotR * 0.92f, axisY - spotR * 0.92f, spotR * 1.84f, spotR * 1.84f, 3.0f, 3.0f, spotFill);
            }
            else
            {
                dc.DrawPath("M 50 0 L 100 100 L 0 100 Z", px - spotR, axisY - spotR, spotR * 2.0f, spotR * 2.0f,
                    spotFill, PhysicsThemeTokens.AmberAccent(), 1.8f);
            }
            string apMsg = PinholeApertureMm < 25.0f ? "孔变大: 模糊过渡光斑" : "孔太大: 糊成孔形亮斑";
            dc.DrawText(apMsg, px - 56.0f, axisY + 42.0f, 124.0f, 16.0f, "Droid Sans Fallback", 10.5f, PhysicsThemeTokens.AmberAccent());
        }
    }
}
