module Aero.Math.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// 暖纸手作模型风 3D 框线渲染引擎（纯 RealScript 零外部依赖）
// 特性：弱透视投影、欧拉角轨道旋转、前景深墨实线 / 背面虚线景深区分、低透明暖纸薄面、高光置顶路径
public class Math3DWireframe
{
    public static float LastPx { get; private set; } = 0.0f;
    public static float LastPy { get; private set; } = 0.0f;
    public static float LastPz { get; private set; } = 0.0f;

    public static void Project(float x, float y, float z, float yaw, float pitch, float cx, float cy, float scale, float dist)
    {
        float cyw = Math.Cosf(yaw); float syw = Math.Sinf(yaw);
        float cph = Math.Cosf(pitch); float sph = Math.Sinf(pitch);
        float x1 = x * cyw + z * syw;
        float z1 = -x * syw + z * cyw;
        float y2 = y * cph - z1 * sph;
        float z2 = y * sph + z1 * cph;
        float denom = dist - z2;
        if (denom < 1.2f) { denom = 1.2f; }
        float p = dist / denom;
        LastPx = cx + x1 * scale * p;
        LastPy = cy - y2 * scale * p;
        LastPz = z2;
    }

    public static void DrawEdge(DrawingContext dc, float x0, float y0, float z0, float x1, float y1, float z1,
        float yaw, float pitch, float cx, float cy, float scale, float dist, uint col, float thick, bool dashed)
    {
        Project(x0, y0, z0, yaw, pitch, cx, cy, scale, dist);
        float sx0 = LastPx; float sy0 = LastPy;
        Project(x1, y1, z1, yaw, pitch, cx, cy, scale, dist);
        float sx1 = LastPx; float sy1 = LastPy;
        if (dashed) { MathPaperTheme.DrawDashedLine(dc, sx0, sy0, sx1, sy1, col, thick, 5.5f); }
        else { dc.DrawLine(sx0, sy0, sx1, sy1, col, thick); }
    }

    public static void DrawQuad3D(DrawingContext dc,
        float x0, float y0, float z0, float x1, float y1, float z1,
        float x2, float y2, float z2, float x3, float y3, float z3,
        float yaw, float pitch, float cx, float cy, float scale, float dist,
        uint fillCol, uint strokeCol, float thick)
    {
        float[] xs = new float[4]; float[] ys = new float[4];
        Project(x0, y0, z0, yaw, pitch, cx, cy, scale, dist); xs[0] = LastPx; ys[0] = LastPy;
        Project(x1, y1, z1, yaw, pitch, cx, cy, scale, dist); xs[1] = LastPx; ys[1] = LastPy;
        Project(x2, y2, z2, yaw, pitch, cx, cy, scale, dist); xs[2] = LastPx; ys[2] = LastPy;
        Project(x3, y3, z3, yaw, pitch, cx, cy, scale, dist); xs[3] = LastPx; ys[3] = LastPy;
        MathGeomGfx.DrawPoly(dc, xs, ys, 4, fillCol, strokeCol, thick);
    }

    public static void DrawTri3D(DrawingContext dc,
        float x0, float y0, float z0, float x1, float y1, float z1, float x2, float y2, float z2,
        float yaw, float pitch, float cx, float cy, float scale, float dist,
        uint fillCol, uint strokeCol, float thick)
    {
        float[] xs = new float[3]; float[] ys = new float[3];
        Project(x0, y0, z0, yaw, pitch, cx, cy, scale, dist); xs[0] = LastPx; ys[0] = LastPy;
        Project(x1, y1, z1, yaw, pitch, cx, cy, scale, dist); xs[1] = LastPx; ys[1] = LastPy;
        Project(x2, y2, z2, yaw, pitch, cx, cy, scale, dist); xs[2] = LastPx; ys[2] = LastPy;
        MathGeomGfx.DrawPoly(dc, xs, ys, 3, fillCol, strokeCol, thick);
    }

    public static void DrawOrbitHint(DrawingContext dc, float x, float y, float w)
    {
        dc.DrawText("拖动旋转 3D 视角 · 实线前景 / 虚线背面", x, y, w, 15.0f, "Droid Sans Fallback", 9.6f, MathPaperTheme.Muted(), HorizontalAlignment.Center, VerticalAlignment.Top);
    }

