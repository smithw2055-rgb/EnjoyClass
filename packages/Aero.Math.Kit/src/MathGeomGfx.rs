module Aero.Math.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// 共享 2D 数学矢量原语与统一高精平面坐标系（暖纸质手绘风格，零微积分符号）
public class MathGeomGfx
{
    public static void DrawArrow(DrawingContext dc, float x0, float y0, float x1, float y1, uint col, float thick, float headLen)
    {
        dc.DrawLine(x0, y0, x1, y1, col, thick);
        float dx = x1 - x0;
        float dy = y1 - y0;
        float len = Math.Sqrtf(dx * dx + dy * dy);
        if (len < 3.0f) { return; }
        float ux = dx / len;
        float uy = dy / len;
        float hl = headLen > 4.0f ? headLen : 8.5f;
        float hw = hl * 0.45f;
        dc.DrawLine(x1, y1, x1 - ux * hl - uy * hw, y1 - uy * hl + ux * hw, col, thick);
        dc.DrawLine(x1, y1, x1 - ux * hl + uy * hw, y1 - uy * hl - ux * hw, col, thick);
    }

    public static void DrawRightAngleMark(DrawingContext dc, float vx, float vy, float dx1, float dy1, float dx2, float dy2, float size, uint col)
    {
        float l1 = Math.Sqrtf(dx1 * dx1 + dy1 * dy1);
        float l2 = Math.Sqrtf(dx2 * dx2 + dy2 * dy2);
        if (l1 < 0.001f || l2 < 0.001f) { return; }
        float u1x = dx1 / l1 * size;
        float u1y = dy1 / l1 * size;
        float u2x = dx2 / l2 * size;
        float u2y = dy2 / l2 * size;
        dc.DrawLine(vx + u1x, vy + u1y, vx + u1x + u2x, vy + u1y + u2y, col, 1.35f);
        dc.DrawLine(vx + u2x, vy + u2y, vx + u1x + u2x, vy + u1y + u2y, col, 1.35f);
    }

    public static void DrawEndpointDot(DrawingContext dc, float cx, float cy, float r, uint col, bool filled)
    {
        if (filled)
        {
            dc.FillEllipse(cx, cy, r, r, col);
            dc.StrokeEllipse(cx, cy, r, r, ParseUtil.ParseColor("#FFFFFFFF"), 1.0f);
        }
        else
        {
            dc.FillEllipse(cx, cy, r, r, MathPaperTheme.GraphBg());
            dc.StrokeEllipse(cx, cy, r, r, col, 1.9f);
        }
    }

    public static void DrawTickMarks(DrawingContext dc, float x0, float y0, float x1, float y1, int count, uint col)
    {
        float dx = x1 - x0;
        float dy = y1 - y0;
        float len = Math.Sqrtf(dx * dx + dy * dy);
        if (len < 12.0f || count <= 0) { return; }
        float nx = -dy / len * 4.5f;
        float ny = dx / len * 4.5f;
        float ux = dx / len;
        float uy = dy / len;
        float mx = (x0 + x1) * 0.5f;
        float my = (y0 + y1) * 0.5f;
        int i = 0;
        while (i < count)
        {
            float off = ((float)i - (float)(count - 1) * 0.5f) * 4.8f;
            float cx = mx + ux * off;
            float cy = my + uy * off;
            dc.DrawLine(cx - nx, cy - ny, cx + nx, cy + ny, col, 1.3f);
            i = i + 1;
        }
    }

    public static void DrawAngleArc(DrawingContext dc, float cx, float cy, float r, float startRad, float endRad, uint col, float thick, string label)
    {
        int segs = 16;
        int i = 0;
        while (i < segs)
        {
            float a0 = startRad + (endRad - startRad) * ((float)i / (float)segs);
            float a1 = startRad + (endRad - startRad) * ((float)(i + 1) / (float)segs);
            dc.DrawLine(cx + Math.Cosf(a0) * r, cy + Math.Sinf(a0) * r,
                        cx + Math.Cosf(a1) * r, cy + Math.Sinf(a1) * r, col, thick);
            i = i + 1;
        }
        if (label != null && label != "")
        {
            float mid = (startRad + endRad) * 0.5f;
            float lx = cx + Math.Cosf(mid) * (r + 12.0f) - 18.0f;
            float ly = cy + Math.Sinf(mid) * (r + 12.0f) - 7.0f;
            dc.DrawText(label, lx, ly, 40.0f, 15.0f, "Consolas", 9.6f, col, HorizontalAlignment.Center, VerticalAlignment.Top);
        }
    }

