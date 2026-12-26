module Aero.Physics.Kit;
import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Vector observation diagram for Grade-8 Fall 22-section synchronized lesson reader.
// Unified dark blueprint grid aesthetic matching Knowledge Tree & Workbench v2.
public class LessonDiagram : CustomDrawElement
{
    private int topic = 0;
    private int example = 0;
    public override string GetTypeName() { return "LessonDiagram"; }
    public void ShowCase(int section, int which)
    {
        topic = section;
        example = which;
        InvalidateDraw();
    }
    private void Caption(DrawingContext dc, string label, float x, float y, uint color)
    {
        dc.DrawText(label, x, y, 240.0f, 20.0f, "Droid Sans Fallback", 13.0f, color);
    }

    private void Vector(DrawingContext dc, float x, float y, float endX, float endY, uint color)
    {
        float dx = endX - x;
        float dy = endY - y;
        float len = Math.Sqrtf(dx * dx + dy * dy);
        if (len < 1.0f) { return; }
        dx = dx / len;
        dy = dy / len;
        dc.DrawLine(x, y, endX, endY, color, 2.2f);
        dc.DrawLine(endX, endY, endX - 9.0f * dx + 4.0f * dy, endY - 9.0f * dy - 4.0f * dx, color, 2.0f);
        dc.DrawLine(endX, endY, endX - 9.0f * dx - 4.0f * dy, endY - 9.0f * dy + 4.0f * dx, color, 2.0f);
    }