    // 1. 可旋转 3D 框线正方体（2.2 立方根体积直觉模型）
    public static void DrawCube3D(DrawingContext dc, float cx, float cy, float scale, float yaw, float pitch, float side, uint accent, bool isNegative, string label)
    {
        float h = Math.Clampf(side, 0.35f, 1.35f) * 0.72f;
        float dist = 6.5f;
        uint frontCol = MathPaperTheme.AxisInk();
        uint backCol = MathPaperTheme.MutedLight();
        uint faceFill = isNegative ? ParseUtil.ParseColor("#20B54D35") : ParseUtil.ParseColor("#1E1D9CB5");
        uint glowFace = isNegative ? ParseUtil.ParseColor("#30C8745B") : ParseUtil.ParseColor("#3024B5D8");

        // 8 vertices of cube
        float[] vx = new float[8]; float[] vy = new float[8]; float[] vz = new float[8];
        float[] sx = new float[8]; float[] sy = new float[8]; float[] sz = new float[8];
        int i = 0;
        while (i < 8)
        {
            vx[i] = (i % 2) != 0 ? h : -h;
            vy[i] = ((i / 2) % 2) != 0 ? h : -h;
            vz[i] = (i >= 4) ? h : -h;
            Project(vx[i], vy[i], vz[i], yaw, pitch, cx, cy, scale, dist);
            sx[i] = LastPx; sy[i] = LastPy; sz[i] = LastPz;
            i = i + 1;
        }

        // Find farthest vertex (hidden back edges touch it)
        int backV = 0;
        i = 1;
        while (i < 8) { if (sz[i] < sz[backV]) { backV = i; } i = i + 1; }

        // Soft front faces
        DrawQuad3D(dc, vx[4], vy[4], vz[4], vx[5], vy[5], vz[5], vx[7], vy[7], vz[7], vx[6], vy[6], vz[6], yaw, pitch, cx, cy, scale, dist, faceFill, 0u, 0.0f);
        DrawQuad3D(dc, vx[2], vy[2], vz[2], vx[3], vy[3], vz[3], vx[7], vy[7], vz[7], vx[6], vy[6], vz[6], yaw, pitch, cx, cy, scale, dist, glowFace, 0u, 0.0f);

        // 12 edges with hidden-line dashing
        int[] ea = new int[12]; int[] eb = new int[12];
        ea[0]=0; eb[0]=1; ea[1]=2; eb[1]=3; ea[2]=4; eb[2]=5; ea[3]=6; eb[3]=7;
        ea[4]=0; eb[4]=2; ea[5]=1; eb[5]=3; ea[6]=4; eb[6]=6; ea[7]=5; eb[7]=7;
        ea[8]=0; eb[8]=4; ea[9]=1; eb[9]=5; ea[10]=2; eb[10]=6; ea[11]=3; eb[11]=7;
        i = 0;
        while (i < 12)
        {
            int a = ea[i]; int b = eb[i];
            bool hidden = (a == backV || b == backV);
            if (hidden) { MathPaperTheme.DrawDashedLine(dc, sx[a], sy[a], sx[b], sy[b], backCol, 1.25f, 5.0f); }
            else { dc.DrawLine(sx[a], sy[a], sx[b], sy[b], (i == 0 || i == 4 || i == 8) ? accent : frontCol, 1.85f); }
            i = i + 1;
        }
        // Highlight corner dot
        dc.FillEllipse(sx[5], sy[5], 3.8f, 3.8f, accent);
        if (label != "")
        {
            dc.DrawText(label, cx - 95.0f, cy + h * scale * 1.15f + 12.0f, 190.0f, 18.0f, "Droid Sans Fallback", 10.6f, accent, HorizontalAlignment.Center, VerticalAlignment.Top);
        }
    }

