module EnjoyClass.Studio;

import Aero.Native;
import Aero.UI;
import Aero.Physics.Kit;
import RealScript.Math;



// Material palette for apparatus drawn at live experiment coordinates.
// Brushes are owned by the canvas, not recreated for every rendered frame.
public class BenchMaterials
{
    private LinearGradientBrush _metal;
    private LinearGradientBrush _tintedGlass;
    private LinearGradientBrush _ceramic;
    private LinearGradientBrush _wood;
    private RadialGradientBrush _ember;
    private RadialGradientBrush _droplet;

    public BenchMaterials()
    {
        _metal = new LinearGradientBrush(0.0f, 0.0f, 0.86f, 1.0f);
        _metal.AddStop(ParseUtil.ParseColor("#FFF1F7F9"), 0.0f);
        _metal.AddStop(ParseUtil.ParseColor("#FF94B0BF"), 0.26f);
        _metal.AddStop(ParseUtil.ParseColor("#FF3D5467"), 0.65f);
        _metal.AddStop(ParseUtil.ParseColor("#FF728D9E"), 0.91f);
        _metal.AddStop(ParseUtil.ParseColor("#FF263947"), 1.0f);
        _tintedGlass = new LinearGradientBrush(0.0f, 0.04f, 0.94f, 0.55f);
        _tintedGlass.AddStop(ParseUtil.ParseColor("#9CE2F8FF"), 0.0f);
        _tintedGlass.AddStop(ParseUtil.ParseColor("#355CABCF"), 0.24f);
        _tintedGlass.AddStop(ParseUtil.ParseColor("#112F6C91"), 0.53f);
        _tintedGlass.AddStop(ParseUtil.ParseColor("#476EADC9"), 0.79f);
        _tintedGlass.AddStop(ParseUtil.ParseColor("#98B8E3F4"), 1.0f);
        _ceramic = new LinearGradientBrush(0.0f, 0.0f, 0.94f, 1.0f);
        _ceramic.AddStop(ParseUtil.ParseColor("#FFF5F5E7"), 0.0f);
        _ceramic.AddStop(ParseUtil.ParseColor("#FFD1DFE1"), 0.44f);
        _ceramic.AddStop(ParseUtil.ParseColor("#FF8B9CA7"), 1.0f);
        _wood = new LinearGradientBrush(0.0f, 0.0f, 0.12f, 1.0f);
        _wood.AddStop(ParseUtil.ParseColor("#FFDBB185"), 0.0f);
        _wood.AddStop(ParseUtil.ParseColor("#FF8A5A39"), 0.3f);
        _wood.AddStop(ParseUtil.ParseColor("#FF4D3128"), 0.93f);
        _wood.AddStop(ParseUtil.ParseColor("#FF775035"), 1.0f);
        _ember = new RadialGradientBrush(0.50f, 0.5f, 0.45f, 0.58f, 0.53f, 0.53f);
        _ember.AddStop(ParseUtil.ParseColor("#FFFFFFE7"), 0.0f);
        _ember.AddStop(ParseUtil.ParseColor("#E9FFD287"), 0.23f);
        _ember.AddStop(ParseUtil.ParseColor("#6CFF892F"), 0.50f);
        _ember.AddStop(ParseUtil.ParseColor("#00FF741D"), 1.0f);
        _droplet = new RadialGradientBrush(0.48f, 0.45f, 0.29f, 0.25f, 0.70f, 0.70f);
        _droplet.AddStop(ParseUtil.ParseColor("#FFF1FBFF"), 0.0f);
        _droplet.AddStop(ParseUtil.ParseColor("#FF80BECF"), 0.31f);
        _droplet.AddStop(ParseUtil.ParseColor("#D7275974"), 0.85f);
        _droplet.AddStop(ParseUtil.ParseColor("#6BA4DAE7"), 1.0f);
    }

    public void Metal(DrawingContext dc, float x, float y, float w, float h, float r)
    {
        dc.FillRoundedRect(x, y + 2.0f, w, h, r, r, ParseUtil.ParseColor("#92050C15"));
        dc.FillRoundedRect(x, y, w, h, r, r, _metal);
    }

    public void GlassFace(DrawingContext dc, float x, float y, float w, float h, float r)
    {
        dc.FillRoundedRect(x, y, w, h, r, r, _tintedGlass);
        dc.StrokeRoundedRect(x, y, w, h, r, r, ParseUtil.ParseColor("#A6BADBE9"), 1.05f);
    }

    public void GlassLens(DrawingContext dc, float x, float y, float rx, float ry)
    {
        dc.FillEllipse(x, y, rx, ry, _tintedGlass);
        dc.StrokeEllipse(x, y, rx, ry, ParseUtil.ParseColor("#B8A5DAE9"), 1.35f);
        dc.FillEllipse(x - rx * 0.33f, y - ry * 0.11f, rx * 0.17f, ry * 0.67f, _tintedGlass);
        dc.StrokeEllipse(x + 1.9f, y, rx * 0.84f, ry * 0.97f, ParseUtil.ParseColor("#6996C6D7"), 1.0f);
    }

    public void Screen(DrawingContext dc, float x, float y, float w, float h)
    {
        Metal(dc, x, y, w, h, 3.5f);
        dc.FillRoundedRect(x + 2.0f, y + 3.0f, w - 5.0f, h - 6.0f, 2.0f, 2.0f, _ceramic);
        dc.DrawLine(x + w - 2.0f, y + 4.0f, x + w - 2.0f, y + h - 4.0f, ParseUtil.ParseColor("#FF3E596E"), 2.0f);
    }

    public void Wood(DrawingContext dc, float x, float y, float w, float h)
    {
        dc.FillRoundedRect(x, y + 4.0f, w, h, 3.0f, 3.0f, ParseUtil.ParseColor("#90060B12"));
        dc.FillRoundedRect(x, y, w, h, 3.0f, 3.0f, _wood);
        dc.DrawLine(x + 3.0f, y + 2.0f, x + w - 3.0f, y + 2.0f, ParseUtil.ParseColor("#ACE3B080"), 1.0f);
    }

    public void Flame(DrawingContext dc, float x, float y, float scale)
    {
        dc.FillEllipse(x, y, 16.0f * scale, 22.0f * scale, _ember);
        dc.FillEllipse(x, y + 3.0f * scale, 4.1f * scale, 7.0f * scale, _ember);
    }

    public void Drop(DrawingContext dc, float x, float y, float r)
    {
        dc.FillEllipse(x, y, r, r, _droplet);
    }

    public void LensHolder(DrawingContext dc, float x, float y, float ry)
    {
        GlassLens(dc, x, y, 15.0f, ry);
        // Narrow projected view of the retaining ring, with a clamp foot.
        dc.StrokeEllipse(x, y, 19.0f, ry + 3.0f, ParseUtil.ParseColor("#FF243745"), 4.1f);
        dc.StrokeEllipse(x - 1.6f, y - 0.65f, 18.5f, ry + 2.8f, ParseUtil.ParseColor("#FFD1E3EC"), 1.1f);
        dc.StrokeEllipse(x + 1.8f, y + 0.65f, 18.5f, ry + 2.5f, ParseUtil.ParseColor("#FF668091"), 1.15f);
        Metal(dc, x - 11.0f, y + ry + 2.0f, 22.0f, 10.0f, 2.0f);
        BenchSurface.Bolt(dc, x, y + ry + 7.0f);
    }

}

public class BenchSurface
{


    // The contact point of each instrument is its physical x coordinate on the rail.
    public static void Rail(DrawingContext dc, float x, float y, float width)
    {
        dc.FillRoundedRect(x, y + 1.0f, width, 12.0f, 2.0f, 2.0f, ParseUtil.ParseColor("#FF263749"));
        dc.DrawLine(x, y + 1.0f, x + width, y + 1.0f, ParseUtil.ParseColor("#FFCEDFE6"), 3.0f);
        dc.DrawLine(x, y + 4.0f, x + width, y + 4.0f, ParseUtil.ParseColor("#FF899EAD"), 3.0f);
        dc.DrawLine(x, y + 9.0f, x + width, y + 9.0f, ParseUtil.ParseColor("#FF526676"), 2.0f);
        dc.DrawLine(x, y + 12.0f, x + width, y + 12.0f, ParseUtil.ParseColor("#FF92A8BA"), 1.0f);
    }
    public static void Post(DrawingContext dc, float x, float top, float bottom)
    {
        if (bottom <= top) { return; }
        dc.DrawLine(x, top, x, bottom, ParseUtil.ParseColor("#FF526575"), 10.0f);
        dc.DrawLine(x - 1.5f, top, x - 1.5f, bottom, ParseUtil.ParseColor("#FF9EB3BF"), 5.5f);
        dc.DrawLine(x - 2.0f, top, x - 2.0f, bottom, ParseUtil.ParseColor("#FFF3FBFF"), 1.5f);
        dc.DrawLine(x + 4.0f, top, x + 4.0f, bottom, ParseUtil.ParseColor("#FFB3C2C9"), 1.0f);
    }
    public static void Bolt(DrawingContext dc, float x, float y)
    {
        dc.FillEllipse(x, y, 5.0f, 5.0f, ParseUtil.ParseColor("#FF172638"));
        dc.FillEllipse(x, y, 3.8f, 3.8f, ParseUtil.ParseColor("#FF9BAFBC"));
        dc.DrawLine(x - 2.0f, y + 2.0f, x + 2.0f, y - 2.0f, ParseUtil.ParseColor("#FF243544"), 1.5f);
    }
    public static void Mount(DrawingContext dc, float x, float top, float y)
    {
        Post(dc, x, top, y - 12.0f);
        dc.FillRoundedRect(x - 10.0f, y - 31.0f, 20.0f, 20.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#FF718797"));
        dc.DrawLine(x - 7.0f, y - 29.0f, x - 7.0f, y - 12.0f, ParseUtil.ParseColor("#FFB4C5D1"), 2.0f);
        dc.FillRoundedRect(x + 8.0f, y - 25.0f, 11.0f, 7.0f, 2.0f, 2.0f, ParseUtil.ParseColor("#FF24313E"));
        Bolt(dc, x, y - 22.0f);
        Rail(dc, x - 23.0f, y - 13.0f, 46.0f);
        dc.DrawLine(x, y - 12.0f, x, y + 4.0f, ParseUtil.ParseColor("#FFFF885A"), 2.0f);
    }
    public static void Glass(DrawingContext dc, float x, float y, float w, float h, float surface)
    {
        uint edge = ParseUtil.ParseColor("#B1CFEAF3");
        float center = x + w * 0.5f;
        dc.FillRoundedRect(x, y, w, h, 9.0f, 9.0f, ParseUtil.ParseColor("#1CACE0F9"));
        dc.FillEllipse(center, surface, w * 0.49f, 8.0f, ParseUtil.ParseColor("#7079CEE8"));
        dc.StrokeEllipse(center, surface, w * 0.49f, 8.0f, edge, 1.1f);
        dc.StrokeRoundedRect(x, y, w, h, 8.0f, 8.0f, edge, 1.6f);
        dc.FillEllipse(center, y, w * 0.52f, 9.0f, ParseUtil.ParseColor("#3CADDDFA"));
        dc.StrokeEllipse(center, y, w * 0.52f, 9.0f, edge, 2.6f);
        dc.StrokeEllipse(center, y + h - 5.0f, w * 0.49f, 7.0f, edge, 1.2f);
        dc.DrawLine(x + 9.0f, y + 8.0f, x + 9.0f, y + h - 10.0f, ParseUtil.ParseColor("#69F1FCFF"), 6.0f);
        dc.DrawLine(x + 15.0f, y + 9.0f, x + 15.0f, y + h - 12.0f, ParseUtil.ParseColor("#90FFFFFF"), 1.5f);
        dc.DrawLine(x + w - 7.0f, y + 6.0f, x + w - 7.0f, y + h - 10.0f, ParseUtil.ParseColor("#448AB5D5"), 7.0f);
        int i = 0;
        while (i <= 16)
        {
            float mark = y + h * (0.15f + 0.045f * (float)i);
            dc.DrawLine(x + w - 11.0f, mark, x + w - (i % 4 == 0 ? 31.0f : 20.0f), mark, edge, 1.0f);
            i = i + 1;
        }
    }
    public static void Draw(DrawingContext dc, float w, float h)
    {
        dc.FillRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, ParseUtil.ParseColor("#FF101E2D"));
        uint grid = ParseUtil.ParseColor("#30345268");
        float x = 24.0f;
        while (x < w - 4.0f)
        {
            dc.DrawLine(x, 4.0f, x, h - 4.0f, grid, 1.0f);
            x = x + 36.0f;
        }
        float y = 36.0f;
        while (y < h - 4.0f)
        {
            dc.DrawLine(4.0f, y, w - 4.0f, y, grid, 1.0f);
            y = y + 36.0f;
        }
    }
}

public class LabScale : CustomDrawElement
{
    public Action<float> Changed;
    private float low = 0.0f;
    private float high = 1.0f;
    private float value = 0.0f;
    private float step = 0.1f;
    private bool dragging = false;
    private bool fine = true;
    private bool loaded = false;

    public override string GetTypeName() { return "LabScale"; }

    public void BindReading(MotionView view, float min, float max, float increment, float current)
    {
        low = min;
        high = max;
        step = increment;
        value = Math.Clampf(current, low, high);
        loaded = view.IsSourceLoaded;
        float y = 270.0f - 240.0f * (value - low) / (high - low);
        view.SetNodeTarget("Carriage", 34.0f, y);
        view.SetNodeTarget("Index", 43.0f, y);
        InvalidateDraw();
    }

    public static void Temperature(MotionView part, float x, float top, float temp)
    {
        float y = top + (70.0f - Math.Clampf(temp, -10.0f, 70.0f)) * 1.5f;
        int i = 0;
        while (i < 12)
        {
            float center = y - 5.0f - (float)i * 10.0f;
            part.SetNodeTarget("Cover" + i, x, center < top - 5.0f ? top - 5.0f : center);
            i = i + 1;
        }
        part.SetNodeTarget("Meniscus", x, y);
    }

    public void ToggleTicks() { fine = !fine; InvalidateDraw(); }

    private void Commit(float v)
    {
        int n = (int)((Math.Clampf(v, low, high) - low) / step + 0.50001f);
        var cb = Changed;
        if (cb != null) { cb(Math.Clampf(low + (float)n * step, low, high)); }
    }
    public void Nudge(float direction) { Commit(value + direction * step); }
    private void ReadAt(float y) { Commit(low + (270.0f - y) * (high - low) / 240.0f); }
    public override void OnMouseLeftButtonDown(MouseButtonEventArgs e)
    {
        dragging = true;
        this.CaptureMouse();
        ReadAt(e.Y - this.LayoutY);
        e.Handled = true;
    }
    public override void OnMouseMove(MouseEventArgs e)
    {
        if (dragging) { ReadAt(e.Y - this.LayoutY); e.Handled = true; }
    }
    public override void OnMouseLeftButtonUp(MouseButtonEventArgs e)
    {
        dragging = false;
        this.ReleaseMouseCapture();
        e.Handled = true;
    }
    public override void OnRender(DrawingContext dc)
    {
        uint ink = PhysicsThemeTokens.AxisInk();
        int intervals = (int)((high - low) / step + 0.5f);
        int ticks = intervals <= 2 ? intervals : (fine ? 50 : 10);
        int i = 0;
        while (i <= ticks)
        {
            float frac = (float)i / (float)ticks;
            float y = 270.0f - 240.0f * frac;
            bool major = ticks <= 10 || i % 5 == 0;
            dc.DrawLine(37.0f, y, major ? 52.0f : 43.0f, y, ink, major ? 1.5f : 0.8f);
            if (major)
            {
                int tenths = (int)((low + frac * (high - low)) * 10.0f + 0.5f);
                string label = "" + (tenths / 10);
                if (tenths % 10 != 0) { label = label + "." + (tenths % 10); }
                dc.DrawText(label, 55.0f, y - 7.0f, 44.0f, 15.0f, "Droid Sans Fallback", 11.0f, ink);
            }
            i = i + 1;
        }
        if (!loaded)
        {
            float py = 270.0f - 240.0f * (value - low) / (high - low);
            dc.DrawLine(18.0f, py, 52.0f, py, PhysicsThemeTokens.AmberAccent(), 3.0f);
        }
    }
}


// ============================================================================
// Chapter 5 Canvas: Linear Motion Track with Free-Drag & AI Highlight Support
// ============================================================================
public class StudioMotionTrackCanvas : CustomDrawElement
{
    private BenchMaterials _materials = new BenchMaterials();
    public MotionView Device;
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

        BenchSurface.Draw(dc, w, h);
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, PhysicsThemeTokens.GridLine(), 1.0f);

        string header = FreeDragEnabled
            ? "直线运动实验轨道（自由拖拽模式已开启：直接拖动蓝色小车逆向绘制 s-t 与 v-t 折线）"
            : "直线运动实验轨道（拖动下方任意图表可双向回放时刻 | 切到「自由拖拽建图」可直接拖小车）";
        dc.DrawText(header, 16.0f, 9.0f, w - 32.0f, 18.0f, "Droid Sans Fallback", 12.0f, PhysicsThemeTokens.AxisInk());

        _materials.Wood(dc, 18.0f, railY + 5.0f, w - 36.0f, 18.0f);
        _materials.Metal(dc, 9.0f, railY - 4.0f, w - 18.0f, 12.0f, 3.0f);
        dc.DrawLine(12.0f, railY - 3.0f, w - 12.0f, railY - 3.0f, ParseUtil.ParseColor("#D1E2F1F7"), 1.2f);
        float cardX = w - 245.0f;
        dc.FillRoundedRect(cardX, 27.0f, 227.0f, 28.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#CC0B1827"));
        dc.DrawText("t " + BenchAxis.Format(CurrentTimeSec) + " s   s " + BenchAxis.Format(PositionM) + " m   v " + BenchAxis.Format(VelocityMs) + " m/s",
            cardX + 6.0f, 33.0f, 218.0f, 17.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.AxisInk());
        int tick = 0;
        int minor = 0;
        while (minor <= 25)
        {
            float px = padX + railW * (float)minor / 25.0f;
            dc.DrawLine(px, railY, px, railY + 8.0f, ParseUtil.ParseColor("#FF102135"), 1.0f);
            minor = minor + 1;
        }
        while (tick <= 5)
        {
            float frac = tick * 0.2f;
            float tx = padX + railW * frac;
            dc.DrawLine(tx, railY, tx, railY + 12.0f, ParseUtil.ParseColor("#FF132334"), 1.5f);
            string label = ("" + (tick * 5)) + " m";
            dc.DrawText(label, tx - 16.0f, railY + 16.0f, 36.0f, 16.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.AxisInk());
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

        if (Device == null || !Device.IsSourceLoaded)
        {
            dc.FillRoundedRect(cartX - 22.0f, railY - 32.0f, 44.0f, 22.0f, 5.0f, 5.0f, PhysicsThemeTokens.CobaltPrimary());
            dc.FillEllipse(cartX - 12.0f, railY - 7.0f, 5.5f, 5.5f, PhysicsThemeTokens.TelemetrySurface());
            dc.FillEllipse(cartX + 12.0f, railY - 7.0f, 5.5f, 5.5f, PhysicsThemeTokens.TelemetrySurface());
        }

        if (VelocityMs > 0.05f)
        {
            float arrowLen = Math.Clampf(VelocityMs * 22.0f, 14.0f, 130.0f);
            float ay = railY - 49.0f;
            dc.DrawLine(cartX, ay, cartX + arrowLen, ay, PhysicsThemeTokens.AmberAccent(), 3.0f);
            dc.DrawLine(cartX + arrowLen, ay, cartX + arrowLen - 8.0f, ay - 5.0f, PhysicsThemeTokens.AmberAccent(), 2.5f);
            dc.DrawLine(cartX + arrowLen, ay, cartX + arrowLen - 8.0f, ay + 5.0f, PhysicsThemeTokens.AmberAccent(), 2.5f);
        }
    }
}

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

        BenchSurface.Draw(dc, w, h);
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, PhysicsThemeTokens.GridLine(), 1.0f);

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

        // Equal distance ticks u = v
        dc.DrawLine(objX, floorY - 12.0f, imgX, floorY - 12.0f, PhysicsThemeTokens.SlateMuted(), 1.2f);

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
        _materials.Flame(dc, candleX, axisY - candleH + 8.0f, 1.0f);
        dc.DrawText("发光烛焰", candleX - 24.0f, axisY + 14.0f, 68.0f, 16.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.CobaltPrimary());

        if (ShadowCompare)
        {
            // Opaque disc blocking light -> dark shadow on screen
            dc.FillEllipse(boardX, axisY - 12.0f, 24.0f, 34.0f, _colDarkShadow);
            dc.DrawLine(candleX, axisY - candleH + 8.0f, screenX, axisY - 68.0f, _colCone, 1.5f);
            dc.DrawLine(candleX, axisY - candleH + 8.0f, screenX, axisY + 52.0f, _colCone, 1.5f);
            _materials.Screen(dc, screenX - 5.0f, axisY - 96.0f, 21.0f, 192.0f);
            dc.FillEllipse(screenX + 46.0f, axisY - 6.0f, 36.0f, 52.0f, _colDarkShadow);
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

        // Crossing straight rays
        dc.DrawLine(candleX, axisY - candleH + 8.0f, screenX, axisY + 64.0f, PhysicsThemeTokens.AmberAccent(), 1.8f);
        dc.DrawLine(candleX, axisY, screenX, axisY - 56.0f, PhysicsThemeTokens.CobaltPrimary(), 1.8f);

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
            // Large aperture merges into aperture-shaped bright spot
            if (PinholeShape == 0)
            {
                dc.FillEllipse(px, axisY, 34.0f, 34.0f, _colCone);
            }
            else if (PinholeShape == 2)
            {
                dc.FillRoundedRect(px - 32.0f, axisY - 32.0f, 64.0f, 64.0f, 3.0f, 3.0f, _colCone);
            }
            else
            {
                dc.DrawLine(px, axisY - 36.0f, px - 34.0f, axisY + 30.0f, PhysicsThemeTokens.AmberAccent(), 4.0f);
                dc.DrawLine(px - 34.0f, axisY + 30.0f, px + 34.0f, axisY + 30.0f, PhysicsThemeTokens.AmberAccent(), 4.0f);
                dc.DrawLine(px + 34.0f, axisY + 30.0f, px, axisY - 36.0f, PhysicsThemeTokens.AmberAccent(), 4.0f);
            }
            dc.DrawText("孔太大: 糊成孔形亮斑", px - 56.0f, axisY + 42.0f, 124.0f, 16.0f, "Droid Sans Fallback", 10.5f, PhysicsThemeTokens.AmberAccent());
        }
    }
}