    private void Sequence(DrawingContext dc, float w, float yOff, string start, string change, string result)
    {
        int i = 0;
        float span = w / 3.0f;
        while (i < 3)
        {
            float x = span * (float)i + 16.0f;
            uint col = i == 0 ? PhysicsThemeTokens.CobaltPrimary() : (i == 1 ? PhysicsThemeTokens.AmberAccent() : PhysicsThemeTokens.TealSecondary());
            dc.FillRoundedRect(x, 39.0f + yOff, span - 38.0f, 84.0f, 9.0f, 9.0f, ParseUtil.ParseColor("#FF122436"));
            dc.StrokeRoundedRect(x, 39.0f + yOff, span - 38.0f, 84.0f, 9.0f, 9.0f, ParseUtil.ParseColor("#FF25425C"), 1.0f);
            dc.DrawLine(x + 12.0f, 53.0f + yOff, x + 42.0f, 53.0f + yOff, col, 3.0f);
            Caption(dc, i == 0 ? start : (i == 1 ? change : result), x + 12.0f, 76.0f + yOff, col);
            if (i < 2) { Vector(dc, x + span - 32.0f, 81.0f + yOff, x + span - 6.0f, 81.0f + yOff, PhysicsThemeTokens.SlateMuted()); }
            i = i + 1;
        }
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth;
        float h = this.ActualHeight > 120.0f ? this.ActualHeight : 165.0f;
        if (w < 100.0f) { return; }
        float mid = w * 0.5f;
        float yOff = (h - 165.0f) * 0.5f;
        uint cyan = ParseUtil.ParseColor("#FF38D9F5");
        uint amber = ParseUtil.ParseColor("#FFFFB84D");
        uint ink = ParseUtil.ParseColor("#FFEAF6FF");
        uint grid = ParseUtil.ParseColor("#FF132538");
        uint axisGrid = PhysicsThemeTokens.GridLine();

        // Deep blueprint background + subtle gridlines
        dc.FillRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, ParseUtil.ParseColor("#FF091522"));
        float gx = 32.0f;
        while (gx < w) { dc.DrawLine(gx, 2.0f, gx, h - 2.0f, grid, 0.65f); gx = gx + 32.0f; }
        float gy = 32.0f;
        while (gy < h) { dc.DrawLine(2.0f, gy, w - 2.0f, gy, grid, 0.65f); gy = gy + 32.0f; }
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, ParseUtil.ParseColor("#FF1F3850"), 1.0f);

        int k = example;
        if (topic == 0)
        {
            if (k < 2)
            {
                // Tuning fork + suspended ping-pong ball (vibrating vs pinched stop)
                float fx = mid - 90.0f;
                dc.FillRoundedRect(fx - 26.0f, 118.0f + yOff, 52.0f, 18.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FF7A5230"));
                dc.DrawLine(fx, 118.0f + yOff, fx, 94.0f + yOff, ink, 4.0f);
                float spread = k == 0 ? 5.0f : 0.0f;
                dc.DrawLine(fx - 12.0f, 94.0f + yOff, fx - 12.0f - spread, 44.0f + yOff, cyan, 3.5f);
                dc.DrawLine(fx + 12.0f, 94.0f + yOff, fx + 12.0f + spread, 44.0f + yOff, cyan, 3.5f);
                dc.DrawLine(fx - 12.0f, 94.0f + yOff, fx + 12.0f, 94.0f + yOff, cyan, 3.5f);
                float bx = fx + 18.0f + (k == 0 ? 48.0f : 8.0f);
                float by = (k == 0 ? 54.0f : 72.0f) + yOff;
                dc.DrawLine(fx + 22.0f, 22.0f + yOff, bx, by, axisGrid, 1.5f);
                dc.FillEllipse(bx, by, 10.0f, 10.0f, amber);
                if (k == 0)
                {
                    dc.StrokeEllipse(fx + 14.0f, 66.0f + yOff, 18.0f, 22.0f, ParseUtil.ParseColor("#6638D9F5"), 1.5f);
                    dc.StrokeEllipse(fx + 14.0f, 66.0f + yOff, 30.0f, 34.0f, ParseUtil.ParseColor("#4438D9F5"), 1.2f);
                    Caption(dc, "音叉振动 → 弹开轻球并产生声波", mid + 10.0f, 54.0f + yOff, cyan);
                }
                else
                {
                    dc.FillRoundedRect(fx - 20.0f, 56.0f + yOff, 40.0f, 12.0f, 4.0f, 4.0f, amber);
                    Caption(dc, "按住叉臂 → 停振不发新声（已发声波续传）", mid + 10.0f, 54.0f + yOff, amber);
                }
            }
            else
            {
                // Bell in vacuum bell jar
                dc.StrokeRoundedRect(mid - 70.0f, 28.0f + yOff, 140.0f, 102.0f, 48.0f, 48.0f, cyan, 2.0f);
                dc.FillRoundedRect(mid - 82.0f, 126.0f + yOff, 164.0f, 14.0f, 4.0f, 4.0f, axisGrid);
                dc.FillEllipse(mid, 78.0f + yOff, 18.0f, 18.0f, amber);
                Vector(dc, mid + 78.0f, 118.0f + yOff, mid + 145.0f, 118.0f + yOff, cyan);
                Caption(dc, "持续抽气 → 罩内电铃仍振", 20.0f, 24.0f + yOff, amber);
                Caption(dc, "罩外声音渐弱趋近 0", mid + 86.0f, 66.0f + yOff, cyan);
            }
            return;
        }
        if (topic == 2)
        {
            // 1.3 Noise control: Source -> Path -> Receiver dB attenuation comparison
            Sequence(dc, w, yOff, "声源端 (减振 -6dB)", "传播路径 (隔声屏 -10dB)", "接收端 (耳罩 -15dB)");
            float hlX = (w / 3.0f) * (float)k + 16.0f;
            dc.StrokeRoundedRect(hlX, 39.0f + yOff, (w / 3.0f) - 38.0f, 84.0f, 9.0f, 9.0f, cyan, 2.5f);
            Caption(dc, k == 0 ? "改变声源振动，全场声级下降" : (k == 1 ? "阻断传播路径，屏后声级下降" : "仅减弱佩戴者入耳声，旁侧声级计不变"), 18.0f, 134.0f + yOff, amber);
            return;
        }
        if (topic == 1)
        {
            int cycles = k == 1 ? 8 : 4;
            float amp = k == 2 ? 44.0f : 22.0f;
            int i = 0;
            float px = 28.0f;
            float py = 80.0f + yOff;
            while (i <= 10)
            {
                float gx2 = 28.0f + (w - 56.0f) * (float)i / 10.0f;
                dc.DrawLine(gx2, 30.0f + yOff, gx2, 130.0f + yOff, axisGrid, 1.0f);
                i = i + 1;
            }
            dc.DrawLine(28.0f, 80.0f + yOff, w - 28.0f, 80.0f + yOff, ink, 1.0f);
            i = 1;
            while (i <= 320)
            {
                float u = (float)i / 320.0f;
                float x = 28.0f + (w - 56.0f) * u;
                float th = u * 6.2831853f * (float)cycles;
                float waveVal = k == 2 ? (1.16f * (0.72f * Math.Sinf(th) + 0.24f * Math.Sinf(2.0f * th) + 0.14f * Math.Sinf(3.0f * th))) : Math.Sinf(th);
                float y = 80.0f + yOff - amp * waveVal;
                dc.DrawLine(px, py, x, y, cyan, 2.2f);
                px = x;
                py = y;
                i = i + 1;
            }
            Caption(dc, k == 2 ? "等时窗 · 振幅加倍并叠加泛音(音色轮廓)" : ("等时观察窗   ·   " + cycles + " 个周期"), 22.0f, 8.0f + yOff, ink);
            Caption(dc, "0 ms", 22.0f, 136.0f + yOff, ink);
            Caption(dc, "10 ms", w - 68.0f, 136.0f + yOff, ink);
            return;
        }
        if (topic == 3 || topic == 12)
        {
            bool sound = topic == 3;
            float part = (w - 60.0f) / 3.0f;
            int j = 0;
            while (j < 3)
            {
                float x = 30.0f + part * (float)j;
                uint col = j == 0 ? amber : (j == 1 ? cyan : ParseUtil.ParseColor("#FFBAA2FF"));
                dc.FillRoundedRect(x, 76.0f + yOff, part - 4.0f, 12.0f, 3.0f, 3.0f, col);
                string name = sound ? (j == 0 ? "次声" : (j == 1 ? "可听声" : "超声")) : (j == 0 ? "红外线" : (j == 1 ? "可见光" : "紫外线"));
                Caption(dc, name, x + part * 0.5f - 21.0f, 100.0f + yOff, col);
                if (j == k) { Vector(dc, x + part * 0.5f, 39.0f + yOff, x + part * 0.5f, 69.0f + yOff, ink); }
                j = j + 1;
            }
            Caption(dc, "频率由低到高  ·  分区示意", 18.0f, 9.0f + yOff, ink);
            if (sound)
            {
                Caption(dc, "20 Hz", 12.0f + part, 50.0f + yOff, ink);
                Caption(dc, "20 000 Hz", 2.0f + 2.0f * part, 50.0f + yOff, ink);
            }
            return;
        }
        if (topic == 4)
        {
            // 2.1 光的色彩: glowing light source -> white card (reflects incident spectrum) & red skirt (reflects red only)
            uint red = ParseUtil.ParseColor("#FFFD5E53");
            uint green = ParseUtil.ParseColor("#FF4CE088");
            uint beam = k == 0 ? ink : (k == 1 ? green : red);
            uint glow = k == 0 ? ParseUtil.ParseColor("#30E8F6FF") : (k == 1 ? ParseUtil.ParseColor("#364CE088") : ParseUtil.ParseColor("#36FD5E53"));
            float srcX = w * 0.22f;
            float srcY = 78.0f + yOff;
            float cardX = mid - 12.0f;

            // Stylized flashlight emitter + soft bloom halo
            dc.FillEllipse(srcX + 18.0f, srcY, 34.0f, 34.0f, glow);
            dc.FillRoundedRect(srcX - 28.0f, srcY - 12.0f, 40.0f, 24.0f, 5.0f, 5.0f, ParseUtil.ParseColor("#FF476075"));
            dc.FillRoundedRect(srcX + 8.0f, srcY - 16.0f, 12.0f, 32.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#FF7996AC"));
            dc.FillEllipse(srcX + 20.0f, srcY, 7.0f, 14.0f, beam);

            // Incident beams with soft glow
            dc.DrawLine(srcX + 24.0f, srcY - 5.0f, cardX - 8.0f, 42.0f + yOff, glow, 9.0f);
            dc.DrawLine(srcX + 24.0f, srcY + 5.0f, cardX - 8.0f, 120.0f + yOff, glow, 9.0f);
            Vector(dc, srcX + 24.0f, srcY - 5.0f, cardX - 6.0f, 42.0f + yOff, beam);
            Vector(dc, srcX + 24.0f, srcY + 5.0f, cardX - 6.0f, 120.0f + yOff, beam);

            // White paper card (top) + reflected rays
            dc.FillRoundedRect(cardX, 22.0f + yOff, 86.0f, 42.0f, 6.0f, 6.0f, beam);
            dc.StrokeRoundedRect(cardX, 22.0f + yOff, 86.0f, 42.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#AAFFFFFF"), 1.2f);
            if (k == 0)
            {
                Vector(dc, cardX + 86.0f, 34.0f + yOff, cardX + 148.0f, 18.0f + yOff, red);
                Vector(dc, cardX + 86.0f, 43.0f + yOff, cardX + 152.0f, 38.0f + yOff, green);
                Vector(dc, cardX + 86.0f, 52.0f + yOff, cardX + 148.0f, 58.0f + yOff, cyan);
                Caption(dc, "白纸 · 反射多种色光", cardX + 160.0f, 30.0f + yOff, ink);
            }
            else
            {
                Vector(dc, cardX + 86.0f, 43.0f + yOff, cardX + 148.0f, 28.0f + yOff, beam);
                Caption(dc, k == 1 ? "白纸 · 反射绿光呈绿" : "白纸 · 反射红光呈红", cardX + 160.0f, 30.0f + yOff, beam);
            }

            // Red skirt card (bottom) + reflected ray (or black absorption under pure green)
            dc.FillRoundedRect(cardX, 98.0f + yOff, 86.0f, 42.0f, 6.0f, 6.0f, k == 1 ? ParseUtil.ParseColor("#FF0B1118") : red);
            dc.StrokeRoundedRect(cardX, 98.0f + yOff, 86.0f, 42.0f, 6.0f, 6.0f, k == 1 ? ParseUtil.ParseColor("#FF384C60") : ParseUtil.ParseColor("#FFFFA8A0"), 1.2f);
            if (k != 1)
            {
                Vector(dc, cardX + 86.0f, 118.0f + yOff, cardX + 152.0f, 102.0f + yOff, red);
                Caption(dc, "红裙 · 主要反射红光", cardX + 160.0f, 108.0f + yOff, red);
            }
            else
            {
                Caption(dc, "红裙 · 吸收绿光呈黑色", cardX + 102.0f, 108.0f + yOff, ParseUtil.ParseColor("#FF95AFC6"));
            }

            Caption(dc, k == 0 ? "白光入射" : (k == 1 ? "纯绿光入射" : "纯红光入射"), srcX - 28.0f, 118.0f + yOff, beam);
            return;
        }
        if (topic == 5)
        {
            Vector(dc, mid - 160.0f, 112.0f + yOff, mid - 160.0f, 48.0f + yOff, amber);
            float opening = k == 2 ? 15.0f : 2.0f;
            dc.DrawLine(mid, 10.0f + yOff, mid, 80.0f + yOff - opening, ink, 5.0f);
            dc.DrawLine(mid, 80.0f + yOff + opening, mid, 150.0f + yOff, ink, 5.0f);
            dc.DrawLine(mid - 160.0f, 48.0f + yOff, mid + 160.0f, 112.0f + yOff, amber, 1.6f);
            dc.DrawLine(mid - 160.0f, 112.0f + yOff, mid + 160.0f, 48.0f + yOff, cyan, 1.6f);
            if (k == 2)
            {
                dc.DrawLine(mid - 160.0f, 48.0f + yOff, mid + 160.0f, 140.0f + yOff, amber, 1.0f);
                dc.DrawLine(mid - 160.0f, 48.0f + yOff, mid + 160.0f, 84.0f + yOff, amber, 1.0f);
                dc.FillEllipse(mid + 160.0f, 112.0f + yOff, 6.0f, 28.0f, ParseUtil.ParseColor("#66F9B454"));
            }
            Vector(dc, mid + 160.0f, 48.0f + yOff, mid + 160.0f, 112.0f + yOff, amber);
            Caption(dc, "物", mid - 170.0f, 20.0f + yOff, ink);
            Caption(dc, "屏上倒像", mid + 130.0f, 20.0f + yOff, ink);
            return;
        }
        if (topic == 6)
        {
            float d = w * (k == 0 ? 0.16f : 0.32f);
            dc.DrawLine(mid, 20.0f + yOff, mid, 145.0f + yOff, ink, 4.0f);
            dc.DrawLine(mid - d, 105.0f + yOff, mid + d, 105.0f + yOff, axisGrid, 1.0f);
            Vector(dc, mid - d, 105.0f + yOff, mid - d, 45.0f + yOff, amber);
            if (k == 2)
            {
                // Opaque screen and hollow virtual-image outline
                dc.DrawLine(mid + d + 12.0f, 30.0f + yOff, mid + d + 12.0f, 118.0f + yOff, ink, 2.0f);
                Caption(dc, "屏", mid + d + 16.0f, 30.0f + yOff, ink);
                dc.StrokeRoundedRect(mid + d - 3.0f, 45.0f + yOff, 6.0f, 60.0f, 1.0f, 1.0f, cyan, 1.4f);
            }
            else
            {
                Vector(dc, mid + d, 105.0f + yOff, mid + d, 45.0f + yOff, cyan);
            }
            Caption(dc, k == 0 ? "物距 40 cm" : "物距 80 cm", mid - d - 25.0f, 120.0f + yOff, amber);
            Caption(dc, k == 2 ? "屏接不到虚像" : (k == 0 ? "像距 40 cm" : "像距 80 cm"), mid + d - 36.0f, 120.0f + yOff, cyan);
            return;
        }
        if (topic == 7 || topic == 8)
        {
            bool mirror = topic == 7;
            float y = (mirror ? 132.0f : 82.0f) + yOff;
            if (!mirror) { dc.FillRoundedRect(4.0f, y, w - 8.0f, h - y - 4.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#88133951")); }
            dc.DrawLine(mid, 8.0f + yOff, mid, 155.0f + yOff, axisGrid, 2.0f);
            dc.DrawLine(30.0f, y, w - 30.0f, y, ink, 2.0f);
            if (mirror)
            {
                float x = k == 0 ? 60.0f : 103.92f;
                float rise = k == 0 ? 103.92f : 60.0f;
                Vector(dc, mid - x, y - rise, mid, y, amber);
                if (k != 2) { Vector(dc, mid, y, mid + x, y - rise, cyan); }
                Caption(dc, k == 0 ? "30°" : "60°", mid - 36.0f, 85.0f + yOff, amber);
                Caption(dc, k == 2 ? "纸板离开光路" : "反射光", mid + 65.0f, 107.0f + yOff, cyan);
            }
            else
            {
                float air = k == 2 ? 0.0f : 58.74f;
                float water = k == 2 ? 0.0f : 38.8f;
                if (k == 1) { Vector(dc, mid + water, 152.0f + yOff, mid, y, cyan); Vector(dc, mid, y, mid - air, 12.0f + yOff, amber); }
                else { Vector(dc, mid - air, 12.0f + yOff, mid, y, amber); Vector(dc, mid, y, mid + water, 152.0f + yOff, cyan); }
                Caption(dc, k == 2 ? "空气   0°" : "空气   40°", 42.0f, 32.0f + yOff, ink);
                Caption(dc, k == 2 ? "水   0°" : "水   约 29°", 42.0f, 110.0f + yOff, cyan);
            }
            return;
        }
        if (topic == 9)
        {
            float f = k == 1 ? 180.0f : 90.0f;
            dc.DrawLine(20.0f, 80.0f + yOff, w - 20.0f, 80.0f + yOff, axisGrid, 1.5f);
            int i = -1;
            while (i <= 1)
            {
                float y = 80.0f + yOff + (float)i * 28.0f;
                Vector(dc, mid - 185.0f, y, mid, y, amber);
                if (k == 2)
                {
                    Vector(dc, mid, y, mid + f, 80.0f + yOff + (float)i * 56.0f, cyan);
                    dc.DrawLine(mid, y, mid - f, 80.0f + yOff, axisGrid, 1.0f);
                }
                else { Vector(dc, mid, y, mid + f, 80.0f + yOff, cyan); }
                i = i + 1;
            }
            if (k == 2)
            {
                dc.FillRoundedRect(mid - 14.0f, 20.0f + yOff, 28.0f, 120.0f, 3.0f, 3.0f, ParseUtil.ParseColor("#993DA9CC"));
                dc.FillEllipse(mid - 20.0f, 80.0f + yOff, 16.0f, 60.0f, ParseUtil.ParseColor("#FF091522"));
                dc.FillEllipse(mid + 20.0f, 80.0f + yOff, 16.0f, 60.0f, ParseUtil.ParseColor("#FF091522"));
            }
            else { dc.FillEllipse(mid, 80.0f + yOff, 10.0f, 60.0f, ParseUtil.ParseColor("#AA4ECCDE")); }
            Caption(dc, k == 2 ? "虚焦点" : "焦点", mid + (k == 2 ? -f : f) - 20.0f, 91.0f + yOff, ink);
            return;
        }
        if (topic == 10 || topic == 11)
        {
            float unit = (w - 80.0f) / 70.0f;
            float obj = k == 0 ? 30.0f : (k == 1 ? 15.0f : 6.0f);
            float img = k == 0 ? 15.0f : (k == 1 ? 30.0f : -15.0f);
            float x = mid - obj * unit;
            float target = mid + img * unit;
            float top = 80.0f + yOff + img * 22.0f / obj;
            dc.DrawLine(18.0f, 80.0f + yOff, w - 18.0f, 80.0f + yOff, axisGrid, 1.0f);
            dc.FillEllipse(mid, 80.0f + yOff, 9.0f, 60.0f, ParseUtil.ParseColor("#AA38BDF8"));
            dc.DrawLine(x, 58.0f + yOff, mid, 58.0f + yOff, amber, 1.2f);
            dc.DrawLine(x, 58.0f + yOff, mid, 80.0f + yOff, amber, 1.2f);
            if (k == 2)
            {
                dc.DrawLine(mid, 58.0f + yOff, mid + 15.0f * unit, 91.0f + yOff, amber, 1.2f);
                dc.DrawLine(mid, 80.0f + yOff, mid + 15.0f * unit, 135.0f + yOff, amber, 1.2f);
            }
            dc.DrawLine(mid, 58.0f + yOff, target, top, k == 2 ? axisGrid : amber, 1.2f);
            dc.DrawLine(mid, 80.0f + yOff, target, top, k == 2 ? axisGrid : amber, 1.2f);
            Vector(dc, x, 80.0f + yOff, x, 58.0f + yOff, amber);
            Vector(dc, target, 80.0f + yOff, target, top, cyan);
            Caption(dc, "物", x - 6.0f, 88.0f + yOff, amber);
            Caption(dc, k == 2 ? "虚像" : "实像", target - 14.0f, (k == 2 ? 90.0f : 42.0f) + yOff, cyan);
            Caption(dc, "F", mid - 10.0f * unit - 4.0f, 87.0f + yOff, ink);
            Caption(dc, "F", mid + 10.0f * unit - 4.0f, 87.0f + yOff, ink);
            return;
        }
        if (topic == 13)
        {
            float stem = 136.0f + yOff;
            dc.FillRoundedRect(mid - 85.0f, 77.0f + yOff, 170.0f, 64.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FF235376"));
            dc.StrokeRoundedRect(mid - 85.0f, 54.0f + yOff, 170.0f, 87.0f, 4.0f, 4.0f, ink, 2.0f);
            dc.DrawLine(mid, 15.0f + yOff, mid, stem, ink, 9.0f);
            // Fixed thermometer scale ticks so 46 °C visually reads higher than 40 °C
            int tk = 0;
            while (tk <= 4)
            {
                float ty = stem - 20.0f * (float)tk;
                dc.DrawLine(mid + 6.0f, ty, mid + 15.0f, ty, ink, 1.1f);
                tk = tk + 1;
            }
            dc.DrawLine(mid, stem - (k == 0 ? 22.0f : (k == 1 ? 92.0f : 80.0f)), mid, stem, amber, 4.0f);
            dc.FillEllipse(mid, stem, 6.0f, 6.0f, amber);
            Caption(dc, k == 0 ? "示数变化中" : (k == 1 ? "46 °C" : "40 °C"), mid + 25.0f, 27.0f + yOff, amber);
            return;
        }
        if (topic == 18 && k != 2)
        {
            float unit = (w - 72.0f) / 6.0f;
            float start = 36.0f + (k == 0 ? 0.0f : 2.0f * unit);
            dc.FillRoundedRect(start, 40.0f + yOff, 3.26f * unit, 21.0f, 4.0f, 4.0f, amber);
            dc.DrawLine(36.0f, 70.0f + yOff, w - 36.0f, 70.0f + yOff, ink, 2.0f);
            int i = 0;
            while (i <= 60)
            {
                float x = 36.0f + unit * (float)i / 10.0f;
                dc.DrawLine(x, 70.0f + yOff, x, (i % 10 == 0 ? 95.0f : 82.0f) + yOff, cyan, 1.0f);
                if (i % 10 == 0) { Caption(dc, "" + (i / 10), x - 4.0f, 102.0f + yOff, ink); }
                i = i + 1;
            }
            Caption(dc, "cm", 32.0f, 130.0f + yOff, ink);
            return;
        }
        if (topic == 20)
        {
            float lastX = 50.0f;
            float lastY = 130.0f + yOff;
            dc.DrawLine(50.0f, 130.0f + yOff, 50.0f, 16.0f + yOff, axisGrid, 2.0f);
            dc.DrawLine(50.0f, 130.0f + yOff, w - 30.0f, 130.0f + yOff, axisGrid, 2.0f);
            Caption(dc, "s / m", 6.0f, 8.0f + yOff, ink);
            Caption(dc, "t / s", w - 43.0f, 138.0f + yOff, ink);
            int i = 0;
            while (i <= 3)
            {
                int distance = k == 0 ? 0 : (k == 1 ? 2 * i : i * i);
                float x = 50.0f + (float)i * (w - 125.0f) / 3.0f;
                float y = 130.0f + yOff - (float)distance * 11.0f;
                dc.DrawLine(lastX, lastY, x, y, cyan, 2.2f);
                dc.FillEllipse(x, y, 4.5f, 4.5f, cyan);
                Caption(dc, "" + distance, x - 4.0f, y - 23.0f, amber);
                Caption(dc, "" + i, x - 4.0f, 138.0f + yOff, ink);
                lastX = x;
                lastY = y;
                i = i + 1;
            }
            return;
        }
        if (topic == 21)
        {
            float origin = w * 0.30f;
            float end = origin + (k == 0 ? 20.0f : (k == 1 ? 0.0f : -5.0f)) * w / 40.0f;
            dc.DrawLine(20.0f, 94.0f + yOff, w - 20.0f, 94.0f + yOff, axisGrid, 3.0f);
            dc.StrokeRoundedRect(origin - 30.0f, 62.0f + yOff, 60.0f, 30.0f, 5.0f, 5.0f, amber, 2.0f);
            dc.FillRoundedRect(end - 26.0f, 65.0f + yOff, 52.0f, 24.0f, 3.0f, 3.0f, cyan);
            Vector(dc, origin, 45.0f + yOff, end, 45.0f + yOff, cyan);
            Caption(dc, "初始位置", origin - 28.0f, 107.0f + yOff, amber);
            Caption(dc, k == 0 ? "1 s 后向右 20 m" : (k == 1 ? "1 s 后位置不变" : "1 s 后向左 5 m"), mid, 110.0f + yOff, cyan);
            return;
        }
        if (topic == 14 && k == 0) { Sequence(dc, w, yOff, "水面", "蒸发吸热", "水蒸气"); }
        if (topic == 14 && k == 1) { Sequence(dc, w, yOff, "液体内部和表面", "沸腾吸热", "水蒸气"); }
        if (topic == 14 && k == 2) { Sequence(dc, w, yOff, "水蒸气", "液化放热", "小水滴"); }
        if (topic == 15 && k == 0) { Sequence(dc, w, yOff, "低温的冰", "吸热升温", "达到熔点"); }
        if (topic == 15 && k == 1) { Sequence(dc, w, yOff, "冰水共存", "继续吸热", "冰量减少"); }
        if (topic == 15 && k == 2) { Sequence(dc, w, yOff, "水和冰共存", "凝固放热", "冰量增加"); }
        if (topic == 16 && k == 0) { Sequence(dc, w, yOff, "固态干冰", "升华吸热", "气态二氧化碳"); }
        if (topic == 16 && k == 1) { Sequence(dc, w, yOff, "水蒸气", "凝华放热", "霜"); }
        if (topic == 16 && k == 2) { Sequence(dc, w, yOff, "水滴", "凝固放热", "冰"); }
        if (topic == 17 && k == 0) { Sequence(dc, w, yOff, "地表水", "蒸发吸热", "水蒸气"); }
        if (topic == 17 && k == 1) { Sequence(dc, w, yOff, "水蒸气", "冷却放热", "云滴或冰晶"); }
        if (topic == 17 && k == 2) { Sequence(dc, w, yOff, "积雪", "熔化吸热", "地表径流"); }
        if (topic == 18 && k == 2) { Sequence(dc, w, yOff, "连续摆动 10 次", "总计 18.0 s", "每次 1.80 s"); }
        if (topic == 19 && k == 0) { Sequence(dc, w, yOff, "前 50 m", "速度 2 m/s", "用时 25 s"); }
        if (topic == 19 && k == 1) { Sequence(dc, w, yOff, "后 50 m", "速度 10 m/s", "用时 5 s"); }
        if (topic == 19 && k == 2) { Sequence(dc, w, yOff, "总路程 100 m", "总时间 30 s", "约 3.33 m/s"); }
    }
}
