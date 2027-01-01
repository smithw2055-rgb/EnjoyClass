module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import Aero.UI.Motion;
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
        dc.FillRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, ParseUtil.ParseColor("#FFFEFDFB"));
        uint grid = ParseUtil.ParseColor("#FFEDE8DF");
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
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, ParseUtil.ParseColor("#FFD8D1C4"), 1.0f);
    }

    public static void DrawBlueprint(DrawingContext dc, float w, float h)
    {
        dc.FillRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, ParseUtil.ParseColor("#FFFEFDFB"));
        uint majorCol = ParseUtil.ParseColor("#FFEDE8DF");
        uint dotCol = ParseUtil.ParseColor("#FFD5CCC0");
        float step = 40.0f;
        float x = step;
        while (x < w - 4.0f)
        {
            dc.DrawLine(x, 4.0f, x, h - 4.0f, majorCol, 1.0f);
            x = x + step;
        }
        float y = step;
        while (y < h - 4.0f)
        {
            dc.DrawLine(4.0f, y, w - 4.0f, y, majorCol, 1.0f);
            y = y + step;
        }
        float gx = step;
        while (gx < w - 4.0f)
        {
            float gy = step;
            while (gy < h - 4.0f)
            {
                dc.FillRect(gx - 1.0f, gy - 1.0f, 2.0f, 2.0f, dotCol);
                gy = gy + step;
            }
            gx = gx + step;
        }
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, ParseUtil.ParseColor("#FFD8D1C4"), 1.2f);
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