    // 2. 3D 圆柱侧面 ↔ 2D 矩形平滑展开（3.3 & MODEL-M05 勾股最短路径）
    // t=0: 完整 3D 圆柱框线（含螺旋蚁路）；t=1: 完全摊平为矩形（蚁路拉直成对角线）
    public static void DrawCylinderUnwrap3D(DrawingContext dc, float cx, float cy, float scale, float yaw, float pitch, float t, bool fullTurn, string pathLabel)
    {
        float u = Math.Clampf(t, 0.0f, 1.0f);
        float R = 0.72f;
        float H = 1.48f;
        float arcSpan = fullTurn ? 6.283185f : 3.141593f;
        float totalW = 2.0f * R * 3.141593f * (fullTurn ? 1.0f : 0.72f);
        float dist = 7.2f;

        uint ink = MathPaperTheme.AxisInk();
        uint muted = MathPaperTheme.MutedLight();
        uint teal = MathPaperTheme.Teal();
        uint amber = MathPaperTheme.Amber();
        uint fillCol = ParseUtil.ParseColor("#201D9CB5");

        // Morph cylinder surface of N=24 vertical strips: curvature kappa = (1 - u) / R
        int segs = 24;
        float[] bx = new float[25]; float[] bz = new float[25];
        float[] tx = new float[25]; float[] ty = new float[25]; float[] tz = new float[25];
        float[] sbx = new float[25]; float[] sby = new float[25]; float[] sbz = new float[25];
        float[] stx = new float[25]; float[] sty = new float[25];

        float kappa = (1.0f - u * 0.999f) / R;
        float halfS = (fullTurn ? 3.141593f : 2.35f) * R;
        int i = 0;
        while (i <= segs)
        {
            float frac = (float)i / (float)segs;
            float s = (frac - 0.5f) * totalW * (fullTurn ? 1.0f : 1.0f);
            float theta = s * kappa;
            float px = kappa > 0.01f ? (Math.Sinf(theta) / kappa) : s;
            float pz = kappa > 0.01f ? ((Math.Cosf(theta) - 1.0f) / kappa + R * (1.0f - u)) : 0.0f;
            bx[i] = px; bz[i] = pz;
            tx[i] = px; ty[i] = H * 0.5f; tz[i] = pz;
            Project(px, -H * 0.5f, pz, yaw, pitch, cx, cy, scale, dist);
            sbx[i] = LastPx; sby[i] = LastPy; sbz[i] = LastPz;
            Project(px, H * 0.5f, pz, yaw, pitch, cx, cy, scale, dist);
            stx[i] = LastPx; sty[i] = LastPy;
            i = i + 1;
        }

        // Translucent curved surface strips
        uint curvedFill = ParseUtil.ParseColor("#141D9CB5");
        i = 0;
        while (i < segs)
        {
            if (Math.Absf(sbx[i + 1] - sbx[i]) >= 0.8f)
            {
                float[] qx = new float[4]; float[] qy = new float[4];
                qx[0] = sbx[i]; qy[0] = sby[i]; qx[1] = sbx[i + 1]; qy[1] = sby[i + 1];
                qx[2] = stx[i + 1]; qy[2] = sty[i + 1]; qx[3] = stx[i]; qy[3] = sty[i];
                MathGeomGfx.DrawPoly(dc, qx, qy, 4, u > 0.85f ? fillCol : curvedFill, 0u, 0.0f);
            }
            i = i + 1;
        }

        // Draw rims (solid front, dashed back)
        i = 0;
        while (i < segs)
        {
            bool back = (sbz[i] + sbz[i + 1]) * 0.5f < -0.05f * (1.0f - u);
            if (back)
            {
                MathPaperTheme.DrawDashedLine(dc, sbx[i], sby[i], sbx[i + 1], sby[i + 1], muted, 1.2f, 5.0f);
                MathPaperTheme.DrawDashedLine(dc, stx[i], sty[i], stx[i + 1], sty[i + 1], muted, 1.2f, 5.0f);
            }
            else
            {
                dc.DrawLine(sbx[i], sby[i], sbx[i + 1], sby[i + 1], ink, 1.75f);
                dc.DrawLine(stx[i], sty[i], stx[i + 1], sty[i + 1], ink, 1.75f);
            }
            i = i + 1;
        }

        // Seam vertical edges
        dc.DrawLine(sbx[0], sby[0], stx[0], sty[0], ink, 1.9f);
        dc.DrawLine(sbx[segs], sby[segs], stx[segs], sty[segs], ink, 1.9f);
        if (u < 0.3f)
        {
            // Light guide generators
            MathPaperTheme.DrawDashedLine(dc, sbx[6], sby[6], stx[6], sty[6], ParseUtil.ParseColor("#55394048"), 1.0f, 5.0f);
            MathPaperTheme.DrawDashedLine(dc, sbx[18], sby[18], stx[18], sty[18], ParseUtil.ParseColor("#55394048"), 1.0f, 5.0f);
        }

        // Highlight helical shortest path (straightens into diagonal at u=1!)
        float endIdxF = fullTurn ? (float)segs : (float)segs * 0.5f;
        float prevX = 0.0f; float prevY = 0.0f;
        i = 0;
        while (i <= segs)
        {
            float frac = (float)i / (float)segs;
            float s = (frac - 0.5f) * totalW * (fullTurn ? 1.0f : 1.0f);
            float pathFrac = Math.Clampf((float)i / (endIdxF > 1.0f ? endIdxF : 1.0f), 0.0f, 1.0f);
            float theta = s * kappa;
            float px = kappa > 0.01f ? (Math.Sinf(theta) / kappa) : s;
            float pz = kappa > 0.01f ? ((Math.Cosf(theta) - 1.0f) / kappa + R * (1.0f - u)) : 0.0f;
            float py = -H * 0.5f + H * pathFrac;
            if ((float)i <= endIdxF + 0.01f)
            {
                Project(px, py, pz, yaw, pitch, cx, cy, scale, dist);
                if (i > 0)
                {
                    dc.DrawLine(prevX, prevY, LastPx, LastPy, ParseUtil.ParseColor("#44F2993A"), 6.0f);
                    dc.DrawLine(prevX, prevY, LastPx, LastPy, amber, 2.6f);
                }
                if (i == 0) { MathGeomGfx.DrawEndpointDot(dc, LastPx, LastPy, 4.8f, teal, true); dc.DrawText("A", LastPx - 14.0f, LastPy - 4.0f, 14.0f, 14.0f, "Consolas", 10.5f, teal); }
                prevX = LastPx; prevY = LastPy;
            }
            i = i + 1;
        }
        MathGeomGfx.DrawEndpointDot(dc, prevX, prevY, 4.8f, amber, true);
        dc.DrawText("B", prevX + 7.0f, prevY - 12.0f, 14.0f, 14.0f, "Consolas", 10.5f, amber);
        // Right-angle mark when flattened
        if (u > 0.72f)
        {
            MathGeomGfx.DrawRightAngleMark(dc, sbx[segs], sby[segs], sbx[0] - sbx[segs], sby[0] - sby[segs], stx[segs] - sbx[segs], sty[segs] - sby[segs], 10.0f, teal);
            dc.DrawText(pathLabel, cx - 120.0f, cy + H * 0.5f * scale + 18.0f, 240.0f, 18.0f, "Droid Sans Fallback", 10.8f, teal, HorizontalAlignment.Center, VerticalAlignment.Top);
        }
        else
        {
            dc.DrawText(fullTurn ? "整圈螺旋线 · 展开成直角三角形斜边" : "半圈最短路径 · 展开宽 = 周长一半", cx - 130.0f, cy + H * 0.5f * scale + 18.0f, 260.0f, 18.0f, "Droid Sans Fallback", 10.6f, MathPaperTheme.InkSoft(), HorizontalAlignment.Center, VerticalAlignment.Top);
        }
    }

