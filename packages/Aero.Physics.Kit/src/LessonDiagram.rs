module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Lifelike, physically accurate animated diagrams for all 22 Grade-8 Fall synchronized lessons.
public class LessonDiagram : CustomDrawElement
{
    private int topic = 0;
    private int example = 0;
    public float AnimClock { get; private set; } = 0.0f;

    public override string GetTypeName() { return "LessonDiagram"; }

    public void ShowCase(int section, int which)
    {
        topic = section;
        example = which;
        InvalidateDraw();
    }

    public void StepAnim(float dt)
    {
        if (this.Visibility != Visibility.Visible) { return; }
        AnimClock = AnimClock + dt;
        if (AnimClock > 628.3185f) { AnimClock = AnimClock - 628.3185f; }
        InvalidateDraw();
    }

    private float Frac01(float v)
    {
        float f = v - (float)((int)v);
        return f < 0.0f ? (f + 1.0f) : f;
    }

    private void Caption(DrawingContext dc, string text, float x, float y, uint color)
    {
        dc.DrawText(text, x, y, 320.0f, 19.0f, "Droid Sans Fallback", 11.5f, color);
    }

    private void Pill(DrawingContext dc, string text, float x, float y, float pw, uint borderCol, uint textCol)
    {
        dc.FillRoundedRect(x, y, pw, 22.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#F4FEFDFB"));
        dc.StrokeRoundedRect(x, y, pw, 22.0f, 6.0f, 6.0f, borderCol, 1.1f);
        dc.DrawText(text, x + 6.0f, y + 3.0f, pw - 12.0f, 16.0f, "Droid Sans Fallback", 10.5f, textCol, HorizontalAlignment.Center, VerticalAlignment.Top);
    }

    private void DrawDashed(DrawingContext dc, float x1, float y1, float x2, float y2, uint col, float width)
    {
        float dx = x2 - x1;
        float dy = y2 - y1;
        float len = Math.Sqrtf(dx * dx + dy * dy);
        if (len < 3.0f) { return; }
        int segs = (int)(len / 9.0f);
        if (segs < 2) { segs = 2; }
        if (segs > 32) { segs = 32; }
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

    private void Vector(DrawingContext dc, float x1, float y1, float x2, float y2, uint color)
    {
        dc.DrawLine(x1, y1, x2, y2, color, 2.2f);
        float dx = x2 - x1;
        float dy = y2 - y1;
        float d = Math.Sqrtf(dx * dx + dy * dy);
        if (d < 4.0f) { return; }
        float ux = dx / d;
        float uy = dy / d;
        dc.DrawLine(x2, y2, x2 - ux * 8.5f - uy * 4.2f, y2 - uy * 8.5f + ux * 4.2f, color, 2.0f);
        dc.DrawLine(x2, y2, x2 - ux * 8.5f + uy * 4.2f, y2 - uy * 8.5f - ux * 4.2f, color, 2.0f);
    }

    private void DrawPhoton(DrawingContext dc, float x1, float y1, float x2, float y2, float t, uint glowCol)
    {
        float px = x1 + (x2 - x1) * t;
        float py = y1 + (y2 - y1) * t;
        dc.FillEllipse(px, py, 5.2f, 5.2f, glowCol);
        dc.FillEllipse(px, py, 2.4f, 2.4f, ParseUtil.ParseColor("#FFFFFFFF"));
    }

    private void DrawCandle(DrawingContext dc, float cx, float baseY, float bodyH, bool inverted, float phase)
    {
        float sway = Math.Sinf(phase * 7.5f) * 1.4f;
        uint wax = ParseUtil.ParseColor("#FFF2DEC0");
        uint waxEdge = ParseUtil.ParseColor("#FFC7A16E");
        uint fOut = ParseUtil.ParseColor("#FFFF8A2B");
        uint fIn = ParseUtil.ParseColor("#FFFFF3B0");
        if (!inverted)
        {
            dc.FillRoundedRect(cx - 5.5f, baseY - bodyH, 11.0f, bodyH, 2.5f, 2.5f, wax);
            dc.StrokeRoundedRect(cx - 5.5f, baseY - bodyH, 11.0f, bodyH, 2.5f, 2.5f, waxEdge, 1.0f);
            dc.DrawLine(cx, baseY - bodyH, cx, baseY - bodyH - 5.0f, ParseUtil.ParseColor("#FF4A3525"), 1.5f);
            dc.FillEllipse(cx + sway, baseY - bodyH - 12.0f, 5.0f, 9.0f, fOut);
            dc.FillEllipse(cx + sway * 0.5f, baseY - bodyH - 10.0f, 2.4f, 4.6f, fIn);
        }
        else
        {
            dc.FillRoundedRect(cx - 5.0f, baseY, 10.0f, bodyH, 2.5f, 2.5f, ParseUtil.ParseColor("#CCF2DEC0"));
            dc.FillEllipse(cx + sway * 0.6f, baseY + bodyH + 10.0f, 4.6f, 8.2f, fOut);
            dc.FillEllipse(cx + sway * 0.3f, baseY + bodyH + 8.0f, 2.2f, 4.2f, fIn);
        }
    }

    private void DrawMirrorBar(DrawingContext dc, float x, float yTop, float yBot)
    {
        dc.FillRect(x - 2.0f, yTop, 4.5f, yBot - yTop, ParseUtil.ParseColor("#FF9BE7FA"));
        dc.DrawLine(x - 2.0f, yTop, x - 2.0f, yBot, ParseUtil.ParseColor("#FFE8FBFF"), 1.6f);
        float hy = yTop + 4.0f;
        while (hy < yBot - 3.0f)
        {
            dc.DrawLine(x + 2.5f, hy, x + 8.5f, hy + 6.0f, ParseUtil.ParseColor("#886A8CA6"), 1.1f);
            hy = hy + 9.0f;
        }
    }

    private void DrawBackdrop(DrawingContext dc, float w, float h)
    {
        dc.FillRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, ParseUtil.ParseColor("#FFFDFBF6"));
        uint g = ParseUtil.ParseColor("#FFECE5D7");
        float gx = 36.0f;
        while (gx < w - 8.0f)
        {
            dc.DrawLine(gx, 6.0f, gx, h - 6.0f, g, 0.8f);
            gx = gx + 36.0f;
        }
        float gy = 36.0f;
        while (gy < h - 8.0f)
        {
            dc.DrawLine(6.0f, gy, w - 6.0f, gy, g, 0.8f);
            gy = gy + 36.0f;
        }
        dc.StrokeRoundedRect(0.5f, 0.5f, w - 1.0f, h - 1.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FFD8D1C4"), 1.2f);
    }

    public override void OnRender(DrawingContext dc)
    {
        float aw = this.ActualWidth > 160.0f ? this.ActualWidth : 640.0f;
        float ah = this.ActualHeight > 120.0f ? this.ActualHeight : 210.0f;
        DrawBackdrop(dc, aw, ah);

        float refW = 680.0f;
        float refH = 220.0f;
        float sx = (aw - 24.0f) / refW;
        float sy = (ah - 18.0f) / refH;
        float s = sx < sy ? sx : sy;
        if (s < 0.5f) { s = 0.5f; }
        float tx = (aw - refW * s) * 0.5f;
        float ty = (ah - refH * s) * 0.5f;
        dc.PushTransform(tx, ty, s, s, 0.0f);
        RenderTopic(dc, refW, refH);
        dc.PopTransform();
    }

    private void RenderTopic(DrawingContext dc, float w, float h)
    {
        float mid = w * 0.5f;
        float cy = h * 0.52f;

        uint cyan = ParseUtil.ParseColor("#FF157A8E");
        uint amber = ParseUtil.ParseColor("#FF9A5A12");
        uint teal = ParseUtil.ParseColor("#FF1A845C");
        uint ink = ParseUtil.ParseColor("#FF1F252B");
        uint muted = ParseUtil.ParseColor("#FF5C6670");
        uint red = ParseUtil.ParseColor("#FFB63B32");
        uint steel = ParseUtil.ParseColor("#FF6B7C8C");
        uint grid = ParseUtil.ParseColor("#FFCFC7B8");

        int k = example;

        // 1.1 声音是什么
        if (topic == 0)
        {
            if (k < 2)
            {
                float fx = w * 0.28f;
                float baseY = h - 38.0f;
                // 3D Wireframe Resonance Box
                Wireframe3DApparatus.DrawWireBox3D(dc, fx - 38.0f, baseY - 22.0f, 76.0f, 22.0f, 18.0f,
                    ParseUtil.ParseColor("#FFDFC19E"), ParseUtil.ParseColor("#FFEED8BD"), ParseUtil.ParseColor("#FFC49E72"), amber, Wireframe3DApparatus.HiddenInk());
                dc.FillRoundedRect(fx - 26.0f, baseY - 15.0f, 52.0f, 11.0f, 2.0f, 2.0f, ParseUtil.ParseColor("#FF4A3525"));
                // Tuning fork
                dc.DrawLine(fx, baseY - 22.0f, fx, baseY - 48.0f, steel, 5.0f);
                float vib = k == 0 ? (Math.Sinf(AnimClock * 26.0f) * 3.8f) : 0.0f;
                dc.DrawLine(fx - 13.0f, baseY - 48.0f, fx + 13.0f, baseY - 48.0f, steel, 4.5f);
                dc.DrawLine(fx - 13.0f, baseY - 48.0f, fx - 13.0f - vib, baseY - 116.0f, cyan, 4.2f);
                dc.DrawLine(fx + 13.0f, baseY - 48.0f, fx + 13.0f + vib, baseY - 116.0f, cyan, 4.2f);
                // Suspended ping-pong ball
                float pivotX = fx + 24.0f;
                float pivotY = 24.0f;
                float swing = k == 0 ? (18.0f + Math.Absf(Math.Sinf(AnimClock * 5.2f)) * 42.0f) : 4.0f;
                float bx = pivotX + swing;
                float by = baseY - 82.0f - (k == 0 ? Math.Absf(Math.Sinf(AnimClock * 5.2f)) * 18.0f : 0.0f);
                dc.DrawLine(pivotX - 10.0f, pivotY, pivotX + 18.0f, pivotY, steel, 2.5f);
                dc.DrawLine(pivotX, pivotY, bx, by, muted, 1.3f);
                dc.FillEllipse(bx, by, 10.5f, 10.5f, amber);
                dc.FillEllipse(bx - 3.0f, by - 3.0f, 3.0f, 2.2f, ParseUtil.ParseColor("#CCFFFFFF"));

                if (k == 0)
                {
                    int ri = 0;
                    while (ri < 3)
                    {
                        float p = Frac01(AnimClock * 0.85f + (float)ri * 0.333f);
                        float rr = 22.0f + p * 64.0f;
                        dc.StrokeEllipse(fx + 16.0f, baseY - 82.0f, rr, rr * 0.85f, ParseUtil.ParseColor("#6638D9F5"), 1.6f);
                        ri = ri + 1;
                    }
                    Pill(dc, "音叉振动 → 轻球弹开 · 空气声速 340 m/s", w * 0.50f, 38.0f, w * 0.45f, cyan, ink);
                    Caption(dc, "声音由物体振动产生，响度不影响同温声速", w * 0.50f, 76.0f, muted);
                    Caption(dc, "回声测距：单程 s = v·t / 2", w * 0.50f, 102.0f, teal);
                }
                else
                {
                    // Hand/clamp pinching prongs
                    dc.FillRoundedRect(fx - 26.0f, baseY - 94.0f, 52.0f, 14.0f, 5.0f, 5.0f, amber);
                    dc.DrawText("按住停振", fx - 24.0f, baseY - 94.0f, 48.0f, 14.0f, "Droid Sans Fallback", 9.5f, ParseUtil.ParseColor("#FFFEFDFB"), HorizontalAlignment.Center, VerticalAlignment.Top);
                    // Previously emitted wave packet still moving rightward!
                    float wp = Frac01(AnimClock * 0.45f);
                    float wx = fx + 96.0f + wp * (w * 0.40f);
                    dc.StrokeEllipse(wx, baseY - 80.0f, 14.0f, 30.0f, teal, 2.0f);
                    Vector(dc, wx + 16.0f, baseY - 80.0f, wx + 46.0f, baseY - 80.0f, teal);
                    Pill(dc, "停振 = 停止发新声，已发声波继续传播", w * 0.48f, 32.0f, w * 0.47f, amber, ink);
                    Caption(dc, "声波离开音叉后仍在空气中向前传播", w * 0.48f, h - 42.0f, teal);
                }
            }
            else
            {
                // 3D Wireframe Domed Vacuum Bell Jar + Foam Pad + Connected Pump Pipe & Box
                float jx = w * 0.31f;
                float jy = h - 34.0f;
                Wireframe3DApparatus.DrawGlassJar3D(dc, jx - 70.0f, 34.0f, 140.0f, jy - 34.0f,
                    0.0f, 0u, cyan, false, false, true);
                // Foam isolation pad inside jar
                Wireframe3DApparatus.DrawWireBox3D(dc, jx - 36.0f, jy - 24.0f, 72.0f, 10.0f, 12.0f,
                    ParseUtil.ParseColor("#FFDFD7C8"), ParseUtil.ParseColor("#FFEAE3D5"), ParseUtil.ParseColor("#FFC8BFAF"), muted, Wireframe3DApparatus.HiddenInk());
                // Bell dome + oscillating striker
                float hm = Math.Sinf(AnimClock * 24.0f) * 7.0f;
                Wireframe3DApparatus.DrawWireSphere3D(dc, jx - 6.0f, jy - 62.0f, 18.0f, ParseUtil.ParseColor("#66D98A2B"), amber, Wireframe3DApparatus.HiddenInk());
                dc.DrawLine(jx + 20.0f, jy - 26.0f, jx + 20.0f + hm, jy - 62.0f, ink, 2.5f);
                dc.FillEllipse(jx + 20.0f + hm, jy - 62.0f, 5.5f, 5.5f, red);
                // Sparse air molecules thinning out
                int mi = 0;
                while (mi < 6)
                {
                    float mx = jx - 42.0f + (float)(mi % 3) * 40.0f + Math.Sinf(AnimClock * 3.0f + (float)mi) * 6.0f;
                    float my = 62.0f + (float)(mi / 3) * 46.0f + Math.Cosf(AnimClock * 2.5f + (float)mi) * 5.0f;
                    dc.FillEllipse(mx, my, 2.4f, 2.4f, ParseUtil.ParseColor("#88157A8E"));
                    mi = mi + 1;
                }
                // Connected pump exhaust pipe + mini 3D vacuum pump box
                dc.DrawLine(jx + 68.0f, jy - 10.0f, jx + 116.0f, jy - 10.0f, steel, 5.0f);
                dc.DrawLine(jx + 68.0f, jy - 11.5f, jx + 116.0f, jy - 11.5f, ParseUtil.ParseColor("#88FFFFFF"), 1.5f);
                Wireframe3DApparatus.DrawWireBox3D(dc, jx + 114.0f, jy - 34.0f, 50.0f, 32.0f, 14.0f,
                    Wireframe3DApparatus.MetalFront(), Wireframe3DApparatus.MetalTop(), Wireframe3DApparatus.MetalSide(), ink, Wireframe3DApparatus.HiddenInk());
                dc.FillEllipse(jx + 139.0f, jy - 18.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FFFEFDFB"));
                dc.StrokeEllipse(jx + 139.0f, jy - 18.0f, 8.0f, 8.0f, cyan, 1.2f);
                Vector(dc, jx + 76.0f, jy - 28.0f, jx + 110.0f, jy - 28.0f, cyan);
                Pill(dc, "抽气减压：电铃仍在振 · 罩外渐近无声", w * 0.56f, 40.0f, w * 0.40f, cyan, ink);
                Caption(dc, "实验事实 + 科学推理 → 真空不能传声", w * 0.56f, 80.0f, amber);
                Caption(dc, "空气越稀薄，罩外听到的声音越弱", w * 0.56f, 108.0f, muted);
            }
            return;
        }

        // 1.2 声音的特性
        if (topic == 1)
        {
            float gw = k == 2 ? (w * 0.62f) : (w - 56.0f);
            float gx = 28.0f;
            float gyTop = 40.0f;
            float gh = h - 76.0f;
            float midY = gyTop + gh * 0.5f;
            dc.FillRoundedRect(gx, gyTop, gw, gh, 6.0f, 6.0f, ParseUtil.ParseColor("#FFFAF8F3"));
            dc.StrokeRoundedRect(gx, gyTop, gw, gh, 6.0f, 6.0f, grid, 1.0f);
            dc.DrawLine(gx, midY, gx + gw, midY, grid, 1.2f);
            int cycles = k == 1 ? 8 : 4;
            float amp = k == 2 ? (gh * 0.40f) : (gh * 0.24f);
            float phase = AnimClock * 2.6f;
            float px = gx;
            float py = midY;
            int i = 0;
            while (i <= 200)
            {
                float u = (float)i / 200.0f;
                float x = gx + gw * u;
                float th = u * 6.2831853f * (float)cycles - phase;
                float wv = k == 2 ? (0.72f * Math.Sinf(th) + 0.26f * Math.Sinf(2.0f * th) + 0.14f * Math.Sinf(3.0f * th)) : Math.Sinf(th);
                float y = midY - amp * wv;
                if (i > 0) { dc.DrawLine(px, py, x, y, cyan, 2.2f); }
                px = x; py = y;
                i = i + 1;
            }
            // Amplitude double arrow
            dc.DrawLine(gx + 18.0f, midY, gx + 18.0f, midY - amp, amber, 2.2f);
            dc.FillEllipse(gx + 18.0f, midY - amp, 3.5f, 3.5f, amber);
            Caption(dc, k == 0 ? "基准音：10 ms 内 4 周期 (400 Hz)，振幅 2 格" : (k == 1 ? "加快振动：10 ms 内 8 周期 (800 Hz) → 音调变高" : "加大振幅(响度↑) + 泛音波形轮廓(音色)"), 26.0f, 12.0f, k == 1 ? cyan : amber);
            Caption(dc, "0 ms", gx, h - 24.0f, muted);
            Caption(dc, "10 ms", gx + gw - 42.0f, h - 24.0f, muted);

            if (k == 2)
            {
                // Mini knock vs blow water bottle comparison on right
                float bx = gx + gw + 18.0f;
                float bw = w - bx - 16.0f;
                dc.FillRoundedRect(bx, gyTop, bw, gh, 7.0f, 7.0f, ParseUtil.ParseColor("#FFF5F0E6"));
                dc.StrokeRoundedRect(bx, gyTop, bw, gh, 7.0f, 7.0f, teal, 1.1f);
                dc.DrawText("水瓶音调对比", bx + 8.0f, gyTop + 6.0f, bw - 16.0f, 16.0f, "Droid Sans Fallback", 11.0f, teal);
                int bi = 0;
                while (bi < 3)
                {
                    float x0 = bx + 18.0f + (float)bi * ((bw - 56.0f) * 0.5f);
                    float wFill = 16.0f + (float)bi * 16.0f;
                    dc.StrokeRoundedRect(x0, gyTop + 30.0f, 22.0f, 62.0f, 4.0f, 4.0f, ink, 1.3f);
                    dc.FillRoundedRect(x0 + 2.0f, gyTop + 90.0f - wFill, 18.0f, wFill, 2.0f, 2.0f, ParseUtil.ParseColor("#8838BDF8"));
                    bi = bi + 1;
                }
                dc.DrawText("敲瓶：水多音低", bx + 8.0f, gyTop + 98.0f, bw - 16.0f, 15.0f, "Droid Sans Fallback", 10.0f, amber);
                dc.DrawText("吹口：水多音高", bx + 8.0f, gyTop + 114.0f, bw - 16.0f, 15.0f, "Droid Sans Fallback", 10.0f, cyan);
            }
            return;
        }

        // 1.3 噪声及其控制 (Lifelike 3-stage scene: Machine -> Barrier -> Student+dB Meter)
        if (topic == 2)
        {
            float floorY = h - 42.0f;
            dc.DrawLine(20.0f, floorY, w - 20.0f, floorY, grid, 2.0f);
            float sx = w * 0.16f;
            float bx = w * 0.48f;
            float rx = w * 0.78f;

            // Left: Machine + damping pad (k==0 highlighted)
            float jiggle = k == 0 ? (Math.Sinf(AnimClock * 14.0f) * 1.0f) : (Math.Sinf(AnimClock * 26.0f) * 2.8f);
            dc.FillRoundedRect(sx - 34.0f, floorY - 58.0f + jiggle, 68.0f, 46.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FFD4D8DC"));
            dc.StrokeRoundedRect(sx - 34.0f, floorY - 58.0f + jiggle, 68.0f, 46.0f, 6.0f, 6.0f, k == 0 ? teal : steel, k == 0 ? 2.2f : 1.2f);
            dc.FillEllipse(sx, floorY - 35.0f + jiggle, 11.0f, 11.0f, amber);
            // Rubber pad under machine
            dc.FillRoundedRect(sx - 40.0f, floorY - 11.0f, 80.0f, 11.0f, 3.0f, 3.0f, k == 0 ? teal : ParseUtil.ParseColor("#FFDFD7C8"));
            Caption(dc, k == 0 ? "声源减振 (-6 dB)" : "噪声源 85 dB", sx - 44.0f, floorY + 6.0f, k == 0 ? teal : muted);

            // Sound waves propagating left -> right
            int wi = 0;
            while (wi < 3)
            {
                float wp = Frac01(AnimClock * 0.75f + (float)wi * 0.333f);
                float wx = sx + 42.0f + wp * (bx - sx - 58.0f);
                float wr = k == 0 ? 12.0f : 22.0f;
                dc.StrokeEllipse(wx, floorY - 38.0f, 6.0f, wr, k == 0 ? teal : amber, 1.8f);
                wi = wi + 1;
            }

            // Middle: Acoustic barrier wall (k==1 highlighted)
            if (k == 1)
            {
                dc.FillRoundedRect(bx - 8.0f, floorY - 96.0f, 16.0f, 96.0f, 4.0f, 4.0f, cyan);
                dc.StrokeRoundedRect(bx - 12.0f, floorY - 100.0f, 24.0f, 102.0f, 5.0f, 5.0f, teal, 1.6f);
                Caption(dc, "隔声屏 (-10 dB)", bx - 44.0f, floorY + 6.0f, cyan);
            }
            else
            {
                DrawDashed(dc, bx, floorY - 88.0f, bx, floorY, grid, 1.5f);
                Caption(dc, "传播途中", bx - 24.0f, floorY + 6.0f, muted);
            }

            // Post-barrier waves
            float postAmp = k == 1 ? 8.0f : (k == 0 ? 12.0f : 22.0f);
            float wp2 = Frac01(AnimClock * 0.75f + 0.2f);
            float wx2 = bx + 20.0f + wp2 * (rx - bx - 54.0f);
            dc.StrokeEllipse(wx2, floorY - 38.0f, 5.0f, postAmp, k == 1 ? cyan : (k == 0 ? teal : amber), 1.6f);

            // Right: Student wearing earmuffs + outdoor dB meter next to them!
            dc.FillEllipse(rx, floorY - 62.0f, 16.0f, 16.0f, ParseUtil.ParseColor("#FFD4E4EE"));
            dc.FillRoundedRect(rx - 14.0f, floorY - 44.0f, 28.0f, 44.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FFE8EFF4"));
            if (k == 2)
            {
                dc.StrokeEllipse(rx, floorY - 64.0f, 20.0f, 18.0f, amber, 2.4f);
                dc.FillRoundedRect(rx - 22.0f, floorY - 69.0f, 8.0f, 16.0f, 4.0f, 4.0f, amber);
                dc.FillRoundedRect(rx + 14.0f, floorY - 69.0f, 8.0f, 16.0f, 4.0f, 4.0f, amber);
            }
            // Outdoor dB meter badge beside student
            string meterVal = k == 0 ? "声级计 79 dB" : (k == 1 ? "声级计 75 dB" : "旁侧声级计 85 dB");
            Pill(dc, meterVal, rx - 46.0f, 26.0f, 114.0f, k == 2 ? red : cyan, k == 2 ? amber : ink);
            Caption(dc, k == 2 ? "耳罩减入耳声 (-15 dB)" : "人耳接收", rx - 44.0f, floorY + 6.0f, k == 2 ? amber : muted);
            Pill(dc, k == 0 ? "声源处控噪：全场声级同步下降" : (k == 1 ? "传播途中隔声：屏障后方声级下降" : "接收端戴耳罩：入耳安静但旁侧环境声级不变"), 22.0f, 14.0f, w * 0.56f, k == 0 ? teal : (k == 1 ? cyan : amber), ink);
            return;
        }

        // 1.4 人耳听不到的声音
        if (topic == 3)
        {
            float barY = 74.0f;
            float x0 = 26.0f;
            float bw = w - 52.0f;
            float seg = bw / 3.0f;
            dc.FillRoundedRect(x0, barY, seg - 4.0f, 34.0f, 6.0f, 6.0f, k == 0 ? ParseUtil.ParseColor("#FFDCEEF3") : ParseUtil.ParseColor("#FFF2ECE0"));
            dc.FillRoundedRect(x0 + seg, barY, seg - 4.0f, 34.0f, 6.0f, 6.0f, k == 1 ? ParseUtil.ParseColor("#FFDDF2E9") : ParseUtil.ParseColor("#FFF2ECE0"));
            dc.FillRoundedRect(x0 + seg * 2.0f, barY, seg, 34.0f, 6.0f, 6.0f, k == 2 ? ParseUtil.ParseColor("#FFFBF1E3") : ParseUtil.ParseColor("#FFF2ECE0"));
            dc.StrokeRoundedRect(x0 + seg * (float)k, barY, seg - (k < 2 ? 4.0f : 0.0f), 34.0f, 6.0f, 6.0f, k == 2 ? amber : (k == 1 ? teal : cyan), 2.2f);
            dc.DrawText("次声波 (<20 Hz)", x0 + 8.0f, barY + 9.0f, seg - 16.0f, 18.0f, "Droid Sans Fallback", 11.5f, k == 0 ? cyan : muted, HorizontalAlignment.Center, VerticalAlignment.Top);
            dc.DrawText("人耳可听 (20–20k Hz)", x0 + seg + 4.0f, barY + 9.0f, seg - 12.0f, 18.0f, "Droid Sans Fallback", 11.5f, k == 1 ? teal : muted, HorizontalAlignment.Center, VerticalAlignment.Top);
            dc.DrawText("超声波 (>20k Hz)", x0 + seg * 2.0f + 8.0f, barY + 9.0f, seg - 16.0f, 18.0f, "Droid Sans Fallback", 11.5f, k == 2 ? amber : muted, HorizontalAlignment.Center, VerticalAlignment.Top);

            // Animated wave strip below spectrum
            float wy = h - 46.0f;
            int wCycles = k == 0 ? 2 : (k == 1 ? 6 : 16);
            float px = x0;
            float py = wy;
            int i = 0;
            while (i <= 140)
            {
                float u = (float)i / 140.0f;
                float x = x0 + bw * 0.56f * u;
                float y = wy - Math.Sinf(u * 6.2831853f * (float)wCycles - AnimClock * 3.0f) * 14.0f;
                if (i > 0) { dc.DrawLine(px, py, x, y, k == 2 ? amber : (k == 1 ? teal : cyan), 2.0f); }
                px = x; py = y;
                i = i + 1;
            }
            string info = k == 0 ? "12 Hz 次声：地震/海啸监测，人耳听不见" : (k == 1 ? "440 Hz 可听声：响度足够时人耳能听到" : "40 kHz 超声：B超/声呐测距 s = vt/2");
            Pill(dc, info, 26.0f, 20.0f, w - 52.0f, k == 2 ? amber : (k == 1 ? teal : cyan), ink);
            Caption(dc, k == 2 ? "声呐往返测距：单程 = 声速 × 时间 ÷ 2" : (k == 0 ? "频率低于 20 Hz，但传感器可探测" : "同温同介质中三类声波声速相同"), x0 + bw * 0.59f, wy - 10.0f, ink);
            return;
        }

        // 2.1 光的色彩
        if (topic == 4)
        {
            uint beam = k == 0 ? ParseUtil.ParseColor("#FF9A9284") : (k == 1 ? ParseUtil.ParseColor("#FF1A845C") : ParseUtil.ParseColor("#FFD93838"));
            uint whiteCard = k == 0 ? ParseUtil.ParseColor("#FFFEFDFB") : (k == 1 ? ParseUtil.ParseColor("#FFC8F2DF") : ParseUtil.ParseColor("#FFFAD1D1"));
            uint redDress = k == 1 ? ParseUtil.ParseColor("#FF151E2A") : ParseUtil.ParseColor("#FFE5484D");

            // Flashlight on left
            float lx = 34.0f;
            float ly = cy;
            dc.FillRoundedRect(lx, ly - 14.0f, 46.0f, 28.0f, 6.0f, 6.0f, steel);
            dc.FillRoundedRect(lx + 42.0f, ly - 18.0f, 12.0f, 36.0f, 3.0f, 3.0f, beam);
            // Beam rays + animated photons to white sheet & red dress
            float tx = w * 0.46f;
            dc.DrawLine(lx + 54.0f, ly - 6.0f, tx - 30.0f, cy - 38.0f, beam, 2.2f);
            dc.DrawLine(lx + 54.0f, ly + 6.0f, tx - 30.0f, cy + 36.0f, beam, 2.2f);
            float pt = Frac01(AnimClock * 0.9f);
            DrawPhoton(dc, lx + 54.0f, ly - 6.0f, tx - 30.0f, cy - 38.0f, pt, beam);
            DrawPhoton(dc, lx + 54.0f, ly + 6.0f, tx - 30.0f, cy + 36.0f, Frac01(pt + 0.5f), beam);

            // White sheet card (top)
            dc.FillRoundedRect(tx - 26.0f, cy - 66.0f, 54.0f, 50.0f, 5.0f, 5.0f, whiteCard);
            dc.StrokeRoundedRect(tx - 26.0f, cy - 66.0f, 54.0f, 50.0f, 5.0f, 5.0f, ink, 1.2f);
            Caption(dc, k == 0 ? "白纸显白" : (k == 1 ? "白纸显绿" : "白纸显红"), tx + 38.0f, cy - 52.0f, whiteCard);

            // Red dress silhouette (bottom, realistic dress shape!)
            dc.DrawPath("M 35 0 L 65 0 L 72 34 L 96 100 L 4 100 L 28 34 Z", tx - 26.0f, cy + 4.0f, 54.0f, 64.0f, redDress, k == 1 ? muted : ink, 1.3f);
            Caption(dc, k == 1 ? "红裙吸绿光 → 显黑色!" : "红裙反射红光 → 显红", tx + 38.0f, cy + 28.0f, k == 1 ? amber : red);

            if (k == 0)
            {
                // Mini 3D wireframe glass prism dispersion inset on right
                float px = w * 0.78f;
                Wireframe3DApparatus.DrawWirePrism3D(dc, px, cy, 54.0f, 52.0f, 20.0f,
                    ParseUtil.ParseColor("#2E38D9F5"), cyan, Wireframe3DApparatus.HiddenInk());
                dc.DrawLine(px - 54.0f, cy + 2.0f, px - 12.0f, cy + 2.0f, ink, 2.2f);
                dc.DrawLine(px + 12.0f, cy, px + 56.0f, cy - 16.0f, red, 2.0f);
                dc.DrawLine(px + 12.0f, cy + 4.0f, px + 56.0f, cy + 4.0f, ParseUtil.ParseColor("#FF46E394"), 2.0f);
                dc.DrawLine(px + 12.0f, cy + 8.0f, px + 56.0f, cy + 24.0f, ParseUtil.ParseColor("#FFA78BFA"), 2.0f);
                Caption(dc, "紫光偏折最大", px - 36.0f, cy + 36.0f, ParseUtil.ParseColor("#FFA78BFA"));
            }
            Pill(dc, k == 0 ? "白光照射：含红绿蓝三原色" : (k == 1 ? "纯绿光照射：不透明物体只反射同色光" : "纯红光照射：红裙反射红光仍显红"), 24.0f, 12.0f, w * 0.60f, k == 1 ? ParseUtil.ParseColor("#FF46E394") : cyan, ink);
            return;
        }

        // 2.2 光的直线传播 (Lifelike candle + pinhole board + screen)
        if (topic == 5)
        {
            float cx = w * 0.16f;
            float bx = w * 0.48f;
            float sx = w * 0.80f;
            float baseY = cy + 36.0f;

            DrawCandle(dc, cx, baseY, 48.0f, false, AnimClock);
            float flameY = baseY - 60.0f;
            float gap = k == 2 ? 22.0f : 5.0f;

            // Pinhole board
            dc.FillRoundedRect(bx - 5.0f, 32.0f, 10.0f, cy - gap - 32.0f, 2.0f, 2.0f, steel);
            dc.FillRoundedRect(bx - 5.0f, cy + gap, 10.0f, (h - 32.0f) - (cy + gap), 2.0f, 2.0f, steel);
            // Face-on aperture inset at top of board
            dc.FillRoundedRect(bx - 22.0f, 10.0f, 44.0f, 26.0f, 5.0f, 5.0f, ParseUtil.ParseColor("#FFF2ECE0"));
            dc.StrokeRoundedRect(bx - 22.0f, 10.0f, 44.0f, 26.0f, 5.0f, 5.0f, cyan, 1.0f);
            if (k == 0) { dc.FillEllipse(bx, 23.0f, 4.5f, 4.5f, amber); }
            else if (k == 1) { dc.DrawPath("M 50 0 L 100 100 L 0 100 Z", bx - 6.0f, 17.0f, 12.0f, 12.0f, amber, 0u, 0.0f); }
            else { dc.FillEllipse(bx, 23.0f, 10.0f, 10.0f, amber); }

            // Exact straight crossing rays passing mathematically through pinhole center (bx, cy)
            float ratio = (sx - bx) / (bx - cx);
            float imgFlameY = cy + (cy - flameY) * ratio;
            float imgBaseY = cy - ((baseY - 6.0f) - cy) * ratio;
            dc.DrawLine(cx, flameY, sx, imgFlameY, amber, 1.7f);
            dc.DrawLine(cx, baseY - 6.0f, sx, imgBaseY, cyan, 1.7f);
            float pt = Frac01(AnimClock * 0.72f);
            DrawPhoton(dc, cx, flameY, sx, imgFlameY, pt, amber);
            DrawPhoton(dc, cx, baseY - 6.0f, sx, imgBaseY, Frac01(pt + 0.35f), cyan);

            // Screen + resulting inverted candle image or blurry bright spot
            dc.FillRoundedRect(sx - 4.0f, 34.0f, 10.0f, (h - 32.0f) - 34.0f, 2.0f, 2.0f, ink);
            if (k < 2)
            {
                DrawCandle(dc, sx + 22.0f, imgBaseY, 42.0f, true, AnimClock);
                Caption(dc, k == 0 ? "圆小孔 → 清晰倒立烛焰" : "三角小孔 → 仍是倒立烛焰!", sx - 58.0f, h - 24.0f, teal);
            }
            else
            {
                dc.FillEllipse(sx + 28.0f, cy, 24.0f, 24.0f, ParseUtil.ParseColor("#66FFB65E"));
                dc.StrokeEllipse(sx + 28.0f, cy, 24.0f, 24.0f, amber, 1.5f);
                Caption(dc, "大孔：重叠糊成孔形亮斑", sx - 64.0f, h - 24.0f, amber);
            }
            Caption(dc, "发光烛焰", cx - 24.0f, h - 24.0f, amber);
            Caption(dc, k == 0 ? "小圆孔" : (k == 1 ? "小三角孔" : "40 mm 大孔"), bx - 24.0f, h - 24.0f, cyan);
            return;
        }

        // 2.3 平面镜
        if (topic == 6)
        {
            float baseY = h - 38.0f;
            float d = k == 0 ? (w * 0.16f) : (w * 0.28f);
            dc.DrawLine(28.0f, baseY, w - 28.0f, baseY, grid, 1.6f);
            DrawMirrorBar(dc, mid, 24.0f, baseY);
            DrawCandle(dc, mid - d, baseY, 54.0f, false, AnimClock);
            DrawDashed(dc, mid - d, baseY - 28.0f, mid + d, baseY - 28.0f, muted, 1.2f);
            if (k == 2)
            {
                dc.FillRoundedRect(mid + d + 12.0f, 40.0f, 8.0f, baseY - 40.0f, 2.0f, 2.0f, ink);
                dc.StrokeRoundedRect(mid + d - 5.0f, baseY - 54.0f, 10.0f, 54.0f, 2.0f, 2.0f, cyan, 1.4f);
                dc.StrokeEllipse(mid + d, baseY - 64.0f, 4.5f, 8.0f, cyan, 1.3f);
                Pill(dc, "光屏接不到虚像（非实际光线会聚）", mid + 18.0f, 14.0f, w * 0.44f, amber, ink);
            }
            else
            {
                DrawCandle(dc, mid + d, baseY, 54.0f, false, AnimClock);
                // Equal height ruler line
                DrawDashed(dc, mid - d, baseY - 72.0f, mid + d, baseY - 72.0f, teal, 1.2f);
                Pill(dc, k == 0 ? "物距 40 cm = 像距 40 cm · 等大" : "拉远至 80 cm：像高不变，仅人眼视角变小", 24.0f, 12.0f, w * 0.56f, cyan, ink);
            }
            Caption(dc, k == 0 ? "物 (u=40cm)" : "物 (u=80cm)", mid - d - 34.0f, h - 24.0f, amber);
            Caption(dc, k == 2 ? "光屏无实像" : (k == 0 ? "等大虚像 (v=40cm)" : "等大虚像 (v=80cm)"), mid + d - 44.0f, h - 24.0f, cyan);
            return;
        }

        // 2.4 光的反射 (Fixed k==2: shows reflected ray STILL exists in original plane when paperboard folds!)
        if (topic == 7)
        {
            float mirrorY = h - 42.0f;
            float r = 92.0f;
            // Plane mirror horizontal with hatched backing below
            dc.FillRect(mid - 165.0f, mirrorY - 2.0f, 330.0f, 4.5f, ParseUtil.ParseColor("#FF9BE7FA"));
            float hx = mid - 158.0f;
            while (hx < mid + 158.0f)
            {
                dc.DrawLine(hx, mirrorY + 2.5f, hx - 6.0f, mirrorY + 9.0f, ParseUtil.ParseColor("#886A8CA6"), 1.1f);
                hx = hx + 11.0f;
            }
            // Normal line (0 deg)
            DrawDashed(dc, mid, mirrorY, mid, mirrorY - r - 24.0f, cyan, 1.6f);
            Caption(dc, "法线 (0°)", mid - 26.0f, mirrorY - r - 42.0f, cyan);

            float incDeg = k == 1 ? 60.0f : 30.0f;
            float rad = incDeg * 0.01745329f;
            float ix = mid - r * Math.Sinf(rad);
            float iy = mirrorY - r * Math.Cosf(rad);
            float rx = mid + r * Math.Sinf(rad);
            float ry = mirrorY - r * Math.Cosf(rad);

            // Incident ray + traveling photon
            Vector(dc, ix, iy, mid, mirrorY, amber);
            DrawPhoton(dc, ix, iy, mid, mirrorY, Frac01(AnimClock * 1.1f), amber);

            if (k < 2)
            {
                // Flat paperboard backdrop
                dc.StrokeRoundedRect(mid - 140.0f, mirrorY - r - 12.0f, 280.0f, r + 10.0f, 4.0f, 4.0f, grid, 1.2f);
                Vector(dc, mid, mirrorY, rx, ry, cyan);
                DrawPhoton(dc, mid, mirrorY, rx, ry, Frac01(AnimClock * 1.1f + 0.5f), cyan);
                Pill(dc, k == 0 ? "与镜面成 60° → 入射角 i = 反射角 r = 30°" : "与镜面成 30° → 入射角 i = 反射角 r = 60°", 24.0f, 12.0f, w * 0.62f, cyan, ink);
                Caption(dc, "镜面转 10° → 反射光线偏转 20°", w * 0.56f, h - 22.0f, teal);
            }
            else
            {
                // Left flat half + Right 3D folded paperboard
                dc.StrokeRoundedRect(mid - 140.0f, mirrorY - r - 12.0f, 140.0f, r + 10.0f, 4.0f, 4.0f, grid, 1.2f);
                dc.DrawPath("M 0 0 L 72 24 L 72 100 L 0 100 Z", mid, mirrorY - r - 12.0f, 118.0f, r + 10.0f, ParseUtil.ParseColor("#44507290"), amber, 1.6f);
                // Crucial physics truth: reflected ray STILL exists in original plane!
                DrawDashed(dc, mid, mirrorY, rx, ry, ParseUtil.ParseColor("#9938D9F5"), 1.8f);
                Pill(dc, "折转右纸板：板上无光迹，但反射光仍在原平面内", 22.0f, 12.0f, w * 0.68f, amber, ink);
                Caption(dc, "证明三线共面（折板未改变反射方向）", mid + 24.0f, h - 22.0f, cyan);
            }
            return;
        }

        // 3.1 光的折射
        if (topic == 8)
        {
            float surfY = h * 0.50f;
            dc.FillRect(10.0f, surfY, w - 20.0f, h - surfY - 8.0f, ParseUtil.ParseColor("#2E1D6EA8"));
            // Subtle water surface ripple
            float rx0 = 16.0f;
            while (rx0 < w - 26.0f)
            {
                float dy = Math.Sinf(rx0 * 0.08f + AnimClock * 3.0f) * 1.4f;
                dc.DrawLine(rx0, surfY + dy, rx0 + 18.0f, surfY - dy, ParseUtil.ParseColor("#AA68D4F5"), 1.6f);
                rx0 = rx0 + 18.0f;
            }
            DrawDashed(dc, mid, 24.0f, mid, h - 22.0f, muted, 1.4f);
            Caption(dc, "空气", 24.0f, surfY - 26.0f, muted);
            Caption(dc, "水", 24.0f, surfY + 8.0f, cyan);

            float pt = Frac01(AnimClock * 0.85f);
            if (k == 0)
            {
                Vector(dc, mid - 86.0f, surfY - 68.0f, mid, surfY, amber);
                Vector(dc, mid, surfY, mid + 52.0f, surfY + 72.0f, cyan);
                DrawPhoton(dc, mid - 86.0f, surfY - 68.0f, mid, surfY, pt, amber);
                DrawPhoton(dc, mid, surfY, mid + 52.0f, surfY + 72.0f, pt, cyan);
                Pill(dc, "空气斜射入水：靠近法线（空气中角更大）", 22.0f, 12.0f, w * 0.58f, cyan, ink);
            }
            else if (k == 1)
            {
                Vector(dc, mid - 52.0f, surfY + 72.0f, mid, surfY, amber);
                Vector(dc, mid, surfY, mid + 86.0f, surfY - 68.0f, cyan);
                DrawDashed(dc, mid, surfY, mid - 66.0f, surfY + 52.0f, teal, 1.4f);
                dc.FillEllipse(mid - 52.0f, surfY + 72.0f, 6.0f, 4.0f, amber);
                dc.StrokeEllipse(mid - 66.0f, surfY + 52.0f, 6.0f, 4.0f, teal, 1.5f);
                Caption(dc, "虚像偏浅", mid - 126.0f, surfY + 40.0f, teal);
                Pill(dc, "水斜射入空气：远离法线 · 光路可逆", 22.0f, 12.0f, w * 0.56f, amber, ink);
            }
            else
            {
                Vector(dc, mid, 28.0f, mid, surfY, amber);
                Vector(dc, mid, surfY, mid, h - 24.0f, cyan);
                DrawPhoton(dc, mid, 28.0f, mid, h - 24.0f, pt, cyan);
                Pill(dc, "垂直入射 (0°)：方向不变，但水中光速变慢", 22.0f, 12.0f, w * 0.58f, teal, ink);
            }
            return;
        }

        // 3.2 透镜
        if (topic == 9)
        {
            float lensX = w * 0.44f;
            float axisY = cy + 6.0f;
            DrawDashed(dc, 24.0f, axisY, w - 24.0f, axisY, grid, 1.4f);
            float f = k == 0 ? 86.0f : (k == 1 ? 148.0f : 94.0f);
            float pt = Frac01(AnimClock * 0.85f);

            if (k < 2)
            {
                float halfW = k == 0 ? 15.0f : 9.0f;
                dc.FillEllipse(lensX, axisY, halfW, 56.0f, ParseUtil.ParseColor("#4438D9F5"));
                dc.StrokeEllipse(lensX, axisY, halfW, 56.0f, cyan, 1.8f);
                dc.FillEllipse(lensX + f, axisY, 4.5f, 4.5f, amber);
                Caption(dc, "实焦点 F", lensX + f - 20.0f, axisY + 10.0f, amber);
                int r = -1;
                while (r <= 1)
                {
                    float ry = axisY + (float)r * 34.0f;
                    dc.DrawLine(34.0f, ry, lensX, ry, amber, 1.8f);
                    Vector(dc, lensX, ry, lensX + f, axisY, cyan);
                    DrawPhoton(dc, 34.0f, ry, lensX, ry, pt, amber);
                    DrawPhoton(dc, lensX, ry, lensX + f, axisY, pt, cyan);
                    r = r + 2;
                }
                Pill(dc, k == 0 ? "厚凸透镜：折射能力强，焦距短 (f=10cm)" : "薄凸透镜：折射能力弱，焦距长 (f=20cm)", 22.0f, 12.0f, w * 0.62f, cyan, ink);
            }
            else
            {
                // True hourglass biconcave lens via DrawPath
                dc.DrawPath("M 0 0 L 100 0 C 66 36 66 64 100 100 L 0 100 C 34 64 34 36 0 0 Z",
                    lensX - 14.0f, axisY - 56.0f, 28.0f, 112.0f, ParseUtil.ParseColor("#4438D9F5"), cyan, 1.8f);
                dc.FillEllipse(lensX - f, axisY, 4.5f, 4.5f, teal);
                Caption(dc, "虚焦点 F", lensX - f - 24.0f, axisY + 10.0f, teal);
                int r = -1;
                while (r <= 1)
                {
                    float ry = axisY + (float)r * 30.0f;
                    float outY = ry + (float)r * 34.0f;
                    dc.DrawLine(34.0f, ry, lensX, ry, amber, 1.8f);
                    Vector(dc, lensX, ry, lensX + 120.0f, outY, cyan);
                    DrawDashed(dc, lensX, ry, lensX - f, axisY, teal, 1.3f);
                    DrawPhoton(dc, lensX, ry, lensX + 120.0f, outY, pt, cyan);
                    r = r + 2;
                }
                Pill(dc, "凹透镜：对光起发散作用，反向延长交于虚焦点", 22.0f, 12.0f, w * 0.66f, teal, ink);
            }
            return;
        }

        // 3.3 凸透镜成像的规律
        if (topic == 10)
        {
            float axisY = cy + 12.0f;
            float fPx = 56.0f;
            float lensX = mid;
            DrawDashed(dc, 22.0f, axisY, w - 22.0f, axisY, grid, 1.4f);
            dc.FillEllipse(lensX, axisY, 12.0f, 54.0f, ParseUtil.ParseColor("#4438D9F5"));
            dc.StrokeEllipse(lensX, axisY, 12.0f, 54.0f, cyan, 1.8f);
            // F & 2F ticks
            dc.FillEllipse(lensX - fPx, axisY, 3.5f, 3.5f, teal);
            dc.FillEllipse(lensX - 2.0f * fPx, axisY, 3.5f, 3.5f, teal);
            dc.FillEllipse(lensX + fPx, axisY, 3.5f, 3.5f, teal);
            dc.FillEllipse(lensX + 2.0f * fPx, axisY, 3.5f, 3.5f, teal);
            Caption(dc, "2F", lensX - 2.0f * fPx - 8.0f, axisY + 8.0f, muted);
            Caption(dc, "F", lensX - fPx - 4.0f, axisY + 8.0f, muted);
            Caption(dc, "F", lensX + fPx - 4.0f, axisY + 8.0f, muted);
            Caption(dc, "2F", lensX + 2.0f * fPx - 8.0f, axisY + 8.0f, muted);

            if (k == 0)
            {
                float ux = lensX - 154.0f;
                float vx = lensX + 86.0f;
                DrawCandle(dc, ux, axisY, 36.0f, false, AnimClock);
                dc.DrawLine(ux, axisY - 46.0f, lensX, axisY - 46.0f, amber, 1.5f);
                dc.DrawLine(lensX, axisY - 46.0f, vx, axisY + 26.0f, cyan, 1.5f);
                dc.DrawLine(ux, axisY - 46.0f, vx, axisY + 26.0f, cyan, 1.5f);
                dc.FillRoundedRect(vx + 2.0f, axisY - 48.0f, 6.0f, 96.0f, 2.0f, 2.0f, ink);
                DrawCandle(dc, vx - 6.0f, axisY, 18.0f, true, AnimClock);
                Pill(dc, "u > 2f：倒立缩小实像（遮挡半镜仍完整仅变暗）", 20.0f, 12.0f, w * 0.68f, cyan, ink);
            }
            else if (k == 1)
            {
                float ux = lensX - 84.0f;
                float vx = lensX + 150.0f;
                DrawCandle(dc, ux, axisY, 32.0f, false, AnimClock);
                dc.DrawLine(ux, axisY - 42.0f, lensX, axisY - 42.0f, amber, 1.5f);
                dc.DrawLine(lensX, axisY - 42.0f, vx, axisY + 58.0f, cyan, 1.5f);
                dc.DrawLine(ux, axisY - 42.0f, vx, axisY + 58.0f, cyan, 1.5f);
                dc.FillRoundedRect(vx + 2.0f, axisY - 50.0f, 6.0f, 114.0f, 2.0f, 2.0f, ink);
                DrawCandle(dc, vx - 6.0f, axisY, 44.0f, true, AnimClock);
                Pill(dc, "f < u < 2f：倒立放大实像（投影仪原理）", 20.0f, 12.0f, w * 0.58f, amber, ink);
            }
            else
            {
                float ux = lensX - 34.0f;
                float ix = lensX - 96.0f;
                DrawCandle(dc, ux, axisY, 26.0f, false, AnimClock);
                // Diverging refracted rays + backward dashed extensions to upright virtual image
                dc.DrawLine(ux, axisY - 36.0f, lensX, axisY - 36.0f, amber, 1.5f);
                Vector(dc, lensX, axisY - 36.0f, lensX + 115.0f, axisY + 34.0f, cyan);
                Vector(dc, ux, axisY - 36.0f, lensX + 115.0f, axisY + 72.0f, cyan);
                DrawDashed(dc, lensX, axisY - 36.0f, ix, axisY - 68.0f, teal, 1.3f);
                DrawDashed(dc, ux, axisY - 36.0f, ix, axisY - 68.0f, teal, 1.3f);
                dc.StrokeRoundedRect(ix - 6.0f, axisY - 62.0f, 12.0f, 62.0f, 3.0f, 3.0f, teal, 1.6f);
                // Human eye icon on right
                dc.StrokeEllipse(lensX + 148.0f, axisY + 12.0f, 16.0f, 10.0f, ink, 1.5f);
                dc.FillEllipse(lensX + 144.0f, axisY + 12.0f, 4.5f, 4.5f, cyan);
                Pill(dc, "u < f：光线发散，透过透镜看正立放大虚像", 20.0f, 12.0f, w * 0.64f, teal, ink);
            }
            return;
        }

        // 3.4 透镜的应用 (Camera / Projector / Eyeball Myopia Correction!)
        if (topic == 11)
        {
            float axisY = cy + 10.0f;
            DrawDashed(dc, 24.0f, axisY, w - 24.0f, axisY, grid, 1.2f);
            if (k == 0)
            {
                // Distant tree -> Camera body with convex lens -> tiny inverted image on sensor
                float tx = w * 0.16f;
                dc.FillRoundedRect(tx - 4.0f, axisY - 36.0f, 8.0f, 36.0f, 2.0f, 2.0f, ParseUtil.ParseColor("#FF8B5A34"));
                dc.FillEllipse(tx, axisY - 48.0f, 20.0f, 22.0f, ParseUtil.ParseColor("#FF2FA87A"));
                float cx = w * 0.56f;
                dc.FillRoundedRect(cx, axisY - 46.0f, 118.0f, 92.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FFEAE4D8"));
                dc.StrokeRoundedRect(cx, axisY - 46.0f, 118.0f, 92.0f, 8.0f, 8.0f, steel, 1.6f);
                dc.FillEllipse(cx, axisY, 10.0f, 32.0f, ParseUtil.ParseColor("#6638D9F5"));
                dc.StrokeEllipse(cx, axisY, 10.0f, 32.0f, cyan, 1.6f);
                dc.DrawLine(tx, axisY - 62.0f, cx + 106.0f, axisY + 18.0f, amber, 1.6f);
                dc.DrawLine(cx + 106.0f, axisY - 34.0f, cx + 106.0f, axisY + 34.0f, cyan, 3.0f);
                Caption(dc, "感光底片(倒立缩小实像)", cx + 6.0f, axisY + 52.0f, cyan);
                Pill(dc, "照相机：远景满足 u > 2f，像距在 f 与 2f 之间", 22.0f, 12.0f, w * 0.62f, cyan, ink);
            }
            else if (k == 1)
            {
                // Slide film (inverted) -> Convex lens -> Large upright image on screen
                float fx = w * 0.24f;
                float lx = w * 0.44f;
                float sx = w * 0.80f;
                dc.FillRoundedRect(fx - 26.0f, axisY - 32.0f, 20.0f, 64.0f, 4.0f, 4.0f, amber);
                Vector(dc, fx, axisY - 22.0f, fx, axisY + 22.0f, red);
                dc.FillEllipse(lx, axisY, 11.0f, 46.0f, ParseUtil.ParseColor("#5538D9F5"));
                dc.StrokeEllipse(lx, axisY, 11.0f, 46.0f, cyan, 1.6f);
                dc.DrawLine(fx, axisY + 22.0f, sx, axisY - 54.0f, amber, 1.6f);
                dc.DrawLine(fx, axisY - 22.0f, sx, axisY + 54.0f, cyan, 1.6f);
                dc.FillRoundedRect(sx, axisY - 62.0f, 8.0f, 124.0f, 2.0f, 2.0f, ink);
                Vector(dc, sx - 12.0f, axisY + 46.0f, sx - 12.0f, axisY - 46.0f, teal);
                Pill(dc, "投影仪：幻灯片倒插在 f < u < 2f，成放大实像", 22.0f, 12.0f, w * 0.64f, amber, ink);
            }
            else
            {
                // Eyeball cross-section + concave lens myopia correction!
                float ex = w * 0.62f;
                float corrX = ex - 88.0f;
                dc.DrawPath("M 0 0 L 100 0 C 66 36 66 64 100 100 L 0 100 C 34 64 34 36 0 0 Z",
                    corrX - 10.0f, axisY - 36.0f, 20.0f, 72.0f, ParseUtil.ParseColor("#5538D9F5"), cyan, 1.6f);
                dc.FillEllipse(ex, axisY, 54.0f, 46.0f, ParseUtil.ParseColor("#FFEBF4F8"));
                dc.StrokeEllipse(ex, axisY, 54.0f, 46.0f, steel, 2.0f);
                // Eye crystalline lens
                dc.FillEllipse(ex - 42.0f, axisY, 7.0f, 22.0f, ParseUtil.ParseColor("#884CDCC9"));
                // Parallel rays slightly diverged by concave lens -> focus cleanly ON retina (ex + 52)
                dc.DrawLine(34.0f, axisY - 22.0f, corrX, axisY - 22.0f, amber, 1.6f);
                dc.DrawLine(corrX, axisY - 22.0f, ex - 42.0f, axisY - 27.0f, cyan, 1.6f);
                dc.DrawLine(ex - 42.0f, axisY - 27.0f, ex + 52.0f, axisY, teal, 1.8f);
                dc.DrawLine(34.0f, axisY + 22.0f, corrX, axisY + 22.0f, amber, 1.6f);
                dc.DrawLine(corrX, axisY + 22.0f, ex - 42.0f, axisY + 27.0f, cyan, 1.6f);
                dc.DrawLine(ex - 42.0f, axisY + 27.0f, ex + 52.0f, axisY, teal, 1.8f);
                dc.FillEllipse(ex + 52.0f, axisY, 4.5f, 4.5f, amber);
                Caption(dc, "凹透镜矫正", corrX - 30.0f, axisY + 42.0f, cyan);
                Caption(dc, "视网膜清晰成像", ex + 12.0f, axisY + 50.0f, teal);
                Pill(dc, "近视配凹透镜(先发散) · 放大镜 u < f 成正立虚像", 22.0f, 12.0f, w * 0.68f, teal, ink);
            }
            return;
        }

        // 3.5 人眼看不见的光
        if (topic == 12)
        {
            float sx = 32.0f;
            float sw = w - 64.0f;
            float sy = 76.0f;
            // IR | Visible Rainbow | UV
            float irW = sw * 0.28f;
            float visW = sw * 0.44f;
            float uvW = sw * 0.28f;
            dc.FillRoundedRect(sx, sy, irW, 38.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#44FF5A45"));
            dc.FillRoundedRect(sx + irW + visW, sy, uvW, 38.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#448B5CF6"));
            string[] cols = "#FFFF4D4D|#FFFF9E38|#FFFFDF5D|#FF46E394|#FF38BDF8|#FF6366F1|#FFA855F7".Split("|");
            float cw = visW / 7.0f;
            int ci = 0;
            while (ci < 7)
            {
                dc.FillRect(sx + irW + (float)ci * cw, sy, cw + 1.0f, 38.0f, ParseUtil.ParseColor(cols[ci]));
                ci = ci + 1;
            }
            float probeX = k == 0 ? (sx + irW * 0.5f) : (k == 1 ? (sx + irW + visW * 0.5f) : (sx + irW + visW + uvW * 0.5f));
            float scan = Math.Sinf(AnimClock * 3.0f) * 14.0f;
            dc.DrawLine(probeX + scan, sy - 16.0f, probeX + scan, sy + 52.0f, ink, 2.2f);
            dc.FillEllipse(probeX + scan, sy - 16.0f, 5.0f, 5.0f, k == 0 ? red : (k == 1 ? teal : ParseUtil.ParseColor("#FFA855F7")));

            Caption(dc, "红外线 (热效应/遥控)", sx + 4.0f, sy + 48.0f, red);
            Caption(dc, "可见光谱 (红 → 紫)", sx + irW + visW * 0.22f, sy + 48.0f, ink);
            Caption(dc, "紫外线 (荧光/杀菌)", sx + irW + visW + 4.0f, sy + 48.0f, ParseUtil.ParseColor("#FFC084FC"));
            Pill(dc, k == 0 ? "红光外侧：红外线不可见，温度计示数明显升高" : (k == 1 ? "人眼仅能直接看见红到紫的可见光波段" : "紫光外侧：紫外线不可见，可激发现金荧光防伪"), 24.0f, 14.0f, w - 48.0f, k == 0 ? red : (k == 1 ? teal : ParseUtil.ParseColor("#FFA855F7")), ink);
            return;
        }

        // 4.1 物质的三态与温度测量 (FIXED exact alignment: k=0 touching bottom, k=1 suspended eye-level, k=2 clinical constriction!)
        if (topic == 13)
        {
            if (k < 2)
            {
                float bx = w * 0.34f;
                float bTop = 64.0f;
                float bH = h - 98.0f;
                // 3D Wireframe Beaker & hot water
                Wireframe3DApparatus.DrawBeaker3D(dc, bx - 64.0f, bTop, 128.0f, bH, 0.80f,
                    ParseUtil.ParseColor("#4438BDF8"), cyan, true);
                // Hot baseplate glow
                dc.FillRoundedRect(bx - 72.0f, bTop + bH, 144.0f, 9.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#AAFF7A38"));

                // Thermometer: k==0 touches hot bottom (46 C), k==1 suspended cleanly mid-water (40 C)
                float bulbY = k == 0 ? (bTop + bH - 7.0f) : (bTop + bH - 34.0f);
                dc.FillRoundedRect(bx - 4.5f, 22.0f, 9.0f, bulbY - 22.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FFFAF8F3"));
                dc.StrokeRoundedRect(bx - 4.5f, 22.0f, 9.0f, bulbY - 22.0f, 4.0f, 4.0f, ink, 1.1f);
                float mercH = k == 0 ? (bulbY - 46.0f + Math.Sinf(AnimClock * 5.0f) * 3.0f) : (bulbY - 58.0f);
                dc.FillRect(bx - 2.0f, bulbY - mercH, 4.0f, mercH, red);
                dc.FillEllipse(bx, bulbY, 7.0f, 7.0f, red);
                // Eye sightline
                float menY = bulbY - mercH;
                if (k == 0)
                {
                    DrawDashed(dc, bx + 4.0f, menY, bx + 86.0f, menY - 26.0f, amber, 1.5f);
                    Caption(dc, "俯视偏大 / 触底 46°C", bx + 80.0f, menY - 34.0f, amber);
                    Pill(dc, "玻璃泡触碰杯底或未稳定：读数偏高失真", w * 0.52f, 22.0f, w * 0.44f, red, ink);
                }
                else
                {
                    DrawDashed(dc, bx + 4.0f, menY, bx + 92.0f, menY, teal, 1.6f);
                    dc.StrokeEllipse(bx + 106.0f, menY, 12.0f, 7.0f, teal, 1.4f);
                    dc.FillEllipse(bx + 103.0f, menY, 3.2f, 3.2f, teal);
                    Pill(dc, "悬在水中 + 稳定平视：准确读数 40.0 °C", w * 0.52f, 22.0f, w * 0.44f, teal, ink);
                    Caption(dc, "不碰杯底杯壁，视线与液柱上表面相平", w * 0.52f, 64.0f, ink);
                }
            }
            else
            {
                // Clinical glass thermometer with zoomed circular inset highlighting the narrow constriction (缩口)!
                float ty = h * 0.54f;
                dc.FillRoundedRect(32.0f, ty - 14.0f, w * 0.56f, 28.0f, 14.0f, 14.0f, ParseUtil.ParseColor("#FFF4EFE5"));
                dc.StrokeRoundedRect(32.0f, ty - 14.0f, w * 0.56f, 28.0f, 14.0f, 14.0f, cyan, 1.6f);
                dc.FillRoundedRect(38.0f, ty - 6.0f, 24.0f, 12.0f, 5.0f, 5.0f, red);
                // Constriction kink + trapped mercury column at 38.5 C
                dc.DrawLine(62.0f, ty, 74.0f, ty - 5.0f, amber, 2.2f);
                dc.DrawLine(74.0f, ty - 5.0f, 84.0f, ty, amber, 2.2f);
                dc.FillRect(84.0f, ty - 3.5f, w * 0.34f, 7.0f, red);
                Caption(dc, "35°C", 84.0f, ty + 18.0f, muted);
                Caption(dc, "38.5°C (锁住不回落)", 84.0f + w * 0.24f, ty + 18.0f, amber);

                // Zoomed constriction loupe on right
                float lx = w * 0.80f;
                float ly = h * 0.56f;
                dc.FillEllipse(lx, ly, 48.0f, 48.0f, ParseUtil.ParseColor("#FFFEFDFB"));
                dc.StrokeEllipse(lx, ly, 48.0f, 48.0f, amber, 2.0f);
                dc.DrawLine(lx - 34.0f, ly, lx - 10.0f, ly, red, 6.0f);
                dc.DrawLine(lx - 10.0f, ly, lx + 8.0f, ly - 10.0f, amber, 2.0f);
                dc.DrawLine(lx + 8.0f, ly - 10.0f, lx + 34.0f, ly, red, 6.0f);
                Caption(dc, "缩口单向阀", lx - 32.0f, ly + 18.0f, amber);
                Pill(dc, "体温计缩口：未甩测 37.0°C 仍显 38.5°C（用前须甩）", 22.0f, 12.0f, w - 44.0f, amber, ink);
            }
            return;
        }

        // 4.2 汽化和液化 (Evaporation+Bubbles / Double-Cup Boil / White-Gas Kettle & Popsicle)
        if (topic == 14)
        {
            if (k == 0)
            {
                // Left: Shallow dish with fan airflow accelerating evaporation
                float dx = w * 0.22f;
                float dy = h - 46.0f;
                dc.FillRoundedRect(dx - 54.0f, dy - 16.0f, 108.0f, 16.0f, 5.0f, 5.0f, ParseUtil.ParseColor("#6638BDF8"));
                dc.StrokeRoundedRect(dx - 58.0f, dy - 20.0f, 116.0f, 22.0f, 6.0f, 6.0f, steel, 1.5f);
                int vi = 0;
                while (vi < 4)
                {
                    float vp = Frac01(AnimClock * 0.8f + (float)vi * 0.25f);
                    float vx = dx - 36.0f + (float)vi * 24.0f;
                    Vector(dc, vx, dy - 24.0f - vp * 12.0f, vx + 8.0f, dy - 52.0f - vp * 14.0f, cyan);
                    vi = vi + 1;
                }
                Caption(dc, "摊大+吹风 → 蒸发吸热快", dx - 64.0f, h - 24.0f, cyan);

                // Right: Pre-boil vs Boiling bubbles (3D beaker)
                float bx = w * 0.72f;
                Wireframe3DApparatus.DrawBeaker3D(dc, bx - 54.0f, 44.0f, 108.0f, h - 88.0f, 0.85f,
                    ParseUtil.ParseColor("#4438BDF8"), cyan, true);
                int bi = 0;
                while (bi < 5)
                {
                    float bp = Frac01(AnimClock * 0.7f + (float)bi * 0.2f);
                    float bby = (h - 54.0f) - bp * (h - 114.0f);
                    float br = 2.5f + bp * 5.5f;
                    dc.StrokeEllipse(bx - 28.0f + (float)bi * 14.0f, bby, br, br, ink, 1.4f);
                    bi = bi + 1;
                }
                Caption(dc, "沸腾：气泡上升变大", bx - 54.0f, h - 24.0f, amber);
                Pill(dc, "蒸发只在表面任何温度发生 · 沸腾内外同时剧烈汽化", 22.0f, 12.0f, w - 44.0f, cyan, ink);
            }
            else if (k == 1)
            {
                // Double beaker: outer 100 C bubbling, inner 100 C calm (ΔT = 0)
                float bx = w * 0.34f;
                float topY = 50.0f;
                float bh = h - 86.0f;
                Wireframe3DApparatus.DrawBeaker3D(dc, bx - 68.0f, topY, 136.0f, bh, 0.82f,
                    ParseUtil.ParseColor("#4438BDF8"), cyan, true);
                // Inner 3D test tube
                Wireframe3DApparatus.DrawTestTube3D(dc, bx - 22.0f, topY + 10.0f, 44.0f, bh - 26.0f,
                    0.76f, ParseUtil.ParseColor("#44246482"), ink, false, false);
                // Outer bubbles rising
                int bi = 0;
                while (bi < 4)
                {
                    float bp = Frac01(AnimClock * 0.8f + (float)bi * 0.25f);
                    float rx = bi % 2 == 0 ? (bx - 46.0f) : (bx + 46.0f);
                    dc.StrokeEllipse(rx, topY + bh - 10.0f - bp * (bh - 36.0f), 2.5f + bp * 3.5f, 2.5f + bp * 3.5f, ink, 1.3f);
                    bi = bi + 1;
                }
                // Blocked heat barrier
                dc.DrawLine(bx - 56.0f, topY + bh * 0.55f, bx - 32.0f, topY + bh * 0.55f, red, 2.0f);
                dc.DrawLine(bx - 32.0f, topY + bh * 0.55f - 8.0f, bx - 32.0f, topY + bh * 0.55f + 8.0f, red, 2.2f);
                Pill(dc, "常压套杯：内外同为 100°C (ΔT=0) → 内管不沸腾", w * 0.52f, 36.0f, w * 0.45f, amber, ink);
                Caption(dc, "沸腾双条件：达到沸点 + 持续吸热", w * 0.52f, 78.0f, cyan);
                Caption(dc, "抽气降至 58 kPa → 内管沸点降为 84.8°C 复沸", w * 0.52f, 106.0f, teal);
            }
            else
            {
                // Left: Kettle spout (transparent A-zone gap -> rising white mist) | Right: Summer popsicle (sinking cold mist)
                float kx = w * 0.20f;
                float ky = h - 48.0f;
                dc.FillRoundedRect(kx - 36.0f, ky - 34.0f, 64.0f, 38.0f, 10.0f, 10.0f, steel);
                dc.DrawLine(kx + 24.0f, ky - 16.0f, kx + 52.0f, ky - 42.0f, steel, 9.0f);
                // Transparent gap box A
                dc.StrokeRoundedRect(kx + 48.0f, ky - 74.0f, 32.0f, 28.0f, 5.0f, 5.0f, cyan, 1.3f);
                Caption(dc, "A透明水蒸气", kx + 84.0f, ky - 66.0f, cyan);
                // Rising mist puffs B
                int pi = 0;
                while (pi < 4)
                {
                    float ph = Frac01(AnimClock * 0.5f + (float)pi * 0.25f);
                    dc.FillEllipse(kx + 66.0f + ph * 16.0f, ky - 82.0f - ph * 34.0f, 14.0f + ph * 10.0f, 10.0f + ph * 6.0f, ParseUtil.ParseColor("#88A9C0CF"));
                    pi = pi + 1;
                }
                Caption(dc, "B热白气上飘(小水滴)", kx + 92.0f, 44.0f, amber);

                // Right: Popsicle + sinking cold white mist
                float px = w * 0.76f;
                dc.FillRoundedRect(px - 16.0f, 56.0f, 32.0f, 56.0f, 8.0f, 8.0f, cyan);
                dc.FillRoundedRect(px - 4.0f, 112.0f, 8.0f, 26.0f, 2.0f, 2.0f, ParseUtil.ParseColor("#FFD4A36A"));
                int qi = 0;
                while (qi < 4)
                {
                    float ph = Frac01(AnimClock * 0.45f + (float)qi * 0.25f);
                    dc.FillEllipse(px + Math.Sinf((float)qi * 2.0f) * 18.0f, 118.0f + ph * 46.0f, 16.0f + ph * 8.0f, 9.0f, ParseUtil.ParseColor("#889ABBC9"));
                    qi = qi + 1;
                }
                Caption(dc, "冰棍冷白气下沉", px - 48.0f, h - 24.0f, teal);
                Pill(dc, "“白气”是水蒸气遇冷放热液化成的小水滴，不是气体！", 22.0f, 10.0f, w - 44.0f, teal, ink);
            }
            return;
        }

        // 4.3 熔化和凝固
        if (topic == 15)
        {
            float gx = 38.0f;
            float gy = h - 38.0f;
            float gw = w * 0.54f;
            float gh = h - 82.0f;
            Vector(dc, gx, gy, gx + gw, gy, muted);
            Vector(dc, gx, gy, gx, gy - gh, muted);
            Caption(dc, "t", gx + gw - 8.0f, gy + 4.0f, muted);
            Caption(dc, "T", gx - 16.0f, gy - gh - 4.0f, muted);

            float p1x = gx + gw * 0.30f;
            float p2x = gx + gw * 0.68f;
            float platY = gy - gh * 0.52f;
            if (k < 2)
            {
                // Crystal melting T-t curve (AB warming, BC flat plateau, CD liquid)
                dc.DrawLine(gx, gy - 12.0f, p1x, platY, k == 0 ? amber : cyan, k == 0 ? 3.2f : 2.0f);
                dc.DrawLine(p1x, platY, p2x, platY, k == 1 ? amber : cyan, k == 1 ? 3.6f : 2.0f);
                dc.DrawLine(p2x, platY, gx + gw - 10.0f, gy - gh * 0.86f, cyan, 2.0f);
                float curT = k == 0 ? (0.06f + Frac01(AnimClock * 0.4f) * 0.22f) : (0.34f + Frac01(AnimClock * 0.35f) * 0.30f);
                float cx = gx + gw * curT;
                float ccy = k == 0 ? (gy - 12.0f - ((curT / 0.30f) * (gy - 12.0f - platY))) : platY;
                dc.FillEllipse(cx, ccy, 6.0f, 6.0f, amber);

                // Right microscopic lattice box
                float rx = gx + gw + 22.0f;
                float rw = w - rx - 18.0f;
                dc.FillRoundedRect(rx, 46.0f, rw, h - 76.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FFF5F0E6"));
                dc.StrokeRoundedRect(rx, 46.0f, rw, h - 76.0f, 8.0f, 8.0f, k == 1 ? amber : cyan, 1.4f);
                int rr = 0;
                while (rr < 3)
                {
                    int cc = 0;
                    while (cc < 4)
                    {
                        bool loose = k == 1 && cc >= 2;
                        float dx = loose ? (Math.Sinf(AnimClock * 4.0f + (float)(rr * 3 + cc)) * 8.0f) : (Math.Sinf(AnimClock * 8.0f + (float)cc) * 1.5f);
                        float dy = loose ? (Math.Cosf(AnimClock * 3.5f + (float)(rr + cc)) * 7.0f) : 0.0f;
                        dc.FillEllipse(rx + 28.0f + (float)cc * ((rw - 56.0f) / 3.0f) + dx, 76.0f + (float)rr * 26.0f + dy, loose ? 5.0f : 6.5f, loose ? 5.0f : 6.5f, loose ? amber : cyan);
                        cc = cc + 1;
                    }
                    rr = rr + 1;
                }
                Caption(dc, k == 0 ? "AB段：固态吸热升温" : "BC段：吸热拆晶格，锁温0°C", rx + 10.0f, h - 50.0f, k == 1 ? amber : cyan);
                Pill(dc, k == 0 ? "晶体熔化前(AB)：吸热全部用于升温" : "固液共存平台(BC)：持续吸热但温度恒定不变", 22.0f, 10.0f, w * 0.66f, k == 1 ? amber : cyan, ink);
            }
            else
            {
                // Amorphous paraffin smooth rise (amber) vs Crystal freezing step-down (teal)
                dc.DrawLine(gx, gy - 14.0f, gx + gw - 12.0f, gy - gh * 0.86f, amber, 2.6f);
                dc.DrawLine(gx, gy - gh * 0.84f, p1x, platY, teal, 2.4f);
                dc.DrawLine(p1x, platY, p2x, platY, teal, 3.0f);
                dc.DrawLine(p2x, platY, gx + gw - 12.0f, gy - 14.0f, teal, 2.4f);
                Caption(dc, "非晶体(石蜡)：无平台", gx + gw + 18.0f, 70.0f, amber);
                Caption(dc, "晶体凝固：放热恒温平台", gx + gw + 18.0f, 104.0f, teal);
                Caption(dc, "同压下熔点 = 凝固点", gx + gw + 18.0f, 136.0f, cyan);
                Pill(dc, "对比：非晶体无固定熔点 · 晶体凝固放热但温度不变", 22.0f, 10.0f, w * 0.70f, teal, ink);
            }
            return;
        }

        // 4.4 升华和凝华 (Lifelike Iodine water-bath / Dry ice stage / Frost vs Icicle)
        if (topic == 16)
        {
            if (k == 0)
            {
                // Glass iodine bulb immersed in 80 C hot water bath (3D beaker)
                float bx = w * 0.30f;
                float bTop = 74.0f;
                Wireframe3DApparatus.DrawBeaker3D(dc, bx - 56.0f, bTop, 112.0f, h - bTop - 28.0f, 0.80f,
                    ParseUtil.ParseColor("#44FF8A38"), amber, true);
                // Sealed iodine hammer
                dc.FillRoundedRect(bx - 18.0f, 34.0f, 36.0f, h - 82.0f, 16.0f, 16.0f, ParseUtil.ParseColor("#559D4EDD"));
                dc.StrokeRoundedRect(bx - 18.0f, 34.0f, 36.0f, h - 82.0f, 16.0f, 16.0f, ink, 1.5f);
                // Dark iodine crystals at bottom + rising purple vapor
                dc.FillEllipse(bx - 5.0f, h - 56.0f, 5.0f, 4.0f, ParseUtil.ParseColor("#FF3A1E54"));
                dc.FillEllipse(bx + 6.0f, h - 55.0f, 4.5f, 3.5f, ParseUtil.ParseColor("#FF3A1E54"));
                int vi = 0;
                while (vi < 5)
                {
                    float vp = Frac01(AnimClock * 0.55f + (float)vi * 0.2f);
                    dc.FillEllipse(bx + Math.Sinf((float)vi * 2.1f) * 8.0f, h - 64.0f - vp * 82.0f, 6.0f + vp * 4.0f, 5.0f, ParseUtil.ParseColor("#88C084FC"));
                    vi = vi + 1;
                }
                Pill(dc, "80°C 热水浴 < 碘熔点 113.5°C → 直接升华", w * 0.48f, 36.0f, w * 0.48f, ParseUtil.ParseColor("#FFC084FC"), ink);
                Caption(dc, "排除了先熔化再汽化的干扰", w * 0.48f, 78.0f, amber);
                Caption(dc, "顶部冷壁：紫红碘蒸气凝华放热成晶粒", w * 0.48f, 108.0f, cyan);
            }
            else if (k == 1)
            {
                // Dry ice stage trough -> CO2 gas absorbs heat -> ambient water vapor condenses into rolling stage mist
                float tx = w * 0.30f;
                float ty = h - 42.0f;
                dc.FillRoundedRect(tx - 60.0f, ty - 28.0f, 120.0f, 30.0f, 5.0f, 5.0f, steel);
                dc.FillEllipse(tx - 24.0f, ty - 24.0f, 10.0f, 7.0f, ink);
                dc.FillEllipse(tx, ty - 22.0f, 12.0f, 7.0f, ink);
                dc.FillEllipse(tx + 24.0f, ty - 24.0f, 10.0f, 7.0f, ink);
                int mi = 0;
                while (mi < 7)
                {
                    float ph = Frac01(AnimClock * 0.4f + (float)mi * 0.14f);
                    dc.FillEllipse(tx - 70.0f + (float)mi * 26.0f + ph * 14.0f, ty - 34.0f - Math.Sinf(ph * 3.14f) * 28.0f, 22.0f, 14.0f, ParseUtil.ParseColor("#88A9C0CF"));
                    mi = mi + 1;
                }
                Pill(dc, "干冰升华吸热降温 → 空气水蒸气液化成舞台白雾", w * 0.48f, 34.0f, w * 0.49f, cyan, ink);
                Caption(dc, "干冰本身变为无色 CO2 气体（不可见）", w * 0.48f, 78.0f, amber);
                Caption(dc, "白雾是空气中水蒸气液化的小水滴", w * 0.48f, 108.0f, teal);
            }
            else
            {
                // Split: Winter window frost (凝华放热) vs Eave icicle (凝固放热)
                float lx = w * 0.25f;
                float rx = w * 0.74f;
                dc.FillRoundedRect(lx - 72.0f, 44.0f, 144.0f, h - 84.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FFE6F2F8"));
                dc.StrokeRoundedRect(lx - 72.0f, 44.0f, 144.0f, h - 84.0f, 8.0f, 8.0f, cyan, 1.6f);
                // Snowflake/frost crystal spokes
                dc.DrawLine(lx - 24.0f, cy, lx + 24.0f, cy, ink, 1.8f);
                dc.DrawLine(lx, cy - 24.0f, lx, cy + 24.0f, ink, 1.8f);
                dc.DrawLine(lx - 17.0f, cy - 17.0f, lx + 17.0f, cy + 17.0f, cyan, 1.5f);
                dc.DrawLine(lx + 17.0f, cy - 17.0f, lx - 17.0f, cy + 17.0f, cyan, 1.5f);
                Caption(dc, "窗花/霜：气→固 凝华放热", lx - 72.0f, h - 26.0f, cyan);

                // Eave + icicles
                dc.FillRoundedRect(rx - 72.0f, 44.0f, 144.0f, 16.0f, 3.0f, 3.0f, steel);
                dc.DrawPath("M 0 0 L 100 0 L 50 100 Z", rx - 46.0f, 60.0f, 20.0f, 68.0f, ParseUtil.ParseColor("#AA9BE7FA"), cyan, 1.2f);
                dc.DrawPath("M 0 0 L 100 0 L 50 100 Z", rx - 10.0f, 60.0f, 24.0f, 86.0f, ParseUtil.ParseColor("#AA9BE7FA"), cyan, 1.2f);
                dc.DrawPath("M 0 0 L 100 0 L 50 100 Z", rx + 26.0f, 60.0f, 18.0f, 56.0f, ParseUtil.ParseColor("#AA9BE7FA"), cyan, 1.2f);
                Caption(dc, "冰柱结冰：液→固 凝固放热", rx - 72.0f, h - 26.0f, amber);
                Pill(dc, "对比：霜/窗花跨越液态属凝华 · 水滴冻冰属凝固", 24.0f, 10.0f, w - 48.0f, teal, ink);
            }
            return;
        }

        // 4.5 水循环 (Solar seawater desalinator / Clouds / Mountain-River-Ocean cycle)
        if (topic == 17)
        {
            if (k == 0)
            {
                // Lifelike Solar Seawater Desalinator cross-section!
                float sx = w * 0.14f;
                float sw = w * 0.48f;
                float botY = h - 36.0f;
                // Glowing Sun
                dc.FillEllipse(sx + 26.0f, 34.0f, 15.0f, 15.0f, amber);
                dc.DrawLine(sx + 44.0f, 44.0f, sx + 96.0f, 94.0f, ParseUtil.ParseColor("#AAFFB65E"), 1.6f);
                // Black heat basin + seawater
                dc.FillRoundedRect(sx, botY - 26.0f, sw * 0.72f, 26.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FF182430"));
                dc.FillRect(sx + 6.0f, botY - 20.0f, sw * 0.72f - 12.0f, 14.0f, ParseUtil.ParseColor("#8838BDF8"));
                // Sloped glass lid
                dc.DrawLine(sx, botY - 78.0f, sx + sw, botY - 38.0f, cyan, 2.5f);
                dc.DrawLine(sx, botY - 78.0f, sx, botY, steel, 2.0f);
                dc.DrawLine(sx + sw, botY - 38.0f, sx + sw, botY, steel, 2.0f);
                // Freshwater cup at right
                dc.StrokeRoundedRect(sx + sw * 0.76f, botY - 32.0f, sw * 0.22f, 32.0f, 4.0f, 4.0f, teal, 1.6f);
                dc.FillRect(sx + sw * 0.76f + 3.0f, botY - 16.0f, sw * 0.22f - 6.0f, 14.0f, ParseUtil.ParseColor("#884CDCC9"));
                // Rising vapor + sliding freshwater drop
                float vp = Frac01(AnimClock * 0.7f);
                Vector(dc, sx + 56.0f, botY - 26.0f, sx + 56.0f, botY - 56.0f, amber);
                Vector(dc, sx + 106.0f, botY - 26.0f, sx + 106.0f, botY - 50.0f, amber);
                dc.FillEllipse(sx + 40.0f + vp * (sw - 68.0f), (botY - 68.0f) + vp * 30.0f, 4.5f, 4.5f, teal);

                Pill(dc, "太阳海水淡化：先蒸发吸热 → 再液化放热", w * 0.65f, 34.0f, w * 0.32f, amber, ink);
                Caption(dc, "黑盘吸热促海水蒸发", w * 0.65f, 76.0f, amber);
                Caption(dc, "冷斜盖液化成纯水滴落", w * 0.65f, 104.0f, teal);
            }
            else
            {
                // Full nature water cycle: Ocean -> Rising Vapor -> Cold Cloud -> Rain/Snow -> Mountain River -> Ocean
                float botY = h - 30.0f;
                // Ocean on left
                dc.FillRoundedRect(22.0f, botY - 32.0f, w * 0.44f, 32.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#661E88C8"));
                // Mountain on right
                dc.DrawPath("M 0 100 L 42 15 L 78 48 L 100 100 Z", w * 0.48f, 62.0f, w * 0.48f, botY - 62.0f, ParseUtil.ParseColor("#FFD4CFC4"), steel, 1.5f);
                // Snow cap
                dc.DrawPath("M 26 42 L 42 15 L 58 42 Z", w * 0.48f, 62.0f, w * 0.48f, botY - 62.0f, ParseUtil.ParseColor("#FFFEFDFB"), 0u, 0.0f);
                // Cloud at top
                float clX = w * 0.44f;
                dc.FillEllipse(clX, 56.0f, 48.0f, 20.0f, ParseUtil.ParseColor("#CC9EC5DC"));
                dc.FillEllipse(clX + 34.0f, 52.0f, 38.0f, 18.0f, ParseUtil.ParseColor("#CCBBD9EA"));
                // Animated evaporation arrows & falling raindrops
                float ph = Frac01(AnimClock * 0.65f);
                Vector(dc, w * 0.20f, botY - 36.0f, w * 0.24f, 86.0f, amber);
                Vector(dc, w * 0.32f, botY - 36.0f, w * 0.36f, 86.0f, amber);
                int ri = 0;
                while (ri < 4)
                {
                    float rx = clX + 18.0f + (float)ri * 22.0f;
                    float ry = 76.0f + Frac01(ph + (float)ri * 0.25f) * 58.0f;
                    dc.DrawLine(rx, ry, rx - 3.0f, ry + 8.0f, cyan, 1.8f);
                    ri = ri + 1;
                }
                Pill(dc, k == 1 ? "高空遇冷：水蒸气液化/凝华放热成云" : "降水与融雪回流：吸放热驱动自然界水循环", 22.0f, 10.0f, w - 44.0f, k == 1 ? cyan : teal, ink);
                Caption(dc, "蒸发吸热", w * 0.22f, botY - 22.0f, amber);
                Caption(dc, "融雪回流", w * 0.72f, botY - 22.0f, teal);
            }
            return;
        }

        // 5.1 长度与时间的测量 (Lifelike Pencil+Ruler for k=0,1; Lifelike Stopwatch+Pendulum for k=2!)
        if (topic == 18)
        {
            if (k < 2)
            {
                float rLeft = 36.0f;
                float rTop = h - 78.0f;
                float pxPerCm = (w - 84.0f) / 6.0f;
                // Brass/silver metric ruler
                dc.FillRoundedRect(rLeft, rTop, w - 72.0f, 44.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FFF2ECE0"));
                dc.StrokeRoundedRect(rLeft, rTop, w - 72.0f, 44.0f, 4.0f, 4.0f, steel, 1.4f);
                int mm = 0;
                while (mm <= 60)
                {
                    float tx = rLeft + (float)mm * (pxPerCm * 0.1f);
                    float th = mm % 10 == 0 ? 18.0f : (mm % 5 == 0 ? 12.0f : 7.0f);
                    dc.DrawLine(tx, rTop, tx, rTop + th, mm % 10 == 0 ? ink : muted, mm % 10 == 0 ? 1.5f : 0.9f);
                    if (mm % 10 == 0)
                    {
                        dc.DrawText("" + (mm / 10), tx - 5.0f, rTop + 21.0f, 18.0f, 14.0f, "Consolas", 10.5f, ink);
                    }
                    mm = mm + 1;
                }
                // Sharpened wooden pencil aligned at 0.00 cm or 2.00 cm (length 3.26 cm)
                float startCm = k == 0 ? 0.0f : 2.0f;
                float endCm = startCm + 3.26f;
                float pX0 = rLeft + startCm * pxPerCm;
                float pX1 = rLeft + endCm * pxPerCm;
                dc.FillRoundedRect(pX0, rTop - 28.0f, (pX1 - pX0) - 22.0f, 24.0f, 3.0f, 3.0f, amber);
                dc.FillRoundedRect(pX0, rTop - 28.0f, 14.0f, 24.0f, 3.0f, 3.0f, red);
                dc.DrawPath("M 0 0 L 100 50 L 0 100 Z", pX1 - 22.0f, rTop - 28.0f, 22.0f, 24.0f, ParseUtil.ParseColor("#FFF2D0A4"), steel, 1.0f);
                dc.DrawPath("M 0 28 L 100 50 L 0 72 Z", pX1 - 8.0f, rTop - 22.0f, 8.0f, 12.0f, ParseUtil.ParseColor("#FF1A2530"), 0u, 0.0f);
                // Vertical perpendicular sightlines
                DrawDashed(dc, pX0, 46.0f, pX0, rTop + 6.0f, teal, 1.4f);
                DrawDashed(dc, pX1, 46.0f, pX1, rTop + 6.0f, cyan, 1.6f);
                Pill(dc, k == 0 ? "从 0 刻度起：3.26 cm（准确 3.2 + 估读 0.06）" : "从 2.00 cm 起：5.26 - 2.00 = 3.26 cm（须做差）", 22.0f, 12.0f, w - 44.0f, cyan, ink);
            }
            else
            {
                // Mechanical Stopwatch (outer seconds dial + inner minute sub-dial) + swinging pendulum!
                float swX = w * 0.28f;
                float swY = cy + 12.0f;
                float swR = 58.0f;
                dc.FillRoundedRect(swX - 8.0f, swY - swR - 14.0f, 16.0f, 14.0f, 3.0f, 3.0f, steel);
                dc.FillEllipse(swX, swY, swR, swR, ParseUtil.ParseColor("#FFFEFDFB"));
                dc.StrokeEllipse(swX, swY, swR, swR, cyan, 2.2f);
                // Minute sub-dial (past half mark -> read 30-60s!)
                dc.StrokeEllipse(swX, swY - 22.0f, 15.0f, 15.0f, amber, 1.3f);
                dc.DrawLine(swX, swY - 22.0f, swX + 9.0f, swY - 28.0f, amber, 1.8f);
                // Sweeping second hand
                float sAng = (AnimClock * 0.9f) - 1.57f;
                dc.DrawLine(swX, swY, swX + Math.Cosf(sAng) * (swR - 12.0f), swY + Math.Sinf(sAng) * (swR - 12.0f), red, 2.2f);
                dc.FillEllipse(swX, swY, 4.0f, 4.0f, ink);

                // Swinging pendulum on right
                float px = w * 0.72f;
                float pTop = 52.0f;
                float pAng = Math.Sinf(AnimClock * 3.5f) * 0.42f;
                float bobX = px + Math.Sinf(pAng) * 86.0f;
                float bobY = pTop + Math.Cosf(pAng) * 86.0f;
                dc.DrawLine(px - 26.0f, pTop, px + 26.0f, pTop, steel, 3.0f);
                dc.DrawLine(px, pTop, bobX, bobY, muted, 1.6f);
                dc.FillEllipse(bobX, bobY, 11.0f, 11.0f, teal);
                Pill(dc, "停表过半格读 30–60 s · 多周期平均减小反应误差", 22.0f, 10.0f, w - 44.0f, amber, ink);
                Caption(dc, "测 10 次 18.0 s → 单次 1.80 s", px - 74.0f, h - 26.0f, teal);
            }
            return;
        }

        // 5.2 速度 (First 50m / Second 50m + incline / 100m Time-share bar!)
        if (topic == 19)
        {
            float trackY = cy + 14.0f;
            float x0 = 36.0f;
            float xMid = mid;
            float xEnd = w - 36.0f;
            dc.DrawLine(x0, trackY, xEnd, trackY, steel, 3.0f);
            dc.DrawLine(x0, trackY - 8.0f, x0, trackY + 8.0f, ink, 1.5f);
            dc.DrawLine(xMid, trackY - 8.0f, xMid, trackY + 8.0f, amber, 1.8f);
            dc.DrawLine(xEnd, trackY - 8.0f, xEnd, trackY + 8.0f, ink, 1.5f);

            if (k < 2)
            {
                float segStart = k == 0 ? x0 : xMid;
                float segEnd = k == 0 ? xMid : xEnd;
                float spd = k == 0 ? 0.30f : 1.10f;
                float cx = segStart + Frac01(AnimClock * spd) * (segEnd - segStart - 36.0f) + 18.0f;
                dc.FillRoundedRect(cx - 18.0f, trackY - 24.0f, 36.0f, 18.0f, 4.0f, 4.0f, k == 0 ? cyan : amber);
                dc.FillEllipse(cx - 10.0f, trackY - 5.0f, 5.0f, 5.0f, ink);
                dc.FillEllipse(cx + 10.0f, trackY - 5.0f, 5.0f, 5.0f, ink);
                Vector(dc, cx + 20.0f, trackY - 15.0f, cx + (k == 0 ? 46.0f : 86.0f), trackY - 15.0f, k == 0 ? cyan : amber);
                Pill(dc, k == 0 ? "前半程 50 m：慢速 2 m/s，耗时高达 25 s" : "后半程 50 m：快速 10 m/s，仅耗时 5 s", 22.0f, 12.0f, w - 44.0f, k == 0 ? cyan : amber, ink);
                Caption(dc, "0 m", x0 - 6.0f, trackY + 12.0f, muted);
                Caption(dc, "50 m (中点)", xMid - 28.0f, trackY + 12.0f, amber);
                Caption(dc, "100 m", xEnd - 24.0f, trackY + 12.0f, muted);
            }
            else
            {
                // Time share bar proving why v_avg != (2+10)/2 = 6 m/s!
                float barW = w - 72.0f;
                float wSlow = barW * (25.0f / 30.0f);
                float wFast = barW - wSlow;
                dc.FillRoundedRect(x0, 56.0f, wSlow - 2.0f, 32.0f, 5.0f, 5.0f, ParseUtil.ParseColor("#FFDCEEF3"));
                dc.FillRoundedRect(x0 + wSlow + 2.0f, 56.0f, wFast - 2.0f, 32.0f, 5.0f, 5.0f, ParseUtil.ParseColor("#FFFBF1E3"));
                dc.DrawText("前半程慢速占 25 s (83%)", x0 + 12.0f, 64.0f, wSlow - 20.0f, 18.0f, "Droid Sans Fallback", 11.5f, cyan);
                dc.DrawText("5s", x0 + wSlow + 6.0f, 64.0f, wFast - 8.0f, 18.0f, "Consolas", 11.0f, amber, HorizontalAlignment.Center, VerticalAlignment.Top);
                Pill(dc, "全程平均速度 v均 = 100 m ÷ 30 s ≈ 3.33 m/s ≠ 6 m/s", 22.0f, 12.0f, w - 44.0f, teal, ink);
                Caption(dc, "慢速段拉高总时间；有红灯停留也必须计入总时间 t总", x0, h - 32.0f, amber);
            }
            return;
        }

        // 5.3 直线运动 (Side-by-side synced s-t and v-t graphs!)
        if (topic == 20)
        {
            float gw = (w - 96.0f) * 0.5f;
            float gh = h - 94.0f;
            float baseY = h - 32.0f;
            float lx = 38.0f;
            float rx = lx + gw + 46.0f;
            float tNorm = Frac01(AnimClock * 0.35f);

            // Left: s-t graph
            Vector(dc, lx, baseY, lx + gw, baseY, muted);
            Vector(dc, lx, baseY, lx, baseY - gh, muted);
            Caption(dc, "s-t 图", lx + 6.0f, baseY - gh - 4.0f, cyan);
            // Right: v-t graph
            Vector(dc, rx, baseY, rx + gw, baseY, muted);
            Vector(dc, rx, baseY, rx, baseY - gh, muted);
            Caption(dc, "v-t 图", rx + 6.0f, baseY - gh - 4.0f, amber);

            if (k == 0)
            {
                float sy = baseY - gh * 0.55f;
                dc.DrawLine(lx, sy, lx + gw - 8.0f, sy, cyan, 2.8f);
                dc.DrawLine(rx, baseY - 2.0f, rx + gw - 8.0f, baseY - 2.0f, amber, 3.0f);
                dc.FillEllipse(lx + tNorm * (gw - 8.0f), sy, 5.0f, 5.0f, ink);
                dc.FillEllipse(rx + tNorm * (gw - 8.0f), baseY - 2.0f, 5.0f, 5.0f, ink);
                Pill(dc, "静止：s-t 呈水平线(位置不变)，v-t 贴着 0 轴", 22.0f, 12.0f, w - 44.0f, cyan, ink);
            }
            else if (k == 1)
            {
                dc.DrawLine(lx, baseY, lx + gw - 8.0f, baseY - gh * 0.85f, cyan, 2.8f);
                float vy = baseY - gh * 0.55f;
                dc.DrawLine(rx, vy, rx + gw - 8.0f, vy, amber, 2.8f);
                dc.FillEllipse(lx + tNorm * (gw - 8.0f), baseY - tNorm * gh * 0.85f, 5.0f, 5.0f, ink);
                dc.FillEllipse(rx + tNorm * (gw - 8.0f), vy, 5.0f, 5.0f, ink);
                Pill(dc, "匀速直线：s-t 呈斜直线，v-t 呈非零水平线", 22.0f, 12.0f, w - 44.0f, teal, ink);
            }
            else
            {
                // Accelerating parabola in s-t + sloped line in v-t
                float px = lx; float py = baseY;
                int si = 1;
                while (si <= 24)
                {
                    float u = (float)si / 24.0f;
                    float nx = lx + u * (gw - 8.0f);
                    float ny = baseY - u * u * gh * 0.85f;
                    dc.DrawLine(px, py, nx, ny, cyan, 2.6f);
                    px = nx; py = ny;
                    si = si + 1;
                }
                dc.DrawLine(rx, baseY, rx + gw - 8.0f, baseY - gh * 0.85f, amber, 2.8f);
                dc.FillEllipse(lx + tNorm * (gw - 8.0f), baseY - tNorm * tNorm * gh * 0.85f, 5.0f, 5.0f, ink);
                dc.FillEllipse(rx + tNorm * (gw - 8.0f), baseY - tNorm * gh * 0.85f, 5.0f, 5.0f, ink);
                Pill(dc, "加速直线：s-t 向上弯(斜率变大)，v-t 斜向上升", 22.0f, 12.0f, w - 44.0f, amber, ink);
            }
            return;
        }

        // 5.4 运动的相对性 (Streamlined high-speed trains + station perspective!)
        float railY = h - 42.0f;
        dc.DrawLine(20.0f, railY, w - 20.0f, railY, steel, 2.5f);
        float shift = Frac01(AnimClock * 0.35f);
        float trainX = k == 0 ? (60.0f + shift * (w - 230.0f)) : (k == 1 ? (mid - 70.0f) : (w - 190.0f - shift * (w - 250.0f)));
        // Streamlined bullet train
        dc.FillRoundedRect(trainX, railY - 40.0f, 136.0f, 34.0f, 10.0f, 10.0f, ParseUtil.ParseColor("#FFD8E8F0"));
        dc.StrokeRoundedRect(trainX, railY - 40.0f, 136.0f, 34.0f, 10.0f, 10.0f, cyan, 1.5f);
        dc.FillRoundedRect(trainX + 18.0f, railY - 31.0f, 22.0f, 12.0f, 3.0f, 3.0f, amber);
        dc.FillRoundedRect(trainX + 48.0f, railY - 31.0f, 22.0f, 12.0f, 3.0f, 3.0f, amber);
        dc.FillRoundedRect(trainX + 78.0f, railY - 31.0f, 22.0f, 12.0f, 3.0f, 3.0f, amber);
        dc.FillRoundedRect(trainX + 108.0f, railY - 31.0f, 18.0f, 12.0f, 4.0f, 4.0f, cyan);
        dc.FillEllipse(trainX + 26.0f, railY - 5.0f, 6.0f, 6.0f, ink);
        dc.FillEllipse(trainX + 110.0f, railY - 5.0f, 6.0f, 6.0f, ink);
        if (k == 0) { Vector(dc, trainX + 142.0f, railY - 23.0f, trainX + 194.0f, railY - 23.0f, teal); }
        else if (k == 2) { Vector(dc, trainX - 6.0f, railY - 23.0f, trainX - 58.0f, railY - 23.0f, amber); }
        Pill(dc, k == 0 ? "以地面为参照：列车向右 +20 m/s 运动" : (k == 1 ? "以本车厢为参照：乘客相对静止 (0 m/s)" : "以更快邻车(25 m/s)为参照：本车相对向后 -5 m/s"), 22.0f, 12.0f, w - 44.0f, k == 0 ? teal : (k == 1 ? cyan : amber), ink);
        Caption(dc, "选定参照物即假定其静止，位置改变才叫运动", 26.0f, h - 24.0f, muted);
    }
}