    // 归一化 SVG 多边形填充（适配 DrawingContext 无 FillPolygon 原语）
    public static void DrawPoly(DrawingContext dc, float[] xs, float[] ys, int n, uint fillCol, uint strokeCol, float thick)
    {
        if (n < 3) { return; }
        float minX = xs[0]; float maxX = xs[0];
        float minY = ys[0]; float maxY = ys[0];
        int i = 1;
        while (i < n)
        {
            if (xs[i] < minX) { minX = xs[i]; }
            if (xs[i] > maxX) { maxX = xs[i]; }
            if (ys[i] < minY) { minY = ys[i]; }
            if (ys[i] > maxY) { maxY = ys[i]; }
            i = i + 1;
        }
        float bw = maxX - minX;
        float bh = maxY - minY;
        if (bw < 1.0f) { bw = 1.0f; }
        if (bh < 1.0f) { bh = 1.0f; }
        if (fillCol != 0u && bw >= 1.5f && bh >= 1.5f)
        {
            int maxQx = 0;
            int maxQy = 0;
            string d = "";
            i = 0;
            while (i < n)
            {
                int qx = (int)((xs[i] - minX) * 10.0f + 0.5f);
                int qy = (int)((ys[i] - minY) * 10.0f + 0.5f);
                if (qx < 0) { qx = 0; }
                if (qy < 0) { qy = 0; }
                if (qx > maxQx) { maxQx = qx; }
                if (qy > maxQy) { maxQy = qy; }
                d = d + (i == 0 ? "M " : " L ") + FmtInt(qx) + " " + FmtInt(qy);
                i = i + 1;
            }
            d = d + " Z";
            if (maxQx > 0 && maxQy > 0)
            {
                dc.DrawPath(d, minX, minY, (float)maxQx * 0.1f, (float)maxQy * 0.1f, fillCol, 0u, 0.0f);
            }
        }
        if (strokeCol != 0u && thick > 0.01f)
        {
            i = 0;
            while (i < n)
            {
                int j = (i + 1) % n;
                dc.DrawLine(xs[i], ys[i], xs[j], ys[j], strokeCol, thick);
                i = i + 1;
            }
        }
    }

    public static void DrawTri(DrawingContext dc, float x0, float y0, float x1, float y1, float x2, float y2, uint fillCol, uint strokeCol, float thick)
    {
        float[] xs = new float[3]; xs[0] = x0; xs[1] = x1; xs[2] = x2;
        float[] ys = new float[3]; ys[0] = y0; ys[1] = y1; ys[2] = y2;
        DrawPoly(dc, xs, ys, 3, fillCol, strokeCol, thick);
    }

    public static void DrawQuad(DrawingContext dc, float x0, float y0, float x1, float y1, float x2, float y2, float x3, float y3, uint fillCol, uint strokeCol, float thick)
    {
        float[] xs = new float[4]; xs[0] = x0; xs[1] = x1; xs[2] = x2; xs[3] = x3;
        float[] ys = new float[4]; ys[0] = y0; ys[1] = y1; ys[2] = y2; ys[3] = y3;
        DrawPoly(dc, xs, ys, 4, fillCol, strokeCol, thick);
    }

    private static string FmtInt(int v) { return "" + v; }

    // 统一高精带刻度笛卡尔坐标系（含网格、箭头、原点 O 与世界坐标映射）
    public static float MapX(float rectX, float rectW, float xMin, float xMax, float wx)
    {
        return rectX + (wx - xMin) / (xMax - xMin) * rectW;
    }

    public static float MapY(float rectY, float rectH, float yMin, float yMax, float wy)
    {
        return rectY + (yMax - wy) / (yMax - yMin) * rectH;
    }

    public static float UnmapX(float rectX, float rectW, float xMin, float xMax, float screenX)
    {
        if (rectW < 1.0f) { return xMin; }
        return xMin + (screenX - rectX) / rectW * (xMax - xMin);
    }

    public static float UnmapY(float rectY, float rectH, float yMin, float yMax, float screenY)
    {
        if (rectH < 1.0f) { return yMin; }
        return yMax - (screenY - rectY) / rectH * (yMax - yMin);
    }

    public static float DragT(MathDiagramStage s, float x0, float x1, float fallbackPose)
    {
        if (s.HasCustomDrag && s.DragLocalX >= 0.0f && Math.Absf(x1 - x0) > 4.0f)
        {
            return Math.Clampf((s.DragLocalX - x0) / (x1 - x0), 0.0f, 1.0f);
        }
        return fallbackPose;
    }