    // 3. 3D 矩形纸片翻折（沿折痕 0°→180° 立体掀页扣合）
    // 矩形 ABCD 宽 2.2 (x: -1.1..1.1), 高 1.3 (y: -0.65..0.65), A=(-1.1,0.65), B=(-1.1,-0.65), C=(1.1,-0.65), D=(1.1,0.65)
    // 折痕 AE: E 在 BC 上, 将 △ABE 掀至 △AFE (AB=AF, BE=FE, ∠AFE=90°)
    public static void DrawFoldPaper3D(DrawingContext dc, float cx, float cy, float scale, float yaw, float pitch, float t)
    {
        float ang = Math.Clampf(t, 0.0f, 1.0f) * 3.141593f;
        float dist = 7.0f;
        float ax = -1.1f; float ay = 0.65f;
        float bx = -1.1f; float by = -0.65f;
        float cx0 = 1.1f; float cy0 = -0.65f;
        float dx0 = 1.1f; float dy0 = 0.65f;
        float ex = -0.25f; float ey = -0.65f;

        // Rotate B around axis AE (in xy-plane) by angle ang out into +z
        float ux = ex - ax; float uy = ey - ay;
        float ulen = Math.Sqrtf(ux * ux + uy * uy);
        ux = ux / ulen; uy = uy / ulen;
        float rx = bx - ax; float ry = by - ay;
        float proj = rx * ux + ry * uy;
        float px = rx - proj * ux; float py = ry - proj * uy;
        float fx = ax + proj * ux + px * Math.Cosf(ang);
        float fy = ay + proj * uy + py * Math.Cosf(ang);
        float fz = Math.Sqrtf(px * px + py * py) * Math.Sinf(ang);

        uint ink = MathPaperTheme.AxisInk();
        uint teal = MathPaperTheme.Teal();
        uint amber = MathPaperTheme.Amber();

        // Stationary paper body A-E-C-D
        DrawQuad3D(dc, ax, ay, 0.0f, ex, ey, 0.0f, cx0, cy0, 0.0f, dx0, dy0, 0.0f,
            yaw, pitch, cx, cy, scale, dist, ParseUtil.ParseColor("#66FEFDFB"), ink, 1.65f);
        // Original ghost △ABE on table
        DrawTri3D(dc, ax, ay, 0.0f, bx, by, 0.0f, ex, ey, 0.0f,
            yaw, pitch, cx, cy, scale, dist, ParseUtil.ParseColor("#16DAD3C6"), 0u, 0.0f);
        DrawEdge(dc, ax, ay, 0.0f, bx, by, 0.0f, yaw, pitch, cx, cy, scale, dist, MathPaperTheme.MutedLight(), 1.25f, true);
        DrawEdge(dc, bx, by, 0.0f, ex, ey, 0.0f, yaw, pitch, cx, cy, scale, dist, MathPaperTheme.MutedLight(), 1.25f, true);

        // Moving 3D triangular flap △AFE (back teal tint when lifted)
        uint flapCol = ang > 1.57f ? ParseUtil.ParseColor("#3A1D9CB5") : ParseUtil.ParseColor("#38F2993A");
        DrawTri3D(dc, ax, ay, 0.0f, fx, fy, fz, ex, ey, 0.0f,
            yaw, pitch, cx, cy, scale, dist, flapCol, teal, 2.0f);

        // Crease highlight AE
        DrawEdge(dc, ax, ay, 0.0f, ex, ey, 0.0f, yaw, pitch, cx, cy, scale, dist, amber, 2.6f, false);

        // Vertex labels
        Project(ax, ay, 0.0f, yaw, pitch, cx, cy, scale, dist); dc.DrawText("A", LastPx - 14.0f, LastPy - 12.0f, 14.0f, 14.0f, "Consolas", 10.5f, ink);
        Project(bx, by, 0.0f, yaw, pitch, cx, cy, scale, dist); dc.DrawText("B", LastPx - 14.0f, LastPy + 2.0f, 14.0f, 14.0f, "Consolas", 10.5f, MathPaperTheme.Muted());
        Project(cx0, cy0, 0.0f, yaw, pitch, cx, cy, scale, dist); dc.DrawText("C", LastPx + 5.0f, LastPy + 2.0f, 14.0f, 14.0f, "Consolas", 10.5f, ink);
        Project(dx0, dy0, 0.0f, yaw, pitch, cx, cy, scale, dist); dc.DrawText("D", LastPx + 5.0f, LastPy - 12.0f, 14.0f, 14.0f, "Consolas", 10.5f, ink);
        Project(ex, ey, 0.0f, yaw, pitch, cx, cy, scale, dist); dc.DrawText("E", LastPx - 4.0f, LastPy + 5.0f, 14.0f, 14.0f, "Consolas", 10.5f, amber);
        Project(fx, fy, fz, yaw, pitch, cx, cy, scale, dist);
        MathGeomGfx.DrawEndpointDot(dc, LastPx, LastPy, 4.5f, teal, true);
        dc.DrawText("F(B')", LastPx + 6.0f, LastPy - 12.0f, 36.0f, 14.0f, "Consolas", 10.5f, teal);

        int deg = (int)(ang * 57.2958f + 0.5f);
        dc.DrawText("翻折角 " + deg + "° · 折痕 AE 高亮 · AF=AB, FE=BE, ∠F=90°", cx - 150.0f, cy + 0.85f * scale + 18.0f, 300.0f, 16.0f, "Droid Sans Fallback", 10.2f, teal, HorizontalAlignment.Center, VerticalAlignment.Top);
    }