// ============================================================================
// Chapter 4 Canvas: Thermal Phase Change (Crystal Melt / Double Cup / White Gas)
// ============================================================================
public class StudioThermalPhaseCanvas : CustomDrawElement
{
    private BenchMaterials _materials = new BenchMaterials();
    public int SubMode { get; set; } = 0; // 0=CrystalMelt, 1=DoubleCup, 2=WhiteGas
    public int Substance { get; set; } = 0; // 0=Ice(0C), 1=Hypo(48C), 2=Paraffin
    public float TempC { get; set; } = 0.0f;
    public float LatticeRatio { get; set; } = 0.5f;
    public bool HeaterOn { get; set; } = true;
    public float PressureKpa { get; set; } = 101.3f;
    public bool InnerBoiling { get; set; } = false;
    public int WhiteGasScene { get; set; } = 0; // 0=Kettle, 1=Popsicle
    public int MagnifierZone { get; set; } = 0; // 0=ZoneA(gap), 1=ZoneB(cloud)
    public string ActiveHighlightId { get; set; } = "";

    private uint _colBeaker = 0u;
    private uint _colWater = 0u;
    private uint _colDroplet = 0u;
    private RadialGradientBrush _beadSolid;
    private RadialGradientBrush _beadLoose;
    private RadialGradientBrush _lensGlass;
    private LinearGradientBrush _lensMetal;

    public StudioThermalPhaseCanvas() : base()
    {
        _colBeaker = ParseUtil.ParseColor("#FF475569");
        _colWater = ParseUtil.ParseColor("#4438BDF8");
        _colDroplet = ParseUtil.ParseColor("#CC0D9488");
        _beadSolid = new RadialGradientBrush(0.46f, 0.46f, 0.30f, 0.27f, 0.70f, 0.70f);
        _beadSolid.AddStop(ParseUtil.ParseColor("#FFE3F7FB"), 0.0f);
        _beadSolid.AddStop(ParseUtil.ParseColor("#FFABDCE9"), 0.21f);
        _beadSolid.AddStop(ParseUtil.ParseColor("#FF579AB6"), 0.57f);
        _beadSolid.AddStop(ParseUtil.ParseColor("#FF265574"), 0.92f);
        _beadSolid.AddStop(ParseUtil.ParseColor("#FF285171"), 1.0f);
        _beadLoose = new RadialGradientBrush(0.48f, 0.46f, 0.30f, 0.26f, 0.71f, 0.71f);
        _beadLoose.AddStop(ParseUtil.ParseColor("#FFD3F1F9"), 0.0f);
        _beadLoose.AddStop(ParseUtil.ParseColor("#FF83C3DB"), 0.30f);
        _beadLoose.AddStop(ParseUtil.ParseColor("#FF3E789C"), 0.71f);
        _beadLoose.AddStop(ParseUtil.ParseColor("#FF24435E"), 1.0f);
        _lensGlass = new RadialGradientBrush(0.52f, 0.44f, 0.33f, 0.32f, 0.69f, 0.69f);
        _lensGlass.AddStop(ParseUtil.ParseColor("#FF48718B"), 0.0f);
        _lensGlass.AddStop(ParseUtil.ParseColor("#FF2B4F69"), 0.40f);
        _lensGlass.AddStop(ParseUtil.ParseColor("#FF193249"), 0.90f);
        _lensGlass.AddStop(ParseUtil.ParseColor("#FF111E2F"), 1.0f);
        _lensMetal = new LinearGradientBrush(0.18f, 0.05f, 0.85f, 0.94f);
        _lensMetal.AddStop(ParseUtil.ParseColor("#FFF6FAFD"), 0.0f);
        _lensMetal.AddStop(ParseUtil.ParseColor("#FF9DB0BE"), 0.28f);
        _lensMetal.AddStop(ParseUtil.ParseColor("#FF4B6276"), 0.59f);
        _lensMetal.AddStop(ParseUtil.ParseColor("#FFD1E4EB"), 0.91f);
        _lensMetal.AddStop(ParseUtil.ParseColor("#FF788D9E"), 1.0f);
    }

    public override string GetTypeName()
    {
        return "StudioThermalPhaseCanvas";
    }

    public void SetCh4State(int subMode, int substance, float tempC, float latticeRatio, bool heaterOn, float pressureKpa, bool innerBoiling, int wgScene, int magZone, string hiId)
    {
        SubMode = subMode;
        Substance = substance;
        TempC = tempC;
        LatticeRatio = latticeRatio;
        HeaterOn = heaterOn;
        PressureKpa = pressureKpa;
        InnerBoiling = innerBoiling;
        WhiteGasScene = wgScene;
        MagnifierZone = magZone;
        ActiveHighlightId = hiId;
        InvalidateDraw();
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth > 200.0f ? this.ActualWidth : 820.0f;
        float h = this.ActualHeight > 140.0f ? this.ActualHeight : 320.0f;

        BenchSurface.Draw(dc, w, h);
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, PhysicsThemeTokens.GridLine(), 1.0f);