    public static void DrawCoordFrame(DrawingContext dc, float x, float y, float w, float h,
        float xMin, float xMax, float yMin, float yMax, float stepX, float stepY, string xLabel, string yLabel)
    {
        uint grid = MathPaperTheme.GridLine();
        uint axis = MathPaperTheme.AxisInk();
        uint muted = MathPaperTheme.Muted();
        uint ink = MathPaperTheme.Ink();

        dc.FillRoundedRect(x, y, w, h, 8.0f, 8.0f, MathPaperTheme.GraphBg());
        dc.StrokeRoundedRect(x, y, w, h, 8.0f, 8.0f, MathPaperTheme.CardBorder(), 1.0f);

        float padL = 22.0f; float padR = 20.0f; float padT = 16.0f; float padB = 18.0f;
        float px = x + padL; float py = y + padT;
        float pw = w - padL - padR; float ph = h - padT - padB;
        if (pw < 30.0f || ph < 30.0f) { return; }

        float gx = xMin;
        int guard = 0;
        while (gx <= xMax + 0.001f && guard < 40)
        {
            float sx = MapX(px, pw, xMin, xMax, gx);
            dc.DrawLine(sx, py, sx, py + ph, grid, 0.85f);
            gx = gx + stepX;
            guard = guard + 1;
        }
        float gy = yMin;
        guard = 0;
        while (gy <= yMax + 0.001f && guard < 40)
        {
            float sy = MapY(py, ph, yMin, yMax, gy);
            dc.DrawLine(px, sy, px + pw, sy, grid, 0.85f);
            gy = gy + stepY;
            guard = guard + 1;
        }

        float ox = MapX(px, pw, xMin, xMax, Math.Clampf(0.0f, xMin, xMax));
        float oy = MapY(py, ph, yMin, yMax, Math.Clampf(0.0f, yMin, yMax));

        DrawArrow(dc, px - 4.0f, oy, px + pw + 8.0f, oy, axis, 1.4f, 7.5f);
        DrawArrow(dc, ox, py + ph + 4.0f, ox, py - 8.0f, axis, 1.4f, 7.5f);
        dc.DrawText(xLabel != "" ? xLabel : "x", px + pw + 2.0f, oy - 16.0f, 18.0f, 14.0f, "Consolas", 10.6f, ink, HorizontalAlignment.Center, VerticalAlignment.Top);
        dc.DrawText(yLabel != "" ? yLabel : "y", ox + 7.0f, py - 11.0f, 18.0f, 14.0f, "Consolas", 10.6f, ink, HorizontalAlignment.Left, VerticalAlignment.Top);

        // 刻度与数字
        gx = xMin; guard = 0;
        while (gx <= xMax + 0.001f && guard < 40)
        {
            if (Math.Absf(gx) > 0.01f)
            {
                float sx = MapX(px, pw, xMin, xMax, gx);
                dc.DrawLine(sx, oy - 3.0f, sx, oy + 3.0f, axis, 1.0f);
                string t = Math.Absf(gx - (float)((int)(gx + (gx >= 0.0f ? 0.5f : -0.5f)))) < 0.05f
                    ? ("" + (int)(gx + (gx >= 0.0f ? 0.5f : -0.5f)))
                    : MathCoreClient.Fmt1(gx);
                dc.DrawText(t, sx - 14.0f, oy + 4.0f, 28.0f, 13.0f, "Consolas", 8.8f, muted, HorizontalAlignment.Center, VerticalAlignment.Top);
            }
            gx = gx + stepX; guard = guard + 1;
        }
        gy = yMin; guard = 0;
        while (gy <= yMax + 0.001f && guard < 40)
        {
            if (Math.Absf(gy) > 0.01f)
            {
                float sy = MapY(py, ph, yMin, yMax, gy);
                dc.DrawLine(ox - 3.0f, sy, ox + 3.0f, sy, axis, 1.0f);
                string t = Math.Absf(gy - (float)((int)(gy + (gy >= 0.0f ? 0.5f : -0.5f)))) < 0.05f
                    ? ("" + (int)(gy + (gy >= 0.0f ? 0.5f : -0.5f)))
                    : MathCoreClient.Fmt1(gy);
                dc.DrawText(t, ox - 25.0f, sy - 6.0f, 21.0f, 13.0f, "Consolas", 8.8f, muted, HorizontalAlignment.Right, VerticalAlignment.Top);
            }
            gy = gy + stepY; guard = guard + 1;
        }
        if (xMin <= 0.0f && xMax >= 0.0f && yMin <= 0.0f && yMax >= 0.0f)
        {
            dc.DrawText("O", ox - 14.0f, oy + 3.0f, 12.0f, 13.0f, "Consolas", 8.8f, muted, HorizontalAlignment.Right, VerticalAlignment.Top);
        }
    }

    public static float InnerX(float x) { return x + 22.0f; }
    public static float InnerY(float y) { return y + 16.0f; }
    public static float InnerW(float w) { return w - 42.0f; }
    public static float InnerH(float h) { return h - 34.0f; }

    public static void DrawMiniCard(DrawingContext dc, float x, float y, float w, float h, uint accent, string title, string body)
    {
        dc.FillRoundedRect(x, y, w, h, 8.0f, 8.0f, MathPaperTheme.CardInsetBg());
        dc.StrokeRoundedRect(x, y, w, h, 8.0f, 8.0f, accent, 1.15f);
        dc.FillRoundedRect(x, y, w, 24.0f, 8.0f, 8.0f, ParseUtil.ParseColor("#FFF2ECE1"));
        dc.FillRect(x, y + 16.0f, w, 8.0f, ParseUtil.ParseColor("#FFF2ECE1"));
        dc.DrawText(title, x + 10.0f, y + 5.0f, w - 20.0f, 16.0f, "Droid Sans Fallback", w > 270.0f ? 13.0f : 10.8f, accent, HorizontalAlignment.Left, VerticalAlignment.Top);
        FormulaDraw.Text(dc, body, x + 10.0f, y + 29.0f, w - 20.0f, h - 34.0f, "Droid Sans Fallback", w > 270.0f && h == 130.0f ? 12.0f : 10.0f, MathPaperTheme.Ink());
    }
}