    // 4. 3D 长方体 4×3×2 展开路径对比（MODEL-M05 Case 2）
    public static void DrawCuboidUnwrap3D(DrawingContext dc, float cx, float cy, float scale, float yaw, float pitch, float t, int mode)
    {
        float u = Math.Clampf(t, 0.0f, 1.0f);
        float ang = u * 1.570796f; // fold out 90 deg to coplanar
        float a = 1.05f; float b = 0.78f; float c = 0.52f; // proportional to 4:3:2
        float dist = 7.4f;
        uint ink = MathPaperTheme.AxisInk();
        uint teal = MathPaperTheme.Teal();
        uint amber = MathPaperTheme.Amber();

        // Front face lies on z=0: (0..a, 0..b) centered at (-a*0.5, -b*0.5)
        float ox = -a * 0.5f; float oy = -b * 0.5f;
        DrawQuad3D(dc, ox, oy, 0.0f, ox + a, oy, 0.0f, ox + a, oy + b, 0.0f, ox, oy + b, 0.0f,
            yaw, pitch, cx, cy, scale, dist, ParseUtil.ParseColor("#201D9CB5"), ink, 1.75f);

        // Right face hinges around x=ox+a from -z toward +x
        float rx = Math.Sinf(ang) * c; float rz = -Math.Cosf(ang) * c;
        DrawQuad3D(dc, ox + a, oy, 0.0f, ox + a + rx, oy, rz, ox + a + rx, oy + b, rz, ox + a, oy + b, 0.0f,
            yaw, pitch, cx, cy, scale, dist, ParseUtil.ParseColor("#24F2993A"), teal, 1.75f);

        // Top face hinges around y=oy+b
        float ty = Math.Sinf(ang) * c; float tz = -Math.Cosf(ang) * c;
        DrawQuad3D(dc, ox, oy + b, 0.0f, ox + a, oy + b, 0.0f, ox + a, oy + b + ty, tz, ox, oy + b + ty, tz,
            yaw, pitch, cx, cy, scale, dist, ParseUtil.ParseColor("#18394048"), ink, 1.45f);

        // Opposite back wireframe outline at u < 0.7
        if (u < 0.7f)
        {
            DrawEdge(dc, ox, oy, -c, ox + a, oy, -c, yaw, pitch, cx, cy, scale, dist, MathPaperTheme.MutedLight(), 1.15f, true);
            DrawEdge(dc, ox, oy, -c, ox, oy + b, -c, yaw, pitch, cx, cy, scale, dist, MathPaperTheme.MutedLight(), 1.15f, true);
            DrawEdge(dc, ox, oy, 0.0f, ox, oy, -c, yaw, pitch, cx, cy, scale, dist, MathPaperTheme.MutedLight(), 1.15f, true);
        }

        // Shortest diagonal from front-bottom-left (ox, oy, 0) to far corner on right face
        float endX = ox + a + rx; float endY = oy + b; float endZ = rz;
        DrawEdge(dc, ox, oy, 0.0f, endX, endY, endZ, yaw, pitch, cx, cy, scale, dist, amber, 2.5f, false);
        Project(ox, oy, 0.0f, yaw, pitch, cx, cy, scale, dist); MathGeomGfx.DrawEndpointDot(dc, LastPx, LastPy, 4.5f, teal, true);
        Project(endX, endY, endZ, yaw, pitch, cx, cy, scale, dist); MathGeomGfx.DrawEndpointDot(dc, LastPx, LastPy, 4.5f, amber, true);

        string txt = mode == 0
            ? "最优展开(4×3×2)：(3+2)²+4² = 41 ⇒ 最短 √41"
            : "对比展开：(4+2)²+3² = 45 ⇒ √45（更长）";
        dc.DrawText(txt, cx - 150.0f, cy + 0.85f * scale + 18.0f, 300.0f, 16.0f, "Droid Sans Fallback", 10.2f, mode == 0 ? teal : MathPaperTheme.CoralText(), HorizontalAlignment.Center, VerticalAlignment.Top);
    }