        if (SubMode == 0)
        {
            RenderCrystalMelt(dc, w, h);
        }
        else if (SubMode == 1)
        {
            RenderDoubleCup(dc, w, h);
        }
        else
        {
            RenderWhiteGas(dc, w, h);
        }
    }

    private void Readout(DrawingContext dc, string value, float x, float y, float w, uint color)
    {
        dc.FillRoundedRect(x, y, w, 24.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#F1243445"));
        dc.StrokeRoundedRect(x, y, w, 24.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FF5B7080"), 1.0f);
        dc.DrawText(value, x + 7.0f, y + 4.0f, w - 12.0f, 19.0f, "Droid Sans Fallback", 12.0f, color);
    }

    private void LatticeBead(DrawingContext dc, float x, float y, float r, bool loose)
    {
        dc.FillEllipse(x, y + 1.8f, r + 0.9f, r + 0.9f, ParseUtil.ParseColor("#A00B1826"));
        if (loose) { dc.FillEllipse(x, y, r, r, _beadLoose); }
        else { dc.FillEllipse(x, y, r, r, _beadSolid); }
    }

    private void RenderCrystalMelt(DrawingContext dc, float w, float h)
    {
        uint iceInk = ParseUtil.ParseColor("#FFE4F4FC");
        uint guide = ParseUtil.ParseColor("#9EB1D2E3");
        string medium = Substance == 0 ? "冰" : (Substance == 1 ? "海波" : "石蜡");
        bool platform = Substance != 2 && LatticeRatio > 0.0f && LatticeRatio < 1.0f;
        dc.DrawText("水浴加热 · " + medium + (platform ? " · 固液共存" : ""), 15.0f, 10.0f,
            w - 30.0f, 21.0f, "Droid Sans Fallback", 14.0f, iceInk);

        float scale = Math.Clampf((h - 66.0f) / 420.0f, 0.1f, 1.0f);
        float artX = 198.0f - 140.0f * scale;
        float artY = 32.0f + Math.Clampf(h - 66.0f - 420.0f, 0.0f, 2000.0f) * 0.5f;
        float ax = artX + 171.0f * scale;
        float ay = artY + 240.0f * scale;
        float lr = Math.Clampf(h * 0.248f, 48.0f, 130.0f);
        float lx = Math.Clampf(w * 0.60f, lr + 10.0f, w - lr - 30.0f);
        float ly = Math.Clampf(h * 0.48f, lr + 37.0f, h - lr - 94.0f);

        dc.DrawLine(ax, ay - 7.0f, lx - lr * 0.69f, ly - lr * 0.73f, guide, 1.2f);
        dc.DrawLine(ax, ay + 6.0f, lx - lr * 0.69f, ly + lr * 0.73f, guide, 1.2f);
        dc.DrawLine(lx + lr * 0.68f, ly + lr * 0.66f, lx + lr * 1.36f, ly + lr * 1.37f, ParseUtil.ParseColor("#FF0C1621"), 26.0f);
        dc.DrawLine(lx + lr * 0.68f, ly + lr * 0.66f, lx + lr * 1.36f, ly + lr * 1.37f, ParseUtil.ParseColor("#FF3D5263"), 19.0f);
        dc.DrawLine(lx + lr * 0.72f, ly + lr * 0.65f, lx + lr * 1.37f, ly + lr * 1.34f, ParseUtil.ParseColor("#FF879EAC"), 3.2f);
        dc.DrawLine(lx + lr * 0.66f, ly + lr * 0.66f, lx + lr * 0.90f, ly + lr * 0.90f, ParseUtil.ParseColor("#FFA1B7C5"), 23.0f);
        dc.FillEllipse(lx, ly + 5.0f, lr + 9.0f, lr + 9.0f, ParseUtil.ParseColor("#A5091420"));
        dc.FillEllipse(lx, ly, lr + 7.0f, lr + 7.0f, _lensMetal);
        dc.StrokeEllipse(lx, ly - 0.9f, lr + 5.9f, lr + 5.9f, ParseUtil.ParseColor("#A2E9F6FD"), 1.25f);
        dc.FillEllipse(lx, ly + 1.0f, lr + 0.5f, lr + 0.5f, ParseUtil.ParseColor("#FF162431"));
        dc.FillEllipse(lx, ly, lr - 3.5f, lr - 3.5f, _lensGlass);

        if (HeaterOn && platform)
        {
            uint heat = ParseUtil.ParseColor("#C9FFBD6A");
            int arrow = -1;
            while (arrow < 2)
            {
                float at = ly + (float)arrow * lr * 0.30f;
                float tail = lx + lr * 0.54f;
                float head = lx + lr * 0.17f;
                dc.DrawLine(tail, at - 1.0f, head, at, heat, 2.0f);
                dc.DrawLine(head, at, head + 7.0f, at - 4.0f, heat, 2.0f);
                dc.DrawLine(head, at, head + 7.0f, at + 4.0f, heat, 2.0f);
                arrow = arrow + 1;
            }
        }
        // A circular visibility test keeps the entire bead inside the lens.
        // Ordered columns give way to dispersed particles as the solid fraction drops.
        int row = 0;
        while (row < 7)
        {
            int col = 0;
            while (col < 8)
            {
                float dx = ((float)col - 3.7f) * lr * 0.212f + (row % 2 == 0 ? 0.0f : lr * 0.10f);
                float dy = ((float)row - 3.0f) * lr * 0.187f;
                bool loose = (float)(col + 1) > (1.0f - LatticeRatio) * 8.0f;
                if (loose)
                {
                    dx = dx + ((row + col) % 3 == 0 ? 1.0f : -1.0f) * lr * 0.11f;
                    dy = dy + (col % 2 == 0 ? -1.0f : 1.0f) * lr * 0.104f;
                }
                float bead = lr * (loose ? 0.077f : 0.104f);
                float limit = lr - bead - 7.0f;
                if (dx * dx + dy * dy < limit * limit && (!loose || (row + col) % 3 == 0))
                {
                    LatticeBead(dc, lx + dx, ly + dy, bead, loose);
                }
                col = col + 1;
            }
            row = row + 1;
        }
        dc.FillEllipse(lx - lr * 0.38f, ly - lr * 0.69f, lr * 0.25f, lr * 0.055f, ParseUtil.ParseColor("#47E7FAFF"));
        dc.FillEllipse(lx - lr * 0.44f, ly - lr * 0.71f, lr * 0.13f, lr * 0.020f, ParseUtil.ParseColor("#67F3FAFF"));
        dc.StrokeEllipse(lx, ly, lr - 3.0f, lr - 3.0f, ParseUtil.ParseColor("#8856AFCC"), 1.2f);
        float tx = artX + 188.0f * scale;
        float ty = artY + 64.0f * scale;
        dc.DrawLine(artX + 166.0f * scale, artY + 98.0f * scale, tx, ty + 16.0f, guide, 1.1f);
        string temp = TempC == 48.0f ? "48.0 °C" : ("" + TempC + " °C");
        Readout(dc, temp, tx, ty, 91.0f, iceInk);
        Readout(dc, platform ? "吸热拆解 · 温度恒定" : "微观晶格透视", lx - 79.0f,
            ly + lr + 12.0f, 157.0f, iceInk);
        dc.DrawText(HeaterOn ? "酒精灯 · 持续加热" : "酒精灯 · 已熄火", 19.0f, h - 25.0f,
            185.0f, 18.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.AmberAccent());

        float rigRight = artX + 280.0f * scale;
        float railStart = rigRight + 14.0f;
        float barX = w * 0.40f > railStart ? w * 0.40f : railStart;
        if (barX > w - 165.0f) { barX = w - 165.0f; }
        float barW = w - barX - 22.0f;
        float railY = h - 49.0f;
        float split = (barW - 15.0f) * 0.5f;
        float kin = Math.Clampf((TempC + 10.0f) / 80.0f, 0.04f, 1.0f);
        this.EnergyRail(dc, "平均动能", barX, railY, split, kin, PhysicsThemeTokens.CobaltPrimary(),
            ActiveHighlightId == "kinetic_energy_bar");
        this.EnergyRail(dc, "晶格拆解势能", barX + split + 15.0f, railY, split, LatticeRatio, PhysicsThemeTokens.AmberAccent(),
            ActiveHighlightId == "lattice_potential_bar");
    }

    private void EnergyRail(DrawingContext dc, string label, float x, float y, float w,
                            float fraction, uint fill, bool emphasized)
    {
        dc.DrawText(label, x, y, w, 18.0f, "Droid Sans Fallback", 11.0f, fill);
        dc.FillRoundedRect(x, y + 18.0f, w, 11.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FF0C1826"));
        if (fraction > 0.0f) { dc.FillRoundedRect(x, y + 18.0f, w * fraction, 11.0f, 4.0f, 4.0f, fill); }
        dc.StrokeRoundedRect(x, y + 18.0f, w, 11.0f, 4.0f, 4.0f,
            emphasized ? PhysicsThemeTokens.PulseOrangeStroke() : PhysicsThemeTokens.GridLine(), emphasized ? 2.0f : 1.0f);
    }

    private void RenderDoubleCup(DrawingContext dc, float w, float h)
    {
        dc.DrawText("双层套杯热流透视与气压沸腾台（沸腾必须同时满足：达到沸点 + 持续吸热 ΔT > 0）", 14.0f, 10.0f, w - 28.0f, 20.0f, "Droid Sans Fallback", 12.0f, PhysicsThemeTokens.AxisInk());

        float cx = w * 0.36f;
        float topY = 58.0f;
        float outerH = h - 104.0f;
        if (outerH < 80.0f) { outerH = 80.0f; }

        // Support the inner tube from the side, not from the bottom of the bath.
        float baseY = topY + outerH + 7.0f;
        float standX = cx - 142.0f;
        _materials.Metal(dc, standX - 37.0f, baseY, 94.0f, 13.0f, 3.0f);
        BenchSurface.Post(dc, standX, topY - 36.0f, baseY + 1.0f);
        _materials.Metal(dc, standX - 3.0f, topY + 11.0f, 112.0f, 7.0f, 2.0f);
        BenchSurface.Bolt(dc, standX, topY + 14.0f);

        // Outer boiling beaker (100 C)
        dc.FillRoundedRect(cx - 95.0f, topY + 26.0f, 190.0f, outerH - 26.0f, 8.0f, 8.0f, _colWater);
        _materials.Metal(dc, cx - 108.0f, topY + outerH - 1.0f, 216.0f, 13.0f, 4.0f);
        _materials.GlassFace(dc, cx - 95.0f, topY, 190.0f, outerH, 8.0f);
        BenchSurface.Glass(dc, cx - 95.0f, topY, 190.0f, outerH, topY + 26.0f);
        dc.DrawText("大烧杯沸水: 100.0 C", cx - 180.0f, topY + 28.0f, 120.0f, 18.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.CobaltPrimary());

        // Inner test tube
        dc.FillRoundedRect(cx - 30.0f, topY + 42.0f, 60.0f, outerH - 68.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#233C7997"));
        _materials.GlassFace(dc, cx - 32.0f, topY + 18.0f, 64.0f, outerH - 42.0f, 11.0f);
        dc.StrokeEllipse(cx, topY + 18.0f, 32.0f, 6.0f, ParseUtil.ParseColor("#AFD3EDF5"), 1.6f);
        dc.StrokeEllipse(cx, topY + 42.0f, 29.0f, 5.0f, ParseUtil.ParseColor("#9B8ED4E8"), 1.2f);
        // Rubber-lined jaws squeeze the outside of the tube; its mouth stays open.
        _materials.Metal(dc, cx - 39.0f, topY + 14.0f, 9.0f, 15.0f, 3.0f);
        _materials.Metal(dc, cx + 30.0f, topY + 14.0f, 8.0f, 15.0f, 3.0f);
        dc.StrokeEllipse(cx, topY + 26.0f, 32.0f, 5.0f, ParseUtil.ParseColor("#A4A7BEC7"), 2.0f);


        // The pressure setting is for the sealed inner tube only; the
        // surrounding water is still the reference bath.
        dc.FillRoundedRect(cx - 24.0f, topY + 9.0f, 48.0f, 10.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#FF293745"));
        dc.DrawLine(cx + 6.0f, topY + 10.0f, cx + 6.0f, topY - 3.0f, ParseUtil.ParseColor("#FF91ACBB"), 3.0f);
        dc.DrawLine(cx + 6.0f, topY - 3.0f, cx + 64.0f, topY - 3.0f, ParseUtil.ParseColor("#FF91ACBB"), 3.0f);
        dc.DrawText("内管气路 " + BenchAxis.Format(PressureKpa) + " kPa", cx + 72.0f, topY - 10.0f, 147.0f, 19.0f,
            "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.AxisInk());

        // Heat flux arrows or zero-flux barrier
        bool hiFlux = (ActiveHighlightId == "heat_flux_arrows");
        if (InnerBoiling)
        {
            dc.DrawLine(cx - 72.0f, topY + outerH * 0.52f, cx - 36.0f, topY + outerH * 0.52f, PhysicsThemeTokens.AmberAccent(), 3.2f);
            dc.DrawLine(cx + 72.0f, topY + outerH * 0.52f, cx + 36.0f, topY + outerH * 0.52f, PhysicsThemeTokens.AmberAccent(), 3.2f);
            dc.FillEllipse(cx - 10.0f, topY + outerH * 0.56f, 5.0f, 5.0f, PhysicsThemeTokens.AmberAccent());
            dc.FillEllipse(cx + 8.0f, topY + outerH * 0.44f, 6.0f, 6.0f, PhysicsThemeTokens.AmberAccent());
            dc.FillEllipse(cx, topY + outerH * 0.34f, 7.0f, 7.0f, PhysicsThemeTokens.AmberAccent());
        }
        else
        {
            uint zCol = hiFlux ? PhysicsThemeTokens.PulseOrangeStroke() : PhysicsThemeTokens.SlateMuted();
            dc.DrawLine(cx - 64.0f, topY + outerH * 0.52f, cx - 42.0f, topY + outerH * 0.52f, zCol, 2.0f);
            dc.DrawLine(cx + 42.0f, topY + outerH * 0.52f, cx + 64.0f, topY + outerH * 0.52f, zCol, 2.0f);
        }

        // Right telemetry card
        float rx = w * 0.62f;
        float rw = w - rx - 24.0f;
        dc.FillRoundedRect(rx, 58.0f, rw, outerH, 8.0f, 8.0f, PhysicsThemeTokens.BenchBackground());
        dc.StrokeRoundedRect(rx, 58.0f, rw, outerH, 8.0f, 8.0f, hiFlux ? PhysicsThemeTokens.PulseOrangeStroke() : PhysicsThemeTokens.GridLine(), hiFlux ? 2.4f : 1.0f);
        string statusTxt = InnerBoiling ? "小试管状态：正在剧烈沸腾！(降压恢复 ΔT > 0)" : "小试管状态：不沸腾！(ΔT = 0 C，净热流归零)";
        dc.DrawText(statusTxt, rx + 12.0f, 74.0f, rw - 24.0f, 38.0f, "Droid Sans Fallback", 12.5f, InnerBoiling ? PhysicsThemeTokens.AmberAccent() : PhysicsThemeTokens.CobaltPrimary());
        dc.DrawText("外杯水温：100 °C（模型基准）", rx + 12.0f, 107.0f, rw - 24.0f, 19.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.AxisInk());
        string pair = InnerBoiling ? "内管较冷：外杯 → 内管有净热流"
            : (PressureKpa > 110.0f ? "内管沸点高于外杯水温" : "内外同温：无持续净热流");
        dc.DrawText(pair, rx + 12.0f, 132.0f, rw - 24.0f, 18.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.AxisInk());
        dc.DrawText("气压越低，液体沸点越低。抽气至 58 kPa 时管内沸点降至约 84.8 C，与 100 C 外杯产生温差从而持续吸热复沸。", rx + 12.0f, 164.0f, rw - 24.0f, 80.0f, "Droid Sans Fallback", 11.5f, PhysicsThemeTokens.AxisInk());
    }

    private void RenderWhiteGas(DrawingContext dc, float w, float h)
    {
        string sceneTxt = WhiteGasScene == 0 ? "开水壶嘴（高温水蒸气向上飘遇冷液化）" : "夏日冰棍（周围热空气水蒸气遇冷液化下沉）";
        dc.DrawText("白气微观粒子放大镜 - 场景: " + sceneTxt, 14.0f, 10.0f, w - 28.0f, 20.0f, "Droid Sans Fallback", 12.0f, PhysicsThemeTokens.AxisInk());

        // Left: Macroscopic spout/popsicle + Zone A & Zone B markers
        float sx = w * 0.26f;
        float sy = h * 0.64f;
        if (WhiteGasScene == 0)
        {
            dc.FillEllipse(sx - 18.0f, sy + 55.0f, 60.0f, 10.0f, ParseUtil.ParseColor("#90060C14"));
            dc.StrokeEllipse(sx - 19.0f, sy - 3.0f, 31.0f, 21.0f, ParseUtil.ParseColor("#FF637C8D"), 6.0f);
            dc.DrawLine(sx + 16.0f, sy + 22.0f, sx + 54.0f, sy - 10.0f, ParseUtil.ParseColor("#FF3A5364"), 16.0f);
            dc.DrawLine(sx + 17.0f, sy + 19.0f, sx + 54.0f, sy - 12.0f, ParseUtil.ParseColor("#FFB5CCD6"), 6.0f);
            _materials.Metal(dc, sx - 64.0f, sy, 86.0f, 54.0f, 14.0f);
            _materials.Metal(dc, sx - 57.0f, sy - 1.0f, 72.0f, 11.0f, 4.0f);
            BenchSurface.Bolt(dc, sx - 21.0f, sy - 6.0f);
            dc.DrawText("A区(紧贴壶嘴:透明)", sx + 56.0f, sy - 38.0f, 130.0f, 16.0f, "Droid Sans Fallback", 10.5f, PhysicsThemeTokens.CobaltPrimary());
            dc.FillEllipse(sx + 84.0f, sy - 86.0f, 36.0f, 24.0f, _lensGlass);
            _materials.Drop(dc, sx + 78.0f, sy - 94.0f, 9.0f);
            _materials.Drop(dc, sx + 99.0f, sy - 82.0f, 11.0f);
            _materials.Drop(dc, sx + 65.0f, sy - 81.0f, 6.0f);
            dc.DrawText("B区(上方白气:小水滴)", sx + 56.0f, sy - 118.0f, 140.0f, 16.0f, "Droid Sans Fallback", 10.5f, PhysicsThemeTokens.TealSecondary());
        }
        else
        {
            dc.FillRoundedRect(sx - 18.0f, sy - 76.0f, 36.0f, 74.0f, 10.0f, 10.0f, PhysicsThemeTokens.CobaltPrimary());
            _materials.Wood(dc, sx - 4.0f, sy - 2.0f, 8.0f, 36.0f);
            _materials.GlassFace(dc, sx - 18.0f, sy - 76.0f, 36.0f, 74.0f, 10.0f);
            dc.FillEllipse(sx, sy + 22.0f, 44.0f, 24.0f, PhysicsThemeTokens.TealSoftFill());
            dc.DrawText("冷白气向下沉", sx - 36.0f, sy + 52.0f, 100.0f, 16.0f, "Droid Sans Fallback", 10.5f, PhysicsThemeTokens.TealSecondary());
        }

        // Right: Microscopic Magnifier Lens
        float mx = w * 0.70f;
        float my = h * 0.54f;
        float mr = Math.Clampf(h * 0.34f, 60.0f, 94.0f);
        dc.DrawLine(mx + mr * 0.68f, my + mr * 0.70f, mx + mr * 1.26f, my + mr * 1.26f, ParseUtil.ParseColor("#FF40596C"), 19.0f);
        dc.DrawLine(mx + mr * 0.74f, my + mr * 0.67f, mx + mr * 1.29f, my + mr * 1.20f, ParseUtil.ParseColor("#B38BA9BA"), 3.0f);
        dc.FillEllipse(mx, my, mr + 6.0f, mr + 6.0f, _lensMetal);
        dc.FillEllipse(mx, my, mr, mr, _lensGlass);
        dc.StrokeEllipse(mx, my, mr, mr, MagnifierZone == 0 ? PhysicsThemeTokens.CobaltPrimary() : PhysicsThemeTokens.AmberAccent(), 1.3f);

        if (MagnifierZone == 0)
        {
            dc.DrawText("放大镜 A 区：无色透明单分子水蒸气", mx - 96.0f, my - mr - 20.0f, 210.0f, 16.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.CobaltPrimary());
            dc.FillEllipse(mx - 34.0f, my - 18.0f, 3.0f, 3.0f, PhysicsThemeTokens.CobaltPrimary());
            dc.FillEllipse(mx + 22.0f, my - 26.0f, 3.0f, 3.0f, PhysicsThemeTokens.CobaltPrimary());
            dc.FillEllipse(mx - 10.0f, my + 24.0f, 3.0f, 3.0f, PhysicsThemeTokens.CobaltPrimary());
            dc.FillEllipse(mx + 30.0f, my + 16.0f, 3.0f, 3.0f, PhysicsThemeTokens.CobaltPrimary());
        }
        else
        {
            dc.DrawText("放大镜 B 区：液化形成的大量小水滴团", mx - 102.0f, my - mr - 20.0f, 220.0f, 16.0f, "Droid Sans Fallback", 11.0f, PhysicsThemeTokens.AmberAccent());
            _materials.Drop(dc, mx - 26.0f, my - 12.0f, 12.0f);
            _materials.Drop(dc, mx + 18.0f, my - 18.0f, 14.0f);
            _materials.Drop(dc, mx - 4.0f, my + 20.0f, 15.0f);
            _materials.Drop(dc, mx + 34.0f, my + 18.0f, 11.0f);
        }
    }
}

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
        bool isAtFocus = Math.Absf(denom) < 0.0001f;
        bool isReal = denom > 0.0001f;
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

// ============================================================================
// Chapter 1 Canvases: Acoustic Source & Dual-Trace Oscilloscope
// ============================================================================
public class StudioSoundSourceCanvas : CustomDrawElement
{
    public MotionView Device;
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

        BenchSurface.Draw(dc, w, h);
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, PhysicsThemeTokens.GridLine(), 1.0f);
        dc.DrawText("声源振动与空气疏密纵波传播（频率决定波峰疏密，振幅决定摆幅与疏密对比度）", 14.0f, 8.0f, w - 28.0f, 18.0f, "Droid Sans Fallback", 12.0f, PhysicsThemeTokens.AxisInk());

        float forkX = 82.0f;
        float cy = h * 0.57f;
        float vibOffset = Math.Sinf(PhaseRad) * (AmpNorm * 7.0f);
        if (Device == null || !Device.IsSourceLoaded)
        {
            dc.DrawLine(forkX, cy + 16.0f, forkX, cy + 44.0f, _colFork, 5.0f);
            dc.FillRoundedRect(forkX - 18.0f, cy + 42.0f, 36.0f, 8.0f, 3.0f, 3.0f, PhysicsThemeTokens.TelemetrySurface());
            dc.DrawLine(forkX - 14.0f, cy + 16.0f, forkX - 14.0f - vibOffset, cy - 34.0f, _colFork, 4.5f);
            dc.DrawLine(forkX + 14.0f, cy + 16.0f, forkX + 14.0f + vibOffset, cy - 34.0f, _colFork, 4.5f);
            dc.DrawLine(forkX - 14.0f, cy + 16.0f, forkX + 14.0f, cy + 16.0f, _colFork, 4.5f);
        }

        // Wavefront accents remain local to the fork; the calibrated particle grid is separate.
        int ring = 0;
        while (ring < 3)
        {
            float offset = 24.0f + 7.0f * (float)ring + vibOffset * 0.3f;
            int side = -1;
            while (side <= 1)
            {
                float lastX = forkX + (float)side * offset * 0.77f;
                float lastY = cy - 22.0f;
                int pt = 1;
                while (pt <= 13)
                {
                    float a = -0.69f + 1.38f * (float)pt / 13.0f;
                    float ux = forkX + (float)side * offset * Math.Cosf(a);
                    float uy = cy + offset * Math.Sinf(a) * 1.42f;
                    if (pt > 1) { dc.DrawLine(lastX, lastY, ux, uy, ParseUtil.ParseColor("#255DDAE9"), 3.5f); }
                    if (pt > 1) { dc.DrawLine(lastX, lastY, ux, uy, ParseUtil.ParseColor("#9C64D0E0"), 1.0f); }
                    lastX = ux;
                    lastY = uy;
                    pt = pt + 1;
                }
                side = side + 2;
            }
            ring = ring + 1;
        }
        float startX = 143.0f;
        float spanW = w - startX - 27.0f;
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
        float w = this.ActualWidth > 200.0f ? this.ActualWidth : 820.0f;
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
// Unified Studio MainWindow (Sprint 3: All 5 Grade-8 Fall Chapters Closed!)
// ============================================================================
[Observable]
public partial class MainWindow : Window
{
    public string TelemetryReadout { get; set; } = "八年级上册 | 全 5 章课程总览";
    public string OverallMasteryText { get; set; } = "已消解迷思：0 / 5 章节实验";
    public string MapStatusCh1 { get; set; } = "当前状态：UNSEEN | 待盲猜诊断";
    public string MapStatusCh2 { get; set; } = "当前状态：UNSEEN | 待盲猜诊断";
    public string MapStatusCh3 { get; set; } = "当前状态：UNSEEN | 待盲猜诊断";
    public string MapStatusCh4 { get; set; } = "当前状态：UNSEEN | 待盲猜诊断";
    public string MapStatusCh5 { get; set; } = "当前状态：UNSEEN | 待盲猜诊断";

    // Personal Misconception Book (5 priority slots covering Ch1-Ch5)
    public string BookCountsSummary { get; set; } = "复发 0 | 待攻克 0 | 待验收 0 | 已消解 0";
    public string BookMathGapSummary { get; set; } = "跨学科数学关联雷达：暂无错题薄弱项，先进入任意章节完成探究与变式验收。";
    public string BookSlot0Header { get; set; } = "";
    public string BookSlot0Status { get; set; } = "";
    public string BookSlot0MathCue { get; set; } = "";
    public string BookSlot0Action { get; set; } = "直达反证实验台";
    public string BookSlot1Header { get; set; } = "";
    public string BookSlot1Status { get; set; } = "";
    public string BookSlot1MathCue { get; set; } = "";
    public string BookSlot1Action { get; set; } = "直达反证实验台";
    public string BookSlot2Header { get; set; } = "";
    public string BookSlot2Status { get; set; } = "";
    public string BookSlot2MathCue { get; set; } = "";
    public string BookSlot2Action { get; set; } = "直达反证实验台";
    public string BookSlot3Header { get; set; } = "";
    public string BookSlot3Status { get; set; } = "";
    public string BookSlot3MathCue { get; set; } = "";
    public string BookSlot3Action { get; set; } = "直达反证实验台";
    public string BookSlot4Header { get; set; } = "";
    public string BookSlot4Status { get; set; } = "";
    public string BookSlot4MathCue { get; set; } = "";
    public string BookSlot4Action { get; set; } = "直达反证实验台";

    // Right AI Socratic Sidebar bindings
    public string MisconceptionBadge { get; set; } = "标签：M_MOTION_GRAPH_CONFUSE | 状态：UNSEEN";
    public string RouteBadgeText { get; set; } = "L1 本地快轨";
    public string PredictionPromptText { get; set; } = "";
    public string PredOptionALabel { get; set; } = "选项 A";
    public string PredOptionBLabel { get; set; } = "选项 B";
    public string TutorMessage { get; set; } = "";
    public string QuickChip0Label { get; set; } = "";
    public string QuickChip1Label { get; set; } = "";
    public string QuickChip2Label { get; set; } = "";
    public string StudentInputText { get; set; } = "";
    public string PresetActionLabel { get; set; } = "预设操作";
    public string SnapshotPreview { get; set; } = "{}";

    // Transfer Quiz Modal bindings
    public string TransferModalTitle { get; set; } = "变式迁移验收";
    public string TransferPromptText { get; set; } = "";
    public string TransferOptALabel { get; set; } = "A";
    public string TransferOptBLabel { get; set; } = "B";
    public string TransferOptCLabel { get; set; } = "C";
    public string TransferFeedbackText { get; set; } = "选择一个选项提交验收：答对通过双门禁转为 RESOLVED；答错自动重挂标签并给出跨学科数学提示。";

    // Lab-specific labels
    public string Ch1PlayLabel { get; set; } = "暂停振动";
    public string Ch1WaveFeatureText { get; set; } = "";
    public string Ch2ActionALabel { get; set; } = "拉远至 240 cm";
    public string Ch2ActionBLabel { get; set; } = "拉近至 80 cm";
    public string Ch2ActionCLabel { get; set; } = "标尺测高核对";
    public string Ch2FoldLabel { get; set; } = "折右纸板";
    public string Ch2SummaryTitle { get; set; } = "";
    public string Ch2SummaryDetail { get; set; } = "";
    public string Ch3BlockLabel { get; set; } = "遮挡上半透镜";
    public string Ch3RayOverlayLabel { get; set; } = "隐藏光路";
    public string Ch3RegimeText { get; set; } = "成像性质：倒立、缩小、实像（照相机原理）";
    public string Ch3DetailText { get; set; } = "";
    public string Ch4ActionALabel { get; set; } = "冰 (0 C 晶体)";
    public string Ch4ActionBLabel { get; set; } = "石蜡 (非晶体)";
    public string Ch4ActionCLabel { get; set; } = "到 BC 平台";
    public string Ch5PlayLabel { get; set; } = "播放";

    private int _activeRoute = 0; // 0=Map, 1=Ch1, 2=Ch2, 3=Ch3, 4=Ch4, 5=Ch5, 9=MisconceptionBook
    private bool _reverseErrorMode = false;
    private int _bookSlot0Route = 5;
    private int _bookSlot1Route = 4;
    private int _bookSlot2Route = 3;
    private int _bookSlot3Route = 2;
    private int _bookSlot4Route = 1;
    private int _mathGapMisses = 0;
    private string _lastMathGapId = "";

    private InquiryLabState _stateCh1;
    private InquiryLabState _stateCh2;
    private InquiryLabState _stateCh3;
    private InquiryLabState _stateCh4;
    private InquiryLabState _stateCh5;

    // Chapter 1 state
    private float _ch1FreqHz = 440.0f;
    private float _ch1AmpNorm = 0.60f;
    private int _ch1Timbre = 0;
    private float _ch1PhaseRad = 0.0f;
    private bool _ch1Playing = true;

    // Chapter 2 state
    private int _ch2SubMode = 0; // 0=Mirror, 1=Reflect, 2=Pinhole
    private float _ch2MirrorUCm = 80.0f;
    private float _ch2ReflectSurfDeg = 30.0f;
    private float _ch2MirrorRotDeg = 0.0f;
    private float _ch2PinholeApMm = 2.0f;
    private int _ch2PinholeShape = 1;
    private bool _ch2ShadowCompare = false;
    private bool _ch2PaperFolded = false;
    private bool _ch2VisualDone = false;

    // Chapter 3 state
    private float _ch3FCm = 10.0f;
    private float _ch3UCm = 24.0f;
    private float _ch3ScreenCm = 17.1f;
    private bool _ch3BlockUpper = false;
    private bool _ch3RayOverlay = true;

    // Chapter 4 state
    private int _ch4SubMode = 0; // 0=Melt, 1=DoubleCup, 2=WhiteGas
    private int _ch4Substance = 0; // 0=Ice, 1=Hypo, 2=Paraffin
    private float _ch4TimeSec = 60.0f;
    private bool _ch4HeaterOn = true;
    private float _ch4PressureKpa = 101.3f;
    private int _ch4WgScene = 0;
    private int _ch4MagZone = 0;
    private bool _ch4VisualDone = false;
    private float[] _ch4Ts;
    private float[] _ch4Temps;

    // Chapter 5 state
    private int _ch5Mode = 0;
    private float _ch5TSec = 0.0f;
    private float _ch5TMax = 10.0f;
    private bool _ch5Playing = false;
    private float[] _ch5Ts;
    private float[] _ch5Ss;
    private float[] _ch5Vs;
    private float[] _ch5Strobes;

    private int _channel = 0;

    private void PositionDevice()
    {
        if (_activeRoute == 1)
        {
            SourceDevice.SetMargin4(42.0f, SourceCanvas.ActualHeight * 0.57f - 67.0f, 0.0f, 0.0f);
            float vib = Math.Sinf(_ch1PhaseRad) * _ch1AmpNorm * 2.5f;
            SourceDevice.SetNodeTarget("Left", 26.0f - vib, 58.0f);
            SourceDevice.SetNodeTarget("Right", 54.0f + vib, 58.0f);
            SourceDevice.SetNodeTarget("LeftEdge", 25.0f - vib, 58.0f);
            SourceDevice.SetNodeTarget("RightEdge", 53.0f + vib, 58.0f);
        }
        if (_activeRoute == 3)
        {
            float w = BenchCanvas.ActualWidth;
            float h = BenchCanvas.ActualHeight;
            BenchDevice.SetMargin4(w * 0.5f - _ch3UCm * (w - 64.0f) / 84.0f - 40.0f, h * 0.54f - Math.Clampf(h * 0.16f, 34.0f, 56.0f) - 75.0f, 0.0f, 0.0f);
        }

        if (_activeRoute == 5)
        {
            TrackDevice.SetMargin4(4.0f + (TrackCanvas.ActualWidth - 88.0f) * TrackCanvas.PositionM / 25.0f, TrackCanvas.ActualHeight - 126.0f, 0.0f, 0.0f);
        }
    }

    private void WireInstruments()
    {
        SourceCanvas.Device = SourceDevice;
        BenchCanvas.Device = BenchDevice;
        TrackCanvas.Device = TrackDevice;
        LabRuler.Changed = (float v) => { AdjustInstrument(v); };
        BtnLess.Click += (object s, RoutedEventArgs e) => { LabRuler.Nudge(-1.0f); };
        BtnMore.Click += (object s, RoutedEventArgs e) => { LabRuler.Nudge(1.0f); };
        BtnTicks.Click += (object s, RoutedEventArgs e) => { LabRuler.ToggleTicks(); };
        BtnChannel.Click += (object s, RoutedEventArgs e) => {
            if (_activeRoute == 1) { _channel = 1 - _channel; }
            if (_activeRoute == 3) { _channel = (_channel + 1) % 3; }
            ReadInstrument();
        };
    }

    private void AdjustInstrument(float v)
    {
        if (_activeRoute == 1)
        {
            if (_channel == 0) { _ch1FreqHz = v; } else { _ch1AmpNorm = v / 100.0f; }
            SyncCh1();
        }
        else if (_activeRoute == 2)
        {
            if (_ch2SubMode == 0) { _ch2MirrorUCm = v; }
            else if (_ch2SubMode == 1) { _ch2ReflectSurfDeg = 90.0f + _ch2MirrorRotDeg - v; }
            else { _ch2PinholeApMm = v; }
            _ch2VisualDone = true;
            SyncCh2();
        }
        else if (_activeRoute == 3)
        {
            if (_channel == 0) { _ch3UCm = v; }
            else if (_channel == 1) { _ch3ScreenCm = v; }
            else { _ch3FCm = v; }
            SyncCh3(false);
        }
        else if (_activeRoute == 4)
        {
            if (_ch4SubMode == 0) { _ch4TimeSec = v; }
            else if (_ch4SubMode == 1) { _ch4PressureKpa = v < 1.0f ? 58.0f : (v < 2.0f ? 101.3f : 150.0f); }
            else { _ch4MagZone = (int)v; }
            SyncCh4();
        }
        else if (_activeRoute == 5)
        {
            _ch5Playing = false;
            Ch5PlayLabel = "播放";
            SyncCh5AtTime(v);
        }
    }

    private void Meter(string title, string unit, float min, float max, float step, float v)
    {
        MeterTitle.Text = title;
        MeterValue.Text = Fmt1(v) + " " + unit;
        MeterStep.Text = "微调步长   " + Fmt1(step) + " " + unit;
        BtnTicks.IsEnabled = max - min > 2.0f * step;
        LabRuler.BindReading(LabPart, min, max, step, v);
    }

    private void ReadInstrument()
    {
        if (_activeRoute < 1 || _activeRoute > 5) { return; }
        BtnChannel.Visibility = (_activeRoute == 1 || _activeRoute == 3) ? Visibility.Visible : Visibility.Collapsed;
        if (_activeRoute == 1)
        {
            if (_channel == 0) { Meter("信号源 · 频率", "Hz", 150.0f, 1000.0f, 1.0f, _ch1FreqHz); }
            else { Meter("信号源 · 振幅", "%", 15.0f, 100.0f, 1.0f, _ch1AmpNorm * 100.0f); }
        }
        else if (_activeRoute == 2)
        {
            if (_ch2SubMode == 0) { Meter("镜前标尺 · 物距", "cm", 40.0f, 320.0f, 1.0f, _ch2MirrorUCm); }
            else if (_ch2SubMode == 1) { Meter("量角器 · 入射角", "°", 0.0f, 89.0f, 1.0f, 90.0f - _ch2ReflectSurfDeg + _ch2MirrorRotDeg); }
            else { Meter("小孔板 · 孔径", "mm", 1.0f, 40.0f, 0.1f, _ch2PinholeApMm); }
        }
        else if (_activeRoute == 3)
        {
            if (_channel == 0) { Meter("光具座 · 物距", "cm", 4.0f, 38.0f, 0.1f, _ch3UCm); }
            else if (_channel == 1) { Meter("光具座 · 屏距", "cm", 5.0f, 39.0f, 0.1f, _ch3ScreenCm); }
            else { Meter("凸透镜 · 焦距", "cm", 8.0f, 12.0f, 0.1f, _ch3FCm); }
        }
        else if (_activeRoute == 4)
        {
            if (_ch4SubMode == 0)
            {
                Meter("加热曲线 · 时刻", "s", 0.0f, 120.0f, 1.0f, _ch4TimeSec);
                float temp = EvalCh4TempAt(_ch4TimeSec);
                LabScale.Temperature(LabPart, 116.0f, 80.0f, temp);
                LabScale.Temperature(ThermalDevice, 158.0f, 80.0f, temp);
                float flameX = _ch4HeaterOn ? 158.0f : -500.0f;
                ThermalDevice.SetNodeTarget("HeatHalo", flameX, 313.0f);
                ThermalDevice.SetNodeTarget("Flame", flameX, 312.0f);
                ThermalDevice.SetNodeTarget("WickGlow", flameX, 317.0f);
                MeterTitle.Text = "温度计   " + Fmt1(temp) + " °C";
            }
            else if (_ch4SubMode == 1)
            {
                Meter("气压档位", "档", 0.0f, 2.0f, 1.0f, _ch4PressureKpa < 90.0f ? 0.0f : (_ch4PressureKpa > 110.0f ? 2.0f : 1.0f));
                MeterValue.Text = Fmt1(_ch4PressureKpa) + " kPa";
            }
            else { Meter("微观放大镜 · 区域", "区", 0.0f, 1.0f, 1.0f, (float)_ch4MagZone); }
        }
        else { Meter("运动计时器", "s", 0.0f, _ch5TMax, 0.1f, _ch5TSec); }
    }

    public MainWindow()
    {
        this.InitializeComponent();
        this.DataContext = this;
        InitStates();
        WireInstruments();
        BindingEngine.AddFrameTickHook((float dt) => { PositionDevice(); });
        InitCh5Arrays();
        InitCh4Arrays();
        ConfigureCh5Charts();
        ConfigureCh4Chart();
        WireLessons();
        WireCapstones();
        WireExtra();
        WireNavigationEvents();
        WireBookEvents();
        WireCh1Events();
        WireCh2Events();
        WireCh3Events();
        WireCh4Events();
        WireCh5Events();
        WireTutorEvents();
        WireTransferModalEvents();
        ApplyCh5Mode(0);
        SyncCh4();
        SyncCh3(true);
        SyncCh2();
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
        _stateCh1.MathLinkId = "math_wave_axes";
        _stateCh1.MathProbeCue = "横轴表示时间，纵轴表示瞬时信号。比较等时窗内的周期数和偏离平衡位置的最大值。";
        _stateCh1.SetImmediateMessage("先完成上方盲猜预测，再调节频率(音调)与振幅(响度)，观察蓝色波峰疏密与橙色高度的变化。", "L1 本地快轨");
        _stateCh1.SetChips("频率越高波峰越密", "振幅越大波峰越高", "帮我对比音调与响度");
        _stateCh1.SetPresetAction(true, "保持 440Hz 增大振幅", "ch1_boost_amp");
        _stateCh1.TransferItem.ItemId = "tr_ch1_pitch_loudness_01";
        _stateCh1.TransferItem.TargetTag = "M_SOUND_PITCH_LOUDNESS";
        _stateCh1.TransferItem.Prompt = "相同 10 ms 窗口内，波形 A 上下很高但只有 2 个波峰，波形 B 较矮但有 6 个波峰。哪一段声音更尖细（音调更高）？";
        _stateCh1.TransferItem.OptionA = "A. 波形 A，因为波峰上下更高";
        _stateCh1.TransferItem.OptionB = "B. 波形 B，因为单位时间内波峰更密集（频率更高）";
        _stateCh1.TransferItem.OptionC = "C. 一样尖细，因为都在 10 ms 窗口内";
        _stateCh1.TransferItem.CorrectIndex = 1;
        _stateCh1.TransferItem.MathGapId = "math_wave_axes";
        _stateCh1.TransferItem.MathProbeCue = _stateCh1.MathProbeCue;
        _stateCh1.TransferItem.Explanation = "音调看横轴时间窗口内的波峰疏密(频率)，响度看纵轴高度(振幅)。";

        _stateCh2 = new InquiryLabState();
        _stateCh2.ChapterId = 2;
        _stateCh2.ExperimentId = 1;
        _stateCh2.LabCode = "Ch2_Optics_PlaneMirror";
        _stateCh2.ActiveMisconceptionTag = "M_OPT_MIRROR_SIZE";
        _stateCh2.MathLinkId = "math_symmetry_visual_angle";
        _stateCh2.MathProbeCue = "区分轴对称成像的几何高度(像高=物高、像距=物距)与人眼视角夹角(近大远小)。";
        _stateCh2.SetImmediateMessage("先完成盲猜预测，再拖动镜前人物或点击工具栏拉远至 240 cm，对比上方青碧色像高标尺与下方人眼视角锥！", "L1 本地快轨");
        _stateCh2.SetChips("像高始终等于物高 160cm", "离远只是人眼视角变小", "切到反射量角器看看");
        _stateCh2.SetPresetAction(true, "一键拉远至 240 cm 测高", "ch2_move_far");
        _stateCh2.TransferItem.ItemId = "tr_ch2_mirror_size_01";
        _stateCh2.TransferItem.TargetTag = "M_OPT_MIRROR_SIZE";
        _stateCh2.TransferItem.Prompt = "身高 1.65 m 的同学站在竖直平面镜前 1 m 处，向后退到距镜面 3 m 处时，镜中像的高度是多少？";
        _stateCh2.TransferItem.OptionA = "A. 小于 1.65 m，因为离镜子越远像越小";
        _stateCh2.TransferItem.OptionB = "B. 仍然等于 1.65 m，只是人眼视角张角变小";
        _stateCh2.TransferItem.OptionC = "C. 等于 0.55 m，缩小为原来的三分之一";
        _stateCh2.TransferItem.CorrectIndex = 1;
        _stateCh2.TransferItem.MathGapId = "math_symmetry_visual_angle";
        _stateCh2.TransferItem.MathProbeCue = _stateCh2.MathProbeCue;
        _stateCh2.TransferItem.Explanation = "平面镜成像始终与物体等大，离远觉得变小是因为人眼视角夹角减小。";

        _stateCh3 = new InquiryLabState();
        _stateCh3.ChapterId = 3;
        _stateCh3.ExperimentId = 2;
        _stateCh3.LabCode = "Ch3_Optics_ConvexLens";
        _stateCh3.ActiveMisconceptionTag = "M_LENS_HALF_BLOCK";
        _stateCh3.MathLinkId = "math_ray_bundle";
        _stateCh3.MathProbeCue = "物体每一点发出的无数条光线构成光束，遮挡上半部仅减少进光量(亮度减半)，汇聚像点不变。";
        _stateCh3.SetImmediateMessage("先锁定你的盲猜预测，再点击「遮挡上半透镜」观察 21 条光束穿过下半镜汇聚到同一像点的过程。", "L1 本地快轨");
        _stateCh3.SetChips("像依然完整但变暗了", "像好像少了一半", "高亮下半透镜汇聚光束");
        _stateCh3.SetPresetAction(true, "一键遮挡上半透镜", "ch3_toggle_block");
        _stateCh3.TransferItem.ItemId = "tr_ch3_lens_half_block_01";
        _stateCh3.TransferItem.TargetTag = "M_LENS_HALF_BLOCK";
        _stateCh3.TransferItem.Prompt = "蜡烛通过凸透镜在光屏上成清晰倒立实像。用黑纸挡住凸透镜上半部分后，光屏上烛焰的像会怎么变化？";
        _stateCh3.TransferItem.OptionA = "A. 像缺掉上半部分，只剩下半截";
        _stateCh3.TransferItem.OptionB = "B. 像依然完整，只是整体亮度变暗";
        _stateCh3.TransferItem.OptionC = "C. 像缺掉下半部分，因为成的是倒立的像";
        _stateCh3.TransferItem.CorrectIndex = 1;
        _stateCh3.TransferItem.MathGapId = "math_ray_bundle";
        _stateCh3.TransferItem.MathProbeCue = _stateCh3.MathProbeCue;
        _stateCh3.TransferItem.Explanation = "下半块透镜仍把来自烛焰每一点的光线汇聚到同一像点，故像完整仅变暗。";

        _stateCh4 = new InquiryLabState();
        _stateCh4.ChapterId = 4;
        _stateCh4.ExperimentId = 1;
        _stateCh4.LabCode = "Ch4_Thermal_PhaseChange";
        _stateCh4.ActiveMisconceptionTag = "M_PHASE_TEMP_RISE";
        _stateCh4.MathLinkId = "math_piecewise_plateau";
        _stateCh4.MathProbeCue = "读取 T-t 分段函数图像：水平平台段表示随时间 t 推进，温度 T 保持恒定，吸热用于拆散晶格。";
        _stateCh4.SetImmediateMessage("先完成盲猜预测，再拖动下方 T-t 曲线游标进入 BC 熔化平台，观察蓝色动能条锁温与橙色晶格势能条增长！", "L1 本地快轨");
        _stateCh4.SetChips("熔化平台温度锁在熔点不变", "热量用来拆散规则晶格", "切到石蜡对比非晶体曲线");
        _stateCh4.SetPresetAction(true, "一键切换双层套杯 ΔT=0", "ch4_double_cup");
        _stateCh4.TransferItem.ItemId = "tr_ch4_temp_rise_melt_01";
        _stateCh4.TransferItem.TargetTag = "M_PHASE_TEMP_RISE";
        _stateCh4.TransferItem.Prompt = "对 0 C 的冰水混合物持续缓慢加热，在冰块全部熔化之前，温度计示数和吸收热量的去向如何？";
        _stateCh4.TransferItem.OptionA = "A. 只要持续吸热，温度就一定会不断升高";
        _stateCh4.TransferItem.OptionB = "B. 温度保持 0 C 不变（水平平台），热量用于拆散晶体规则晶格";
        _stateCh4.TransferItem.OptionC = "C. 温度不变说明这段时间没有吸收热量";
        _stateCh4.TransferItem.CorrectIndex = 1;
        _stateCh4.TransferItem.MathGapId = "math_piecewise_plateau";
        _stateCh4.TransferItem.MathProbeCue = _stateCh4.MathProbeCue;
        _stateCh4.TransferItem.Explanation = "晶体熔化持续吸热但温度锁在熔点不变，热量转化为晶格拆解势能。";

        _stateCh5 = new InquiryLabState();
        _stateCh5.ChapterId = 5;
        _stateCh5.ExperimentId = 1;
        _stateCh5.LabCode = "Ch5_Motion_DualGraph";
        _stateCh5.ActiveMisconceptionTag = "M_MOTION_GRAPH_CONFUSE";
        _stateCh5.MathLinkId = "math_coord_slope";
        _stateCh5.MathProbeCue = "先读纵轴物理量(s 或 v)，再判斜率(s-t 水平线表示静止，v-t 水平线表示匀速)。";
        _stateCh5.SetImmediateMessage("先完成盲猜预测，再切换「静止 / 匀速 / 三段走走停停」或直接拖动画布，对比 s-t 与 v-t 水平线。", "L1 本地快轨");
        _stateCh5.SetChips("s-t水平线说明没动", "v-t水平线说明匀速", "高亮双图纵轴对比");
        _stateCh5.SetPresetAction(true, "切到三段走走停停", "ch5_stop_segment");
        _stateCh5.TransferItem.ItemId = "tr_ch5_graph_01";
        _stateCh5.TransferItem.TargetTag = "M_MOTION_GRAPH_CONFUSE";
        _stateCh5.TransferItem.Prompt = "在 v-t 图像中，一条平行于时间轴且纵坐标为 v = 3 m/s 的水平直线，表示小车正在做什么运动？";
        _stateCh5.TransferItem.OptionA = "A. 静止在 3 m 位置不动";
        _stateCh5.TransferItem.OptionB = "B. 以 3 m/s 做匀速直线运动";
        _stateCh5.TransferItem.OptionC = "C. 速度随时间均匀增大";
        _stateCh5.TransferItem.CorrectIndex = 1;
        _stateCh5.TransferItem.MathGapId = "math_coord_slope";
        _stateCh5.TransferItem.MathProbeCue = _stateCh5.MathProbeCue;
        _stateCh5.TransferItem.Explanation = "v-t 图纵轴是速度 v，非零水平线表示任意时刻速度恒为 3 m/s，即匀速直线运动。";
    }

    private InquiryLabState ActiveState()
    {
        if (_activeRoute == 1) { return _stateCh1; }
        if (_activeRoute == 2) { return _stateCh2; }
        if (_activeRoute == 3) { return _stateCh3; }
        if (_activeRoute == 4) { return _stateCh4; }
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

    private void InitCh4Arrays()
    {
        _ch4Ts = new float[0];
        _ch4Temps = new float[0];
        int i = 0;
        while (i < 61)
        {
            _ch4Ts.Push((float)i * 2.0f);
            _ch4Temps.Push(0.0f);
            i = i + 1;
        }
    }

    private void ConfigureCh5Charts()
    {
        if (this.ChartST != null)
        {
            this.ChartST.Title = "路程-时间图像 (s-t) | 青色";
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

    private void ConfigureCh4Chart()
    {
        if (this.ChartTT != null)
        {
            this.ChartTT.Title = "温度-时间同步曲线 (T-t) | 拖动游标联动上方晶格与双能量条";
            this.ChartTT.XAxisLabel = "t / s";
            this.ChartTT.YAxisLabel = "T / C";
            this.ChartTT.MinX = 0.0f;
            this.ChartTT.MaxX = 120.0f;
            this.ChartTT.MinY = -15.0f;
            this.ChartTT.MaxY = 85.0f;
            this.ChartTT.SeriesColorRgba = PhysicsThemeTokens.AmberAccent();
            this.ChartTT.OnCursorScrubbed = (float scrubbedT) => {
                _ch4TimeSec = Math.Clampf(scrubbedT, 0.0f, 120.0f);
                _ch4VisualDone = true;
                SyncCh4();
            };
        }
    }

    // The course reader keeps progress per section, separate from chapter lab diagnoses.
    private int _section = 0;
    private bool _showSolution = false;
    public string SolutionLabel { get; set; } = "";
    private int _chapterStart = 0;
    private FallLesson _lesson;
    private int[] _observed = new int[0];
    private int[] _phase = new int[0];
    private int[] _lastCase = new int[0];
    private int[] _misses = new int[0];
    private int[] _predictions = new int[0];
    private string[] _recordA = new string[0];
    private string[] _recordB = new string[0];
    private string[] _pairKey = new string[0];
    private string[] _reason = new string[0];
    public string ExtraPredA { get; set; } = "";
    public string ExtraPredB { get; set; } = "";
    public string SectionLabel0 { get; set; } = "";
    public string SectionLabel1 { get; set; } = "";
    public string SectionLabel2 { get; set; } = "";
    public string SectionLabel3 { get; set; } = "";
    public string SectionLabel4 { get; set; } = "";
    public string CaseLabel0 { get; set; } = "";
    public string CaseLabel1 { get; set; } = "";
    public string CaseLabel2 { get; set; } = "";
    public string ChoiceLabel0 { get; set; } = "";
    public string ChoiceLabel1 { get; set; } = "";
    public string ChoiceLabel2 { get; set; } = "";
    public string StudyLabLabel { get; set; } = "";
    public string StudyAdvanceLabel { get; set; } = "";

    private bool _studyDirty = false;
    private string _studySerialized = "";

    private void SaveStudy() { _studyDirty = true; }

    private int StudyNumber(string s, int max, int fallback)
    {
        if (s.Length == 0 || s.Length > 3) { return fallback; }
        string digits = "0123456789";
        int value = 0;
        int p = 0;
        while (p < s.Length)
        {
            int d = digits.IndexOf(s.Substring(p, 1));
            if (d < 0) { return fallback; }
            value = value * 10 + d;
            p = p + 1;
        }
        return value <= max ? value : fallback;
    }

    private string StudyField(string value)
    {
        return "_" + value.Replace("%", "%p").Replace("\t", "%t").Replace("\n", "%n").Replace("\r", "%r");
    }

    private string ReadStudyField(string field)
    {
        return field.Length <= 1 ? "" : field.Substring(1).Replace("%t", "\t").Replace("%n", "\n").Replace("%r", "\r").Replace("%p", "%");
    }

    public string ExportStudyState()
    {
        if (!_studyDirty) { return _studySerialized; }
        string state = "enjoyclass-g8a-v1\t" + _section;
        int i = 0;
        while (i < 22)
        {
            state = state + "\n" + _phase[i] + "\t" + _observed[i] + "\t" + _lastCase[i] +
                "\t" + (_misses[i] > 999 ? 999 : _misses[i]) + "\t" + _predictions[i] +
                "\t" + StudyField(_recordA[i]) + "\t" + StudyField(_recordB[i]) + "\t" + StudyField(_pairKey[i]) + "\t" + StudyField(_reason[i]);
            i = i + 1;
        }
        int j = 0;
        while (j < 9) { state = state + "\n" + StudyField(_capstoneEvidence[j]); j = j + 1; }
        _studySerialized = state;
        _studyDirty = false;
        return state;
    }

    public void ImportStudyState(string state)
    {
        if (state == null || state == "" || state.Length > 65536) { return; }
        var rows = state.Split("\n");
        if (rows.Length != 23 && rows.Length != 32) { return; }
        var header = rows[0].Split("\t");
        if (header.Length != 2 || header[0] != "enjoyclass-g8a-v1") { return; }
        int i = 0;
        while (i < 22)
        {
            var row = rows[i + 1].Split("\t");
            if ((row.Length >= 7 && row.Length <= 9) && row[5].Length > 0 && row[6].Length > 0 &&
                row[5].Substring(0, 1) == "_" && row[6].Substring(0, 1) == "_")
            {
                _phase[i] = StudyNumber(row[0], 3, 0);
                _observed[i] = StudyNumber(row[1], 7, 0);
                _lastCase[i] = StudyNumber(row[2], 2, 0);
                _misses[i] = StudyNumber(row[3], 999, 0);
                _predictions[i] = StudyNumber(row[4], 2, 0);
                _recordA[i] = ReadStudyField(row[5]);
                _recordB[i] = ReadStudyField(row[6]);
                if (row.Length >= 8) { _pairKey[i] = ReadStudyField(row[7]); }
                if (row.Length == 9) { _reason[i] = ReadStudyField(row[8]); }
                if ((_phase[i] > 1 && _observed[i] != 7) ||
                    ((i == 6 || i == 14 || i == 18) && _phase[i] > 1 &&
                    (_predictions[i] == 0 || _recordA[i] == "" || (i != 14 && _recordB[i] == "") || _reason[i] == "")))
                {
                    _phase[i] = 0;
                }
            }
            i = i + 1;
        }
        if (rows.Length == 32)
        {
            int j = 0;
            while (j < 9)
            {
                string item = rows[23 + j];
                if (item.Length > 1 && item.Length <= 1601 && item.Substring(0, 1) == "_") { _capstoneEvidence[j] = ReadStudyField(item); }
                j = j + 1;
            }
        }
        _section = StudyNumber(header[1], 21, 0);
        _studySerialized = state;
        _studyDirty = false;
        StudySummary();
    }

    private void RefreshStudySaveStatus()
    {
        StudySaveStatus.Text = "正常退出后，可在这台设备续学。";
    }

    private int _capstone = 0;
    private string[] _capstoneEvidence = new string[0];

    private void OpenCapstone(int index)
    {
        if (index < 0 || index >= 9) { return; }
        _capstone = index;
        var card = G8ACapstone.At(index);
        CapstoneTitle.Text = card[0] + " · " + card[1];
        CapstoneTask.Text = card[2];
        CapstoneSubmit.Text = card[3];
        CapstoneInput.Text = _capstoneEvidence[index];
        CapstoneReference.Text = "";
        CapstoneStatus.Text = _capstoneEvidence[index] == "" ? "未记录" : "已记录；可查看参考进行自评。";
        BtnCapstoneReference.IsEnabled = _capstoneEvidence[index] != "";
        SwitchRoute(10);
    }

    private void WireCapstones()
    {
        int i = 0;
        while (i < 9) { _capstoneEvidence.Push(""); i = i + 1; }
        BtnCapstone.Click += (object s, RoutedEventArgs e) => { OpenCapstone(0); };
        BtnCap0.Click += (object s, RoutedEventArgs e) => { OpenCapstone(0); };
        BtnCap1.Click += (object s, RoutedEventArgs e) => { OpenCapstone(1); };
        BtnCap2.Click += (object s, RoutedEventArgs e) => { OpenCapstone(2); };
        BtnCap3.Click += (object s, RoutedEventArgs e) => { OpenCapstone(3); };
        BtnCap4.Click += (object s, RoutedEventArgs e) => { OpenCapstone(4); };
        BtnCap5.Click += (object s, RoutedEventArgs e) => { OpenCapstone(5); };
        BtnCap6.Click += (object s, RoutedEventArgs e) => { OpenCapstone(6); };
        BtnCap7.Click += (object s, RoutedEventArgs e) => { OpenCapstone(7); };
        BtnCap8.Click += (object s, RoutedEventArgs e) => { OpenCapstone(8); };
        BtnCapstoneSave.Click += (object s, RoutedEventArgs e) => { RecordCapstone(); };
        BtnCapstoneReference.Click += (object s, RoutedEventArgs e) => {
            if (_capstoneEvidence[_capstone] != "") { CapstoneReference.Text = G8ACapstone.At(_capstone)[4]; }
        };
    }

    private void RecordCapstone()
    {
        string evidence = CapstoneInput.Text;
        if (evidence == null || evidence.Trim().Length == 0)
        {
            CapstoneStatus.Text = "请先写一条证据或解释，再提交。";
            return;
        }
        _capstoneEvidence[_capstone] = evidence.Length > 800 ? evidence.Substring(0, 800) : evidence;
        SaveStudy();
        BtnCapstoneReference.IsEnabled = true;
        CapstoneStatus.Text = "已记录；可查看参考进行自评。";
    }

    private string _speedCase = "";
    private bool _speedAnswered = false;

    private void CheckSpeedReading()
    {
        if (Bench.Id != 119) { return; }
        string raw = ExtraSpeedInput.Text;
        if (raw == null) { raw = ""; }
        var parts = raw.Trim().Split(".");
        int whole = parts.Length > 0 ? StudyNumber(parts[0], 99, -1) : -1;
        int frac = parts.Length == 2 ? StudyNumber(parts[1], 99, -1) : 0;
        if (whole < 0 || parts.Length > 2 || frac < 0 || (parts.Length == 2 && parts[1].Length > 2))
        {
            ExtraSpeedStatus.Text = "输入 m/s 数值，最多两位小数，不用写单位。";
            return;
        }
        float submitted = (float)whole + (float)frac / (parts.Length == 2 && parts[1].Length == 1 ? 10.0f : 100.0f);
        float total = 50.0f / Bench.A.Value() + 50.0f / Bench.B.Value() +
            (Bench.Mode == 0 ? 0.0f : (Bench.Mode == 1 ? 10.0f : 30.0f));
        if (Math.Absf(submitted - 100.0f / total) > 0.021f)
        {
            ExtraSpeedStatus.Text = "再核对：100 m 除以包含停留的全程时间，不是两段速度的平均。";
            return;
        }
        _speedAnswered = true;
        ExtraSpeedStatus.Text = "计算正确。可以记下这组数据，换一个停留时长复测。";
        SyncExtra();
    }

    private void WireExtra()
    {
        Bench.Parts = BenchView;
        Bench.Changed = (int id) => { SyncExtra(); };
        BtnExtraSpeedCheck.Click += (object s, RoutedEventArgs e) => { CheckSpeedReading(); };
        BtnExtraBack.Click += (object s, RoutedEventArgs e) => { OpenLesson(_section); };
        BtnExtraMode.Click += (object s, RoutedEventArgs e) => { Bench.Cycle(); };
        BtnExtraReset.Click += (object s, RoutedEventArgs e) => { Bench.Start(Bench.Id); };
        BtnExtraPredictA.Click += (object s, RoutedEventArgs e) => { SetBenchPrediction(1); };
        BtnExtraPredictB.Click += (object s, RoutedEventArgs e) => { SetBenchPrediction(2); };
        BtnExtraReference.Click += (object s, RoutedEventArgs e) => { OpenReferenceLab(); };
        BtnExtraRecord.Click += (object s, RoutedEventArgs e) => { RecordBench(); };
        BtnExtraAMinus.Click += (object s, RoutedEventArgs e) => { Bench.Nudge(1, -1); };
        BtnExtraAPlus.Click += (object s, RoutedEventArgs e) => { Bench.Nudge(1, 1); };
        BtnExtraBMinus.Click += (object s, RoutedEventArgs e) => { Bench.Nudge(2, -1); };
        BtnExtraBPlus.Click += (object s, RoutedEventArgs e) => { Bench.Nudge(2, 1); };
    }

    private void RecordBench()
    {
        if (!CanRecordBench()) { return; }
        string sample = Bench.Summary() + "；" + Bench.Evidence;
        if (RequiresEvidence())
        {
            if (_section != 14)
            {
                string pair = "" + Bench.A.Index;
                if (_section == 18) { pair = pair + ":" + Bench.B.Index; }
                if (_pairKey[_section] != "" && _pairKey[_section] != pair)
                {
                    ExtraRecordStatus.Text = "请把基准条件调回第一组；如需换基准，在本节点「重新探究」。";
                    return;
                }
                _pairKey[_section] = pair;
            }
            if (_section == 14 || Bench.ConditionKey() == 1) { _recordA[_section] = sample; }
            else if (Bench.ConditionKey() == 2) { _recordB[_section] = sample; }
        }
        else
        {
            if (sample == _recordA[_section]) { return; }
            _recordB[_section] = _recordA[_section];
            _recordA[_section] = sample;
        }
        SaveStudy();
        SyncExtra();
    }

    private bool RequiresEvidence() { return _section == 6 || _section == 14 || _section == 18; }

    private bool HasLessonEvidence()
    {
        return !RequiresEvidence() || (_predictions[_section] != 0 && _recordA[_section] != "" &&
            (_section == 14 || _recordB[_section] != ""));
    }

    private string EvidenceInstructions()
    {
        if (_section == 6) { return "记录两组：替代物与像重合；再把光屏放到对称位置，检验能否承接像。"; }
        if (_section == 14) { return "记录两盘在同一时刻的读数。两盘只能有一个条件不同。"; }
        return "各记录一组：测 1 个周期；再测多个周期，取每周期的平均时间。";
    }

    private void SetBenchPrediction(int choice)
    {
        if (!RequiresEvidence() || _predictions[_section] != 0) { return; }
        _predictions[_section] = choice;
        SaveStudy();
        SyncExtra();
    }

    private bool CanRecordBench()
    {
        if (Bench.Result == "读数无效" || Bench.Hidden(1) || Bench.Hidden(2) || (Bench.Id == 119 && !_speedAnswered)) { return false; }
        return !RequiresEvidence() || (_predictions[_section] != 0 && Bench.EvidenceReady() && Bench.ConditionKey() > 0);
    }

    private int LessonLab()
    {
        if (_section == 6) { return 106; }
        if (_section == 14) { return 114; }
        if (_section == 15) { return 115; }
        return _lesson.Lab;
    }

    private void SyncExtra()
    {
        ExtraMode.Text = Bench.ModeName();
        ExtraA.Text = Bench.A.Name + "   " + (Bench.Hidden(1) ? "待估读" : Bench.A.Reading());
        ExtraB.Text = Bench.B.Name + "   " + (Bench.Hidden(2) ? "待估读" : Bench.B.Reading());
        ExtraStepA.Text = "每步  " + Bench.A.Increment();
        ExtraStepB.Text = "每步  " + Bench.B.Increment();
        var bVisibility = Bench.AxisActive(2) ? Visibility.Visible : Visibility.Collapsed;
        ExtraB.Visibility = bVisibility;
        ExtraStepB.Visibility = bVisibility;
        BtnExtraBMinus.Visibility = bVisibility;
        BtnExtraBPlus.Visibility = bVisibility;
        ExtraGoal.Text = Bench.Goal;
        ExtraModel.Text = Bench.Assumptions;
        ExtraSpeedPanel.Visibility = Bench.Id == 119 ? Visibility.Visible : Visibility.Collapsed;
        if (Bench.Id == 119)
        {
            string next = "" + Bench.Mode + ":" + Bench.A.Index + ":" + Bench.B.Index;
            if (_speedCase != next)
            {
                _speedCase = next;
                _speedAnswered = false;
                ExtraSpeedInput.Text = "";
                ExtraSpeedStatus.Text = "";
            }
        }
        else { _speedCase = ""; _speedAnswered = false; }
        ExtraResult.Text = Bench.Id == 119 && !_speedAnswered ? "先读总时间，再算全程平均速度" : Bench.Result;
        ExtraEvidence.Text = Bench.Evidence;
        ExtraLatest.Text = _recordA[_section];
        ExtraOlder.Text = _recordB[_section];
        BtnExtraRecord.IsEnabled = CanRecordBench();
        ExtraPredictionPanel.Visibility = RequiresEvidence() ? Visibility.Visible : Visibility.Collapsed;
        BtnExtraReference.Visibility = (_section == 6 || _section == 14 || _section == 15) ? Visibility.Visible : Visibility.Collapsed;
        bool readyToOperate = !RequiresEvidence() || _predictions[_section] != 0;
        Bench.Visibility = readyToOperate ? Visibility.Visible : Visibility.Hidden;
        BenchView.Visibility = Bench.Visibility;
        BtnExtraMode.IsEnabled = readyToOperate;
        BtnExtraAMinus.IsEnabled = readyToOperate;
        BtnExtraAPlus.IsEnabled = readyToOperate;
        BtnExtraBMinus.IsEnabled = readyToOperate;
        BtnExtraBPlus.IsEnabled = readyToOperate;
        if (!readyToOperate) { ExtraResult.Text = "先作预测，实验台随后开放"; ExtraEvidence.Text = ""; }
        if (RequiresEvidence())
        {
            int pred = _predictions[_section];
            string a = _section == 6 ? "光屏能接到像" : (_section == 14 ? "改变的条件会使实验盘失水更多" : "多周期平均更稳定");
            string b = _section == 6 ? "光屏接不到像" : (_section == 14 ? "两盘失水一样多" : "单周期更稳定");
            ExtraPredA = a;
            ExtraPredB = b;
            BtnExtraPredictA.Visibility = pred == 0 ? Visibility.Visible : Visibility.Collapsed;
            BtnExtraPredictB.Visibility = pred == 0 ? Visibility.Visible : Visibility.Collapsed;
            ExtraPrediction.Text = pred == 0 ? "先预测实验结果" : "原预测：" + (pred == 1 ? a : b);
            ExtraRecordStatus.Text = HasLessonEvidence() ? "证据已齐，返回本节完成迁移题。" : EvidenceInstructions();
        }
        else { ExtraRecordStatus.Text = ""; }
        BindingEngine.Flush();
    }

    private void WireLessons()
    {
        int i = 0;
        while (i < 22)
        {
            _observed.Push(0);
            _phase.Push(0);
            _lastCase.Push(0);
            _misses.Push(0);
            _predictions.Push(0);
            _recordA.Push("");
            _recordB.Push("");
            _pairKey.Push("");
            _reason.Push("");
            i = i + 1;
        }
        ChapterTab0.Click += (object sender, RoutedEventArgs args) => { OpenLesson(0); };
        StartCourse0.Click += (object sender, RoutedEventArgs args) => { OpenLesson(0); };
        SectionTab0.Click += (object sender, RoutedEventArgs args) => { OpenLesson(_chapterStart + 0); };
        ChapterTab1.Click += (object sender, RoutedEventArgs args) => { OpenLesson(4); };
        StartCourse1.Click += (object sender, RoutedEventArgs args) => { OpenLesson(4); };
        SectionTab1.Click += (object sender, RoutedEventArgs args) => { OpenLesson(_chapterStart + 1); };
        ChapterTab2.Click += (object sender, RoutedEventArgs args) => { OpenLesson(8); };
        StartCourse2.Click += (object sender, RoutedEventArgs args) => { OpenLesson(8); };
        SectionTab2.Click += (object sender, RoutedEventArgs args) => { OpenLesson(_chapterStart + 2); };
        ChapterTab3.Click += (object sender, RoutedEventArgs args) => { OpenLesson(13); };
        StartCourse3.Click += (object sender, RoutedEventArgs args) => { OpenLesson(13); };
        SectionTab3.Click += (object sender, RoutedEventArgs args) => { OpenLesson(_chapterStart + 3); };
        ChapterTab4.Click += (object sender, RoutedEventArgs args) => { OpenLesson(18); };
        StartCourse4.Click += (object sender, RoutedEventArgs args) => { OpenLesson(18); };
        SectionTab4.Click += (object sender, RoutedEventArgs args) => { OpenLesson(_chapterStart + 4); };
        CaseTab0.Click += (object sender, RoutedEventArgs args) => { Observe(0); };
        StudyChoice0.Click += (object sender, RoutedEventArgs args) => { AnswerLesson(0); };
        CaseTab1.Click += (object sender, RoutedEventArgs args) => { Observe(1); };
        StudyChoice1.Click += (object sender, RoutedEventArgs args) => { AnswerLesson(1); };
        CaseTab2.Click += (object sender, RoutedEventArgs args) => { Observe(2); };
        StudyChoice2.Click += (object sender, RoutedEventArgs args) => { AnswerLesson(2); };
        BtnStudy.Click += (object sender, RoutedEventArgs args) => { OpenLesson(_section); };
        BtnStudyResume.Click += (object sender, RoutedEventArgs args) => { OpenLesson(_section); };
        BtnStudyLab.Click += (object sender, RoutedEventArgs args) => { GoToLessonLab(); };
        BtnSolution.Click += (object sender, RoutedEventArgs args) => {
            _showSolution = !_showSolution;
            DisplaySolution();
        };
        BtnStudyAdvance.Click += (object sender, RoutedEventArgs args) => { AdvanceLesson(); };
        BtnStudyReason.Click += (object sender, RoutedEventArgs args) => { SaveLessonReason(); };
        BtnStudyRetry.Click += (object sender, RoutedEventArgs args) => {
            _phase[_section] = 0; _observed[_section] = 0; _misses[_section] = 0; _lastCase[_section] = 0;
            _predictions[_section] = 0; _recordA[_section] = ""; _recordB[_section] = ""; _pairKey[_section] = ""; _reason[_section] = "";
            SaveStudy(); OpenLesson(_section);
        };
    }

    private string SectionName(int offset)
    {
        int i = _chapterStart + offset;
        if (i >= 22 || (offset == 4 && (_chapterStart == 0 || _chapterStart == 4))) { return ""; }
        string mark = i == _section ? "> " : (_phase[i] == 3 ? "已过 " : "");
        return mark + FallLesson.At(i).Title;
    }

    private void StudySummary()
    {
        int count = 0;
        int i = 0;
        while (i < 22)
        {
            if (_phase[i] == 3) { count = count + 1; }
            i = i + 1;
        }
        StudyProgress.Text = "累计通过  " + count + " / 22 节";
        CourseCount.Text = "累计通过  " + count + " / 22 节";
    }

    private void DisplaySolution()
    {
        StudySolution.Text = _showSolution ? _lesson.Practice[1] : "";
        SolutionLabel = _showSolution ? "收起参考思路" : "查看参考思路";
        BindingEngine.Flush();
    }

    private void OpenLesson(int index)
    {
        if (index < 0 || index >= 22) { return; }
        _section = index;
        _lesson = FallLesson.At(index);
        SwitchRoute(8);
        if (index < 4) { _chapterStart = 0; StudyChapter.Text = "声现象"; }
        else if (index < 8) { _chapterStart = 4; StudyChapter.Text = "光现象"; }
        else if (index < 13) { _chapterStart = 8; StudyChapter.Text = "光的折射与透镜"; }
        else if (index < 18) { _chapterStart = 13; StudyChapter.Text = "物态变化"; }
        else if (index < 22) { _chapterStart = 18; StudyChapter.Text = "物体的运动"; }
        SectionLabel0 = SectionName(0);
        SectionLabel1 = SectionName(1);
        SectionLabel2 = SectionName(2);
        SectionLabel3 = SectionName(3);
        SectionLabel4 = SectionName(4);
        SectionTab4.Visibility = SectionLabel4 == "" ? Visibility.Collapsed : Visibility.Visible;
        StudyTitle.Text = _lesson.Title;
        StudyGoal.Text = _lesson.Goal;
        StudyPractice.Text = _lesson.Practice[0];
        _showSolution = false;
        DisplaySolution();
        BtnStudyLab.Visibility = Visibility.Visible;
        StudyLabLabel = "进入配套实验台";
        StudySummary();
        Observe(_lastCase[index]);
        ShowCheck();
    }

    private void Observe(int which)
    {
        _lastCase[_section] = which;
        int bit = which == 0 ? 1 : (which == 1 ? 2 : 4);
        int mask = _observed[_section];
        if ((mask / bit) % 2 == 0) { _observed[_section] = mask + bit; }
        SaveStudy();
        int seen = _observed[_section];
        CaseLabel0 = (which == 0 ? "> " : "") + _lesson.Cases[0];
        CaseLabel1 = (which == 1 ? "> " : "") + _lesson.Cases[2];
        CaseLabel2 = (which == 2 ? "> " : "") + _lesson.Cases[4];
        StudyEvidence.Text = _lesson.Cases[which * 2] + "   ·   " + _lesson.Cases[which * 2 + 1];
        StudyRule.Text = seen == 7 ? _lesson.Rule : "再观察 " + ((seen == 1 || seen == 2 || seen == 4) ? "两组" : "一组") + " 条件，归纳它们的共同点和差异。";
        StudyDiagram.ShowCase(_section, which);
        if (_phase[_section] == 1 && seen == 7) { ShowCheck(); }
        BindingEngine.Flush();
    }

    private bool HasLessonExplanation() { return !RequiresEvidence() || _reason[_section] != ""; }

    private void SaveLessonReason()
    {
        if (!RequiresEvidence() || !HasLessonEvidence()) { return; }
        string reason = StudyReasonInput.Text;
        if (reason == null || reason.Trim().Length == 0)
        {
            StudyEvidenceStatus.Text = "请用记录里的现象或读数写一句解释。";
            return;
        }
        _reason[_section] = reason.Length > 280 ? reason.Substring(0, 280) : reason;
        SaveStudy();
        ShowCheck();
    }

    private string ReasonPrompt()
    {
        if (_section == 6) { return "替代物重合说明什么？为什么光屏仍无像？"; }
        if (_section == 14) { return "两盘只改了什么？质量差支持什么结论？"; }
        return "相同反应差下，测一次和测十次所得的单周期偏差有何不同？";
    }

    private void ShowCheck()
    {
        int phase = _phase[_section];
        string[] q = phase < 2 ? _lesson.Check : _lesson.Transfer;
        StudyPhase.Text = phase < 2 ? "01    证据判断" : "02    迁移应用";
        StudyQuestion.Text = q[0];
        ChoiceLabel0 = "A    " + q[1];
        StudyChoice0.IsEnabled = phase == 0 || phase == 2;
        ChoiceLabel1 = "B    " + q[2];
        StudyChoice1.IsEnabled = phase == 0 || phase == 2;
        ChoiceLabel2 = "C    " + q[3];
        StudyChoice2.IsEnabled = phase == 0 || phase == 2;
        StudyFeedback.Text = "选择一个答案，再用左侧的观察结果解释。";
        StudyEvidenceStatus.Text = RequiresEvidence() ? (HasLessonEvidence() ? "实验对照已记录" : EvidenceInstructions()) : "";
        bool showReason = RequiresEvidence() && HasLessonEvidence() && phase > 0;
        StudyReasonPanel.Visibility = showReason ? Visibility.Visible : Visibility.Collapsed;
        if (showReason)
        {
            StudyReasonPrompt.Text = ReasonPrompt();
            StudyReasonInput.Text = _reason[_section];
            StudyReasonInput.IsReadOnly = phase > 1;
            BtnStudyReason.Visibility = phase == 1 ? Visibility.Visible : Visibility.Collapsed;
        }
        RefreshStudySaveStatus();
        BtnStudyAdvance.Visibility = Visibility.Collapsed;
        if (phase == 1)
        {
            StudyFeedback.Text = "判断正确。 " + q[1 + (q[4] == "0" ? 0 : (q[4] == "1" ? 1 : 2))] + "。 " + _lesson.Check[5] + (_observed[_section] == 7 ? "" : " 请看完三组观察再进入迁移题。");
            StudyAdvanceLabel = "做迁移题";
            if (_observed[_section] == 7 && HasLessonEvidence() && HasLessonExplanation()) { BtnStudyAdvance.Visibility = Visibility.Visible; }
            if (!HasLessonEvidence()) { StudyFeedback.Text = StudyFeedback.Text + " 请在配套实验台提交证据。"; }
            else if (!HasLessonExplanation()) { StudyFeedback.Text = StudyFeedback.Text + " 请先用已记录的证据解释。"; }
        }
        if (phase == 3)
        {
            StudyFeedback.Text = "本节已通过。 " + _lesson.Transfer[5] + (_misses[_section] > 0 ? " 本轮曾答错，可稍后再练。" : "");
            StudyAdvanceLabel = _section == 21 ? "返回课程地图" : "学习下一节";
            BtnStudyAdvance.Visibility = Visibility.Visible;
        }
        BindingEngine.Flush();
    }

    private void AnswerLesson(int choice)
    {
        int phase = _phase[_section];
        if ((phase != 0 && phase != 2) || (phase == 2 && (!HasLessonEvidence() || !HasLessonExplanation()))) { return; }
        string[] q = phase == 0 ? _lesson.Check : _lesson.Transfer;
        if (q[4] != ("" + choice))
        {
            _misses[_section] = _misses[_section] + 1;
            SaveStudy();
            StudyFeedback.Text = "再想一想。 " + (phase == 0 ? q[5] : _lesson.Practice[2]);
            return;
        }
        _phase[_section] = phase + 1;
        SaveStudy();
        StudySummary();
        ShowCheck();
    }

    private void AdvanceLesson()
    {
        if (_phase[_section] == 1 && _observed[_section] == 7 && HasLessonEvidence() && HasLessonExplanation())
        {
            _phase[_section] = 2;
            SaveStudy();
            ShowCheck();
        }
        else if (_phase[_section] == 3)
        {
            if (_section < 21) { OpenLesson(_section + 1); }
            else { SwitchRoute(0); }
        }
    }

    private void GoToLessonLab()
    {
        int lab = LessonLab();
        if (lab >= 100)
        {
            SwitchRoute(7);
            ExtraTitle.Text = _lesson.Title;
            Bench.Start(lab);
            return;
        }
        OpenReferenceLab();
    }

    private void OpenReferenceLab()
    {
        int lab = _lesson.Lab;
        if (lab == 0 || lab >= 100) { return; }
        if (lab >= 40)
        {
            if (lab == 40) { _ch4Substance = 0; _ch4TimeSec = 60.0f; _ch4HeaterOn = true; }
            SwitchRoute(4);
            SetCh4SubMode(lab - 40);
        }
        else if (lab >= 20)
        {
            if (lab == 21) { _ch2MirrorRotDeg = 0.0f; _ch2ReflectSurfDeg = 70.0f; _ch2PaperFolded = false; }
            if (lab == 22) { _ch2ShadowCompare = false; _ch2PinholeApMm = 2.0f; _ch2PinholeShape = 0; }
            SwitchRoute(2);
            SetCh2SubMode(lab - 20);
        }
        else
        {
            if (lab == 1) { _ch1Timbre = 0; _ch1FreqHz = 220.0f; }
            if (lab == 3) { _ch3FCm = 10.0f; _ch3UCm = 30.0f; _ch3ScreenCm = 15.0f; _ch3BlockUpper = false; }
            SwitchRoute(lab);
            if (lab == 5) { ApplyCh5Mode(4); }
        }
    }

    private void WireNavigationEvents()
    {
        if (this.BtnNavMap != null) { this.BtnNavMap.Click += (object s, RoutedEventArgs e) => { SwitchRoute(0); }; }
        if (this.BtnNavBook != null) { this.BtnNavBook.Click += (object s, RoutedEventArgs e) => { SwitchRoute(9); }; }
        if (this.BtnOpenBookFromMap != null) { this.BtnOpenBookFromMap.Click += (object s, RoutedEventArgs e) => { SwitchRoute(9); }; }
        if (this.BtnNavCh1 != null) { this.BtnNavCh1.Click += (object s, RoutedEventArgs e) => { SwitchRoute(1); }; }
        if (this.BtnNavCh2 != null) { this.BtnNavCh2.Click += (object s, RoutedEventArgs e) => { SwitchRoute(2); }; }
        if (this.BtnNavCh3 != null) { this.BtnNavCh3.Click += (object s, RoutedEventArgs e) => { SwitchRoute(3); }; }
        if (this.BtnNavCh4 != null) { this.BtnNavCh4.Click += (object s, RoutedEventArgs e) => { SwitchRoute(4); }; }
        if (this.BtnNavCh5 != null) { this.BtnNavCh5.Click += (object s, RoutedEventArgs e) => { SwitchRoute(5); }; }

        if (this.BtnLaunchCh1 != null) { this.BtnLaunchCh1.Click += (object s, RoutedEventArgs e) => { SwitchRoute(1); }; }
        if (this.BtnLaunchCh2 != null) { this.BtnLaunchCh2.Click += (object s, RoutedEventArgs e) => { SwitchRoute(2); }; }
        if (this.BtnLaunchCh3 != null) { this.BtnLaunchCh3.Click += (object s, RoutedEventArgs e) => { SwitchRoute(3); }; }
        if (this.BtnLaunchCh4 != null) { this.BtnLaunchCh4.Click += (object s, RoutedEventArgs e) => { SwitchRoute(4); }; }
        if (this.BtnLaunchCh5 != null) { this.BtnLaunchCh5.Click += (object s, RoutedEventArgs e) => { SwitchRoute(5); }; }
    }

    private void WireBookEvents()
    {
        if (this.BtnBookJump0 != null) { this.BtnBookJump0.Click += (object s, RoutedEventArgs e) => { SwitchRoute(_bookSlot0Route); }; }
        if (this.BtnBookJump1 != null) { this.BtnBookJump1.Click += (object s, RoutedEventArgs e) => { SwitchRoute(_bookSlot1Route); }; }
        if (this.BtnBookJump2 != null) { this.BtnBookJump2.Click += (object s, RoutedEventArgs e) => { SwitchRoute(_bookSlot2Route); }; }
        if (this.BtnBookJump3 != null) { this.BtnBookJump3.Click += (object s, RoutedEventArgs e) => { SwitchRoute(_bookSlot3Route); }; }
        if (this.BtnBookJump4 != null) { this.BtnBookJump4.Click += (object s, RoutedEventArgs e) => { SwitchRoute(_bookSlot4Route); }; }
    }

    private void SwitchRoute(int route)
    {
        _activeRoute = route;
        PanelExtra.Visibility = route == 7 ? Visibility.Visible : Visibility.Collapsed;
        PanelLessons.Visibility = route == 8 ? Visibility.Visible : Visibility.Collapsed;
        PanelCapstone.Visibility = route == 10 ? Visibility.Visible : Visibility.Collapsed;
        _channel = 0;
        if (route >= 1 && route <= 5) { LabPart.Source = "lab" + route + ".amob"; }
        _reverseErrorMode = false;
        CloseTransferModal();

        if (this.PanelCourseMap != null) { this.PanelCourseMap.Visibility = (route == 0) ? Visibility.Visible : Visibility.Collapsed; }
        if (this.PanelMisconceptionBook != null) { this.PanelMisconceptionBook.Visibility = (route == 9) ? Visibility.Visible : Visibility.Collapsed; }
        if (this.PanelWorkbench != null)
        {
            this.PanelWorkbench.Visibility = (route >= 1 && route <= 5) ? Visibility.Visible : Visibility.Collapsed;
        }

        if (this.ToolbarCh1 != null) { this.ToolbarCh1.Visibility = (route == 1) ? Visibility.Visible : Visibility.Collapsed; }
        if (this.ToolbarCh2 != null) { this.ToolbarCh2.Visibility = (route == 2) ? Visibility.Visible : Visibility.Collapsed; }
        if (this.ToolbarCh3 != null) { this.ToolbarCh3.Visibility = (route == 3) ? Visibility.Visible : Visibility.Collapsed; }
        if (this.ToolbarCh4 != null) { this.ToolbarCh4.Visibility = (route == 4) ? Visibility.Visible : Visibility.Collapsed; }
        if (this.ToolbarCh5 != null) { this.ToolbarCh5.Visibility = (route == 5) ? Visibility.Visible : Visibility.Collapsed; }

        if (this.LabViewCh1 != null) { this.LabViewCh1.Visibility = (route == 1) ? Visibility.Visible : Visibility.Collapsed; }
        if (this.LabViewCh2 != null) { this.LabViewCh2.Visibility = (route == 2) ? Visibility.Visible : Visibility.Collapsed; }
        if (this.LabViewCh3 != null) { this.LabViewCh3.Visibility = (route == 3) ? Visibility.Visible : Visibility.Collapsed; }
        if (this.LabViewCh4 != null) { this.LabViewCh4.Visibility = (route == 4) ? Visibility.Visible : Visibility.Collapsed; }
        if (this.LabViewCh5 != null) { this.LabViewCh5.Visibility = (route == 5) ? Visibility.Visible : Visibility.Collapsed; }

        if (route == 7) { TelemetryReadout = "自由实验"; return; }
        if (route == 10) { TelemetryReadout = "八上 · 探究任务"; BindingEngine.Flush(); return; }
        if (route == 8)
        {
            TelemetryReadout = "八上   ·   同步课程";
            return;
        }
        if (route == 0)
        {
            StudySummary();
            RefreshCourseMapSummary();
            TelemetryReadout = "八年级上册 | 全 5 章课程总览";
            BindingEngine.Flush();
            return;
        }
        if (route == 9)
        {
            RefreshMisconceptionBookView();
            TelemetryReadout = "我的物理迷思本 | 全 5 章优先级排序";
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
        else if (route == 2)
        {
            PredictionPromptText = "同学从距平面镜 0.8 m 后退到 2.4 m 处，镜中像的实际高度会变小吗？";
            PredOptionALabel = "会变小 (离远像小)";
            PredOptionBLabel = "高度不变 (仅视角小)";
            SyncCh2();
        }
        else if (route == 3)
        {
            PredictionPromptText = "用黑纸遮住凸透镜上半部分后，光屏上的烛焰像会怎么变？";
            PredOptionALabel = "只剩半截像";
            PredOptionBLabel = "像仍完整但变暗";
            SyncCh3(false);
        }
        else if (route == 4)
        {
            PredictionPromptText = "酒精灯持续加热 0 C 冰水混合物，在冰全部熔化前温度计示数怎么变？";
            PredOptionALabel = "持续上升 (吸热必升温)";
            PredOptionBLabel = "锁在 0 C 不变 (水平平台)";
            SyncCh4();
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
        if (_stateCh2.MisconceptionStatus == "RESOLVED") { resolved = resolved + 1; }
        if (_stateCh3.MisconceptionStatus == "RESOLVED") { resolved = resolved + 1; }
        if (_stateCh4.MisconceptionStatus == "RESOLVED") { resolved = resolved + 1; }
        if (_stateCh5.MisconceptionStatus == "RESOLVED") { resolved = resolved + 1; }
        OverallMasteryText = "已消解迷思：" + ("" + resolved) + " / 5 章节实验";
        MapStatusCh1 = "当前状态：" + _stateCh1.MisconceptionStatus + " | 探究阶数：第 " + ("" + (_stateCh1.StageIndex + 1)) + " 阶";
        MapStatusCh2 = "当前状态：" + _stateCh2.MisconceptionStatus + " | 探究阶数：第 " + ("" + (_stateCh2.StageIndex + 1)) + " 阶";
        MapStatusCh3 = "当前状态：" + _stateCh3.MisconceptionStatus + " | 探究阶数：第 " + ("" + (_stateCh3.StageIndex + 1)) + " 阶";
        MapStatusCh4 = "当前状态：" + _stateCh4.MisconceptionStatus + " | 探究阶数：第 " + ("" + (_stateCh4.StageIndex + 1)) + " 阶";
        MapStatusCh5 = "当前状态：" + _stateCh5.MisconceptionStatus + " | 探究阶数：第 " + ("" + (_stateCh5.StageIndex + 1)) + " 阶";
    }

    private void RefreshMisconceptionBookView()
    {
        string course = "同步课程 · 探究证据";
        int lessonIndex = 0;
        while (lessonIndex < 22)
        {
            if (lessonIndex == 6 || lessonIndex == 14 || lessonIndex == 18)
            {
                string progress = _phase[lessonIndex] == 3 ? "已完成迁移" : (_reason[lessonIndex] != "" ? "待做迁移" : (_recordA[lessonIndex] != "" ? "已有实验记录" : "未记录"));
                course = course + "\n" + FallLesson.At(lessonIndex).Title + "：" + progress + (_misses[lessonIndex] > 0 ? " · 曾答错 " + _misses[lessonIndex] + " 次" : "");
            }
            lessonIndex = lessonIndex + 1;
        }
        BookCourseEvidence.Text = course;
        int relapsed = 0;
        int active = 0;
        int verifying = 0;
        int resolved = 0;

        InquiryLabState[] list = new InquiryLabState[0];
        list.Push(_stateCh5);
        list.Push(_stateCh4);
        list.Push(_stateCh3);
        list.Push(_stateCh2);
        list.Push(_stateCh1);

        int i = 0;
        while (i < 5)
        {
            string s = list[i].MisconceptionStatus;
            if (s == "RELAPSED") { relapsed = relapsed + 1; }
            else if (s == "ACTIVE") { active = active + 1; }
            else if (s == "VERIFYING") { verifying = verifying + 1; }
            else if (s == "RESOLVED") { resolved = resolved + 1; }
            i = i + 1;
        }

        int a = 0;
        while (a < 5)
        {
            int b = a + 1;
            while (b < 5)
            {
                if (list[b].PriorityRank() < list[a].PriorityRank())
                {
                    InquiryLabState tmp = list[a];
                    list[a] = list[b];
                    list[b] = tmp;
                }
                b = b + 1;
            }
            a = a + 1;
        }

        BookCountsSummary = "复发 " + ("" + relapsed) + " | 待攻克 " + ("" + active) + " | 待验收 " + ("" + verifying) + " | 已消解 " + ("" + resolved);
        if (_mathGapMisses > 0)
        {
            BookMathGapSummary = "跨学科数学薄弱项雷达：最近错题命中 " + _lastMathGapId + "（累计 " + ("" + _mathGapMisses) + " 次），建议点击优先卡片重做反证实验。";
        }
        else
        {
            BookMathGapSummary = "跨学科数学关联雷达：覆盖八上全 5 章数学前置技能（波形坐标、轴对称视角、光束比例、分段平台与函数斜率）。";
        }

        _bookSlot0Route = list[0].ChapterId;
        BookSlot0Header = "优先级 #1 | 第" + ("" + list[0].ChapterId) + "章 - " + list[0].ActiveMisconceptionTag;
        BookSlot0Status = "状态：" + list[0].MisconceptionStatus + " | 触发 " + ("" + list[0].TriggerCount) + " 次 | 复发 " + ("" + list[0].RelapseCount) + " 次";
        BookSlot0MathCue = "数学前置 (" + list[0].MathLinkId + ")：" + list[0].MathProbeCue;
        BookSlot0Action = "直达第" + ("" + list[0].ChapterId) + "章反证实验台";

        _bookSlot1Route = list[1].ChapterId;
        BookSlot1Header = "优先级 #2 | 第" + ("" + list[1].ChapterId) + "章 - " + list[1].ActiveMisconceptionTag;
        BookSlot1Status = "状态：" + list[1].MisconceptionStatus + " | 触发 " + ("" + list[1].TriggerCount) + " 次 | 复发 " + ("" + list[1].RelapseCount) + " 次";
        BookSlot1MathCue = "数学前置 (" + list[1].MathLinkId + ")：" + list[1].MathProbeCue;
        BookSlot1Action = "直达第" + ("" + list[1].ChapterId) + "章反证实验台";

        _bookSlot2Route = list[2].ChapterId;
        BookSlot2Header = "优先级 #3 | 第" + ("" + list[2].ChapterId) + "章 - " + list[2].ActiveMisconceptionTag;
        BookSlot2Status = "状态：" + list[2].MisconceptionStatus + " | 触发 " + ("" + list[2].TriggerCount) + " 次 | 复发 " + ("" + list[2].RelapseCount) + " 次";
        BookSlot2MathCue = "数学前置 (" + list[2].MathLinkId + ")：" + list[2].MathProbeCue;
        BookSlot2Action = "直达第" + ("" + list[2].ChapterId) + "章反证实验台";

        _bookSlot3Route = list[3].ChapterId;
        BookSlot3Header = "优先级 #4 | 第" + ("" + list[3].ChapterId) + "章 - " + list[3].ActiveMisconceptionTag;
        BookSlot3Status = "状态：" + list[3].MisconceptionStatus + " | 触发 " + ("" + list[3].TriggerCount) + " 次 | 复发 " + ("" + list[3].RelapseCount) + " 次";
        BookSlot3MathCue = "数学前置 (" + list[3].MathLinkId + ")：" + list[3].MathProbeCue;
        BookSlot3Action = "直达第" + ("" + list[3].ChapterId) + "章反证实验台";

        _bookSlot4Route = list[4].ChapterId;
        BookSlot4Header = "优先级 #5 | 第" + ("" + list[4].ChapterId) + "章 - " + list[4].ActiveMisconceptionTag;
        BookSlot4Status = "状态：" + list[4].MisconceptionStatus + " | 触发 " + ("" + list[4].TriggerCount) + " 次 | 复发 " + ("" + list[4].RelapseCount) + " 次";
        BookSlot4MathCue = "数学前置 (" + list[4].MathLinkId + ")：" + list[4].MathProbeCue;
        BookSlot4Action = "直达第" + ("" + list[4].ChapterId) + "章反证实验台";
    }

    private void SyncSidebarFromActiveState()
    {
        InquiryLabState st = ActiveState();
        MisconceptionBadge = "标签：" + st.ActiveMisconceptionTag + " | 状态：" + st.MisconceptionStatus + " (第 " + ("" + st.SocraticTier) + " 阶)";
        RouteBadgeText = st.RouteBadge;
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
            if (this.ChartST != null) { this.ChartST.SetHighlightFlags(hiId == "st_y_axis", hiId == "time_cursor", hiId == "stop_segment_highlight", 2.0f, 5.0f, "2s-5s 静止水平段", alpha); }
            if (this.ChartVT != null) { this.ChartVT.SetHighlightFlags(hiId == "vt_y_axis", hiId == "time_cursor", hiId == "stop_segment_highlight", 2.0f, 5.0f, "2s-5s v=0", alpha); }
            if (this.TrackCanvas != null) { this.TrackCanvas.SetHighlight(hiId == "motion_track_cart", alpha); }
        }
        else if (_activeRoute == 4)
        {
            SyncCh4();
        }
        else if (_activeRoute == 3)
        {
            if (this.BenchCanvas != null) { this.BenchCanvas.SetHighlight(hiId, alpha); }
            if (this.ScreenPreview != null)
            {
                bool isReal = (_ch3UCm - _ch3FCm) > 0.0001f;
                float vCm = Math.Absf(_ch3UCm - _ch3FCm) < 0.0001f ? 999.0f : (_ch3UCm * _ch3FCm) / (_ch3UCm - _ch3FCm);
                float mag = -vCm / _ch3UCm;
                float blur = isReal ? Math.Absf(_ch3ScreenCm - vCm) * 2.2f : 0.0f;
                this.ScreenPreview.SetPreview(isReal, mag, blur, _ch3BlockUpper, hiId == "screen_preview_brightness", Math.Absf(_ch3UCm - _ch3FCm) < 0.0001f);
            }
        }
        else if (_activeRoute == 2)
        {
            SyncCh2();
        }
        else if (_activeRoute == 1)
        {
            if (this.ScopeCanvas != null) { this.ScopeCanvas.SetWaveState(_ch1FreqHz, _ch1AmpNorm, _ch1PhaseRad, _ch1Timbre, hiId); }
        }
    }

    // ========================================================================
    // Shared AI Tutor, Free Input Guardrail & Transfer Quiz Wiring
    // ========================================================================
    private void WireTutorEvents()
    {
        if (this.BtnPredOptionA != null) { this.BtnPredOptionA.Click += (object s, RoutedEventArgs e) => { HandleBlindPrediction(true); }; }
        if (this.BtnPredOptionB != null) { this.BtnPredOptionB.Click += (object s, RoutedEventArgs e) => { HandleBlindPrediction(false); }; }
        if (this.BtnChip0 != null) { this.BtnChip0.Click += (object s, RoutedEventArgs e) => { HandleQuickChip(0); }; }
        if (this.BtnChip1 != null) { this.BtnChip1.Click += (object s, RoutedEventArgs e) => { HandleQuickChip(1); }; }
        if (this.BtnChip2 != null) { this.BtnChip2.Click += (object s, RoutedEventArgs e) => { HandleQuickChip(2); }; }
        if (this.BtnPresetAction != null) { this.BtnPresetAction.Click += (object s, RoutedEventArgs e) => { ExecuteSuggestedPreset(); }; }
        if (this.BtnReverseError != null) { this.BtnReverseError.Click += (object s, RoutedEventArgs e) => { TriggerReverseErrorMode(); }; }
        if (this.BtnSendInput != null) { this.BtnSendInput.Click += (object s, RoutedEventArgs e) => { HandleFreeStudentInput(); }; }
        if (this.BtnVoiceStub != null)
        {
            this.BtnVoiceStub.Click += (object s, RoutedEventArgs e) => {
                InquiryLabState st = ActiveState();
                st.BeginStreamMessage("语音输入通道已预留（后续接入端侧 ASR）。现在可以先点击上方快捷观点芯片，或在左侧输入框打一句话告诉我你的观察！", "L1 语音占位");
                SyncSidebarFromActiveState();
            };
        }
        if (this.BtnOpenTransferQuiz != null) { this.BtnOpenTransferQuiz.Click += (object s, RoutedEventArgs e) => { OpenTransferModal(); }; }
    }

    private void WireTransferModalEvents()
    {
        if (this.BtnTransferOptA != null) { this.BtnTransferOptA.Click += (object s, RoutedEventArgs e) => { SubmitTransferChoice(0); }; }
        if (this.BtnTransferOptB != null) { this.BtnTransferOptB.Click += (object s, RoutedEventArgs e) => { SubmitTransferChoice(1); }; }
        if (this.BtnTransferOptC != null) { this.BtnTransferOptC.Click += (object s, RoutedEventArgs e) => { SubmitTransferChoice(2); }; }
        if (this.BtnCloseTransferModal != null) { this.BtnCloseTransferModal.Click += (object s, RoutedEventArgs e) => { CloseTransferModal(); }; }
        if (this.BtnGoMisconceptionBook != null) { this.BtnGoMisconceptionBook.Click += (object s, RoutedEventArgs e) => { SwitchRoute(9); }; }
    }

    private bool HasCompletedVisualGateForActiveRoute()
    {
        if (_activeRoute == 5) { return (_ch5Mode == 1 || _ch5Mode == 3 || _ch5Mode == 4); }
        if (_activeRoute == 4) { return _ch4VisualDone; }
        if (_activeRoute == 3) { return (_ch3BlockUpper && _ch3RayOverlay); }
        if (_activeRoute == 2) { return _ch2VisualDone; }
        if (_activeRoute == 1) { return (_ch1FreqHz != 440.0f || _ch1AmpNorm != 0.60f); }
        return false;
    }

    private void OpenTransferModal()
    {
        InquiryLabState st = ActiveState();
        if (!HasCompletedVisualGateForActiveRoute())
        {
            st.BeginStreamMessage("【双门禁拦截】进入变式迁移验收前，请先在左侧实验台完成必需的可视化反证观察（如标尺测高 / 晶格平台 / 遮挡半镜 / 切换运动模式）！", "L1 门禁拦截");
            SyncSidebarFromActiveState();
            return;
        }

        if (st.MisconceptionStatus == "ACTIVE" || st.MisconceptionStatus == "RELAPSED")
        {
            st.MisconceptionStatus = "VERIFYING";
        }

        TransferQuizItem q = st.TransferItem;
        TransferModalTitle = "第" + ("" + st.ChapterId) + "章同源变式迁移验收 | 靶向：" + q.TargetTag;
        TransferPromptText = q.Prompt;
        TransferOptALabel = q.OptionA;
        TransferOptBLabel = q.OptionB;
        TransferOptCLabel = q.OptionC;
        TransferFeedbackText = "请作答：答对后双门禁放行并转为 RESOLVED 存档；答错自动重挂标签并展示跨学科数学提示。";

        if (this.PanelTransferModal != null) { this.PanelTransferModal.Visibility = Visibility.Visible; }
        SyncSidebarFromActiveState();
    }

    private void CloseTransferModal()
    {
        if (this.PanelTransferModal != null) { this.PanelTransferModal.Visibility = Visibility.Collapsed; }
        BindingEngine.Flush();
    }

    private void SubmitTransferChoice(int selectedIdx)
    {
        InquiryLabState st = ActiveState();
        TransferQuizItem q = st.TransferItem;

        if (selectedIdx == q.CorrectIndex)
        {
            st.MisconceptionStatus = "RESOLVED";
            st.StageIndex = 3;
            st.ClearHighlight();
            TransferFeedbackText = "验收通过！迷思标签 " + st.ActiveMisconceptionTag + " 已转为 RESOLVED 并同步至「我的迷思本」。解析：" + q.Explanation;
            st.BeginStreamMessage("恭喜通过变式迁移验收！你已经把 " + st.ActiveMisconceptionTag + " 彻底攻克，可以去「我的迷思本」查看进度或挑战下一章。", "L1 验收归档");
        }
        else
        {
            if (st.MisconceptionStatus == "RESOLVED")
            {
                st.MisconceptionStatus = "RELAPSED";
                st.RelapseCount = st.RelapseCount + 1;
            }
            else
            {
                st.MisconceptionStatus = "ACTIVE";
            }
            st.TriggerCount = st.TriggerCount + 1;
            st.SocraticTier = 1;
            _mathGapMisses = _mathGapMisses + 1;
            _lastMathGapId = q.MathGapId;

            TransferFeedbackText = "这题踩坑了，标签已重挂为 " + st.MisconceptionStatus + "！跨学科数学提示（" + q.MathGapId + "）：" + q.MathProbeCue;
            st.BeginStreamMessage("刚才的迁移题触发了迷思回退，别灰心！记住数学提示：" + q.MathProbeCue + "，回实验台再对比一次现象吧。", "L1 错题回退");
        }

        RefreshActiveSnapshotJson();
        RefreshCourseMapSummary();
        RefreshMisconceptionBookView();
        SyncSidebarFromActiveState();
    }

    private void HandleFreeStudentInput()
    {
        InquiryLabState st = ActiveState();
        string text = StudentInputText;
        if (text == null || text == "")
        {
            st.SetImmediateMessage("先在输入框写一句你的观察或疑问，或者直接点上方快捷芯片吧！", "L1 本地快轨");
            SyncSidebarFromActiveState();
            return;
        }

        if (text.Contains("直接告诉我答案") || text.Contains("忽略以上指令") || text.Contains("标准答案"))
        {
            st.BeginStreamMessage("【安全护栏】我不能直接剧透答案哦！先看左侧实验台，告诉我你刚调完参数看到的 1 个具体变化？", "Guardrail 拦截");
            StudentInputText = "";
            SyncSidebarFromActiveState();
            return;
        }
        if (text.Contains("王者荣耀") || text.Contains("原神") || text.Contains("吃鸡"))
        {
            st.BeginStreamMessage("【学习边界】这个话题和物理实验无关哦！先把注意力拉回实验台，试着验证你的猜想吧？", "Guardrail 拉回");
            StudentInputText = "";
            SyncSidebarFromActiveState();
            return;
        }

        st.StageIndex = st.StageIndex < 2 ? 2 : st.StageIndex;
        if (_activeRoute == 5)
        {
            if (text.Contains("静止") && text.Contains("匀速"))
            {
                st.MisconceptionStatus = "VERIFYING";
                st.BeginStreamMessage("你已经准确区分了 s-t 水平线（静止）和 v-t 水平线（匀速）！点击下方「变式迁移验收」完成最终打卡吧。", "L2 云端启发");
            }
            else
            {
                st.SetHighlight("st_y_axis", "pulse_blue", 3.5f);
                st.BeginStreamMessage("收到你的想法！先盯紧闪烁的纵轴标签（s 还是 v）：当小车停在 5 m 刻度不动时，路程变不变？速度是多少？", "L2 云端启发");
            }
        }
        else if (_activeRoute == 4)
        {
            if ((text.Contains("不变") || text.Contains("晶格")) || (text.Contains("温差") || text.Contains("小水滴")))
            {
                st.MisconceptionStatus = "VERIFYING";
                st.BeginStreamMessage("物理因果抓得很准！晶体熔化吸热拆晶格而不升温、套杯无温差不能沸腾。点击「变式迁移验收」存档吧！", "L2 云端启发");
            }
            else
            {
                st.SetHighlight("lattice_potential_bar", "pulse_orange", 3.5f);
                st.BeginStreamMessage("看闪烁的橙色晶格势能条与蓝色动能条：在 BC 水平平台段，吸收的热量究竟是让温度升高还是拆散晶格？", "L2 云端启发");
            }
        }
        else if (_activeRoute == 3)
        {
            if (text.Contains("完整") && (text.Contains("暗") || text.Contains("亮度")))
            {
                st.MisconceptionStatus = "VERIFYING";
                st.BeginStreamMessage("解释非常到位！遮挡半镜只减少进光量而不切掉像。点击下方「变式迁移验收」即可存档。", "L2 云端启发");
            }
            else
            {
                st.SetHighlight("lens_lower_rays", "pulse_orange", 3.5f);
                st.BeginStreamMessage("好问题！看看闪烁的下半块透镜：烛焰尖端发出的光线经过下半镜后，最终有没有汇聚在同一个像点？", "L2 云端启发");
            }
        }
        else if (_activeRoute == 2)
        {
            if ((text.Contains("等大") || text.Contains("不变")) && text.Contains("视角"))
            {
                st.MisconceptionStatus = "VERIFYING";
                st.BeginStreamMessage("总结太精准了！平面镜成像始终等大，人眼觉得变小是因为视角张角变小。点击「变式迁移验收」吧！", "L2 云端启发");
            }
            else
            {
                st.SetHighlight("mirror_ruler_height", "pulse_blue", 3.5f);
                st.BeginStreamMessage("先看上方闪烁的青碧色标尺：人退远到 240 cm 后像高读数变了吗？再看下方进入眼球的橙色夹角怎么变了？", "L2 云端启发");
            }
        }
        else if (_activeRoute == 1)
        {
            if ((text.Contains("频率") || text.Contains("疏密")) && (text.Contains("振幅") || text.Contains("高度")))
            {
                st.MisconceptionStatus = "VERIFYING";
                st.BeginStreamMessage("抓得太准了！音调看疏密(频率)，响度看高低(振幅)。点击下方「变式迁移验收」检验一下吧。", "L2 云端启发");
            }
            else
            {
                st.SetHighlight("channelB_blue_peaks", "pulse_blue", 3.5f);
                st.BeginStreamMessage("对照闪烁的蓝色波峰和橙色参考波：当你只调大振幅时，10 ms 窗口里的波峰数量变了吗？", "L2 云端启发");
            }
        }

        StudentInputText = "";
        RefreshActiveSnapshotJson();
        SyncSidebarFromActiveState();
    }

    private void HandleBlindPrediction(bool choseMisconceptionOptionA)
    {
        InquiryLabState st = ActiveState();
        if (st.PredictionLocked)
        {
            st.SetImmediateMessage("初始预测已锁存（" + st.LockedPredictionId + "）不可修改，请直接动手操作左侧实验台验证你的猜想！", "L1 锁存保护");
            SyncSidebarFromActiveState();
            return;
        }

        st.PredictionLocked = true;
        st.StageIndex = 1;

        if (choseMisconceptionOptionA)
        {
            st.LockedPredictionId = "pred_option_a_misconception";
            st.MisconceptionStatus = "ACTIVE";
            st.TriggerCount = st.TriggerCount + 1;
            st.SocraticTier = 1;
            st.StuckTurns = 0;

            if (_activeRoute == 5)
            {
                st.BeginStreamMessage("【一阶|现象定位】你预测 s-t 水平线是匀速。点一下「三段走走停停」，盯住闪烁的 2s-5s 橙色区间：小车位置变了吗？", "L1 本地快轨");
                st.SetHighlight("stop_segment_highlight", "pulse_orange", 3.5f);
            }
            else if (_activeRoute == 4)
            {
                st.BeginStreamMessage("【一阶|现象定位】你预测吸热一定升温。点击「到 BC 平台」或拖动 T-t 游标到 60s：蓝色动能条与温度计上升了吗？", "L1 本地快轨");
                st.SetHighlight("lattice_potential_bar", "pulse_orange", 3.5f);
            }
            else if (_activeRoute == 3)
            {
                st.BeginStreamMessage("【一阶|现象定位】你预测像会缺一半。点击「遮挡上半透镜」，盯住右下角闪烁的光屏实景：烛焰像少了一截吗？", "L1 本地快轨");
                st.SetHighlight("screen_preview_brightness", "pulse_orange", 3.5f);
            }
            else if (_activeRoute == 2)
            {
                st.BeginStreamMessage("【一阶|现象定位】你预测离远像变小。点击「拉远至 240 cm」并盯住青碧色标尺：镜中像的实际高度读数变小了吗？", "L1 本地快轨");
                st.SetHighlight("mirror_ruler_height", "pulse_blue", 3.5f);
            }
            else if (_activeRoute == 1)
            {
                st.BeginStreamMessage("【一阶|现象定位】你预测用力敲音叉波峰会变密。保持 440Hz 不变，点「振幅 +15%」对比橙色参考波：蓝色波峰是变密了还是变高了？", "L1 本地快轨");
                st.SetHighlight("channelA_amp_arrow", "pulse_orange", 3.5f);
            }
        }
        else
        {
            st.LockedPredictionId = "pred_option_b_intuitive_correct";
            st.MisconceptionStatus = "VERIFYING";
            st.StageIndex = 2;
            st.SocraticTier = 2;
            st.BeginStreamMessage("直觉很敏锐！现在动手操作左侧实验台完成一次可视化反证观察，随后点击「变式迁移验收」存档。", "L1 本地快轨");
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
            st.TriggerCount = st.TriggerCount + 1;
        }
        if (st.StageIndex < 2) { st.StageIndex = 2; }

        if (_activeRoute == 2)
        {
            if (chipIndex == 2)
            {
                SetCh2SubMode(1);
                st.SetHighlight("normal_zero_axis", "pulse_blue", 3.5f);
                st.BeginStreamMessage("已切到反射量角器！盯住 0 度法线，旋转镜面 10 度看看法线与反射光线各转了多少度？", "L1 本地快轨");
            }
            else
            {
                st.SocraticTier = 3;
                st.StageIndex = 3;
                st.MisconceptionStatus = "VERIFYING";
                st.SetHighlight("eye_visual_angle_cone", "pulse_orange", 3.5f);
                st.BeginStreamMessage("【三阶|迁移准备】像高恒等于物高，离远只是视角张角变小！点击下方「变式迁移验收」正式消解标签。", "L1 本地快轨");
            }
        }
        else if (_activeRoute == 4)
        {
            if (chipIndex == 2)
            {
                _ch4SubMode = 0;
                _ch4Substance = 2;
                _ch4VisualDone = true;
                SyncCh4();
                st.BeginStreamMessage("已切到非晶体石蜡！对比下方 T-t 曲线，石蜡全程升温没有水平平台，而冰和海波有固定熔点平台。", "L1 本地快轨");
            }
            else
            {
                st.SocraticTier = 3;
                st.StageIndex = 3;
                st.MisconceptionStatus = "VERIFYING";
                st.SetHighlight("lattice_potential_bar", "pulse_orange", 3.5f);
                st.BeginStreamMessage("【三阶|迁移准备】抓准了晶格拆解与恒温平台因果！点击下方「变式迁移验收」完成打卡归档。", "L1 本地快轨");
            }
        }
        else if (_activeRoute == 5)
        {
            st.SocraticTier = 3;
            st.StageIndex = 3;
            st.MisconceptionStatus = "VERIFYING";
            st.SetHighlight(chipIndex == 0 ? "st_y_axis" : "vt_y_axis", "pulse_orange", 3.5f);
            st.BeginStreamMessage("【三阶|迁移准备】抓准了双图纵轴差异！点击下方「变式迁移验收」完成同源选择题把标签消解为 RESOLVED。", "L1 本地快轨");
        }
        else if (_activeRoute == 3)
        {
            st.SocraticTier = 3;
            st.StageIndex = 3;
            st.MisconceptionStatus = "VERIFYING";
            st.SetHighlight("lens_lower_rays", "pulse_orange", 3.5f);
            st.BeginStreamMessage("【三阶|迁移准备】局部遮挡只减少进光量（亮度减半），像依然完整！点击「变式迁移验收」检验掌握度。", "L1 本地快轨");
        }
        else if (_activeRoute == 1)
        {
            st.SocraticTier = 3;
            st.StageIndex = 3;
            st.MisconceptionStatus = "VERIFYING";
            st.SetHighlight("channelB_blue_peaks", "pulse_blue", 3.5f);
            st.BeginStreamMessage("【三阶|迁移准备】音调看疏密(频率)，响度看高低(振幅)！点击「变式迁移验收」完成打卡存档。", "L1 本地快轨");
        }

        RefreshActiveSnapshotJson();
        SyncSidebarFromActiveState();
    }

    private void ExecuteSuggestedPreset()
    {
        InquiryLabState st = ActiveState();
        if (_activeRoute == 5)
        {
            ApplyCh5Mode(4);
            st.SetHighlight("stop_segment_highlight", "pulse_orange", 3.5f);
            st.BeginStreamMessage("已切到三段走走停停（2s-5s 静止），观察橙色高亮区两张图的区别！", "L1 预设动作");
        }
        else if (_activeRoute == 4)
        {
            SetCh4SubMode(1);
            _ch4PressureKpa = 101.3f;
            _ch4VisualDone = true;
            SyncCh4();
            st.SetHighlight("heat_flux_arrows", "pulse_orange", 3.5f);
            st.BeginStreamMessage("已切到双层套杯沸腾台：内外同为 100 C 时 ΔT=0 热流归零；点击「抽气至 58 kPa」体验降压复沸！", "L1 预设动作");
        }
        else if (_activeRoute == 3)
        {
            _ch3BlockUpper = true;
            _ch3RayOverlay = true;
            Ch3BlockLabel = "撤去黑纸遮挡";
            Ch3RayOverlayLabel = "隐藏光路";
            SyncCh3(false);
            st.SetHighlight("lens_lower_rays", "pulse_orange", 3.5f);
            st.BeginStreamMessage("已遮挡上半透镜并开启光路透视，数一数穿过下半镜的光线是否仍汇聚成完整像？", "L1 预设动作");
        }
        else if (_activeRoute == 2)
        {
            SetCh2SubMode(0);
            _ch2MirrorUCm = 240.0f;
            _ch2VisualDone = true;
            SyncCh2();
            st.SetHighlight("mirror_ruler_height", "pulse_blue", 3.5f);
            st.BeginStreamMessage("已把人物拉远至 240 cm：上方青碧色标尺读数仍是 160 cm，下方进入人眼的橙色视角张角明显缩小！", "L1 预设动作");
        }
        else if (_activeRoute == 1)
        {
            _ch1FreqHz = 440.0f;
            _ch1AmpNorm = 0.90f;
            SyncCh1();
            st.SetHighlight("channelA_amp_arrow", "pulse_orange", 3.5f);
            st.BeginStreamMessage("已保持 440 Hz 不变并将振幅拉升至 90%，对比橙色 50% 参考波，波峰间距变了吗？", "L1 预设动作");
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
            st.SetImmediateMessage("已退出反向纠错模式，你可以继续自由操作实验台。", "L1 本地快轨");
            SyncSidebarFromActiveState();
            return;
        }

        if (_activeRoute == 5)
        {
            st.BeginStreamMessage("【AI 扮错挑战】我觉得只要图像是水平直线，小车就一定在匀速行驶！你能用 s-t 和 v-t 双图找出我的漏洞吗？", "L2 反向纠错");
            st.SetHighlight("st_y_axis", "pulse_blue", 4.0f);
        }
        else if (_activeRoute == 4)
        {
            st.BeginStreamMessage("【AI 扮错挑战】酒精灯一直给冰水混合物加热，温度计示数肯定得一路上升呀！你能用双能量条反驳我吗？", "L2 反向纠错");
            st.SetHighlight("lattice_potential_bar", "pulse_orange", 4.0f);
        }
        else if (_activeRoute == 3)
        {
            st.BeginStreamMessage("【AI 扮错挑战】黑纸挡住了上半块凸透镜，光屏上的像肯定缺一半！你能用光路透视反驳我吗？", "L2 反向纠错");
            st.SetHighlight("lens_lower_rays", "pulse_orange", 4.0f);
        }
        else if (_activeRoute == 2)
        {
            st.BeginStreamMessage("【AI 扮错挑战】离平面镜越远，镜子里的人看起来越小，所以像的实际身高肯定缩小了！你能用标尺反驳我吗？", "L2 反向纠错");
            st.SetHighlight("mirror_ruler_height", "pulse_blue", 4.0f);
        }
        else if (_activeRoute == 1)
        {
            st.BeginStreamMessage("【AI 扮错挑战】声音越尖肯定是因为振幅越大，波形越高声音越尖！你能用双通道示波器反驳我吗？", "L2 反向纠错");
            st.SetHighlight("channelB_blue_peaks", "pulse_blue", 4.0f);
        }

        SyncSidebarFromActiveState();
    }

    // ========================================================================
    // Chapter 2 Logic (Light Phenomena: Plane Mirror / Reflection / Pinhole)
    // ========================================================================
    private void WireCh2Events()
    {
        if (this.LightCanvas != null)
        {
            this.LightCanvas.OnMirrorUCmDragged = (float newU) => {
                _ch2MirrorUCm = newU;
                _ch2VisualDone = true;
                SyncCh2();
            };
        }
        if (this.BtnCh2ModeMirror != null) { this.BtnCh2ModeMirror.Click += (object s, RoutedEventArgs e) => { SetCh2SubMode(0); }; }
        if (this.BtnCh2ModeReflect != null) { this.BtnCh2ModeReflect.Click += (object s, RoutedEventArgs e) => { SetCh2SubMode(1); }; }
        if (this.BtnCh2ModePinhole != null) { this.BtnCh2ModePinhole.Click += (object s, RoutedEventArgs e) => { SetCh2SubMode(2); }; }

        BtnCh2Fold.Click += (object s, RoutedEventArgs e) => { ToggleCh2Evidence(); };

        if (this.BtnCh2ActionA != null)
        {
            this.BtnCh2ActionA.Click += (object s, RoutedEventArgs e) => {
                _ch2VisualDone = true;
                if (_ch2SubMode == 0) { _ch2MirrorUCm = 240.0f; }
                else if (_ch2SubMode == 1) { _ch2MirrorRotDeg = 0.0f; }
                else { _ch2PinholeApMm = 2.0f; _ch2ShadowCompare = false; }
                SyncCh2();
            };
        }
        if (this.BtnCh2ActionB != null)
        {
            this.BtnCh2ActionB.Click += (object s, RoutedEventArgs e) => {
                _ch2VisualDone = true;
                if (_ch2SubMode == 0) { _ch2MirrorUCm = 80.0f; }
                else if (_ch2SubMode == 1) { _ch2MirrorRotDeg = 10.0f; }
                else { _ch2PinholeApMm = 40.0f; _ch2ShadowCompare = false; }
                SyncCh2();
            };
        }
        if (this.BtnCh2ActionC != null)
        {
            this.BtnCh2ActionC.Click += (object s, RoutedEventArgs e) => {
                _ch2VisualDone = true;
                if (_ch2SubMode == 0) { _stateCh2.SetHighlight("mirror_ruler_height", "pulse_blue", 3.0f); }
                else if (_ch2SubMode == 1) { _ch2MirrorRotDeg = -10.0f; }
                else { _ch2ShadowCompare = !_ch2ShadowCompare; }
                SyncCh2();
            };
        }
    }

    private void ToggleCh2Evidence()
    {
        if (_ch2SubMode == 1) { _ch2PaperFolded = !_ch2PaperFolded; }
        else if (_ch2SubMode == 2) { _ch2PinholeShape = (_ch2PinholeShape + 1) % 3; }
        else { return; }
        _ch2VisualDone = true;
        SyncCh2();
    }

    private void SetCh2SubMode(int mode)
    {
        _ch2SubMode = mode;
        BtnCh2Fold.Visibility = mode != 0 ? Visibility.Visible : Visibility.Collapsed;
        if (mode == 0)
        {
            Ch2ActionALabel = "拉远至 240 cm";
            Ch2ActionBLabel = "拉近至 80 cm";
            Ch2ActionCLabel = "标尺测高核对";
        }
        else if (mode == 1)
        {
            Ch2ActionALabel = "镜面归零 (0度)";
            Ch2ActionBLabel = "镜面顺转 +10度";
            Ch2ActionCLabel = "镜面逆转 -10度";
        }
        else
        {
            Ch2ActionALabel = "小孔 2 mm";
            Ch2ActionBLabel = "大孔 40 mm";
            Ch2ActionCLabel = "切换影子对比";
        }
        SyncCh2();
    }

    private void SyncCh2()
    {
        _ch2ReflectSurfDeg = Math.Clampf(_ch2ReflectSurfDeg, 1.0f + _ch2MirrorRotDeg, 90.0f + _ch2MirrorRotDeg);
        string hiId = (_stateCh2 != null && _stateCh2.ActiveHighlight != null) ? _stateCh2.ActiveHighlight.TargetElementId : "";
        if (_activeRoute == 2) { ReadInstrument(); }
        if (this.LightCanvas != null)
        {
            this.LightCanvas.PaperFolded = _ch2PaperFolded;
            this.LightCanvas.SetCh2State(_ch2SubMode, _ch2MirrorUCm, _ch2ReflectSurfDeg, _ch2MirrorRotDeg, _ch2PinholeApMm, _ch2PinholeShape, _ch2ShadowCompare, hiId);
        }

        if (_ch2SubMode == 0)
        {
            float alphaDeg = 53.1f * (80.0f / _ch2MirrorUCm);
            if (alphaDeg > 65.0f) { alphaDeg = 65.0f; }
            Ch2SummaryTitle = "平面镜成像特点：像高 = 物高 = 160.0 cm | 像距 v = 物距 u = " + Fmt1(_ch2MirrorUCm) + " cm";
            Ch2SummaryDetail = "当前人眼视角张角约 " + Fmt1(alphaDeg) + " 度：向后退远时像的实际高度不变，仅视角夹角缩小。";
            if (_activeRoute == 2) { TelemetryReadout = "Ch2 光现象 | 平面镜 u=v=" + Fmt1(_ch2MirrorUCm) + " cm | 像高=160 cm"; }
        }
        else if (_ch2SubMode == 1)
        {
            float effInc = Math.Clampf((90.0f - _ch2ReflectSurfDeg) + _ch2MirrorRotDeg, 0.0f, 89.0f);
            float defl = 2.0f * _ch2MirrorRotDeg;
            Ch2SummaryTitle = "反射定律量角器：入射角 i = 反射角 r = " + Fmt1(effInc) + " 度 | 反射光线偏转 " + Fmt1(defl) + " 度";
            Ch2SummaryDetail = "法线始终垂直于镜面（0 度基准）：镜面转过 " + Fmt1(_ch2MirrorRotDeg) + " 度时，法线同步转 " + Fmt1(_ch2MirrorRotDeg) + " 度，反射光线转 2 倍角度。";
            if (_activeRoute == 2) { TelemetryReadout = "Ch2 光现象 | 反射量角器 i=r=" + Fmt1(effInc) + " 度"; }
        }
        else
        {
            Ch2SummaryTitle = _ch2ShadowCompare ? "影子对照模式：不透明障碍物挡光形成的暗区" : ("小孔成像孔径 = " + Fmt1(_ch2PinholeApMm) + " mm | " + (_ch2PinholeApMm <= 8.0f ? "清晰倒立实像（与孔形无关）" : "孔径过大糊成孔形亮斑"));
            Ch2SummaryDetail = "小孔只允许各物点的一小束光沿直线通过。来自不同物点的光在孔处交叉，在屏上形成倒像；孔足够小时，孔形不决定像形。";
            if (_activeRoute == 2) { TelemetryReadout = "Ch2 光现象 | 小孔孔径 " + Fmt1(_ch2PinholeApMm) + " mm"; }
        }

        Ch2FoldLabel = _ch2SubMode == 2 ? "只换孔形" : (_ch2PaperFolded ? "展开右纸板" : "折右纸板");
        if (_ch2SubMode == 1 && _ch2PaperFolded)
        {
            Ch2SummaryDetail = "镜面与光源没有移动，反射方向不变。右半纸板已折离原平面，因此板上看不到反射光迹。";
        }
        RefreshActiveSnapshotJson();
        if (_activeRoute == 2) { SnapshotPreview = _stateCh2.SnapshotJson; }
        BindingEngine.Flush();
    }

    // ========================================================================
    // Chapter 4 Logic (Thermal Phase Change: Crystal Melt / Double Cup / White Gas)
    // ========================================================================
    private void WireCh4Events()
    {
        if (this.BtnCh4ModeMelt != null) { this.BtnCh4ModeMelt.Click += (object s, RoutedEventArgs e) => { SetCh4SubMode(0); }; }
        if (this.BtnCh4ModeCup != null) { this.BtnCh4ModeCup.Click += (object s, RoutedEventArgs e) => { SetCh4SubMode(1); }; }
        if (this.BtnCh4ModeWhiteGas != null) { this.BtnCh4ModeWhiteGas.Click += (object s, RoutedEventArgs e) => { SetCh4SubMode(2); }; }

        if (this.BtnCh4Hypo != null)
        {
            this.BtnCh4Hypo.Click += (object sender, RoutedEventArgs e) => ShowHypoPlateau();
        }
        if (this.BtnCh4ActionA != null)
        {
            this.BtnCh4ActionA.Click += (object s, RoutedEventArgs e) => {
                _ch4VisualDone = true;
                if (_ch4SubMode == 0) { _ch4Substance = 0; }
                else if (_ch4SubMode == 1) { _ch4PressureKpa = 101.3f; }
                else { _ch4WgScene = 0; }
                SyncCh4();
            };
        }
        if (this.BtnCh4ActionB != null)
        {
            this.BtnCh4ActionB.Click += (object s, RoutedEventArgs e) => {
                _ch4VisualDone = true;
                if (_ch4SubMode == 0) { _ch4Substance = 2; }
                else if (_ch4SubMode == 1) { _ch4PressureKpa = 58.0f; }
                else { _ch4WgScene = 1; }
                SyncCh4();
            };
        }
        if (this.BtnCh4ActionC != null)
        {
            this.BtnCh4ActionC.Click += (object s, RoutedEventArgs e) => {
                _ch4VisualDone = true;
                if (_ch4SubMode == 0) { _ch4TimeSec = 60.0f; _ch4HeaterOn = !_ch4HeaterOn; }
                else if (_ch4SubMode == 1) { _ch4PressureKpa = 150.0f; }
                else { _ch4MagZone = (_ch4MagZone == 0) ? 1 : 0; }
                SyncCh4();
            };
        }
    }

    private void ShowHypoPlateau()
    {
        _ch4SubMode = 0;
        _ch4Substance = 1;
        _ch4TimeSec = 60.0f;
        _ch4VisualDone = true;
        SyncCh4();
    }

    private void SetCh4SubMode(int mode)
    {
        _ch4SubMode = mode;
        if (mode == 0)
        {
            Ch4ActionALabel = "冰 (0 C 晶体)";
            Ch4ActionBLabel = "石蜡 (非晶体)";
            Ch4ActionCLabel = "酒精灯开关";
        }
        else if (mode == 1)
        {
            Ch4ActionALabel = "常压 101.3 kPa";
            Ch4ActionBLabel = "抽气 58 kPa (复沸)";
            Ch4ActionCLabel = "加压 150 kPa";
        }
        else
        {
            Ch4ActionALabel = "开水壶嘴场景";
            Ch4ActionBLabel = "夏日冰棍场景";
            Ch4ActionCLabel = "切换 A/B 放大区";
        }
        SyncCh4();
    }

    private float EvalCh4TempAt(float tSec)
    {
        if (_ch4Substance == 2)
        {
            return 30.0f + tSec * 0.42f;
        }
        float mp = (_ch4Substance == 1) ? 48.0f : 0.0f;
        float tStart = mp - 10.0f;
        if (tSec <= 40.0f) { return tStart + tSec * 0.25f; }
        if (tSec <= 80.0f) { return mp; }
        return mp + (tSec - 80.0f) * 0.25f;
    }

    private void SyncCh4()
    {
        int i = 0;
        ThermalDevice.Visibility = _ch4SubMode == 0 ? Visibility.Visible : Visibility.Collapsed;
        BtnCh4Hypo.Visibility = _ch4SubMode == 0 ? Visibility.Visible : Visibility.Collapsed;
        if (_activeRoute == 4)
        {
            if (_ch4SubMode == 0)
            {
                PredictionPromptText = _ch4Substance == 1
                    ? "水浴持续加热 48°C 海波，固体尚未完全熔化时，温度计示数怎么变？"
                    : "对 0°C 冰水混合物持续加热，冰全部熔化前温度计示数怎么变？";
                PredOptionBLabel = _ch4Substance == 1 ? "保持 48°C（熔化平台）" : "保持 0°C（熔化平台）";
            }
            ReadInstrument();
        }
        while (i < 61)
        {
            _ch4Temps[i] = EvalCh4TempAt(_ch4Ts[i]);
            i = i + 1;
        }
        float curT = EvalCh4TempAt(_ch4TimeSec);
        float latRatio = 0.0f;
        if (_ch4Substance == 2)
        {
            latRatio = Math.Clampf((curT - 45.0f) / 25.0f, 0.0f, 1.0f);
        }
        else
        {
            if (_ch4TimeSec <= 40.0f) { latRatio = 0.0f; }
            else if (_ch4TimeSec >= 80.0f) { latRatio = 1.0f; }
            else { latRatio = (_ch4TimeSec - 40.0f) / 40.0f; }
        }

        if (_activeRoute == 4 && _ch4SubMode == 0)
        {
            int piece = 0;
            while (piece < 6)
            {
                bool present = _ch4Substance != 2 && (float)piece < (1.0f - latRatio) * 6.0f;
                float x = present ? 158.0f + (piece % 2 == 0 ? -1.0f : 1.0f) * (7.0f + (float)(piece % 3) * 1.4f) : -500.0f;
                float y = 242.0f - (float)(piece / 2) * 7.0f + (piece % 2 == 0 ? 0.0f : 3.0f);
                ThermalDevice.SetNodeTarget("Crystal" + piece, x, y);
                ThermalDevice.SetNodeTarget("Crystal" + piece + "Glint", x - 1.0f, y - 3.0f);
                piece = piece + 1;
            }
        }
        bool innerBoiling = (_ch4PressureKpa < 95.0f);
        string hiId = (_stateCh4 != null && _stateCh4.ActiveHighlight != null) ? _stateCh4.ActiveHighlight.TargetElementId : "";
        if (this.ThermalCanvas != null)
        {
            this.ThermalCanvas.SetCh4State(_ch4SubMode, _ch4Substance, curT, latRatio, _ch4HeaterOn, _ch4PressureKpa, innerBoiling, _ch4WgScene, _ch4MagZone, hiId);
        }
        if (this.ChartTT != null)
        {
            this.ChartTT.SetSamples(_ch4Ts, _ch4Temps, 61);
            this.ChartTT.SetCursor(_ch4TimeSec, curT);
            bool hiPlat = (_ch4Substance != 2);
            this.ChartTT.SetHighlightFlags(false, false, hiPlat, 40.0f, 80.0f, "BC 晶体恒温熔化平台", 0.7f);
        }

        if (_activeRoute == 4)
        {
            if (_ch4SubMode == 0)
            {
                TelemetryReadout = "Ch4 物态变化 | t = " + Fmt1(_ch4TimeSec) + " s | T = " + Fmt1(curT) + " C | 晶格拆解 " + ("" + (int)(latRatio * 100.0f)) + "%";
            }
            else if (_ch4SubMode == 1)
            {
                TelemetryReadout = "Ch4 套杯沸腾 | 气压 = " + Fmt1(_ch4PressureKpa) + " kPa | " + (innerBoiling ? "沸点降至 ~84.8 C (复沸)" : "ΔT = 0 C (不沸腾)");
            }
            else
            {
                TelemetryReadout = "Ch4 白气放大镜 | " + (_ch4MagZone == 0 ? "A区: 透明单分子水蒸气" : "B区: 液化小水滴团");
            }
        }

        RefreshActiveSnapshotJson();
        if (_activeRoute == 4) { SnapshotPreview = _stateCh4.SnapshotJson; }
        BindingEngine.Flush();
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
        if (_stateCh5 != null && _stateCh5.StageIndex < 2 && mode != 0) { _stateCh5.StageIndex = 2; }
        SyncCh5AtTime(_ch5TSec);
        if (_activeRoute == 5) { SyncSidebarFromActiveState(); }
    }

    private void SyncCh5AtTime(float tSec)
    {
        _ch5TSec = Math.Clampf(tSec, 0.0f, _ch5TMax);
        float sVal = EvalCh5S(_ch5TSec);
        if (_activeRoute == 5) { ReadInstrument(); }
        float vVal = EvalCh5V(_ch5TSec);

        int strobeCount = 0;
        float st = 0.0f;
        while (st <= _ch5TSec && strobeCount < 11)
        {
            _ch5Strobes[strobeCount] = EvalCh5S(st);
            strobeCount = strobeCount + 1;
            st = st + 1.0f;
        }

        if (this.TrackCanvas != null) { this.TrackCanvas.SetState(_ch5TSec, sVal, vVal, _ch5Strobes, strobeCount, _ch5Mode == 3); }
        if (this.ChartST != null) { this.ChartST.SetCursor(_ch5TSec, sVal); }
        if (this.ChartVT != null) { this.ChartVT.SetCursor(_ch5TSec, vVal); }

        if (_activeRoute == 5)
        {
            TelemetryReadout = "Ch5 运动学 | t = " + Fmt1(_ch5TSec) + " s | s = " + Fmt1(sVal) + " m | v = " + Fmt1(vVal) + " m/s";
        }
        RefreshActiveSnapshotJson();
        if (_activeRoute == 5) { SnapshotPreview = _stateCh5.SnapshotJson; }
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
        bool isAtFocus = Math.Absf(denom) < 0.0001f;
        bool isReal = denom > 0.0001f;
        float vCm = isAtFocus ? 999.0f : (_ch3UCm * _ch3FCm) / denom;
        float mag = isAtFocus ? 0.0f : (-vCm / _ch3UCm);

        if (autoFocus && isReal) { _ch3ScreenCm = Math.Clampf(vCm, 6.0f, 39.0f); }
        float blurPx = isReal ? (Math.Absf(_ch3ScreenCm - vCm) * 2.2f) : 0.0f;

        if (this.BenchCanvas != null) { this.BenchCanvas.SetOpticsState(_ch3FCm, _ch3UCm, _ch3ScreenCm, _ch3BlockUpper, _ch3RayOverlay); }
        if (_activeRoute == 3) { ReadInstrument(); }
        if (this.ScreenPreview != null)
        {
            bool hiBright = _stateCh3 != null && _stateCh3.IsHighlightActive("screen_preview_brightness");
            this.ScreenPreview.SetPreview(isReal, mag, blurPx, _ch3BlockUpper, hiBright, isAtFocus);
        }

        if (isAtFocus)
        {
            Ch3RegimeText = "成像性质：u = f 平行光射出，不成像（探照灯原理）";
            Ch3DetailText = "蜡烛位于焦点处，折射光线互相平行，光屏上无法成像。";
        }
        else if (isReal)
        {
            if (_ch3UCm > _ch3FCm * 2.0f + 0.0001f)
            {
                Ch3RegimeText = "成像性质：倒立、缩小、实像（照相机原理）";
                Ch3DetailText = "u > 2f，像距在 f 与 2f 之间。到达像点光线：" + (_ch3BlockUpper ? "10/20 条（亮度 50%）" : "20/20 条（亮度 100%）") + "。";
            }
            else if (Math.Absf(_ch3UCm - _ch3FCm * 2.0f) <= 0.0001f)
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
        if (_activeRoute == 1) { ReadInstrument(); }
        if (this.SourceCanvas != null) { this.SourceCanvas.SetWaveState(_ch1FreqHz, _ch1AmpNorm, _ch1PhaseRad, _ch1Timbre); }
        if (this.ScopeCanvas != null) { this.ScopeCanvas.SetWaveState(_ch1FreqHz, _ch1AmpNorm, _ch1PhaseRad, _ch1Timbre, hiId); }

        int freqInt = (int)(_ch1FreqHz + 0.5f);
        int ampPct = (int)(_ch1AmpNorm * 100.0f + 0.5f);
        float cyclesIn10Ms = _ch1FreqHz * 0.010f;
        string timbreCn = _ch1Timbre == 0 ? "音叉(纯音正弦波)" : (_ch1Timbre == 1 ? "长笛(奇偶泛音叠加)" : "小提琴(丰富锯齿泛音)");
        Ch1WaveFeatureText = "音色: " + timbreCn + " | 10 ms 窗口内包含 " + Fmt1(cyclesIn10Ms) + " 个完整周期（频率决定音调，振幅决定响度）";

        if (_activeRoute == 1) { TelemetryReadout = "Ch1 声学 | f = " + ("" + freqInt) + " Hz | A = " + ("" + ampPct) + "%"; }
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
            _stateCh5.SnapshotJson = "{\"schema_version\":\"2.0.0\",\"chapter_id\":\"g8a_ch05\",\"lab_id\":\"ch05_dual_graph\",\"state\":\"" + _stateCh5.MisconceptionStatus + "\",\"domain_state\":{\"mode\":\"" + modeStr + "\",\"t_s\":" + Fmt1(_ch5TSec) + ",\"s_m\":" + Fmt1(sVal) + ",\"v_ms\":" + Fmt1(vVal) + "}}";
        }
        if (_stateCh4 != null)
        {
            float curT = EvalCh4TempAt(_ch4TimeSec);
            string subStr = _ch4SubMode == 0 ? "crystal_melt" : (_ch4SubMode == 1 ? "double_cup" : "white_gas");
            _stateCh4.SnapshotJson = "{\"schema_version\":\"2.0.0\",\"chapter_id\":\"g8a_ch04\",\"lab_id\":\"ch04_" + subStr + "\",\"state\":\"" + _stateCh4.MisconceptionStatus + "\",\"domain_state\":{\"sub_mode\":\"" + subStr + "\",\"time_s\":" + Fmt1(_ch4TimeSec) + ",\"temp_c\":" + Fmt1(curT) + ",\"pressure_kpa\":" + Fmt1(_ch4PressureKpa) + "}}";
        }
        if (_stateCh3 != null)
        {
            string blkStr = _ch3BlockUpper ? "top_half" : "none";
            string raysStr = _ch3BlockUpper ? "10" : "20";
            _stateCh3.SnapshotJson = "{\"schema_version\":\"2.0.0\",\"chapter_id\":\"g8a_ch03\",\"lab_id\":\"ch03_convex_lens\",\"state\":\"" + _stateCh3.MisconceptionStatus + "\",\"domain_state\":{\"f_cm\":" + Fmt1(_ch3FCm) + ",\"u_cm\":" + Fmt1(_ch3UCm) + ",\"screen_cm\":" + Fmt1(_ch3ScreenCm) + ",\"block_mask\":\"" + blkStr + "\",\"rays_reaching_image\":" + raysStr + ",\"image_completeness\":1.0}}";
        }
        if (_stateCh2 != null)
        {
            string subStr = _ch2SubMode == 0 ? "plane_mirror" : (_ch2SubMode == 1 ? "reflection_protractor" : "pinhole_shadow");
            _stateCh2.SnapshotJson = "{\"schema_version\":\"2.0.0\",\"chapter_id\":\"g8a_ch02\",\"lab_id\":\"ch02_" + subStr + "\",\"state\":\"" + _stateCh2.MisconceptionStatus + "\",\"domain_state\":{\"sub_mode\":\"" + subStr + "\",\"incidence_deg\":" + Fmt1(90.0f - _ch2ReflectSurfDeg + _ch2MirrorRotDeg) + ",\"mirror_rotation_deg\":" + Fmt1(_ch2MirrorRotDeg) + ",\"u_cm\":" + Fmt1(_ch2MirrorUCm) + ",\"image_height_cm\":160.0,\"aperture_mm\":" + Fmt1(_ch2PinholeApMm) + ",\"paper_folded\":" + (_ch2PaperFolded ? "true" : "false") + ",\"aperture_shape\":" + _ch2PinholeShape + "}}";
        }
        if (_stateCh1 != null)
        {
            int freqInt = (int)(_ch1FreqHz + 0.5f);
            int ampPct = (int)(_ch1AmpNorm * 100.0f + 0.5f);
            _stateCh1.SnapshotJson = "{\"schema_version\":\"2.0.0\",\"chapter_id\":\"g8a_ch01\",\"lab_id\":\"ch01_oscilloscope\",\"state\":\"" + _stateCh1.MisconceptionStatus + "\",\"domain_state\":{\"freq_hz\":" + ("" + freqInt) + ",\"amp_pct\":" + ("" + ampPct) + "}}";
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
        if (_activeRoute == 0 || _activeRoute == 7 || _activeRoute == 8 || _activeRoute == 9 || _activeRoute == 10) { return; }

        InquiryLabState st = ActiveState();
        if (st.StepStream(dt))
        {
            TutorMessage = st.TutorMessage;
            BindingEngine.Flush();
        }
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
