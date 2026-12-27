module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Thin interactive animated dispatcher for Grade-8 Spring (Ch6-Ch10) modular renderers:
// Ch6DensityRenderer, Ch7ForceRenderer, Ch8DynamicsRenderer, Ch9FluidRenderer, Ch10CosmicRenderer.
// Supports live frame animation via StepAnim(dt), bidirectional mouse scrubbing on Ch9 F_buoy-h plot,
// and renders a semantic bottom control legend for ToggleA / ToggleB / ModeTag.
public class SpringLabCanvas : CustomDrawElement
{
    public int Chapter { get; set; } = 6;     // 6..10
    public int SubMode { get; set; } = 0;
    public float Gravity { get; set; } = 10.0f;
    public float ParamA { get; set; } = 0.0f;
    public float ParamB { get; set; } = 0.0f;
    public bool ToggleA { get; set; } = false;
    public bool ToggleB { get; set; } = false;
    public int ModeTag { get; set; } = 0;
    public string ControlHint { get; set; } = "";
    public float AnimClock { get; private set; } = 0.0f;
    public Action<float> OnDepthScrubbed;

    private bool _scrubbingDepth = false;

    public override string GetTypeName() { return "SpringLabCanvas"; }

    public void StepAnim(float dt)
    {
        AnimClock = AnimClock + dt;
        if (AnimClock > 628.3185f) { AnimClock = AnimClock - 628.3185f; }
        InvalidateDraw();
    }

    public void DrawArrow(DrawingContext dc, float x0, float y0, float x1, float y1, uint col, float thick)
    {
        float dx = x1 - x0;
        float dy = y1 - y0;
        float len = Math.Sqrtf(dx * dx + dy * dy);
        if (len < 2.0f) { return; }
        float ux = dx / len;
        float uy = dy / len;
        dc.DrawLine(x0, y0, x1, y1, col, thick);
        dc.DrawLine(x1, y1, x1 - 10.0f * ux + 4.5f * uy, y1 - 10.0f * uy - 4.5f * ux, col, thick);
        dc.DrawLine(x1, y1, x1 - 10.0f * ux - 4.5f * uy, y1 - 10.0f * uy + 4.5f * ux, col, thick);
    }

    public void DrawBackdrop(DrawingContext dc, float w, float h, string badge)
    {
        uint bg = ParseUtil.ParseColor("#FF091522");
        uint grid = ParseUtil.ParseColor("#FF132538");
        uint border = ParseUtil.ParseColor("#FF25425C");
        uint cyan = ParseUtil.ParseColor("#FF38D9F5");
        dc.FillRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, bg);
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, border, 1.1f);
        float gx = 40.0f;
        while (gx < w)
        {
            dc.DrawLine(gx, 0.0f, gx, h, grid, 0.7f);
            gx = gx + 40.0f;
        }
        float gy = 40.0f;
        while (gy < h)
        {
            dc.DrawLine(0.0f, gy, w, gy, grid, 0.7f);
            gy = gy + 40.0f;
        }
        dc.FillRoundedRect(14.0f, 12.0f, 380.0f, 26.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FF14273A"));
        dc.StrokeRoundedRect(14.0f, 12.0f, 380.0f, 26.0f, 6.0f, 6.0f, border, 1.0f);
        dc.DrawText(badge, 24.0f, 17.0f, 360.0f, 18.0f, "Droid Sans Fallback", 12.5f, cyan);

        string gTag = "g = " + LabPresetsCatalog.Fmt1(Gravity) + " N/kg";
        dc.FillRoundedRect(w - 134.0f, 12.0f, 120.0f, 26.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FF2B241A"));
        dc.StrokeRoundedRect(w - 134.0f, 12.0f, 120.0f, 26.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FF805D32"), 1.0f);
        dc.DrawText(gTag, w - 122.0f, 17.0f, 100.0f, 18.0f, "Droid Sans Fallback", 12.0f, ParseUtil.ParseColor("#FFFFB65E"));

        if (ControlHint != null && ControlHint != "" && h > 220.0f)
        {
            dc.FillRoundedRect(14.0f, h - 34.0f, w - 28.0f, 24.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FF112131"));
            dc.StrokeRoundedRect(14.0f, h - 34.0f, w - 28.0f, 24.0f, 6.0f, 6.0f, border, 0.9f);
            dc.DrawText(ControlHint, 24.0f, h - 29.0f, w - 48.0f, 17.0f, "Droid Sans Fallback", 11.2f, ParseUtil.ParseColor("#FF9DB1C6"));
        }
    }

    private void TryScrubCh9Plot(float localX, float localY)
    {
        if (Chapter != 9 || SubMode != 3) { return; }
        float depth = Ch9FluidRenderer.TryMapPlotToDepthCm(localX, localY, this.ActualWidth, this.ActualHeight);
        if (depth >= 0.0f)
        {
            ParamA = depth;
            InvalidateDraw();
            var cb = OnDepthScrubbed;
            if (cb != null) { cb(depth); }
        }
    }

    public override void OnMouseLeftButtonDown(MouseButtonEventArgs e)
    {
        if (Chapter == 9 && SubMode == 3)
        {
            float lx = e.X - this.LayoutX;
            float ly = e.Y - this.LayoutY;
            if (Ch9FluidRenderer.TryMapPlotToDepthCm(lx, ly, this.ActualWidth, this.ActualHeight) >= 0.0f)
            {
                _scrubbingDepth = true;
                this.CaptureMouse();
                TryScrubCh9Plot(lx, ly);
                e.Handled = true;
            }
        }
    }

    public override void OnMouseMove(MouseEventArgs e)
    {
        if (!_scrubbingDepth) { return; }
        TryScrubCh9Plot(e.X - this.LayoutX, e.Y - this.LayoutY);
        e.Handled = true;
    }

    public override void OnMouseLeftButtonUp(MouseButtonEventArgs e)
    {
        if (!_scrubbingDepth) { return; }
        _scrubbingDepth = false;
        this.ReleaseMouseCapture();
        e.Handled = true;
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth;
        float h = this.ActualHeight;
        if (w < 120.0f || h < 120.0f) { return; }

        if (Chapter == 6) { Ch6DensityRenderer.Render(dc, this, w, h); return; }
        if (Chapter == 7) { Ch7ForceRenderer.Render(dc, this, w, h); return; }
        if (Chapter == 8) { Ch8DynamicsRenderer.Render(dc, this, w, h); return; }
        if (Chapter == 9) { Ch9FluidRenderer.Render(dc, this, w, h); return; }
        Ch10CosmicRenderer.Render(dc, this, w, h);
    }
}