    // 5. 3D 轴对称掀页翻转（1.4 / 4.2 / 8.2：沿对称轴在空间翻 0°→180°）
    public static void DrawMirrorFlip3D(DrawingContext dc, float[] px, float[] py, int n,
        float cx, float cy, float scale, float yaw, float pitch, float axisX0, float axisY0, float axisX1, float axisY1, float t, bool showTarget)
    {
        float ang = Math.Clampf(t, 0.0f, 1.0f) * 3.141593f;
        float dist = 7.4f;
        float ax = axisX1 - axisX0; float ay = axisY1 - axisY0;
        float alen = Math.Sqrtf(ax * ax + ay * ay);
        if (alen < 0.001f) { return; }
        ax = ax / alen; ay = ay / alen;

        uint ink = MathPaperTheme.AxisInk();
        uint teal = MathPaperTheme.Teal();
        uint amber = MathPaperTheme.Amber();

        // Draw mirror axis
        DrawEdge(dc, axisX0, axisY0, 0.0f, axisX1, axisY1, 0.0f, yaw, pitch, cx, cy, scale, dist, amber, 2.2f, false);

        // Ghost original polygon on z=0 plane
        float[] oxs = new float[8]; float[] oys = new float[8];
        float[] fxs = new float[8]; float[] fys = new float[8];
        float[] rxs = new float[8]; float[] rys = new float[8];
        int count = n > 8 ? 8 : n;
        int i = 0;
        while (i < count)
        {
            Project(px[i], py[i], 0.0f, yaw, pitch, cx, cy, scale, dist);
            oxs[i] = LastPx; oys[i] = LastPy;

            float rx = px[i] - axisX0; float ry = py[i] - axisY0;
            float d = rx * ax + ry * ay;
            float vx = rx - d * ax; float vy = ry - d * ay;
            // Flipped position at angle ang
            float fx = axisX0 + d * ax + vx * Math.Cosf(ang);
            float fy = axisY0 + d * ay + vy * Math.Cosf(ang);
            float fz = Math.Sqrtf(vx * vx + vy * vy) * Math.Sinf(ang);
            Project(fx, fy, fz, yaw, pitch, cx, cy, scale, dist);
            fxs[i] = LastPx; fys[i] = LastPy;

            // Fully mirrored target at ang=pi
            float mx = axisX0 + d * ax - vx;
            float my = axisY0 + d * ay - vy;
            Project(mx, my, 0.0f, yaw, pitch, cx, cy, scale, dist);
            rxs[i] = LastPx; rys[i] = LastPy;
            i = i + 1;
        }
        MathGeomGfx.DrawPoly(dc, oxs, oys, count, ParseUtil.ParseColor("#20394048"), MathPaperTheme.MutedLight(), 1.3f);
        if (showTarget)
        {
            MathGeomGfx.DrawPoly(dc, rxs, rys, count, ParseUtil.ParseColor("#162AC784"), MathPaperTheme.Emerald(), 1.25f);
        }
        uint movingCol = ang > 1.57f ? ParseUtil.ParseColor("#3A1D9CB5") : ParseUtil.ParseColor("#3624B5D8");
        MathGeomGfx.DrawPoly(dc, fxs, fys, count, movingCol, teal, 2.0f);
    }
}
