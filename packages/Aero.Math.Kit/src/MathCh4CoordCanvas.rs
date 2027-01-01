module Aero.Math.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Chapter 4 (平面直角坐标系, Stage 4) 高精坐标系 + 3D 轴对称掀页升级版
// SubMode: 0=4.1(可拖拽 P(x,y) + 双向垂线距离), 1=4.2(平移向量割补 / 3D 轴对称掀页 vs 原点中心旋转)
public class MathCh4CoordRenderer
{
    public static void Render(DrawingContext dc, MathDiagramStage s, float w, float h)
    {
        uint cyan = MathPaperTheme.TealDark();
        uint teal = MathPaperTheme.Emerald();
        uint amber = MathPaperTheme.Amber();
        uint red = MathPaperTheme.CoralText();
        uint violet = MathPaperTheme.Violet();
        uint ink = MathPaperTheme.Ink();

        float pose = Math.Clampf(s.PoseParam, 0.0f, 1.0f);
        float topY = s.CounterExampleOn ? 78.0f : 52.0f;
        float panelH = h - topY - 56.0f;

        if (s.SubMode == 0)
        {
            // 4.1 Unified high-precision coordinate plane drawn AFTER DrawBackdrop!
            s.DrawBackdrop(dc, w, h, "4.1 点的位置与坐标 · 到 x 轴看 |y|、到 y 轴看 |x| 可拖拽实验室");
            float gx = 20.0f; float gy = topY + 4.0f; float gw = w * 0.56f - 20.0f; float gh = panelH - 8.0f;
            MathGeomGfx.DrawCoordFrame(dc, gx, gy, gw, gh, -5.0f, 5.0f, -5.0f, 5.0f, 1.0f, 1.0f, "x", "y");
            float ix = MathGeomGfx.InnerX(gx); float iy = MathGeomGfx.InnerY(gy);
            float iw = MathGeomGfx.InnerW(gw); float ih = MathGeomGfx.InnerH(gh);

            // Draggable P(x, y) defaulting to (-3, 4), pixel-locked to DragLocalX/DragLocalY
            float rawX = pose * 10.0f - 5.0f;
            float wx = (float)((int)(rawX >= 0.0f ? rawX + 0.5f : rawX - 0.5f));
            float wy = s.CaseIndex == 1 ? -3.0f : 4.0f;
            if (s.HasCustomDrag && s.DragLocalX >= 0.0f)
            {
                float rx = MathGeomGfx.UnmapX(ix, iw, -5.0f, 5.0f, s.DragLocalX);
                float ry = MathGeomGfx.UnmapY(iy, ih, -5.0f, 5.0f, s.DragLocalY);
                wx = (float)((int)(rx >= 0.0f ? (rx + 0.5f) : (rx - 0.5f)));
                wy = (float)((int)(ry >= 0.0f ? (ry + 0.5f) : (ry - 0.5f)));
            }
            wx = Math.Clampf(wx, -5.0f, 5.0f);
            wy = Math.Clampf(wy, -5.0f, 5.0f);
            float px = MathGeomGfx.MapX(ix, iw, -5.0f, 5.0f, wx);
            float py = MathGeomGfx.MapY(iy, ih, -5.0f, 5.0f, wy);
            float ox = MathGeomGfx.MapX(ix, iw, -5.0f, 5.0f, 0.0f);
            float oy = MathGeomGfx.MapY(iy, ih, -5.0f, 5.0f, 0.0f);

            if (s.AuxLineReveal)
            {
                MathPaperTheme.DrawDashedLine(dc, ix, py, ix + iw, py, amber, 1.6f, 5.0f);
            }
            // Perpendicular to x-axis (vertical -> |y|) & y-axis (horizontal -> |x|)
            uint colX = s.CounterExampleOn ? red : teal;
            uint colY = s.CounterExampleOn ? red : amber;
            dc.DrawLine(px, py, px, oy, colX, 2.8f);
            dc.DrawLine(px, py, ox, py, colY, 2.8f);
            if (Math.Absf(wx) > 0.1f && Math.Absf(wy) > 0.1f)
            {
                MathGeomGfx.DrawRightAngleMark(dc, px, oy, wx > 0 ? -1.0f : 1.0f, 0.0f, 0.0f, wy > 0 ? -1.0f : 1.0f, 7.0f, colX);
                MathGeomGfx.DrawRightAngleMark(dc, ox, py, wx > 0 ? -1.0f : 1.0f, 0.0f, 0.0f, wy > 0 ? 1.0f : -1.0f, 7.0f, colY);
            }
            MathGeomGfx.DrawEndpointDot(dc, px, py, 5.5f, cyan, true);
            string pLbl = "P(" + (int)wx + ", " + (int)wy + ")";
            dc.DrawText(pLbl, px + (wx < 0 ? 8.0f : -66.0f), py + (wy > 0 ? -16.0f : 6.0f), 68.0f, 15.0f, "Consolas", 10.2f, cyan);

            string quad = (wx == 0.0f && wy == 0.0f) ? "原点 O"
                : (wx == 0.0f ? "在 y 轴上（x=0）"
                : (wy == 0.0f ? "在 x 轴上（y=0）"
                : (wx > 0.0f ? (wy > 0.0f ? "第一象限 (+, +)" : "第四象限 (+, -)") : (wy > 0.0f ? "第二象限 (-, +)" : "第三象限 (-, -)"))));

            MathGeomGfx.DrawMiniCard(dc, w * 0.59f, topY + 6.0f, w * 0.37f, panelH - 12.0f, s.CounterExampleOn ? red : cyan,
                "坐标位置与距离（可直拖点 P）",
                "• 当前点：" + pLbl + "\n• 所在区：" + quad +
                "\n• 到 x 轴距离 = |y| = " + (int)Math.Absf(wy) + "（绿竖线）" +
                "\n• 到 y 轴距离 = |x| = " + (int)Math.Absf(wx) + "（橙横线）" +
                (s.CounterExampleOn ? "\n✘ 反例：横纵距离写反直接判错！" : "\n• 提示：直接点击画布任意处移动 P！"));
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 4, s.CurrentStage, "到 x 轴看 |y| · 到 y 轴看 |x| · 坐标轴上点不属于任何象限", !s.CounterExampleOn, quad);
            return;
        }

        // 4.2 Case 0 = Translation + Bounding Box S=12; Case 1 = 3D Axis Reflection Flip vs 2D Origin Rotation!
        s.DrawBackdrop(dc, w, h, s.CaseIndex == 1
            ? "4.2 轴对称 3D 立体掀页翻转（沿 x/y 轴变号） vs 原点中心对称"
            : "4.2 图形平移向量 (Δx, Δy) 与外接矩形割补求面积（S = 12）");
        if (s.CaseIndex == 1)
        {
            float cx3 = w * 0.31f; float cy3 = topY + panelH * 0.54f; float sc3 = 72.0f;
            float[] px = new float[3]; float[] py = new float[3];
            px[0] = 0.4f; py[0] = 0.4f;
            px[1] = 1.6f; py[1] = 0.4f;
            px[2] = 1.2f; py[2] = 1.35f;
            bool yAxis = !s.CounterExampleOn;
            // Draw coordinate cross in 3D plane z=0
            Math3DWireframe.DrawEdge(dc, -2.0f, 0.0f, 0.0f, 2.0f, 0.0f, 0.0f, s.OrbitYaw, s.OrbitPitch, cx3, cy3, sc3, 7.4f, ink, 1.5f, false);
            Math3DWireframe.DrawEdge(dc, 0.0f, -1.6f, 0.0f, 0.0f, 1.6f, 0.0f, s.OrbitYaw, s.OrbitPitch, cx3, cy3, sc3, 7.4f, ink, 1.5f, false);
            if (yAxis) { Math3DWireframe.DrawMirrorFlip3D(dc, px, py, 3, cx3, cy3, sc3, s.OrbitYaw, s.OrbitPitch, 0.0f, -1.5f, 0.0f, 1.5f, pose, true); }
            else { Math3DWireframe.DrawMirrorFlip3D(dc, px, py, 3, cx3, cy3, sc3, s.OrbitYaw, s.OrbitPitch, -1.8f, 0.0f, 1.8f, 0.0f, pose, true); }
            Math3DWireframe.DrawOrbitHint(dc, 16.0f, topY + panelH - 12.0f, w * 0.52f);
            MathGeomGfx.DrawMiniCard(dc, w * 0.58f, topY + 8.0f, w * 0.38f, panelH - 16.0f, yAxis ? teal : amber,
                yAxis ? "关于 y 轴 3D 掀页：(-x, y)" : "关于 x 轴 3D 掀页：(x, -y)",
                "• 拖动滑块控制掀页角：" + (int)(pose * 180.0f + 0.5f) + "°\n• 关于 y 轴对称：纵坐标不变，x 变号\n• 关于 x 轴对称：横坐标不变，y 变号\n• 关于原点对称：(-x, -y)（等价 2D 转180°）\n• 切「反例」切换 x 轴掀页对照！");
            StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 4, s.CurrentStage, "关于哪轴对称哪轴坐标不变 · 3D 掀页直观看懂符号翻转", true, "3D 轴对称 ✓");
            return;
        }

        // Case 0: Coordinate plane with Bounding Box S=12 + live translation vector!
        float gx0 = 20.0f; float gy0 = topY + 4.0f; float gw0 = w * 0.56f - 20.0f; float gh0 = panelH - 8.0f;
        MathGeomGfx.DrawCoordFrame(dc, gx0, gy0, gw0, gh0, -5.0f, 5.0f, -3.0f, 6.0f, 1.0f, 1.0f, "x", "y");
        float ix0 = MathGeomGfx.InnerX(gx0); float iy0 = MathGeomGfx.InnerY(gy0);
        float iw0 = MathGeomGfx.InnerW(gw0); float ih0 = MathGeomGfx.InnerH(gh0);
        float tMove = MathGeomGfx.DragT(s, ix0, ix0 + iw0, pose);
        float dxT = (float)((int)(tMove * 3.0f + 0.1f));
        float dyT = (float)((int)(tMove * 2.0f + 0.1f));

        // Original A(-1,4), B(-4,-1), C(2,1) + bounding box
        float ax = MathGeomGfx.MapX(ix0, iw0, -5.0f, 5.0f, -1.0f); float ay = MathGeomGfx.MapY(iy0, ih0, -3.0f, 6.0f, 4.0f);
        float bx = MathGeomGfx.MapX(ix0, iw0, -5.0f, 5.0f, -4.0f); float by = MathGeomGfx.MapY(iy0, ih0, -3.0f, 6.0f, -1.0f);
        float cx = MathGeomGfx.MapX(ix0, iw0, -5.0f, 5.0f, 2.0f);  float cy = MathGeomGfx.MapY(iy0, ih0, -3.0f, 6.0f, 1.0f);
        if (s.AuxLineReveal || dxT < 0.1f)
        {
            dc.StrokeRect(bx, ay, cx - bx, by - ay, amber, 1.5f);
            dc.FillRect(bx, ay, cx - bx, by - ay, ParseUtil.ParseColor("#14F2993A"));
        }
        MathGeomGfx.DrawTri(dc, ax, ay, bx, by, cx, cy, ParseUtil.ParseColor("#222AC784"), teal, 2.2f);
        if (dxT > 0.1f || dyT > 0.1f)
        {
            float ax2 = MathGeomGfx.MapX(ix0, iw0, -5.0f, 5.0f, -1.0f + dxT); float ay2 = MathGeomGfx.MapY(iy0, ih0, -3.0f, 6.0f, 4.0f + dyT);
            float bx2 = MathGeomGfx.MapX(ix0, iw0, -5.0f, 5.0f, -4.0f + dxT); float by2 = MathGeomGfx.MapY(iy0, ih0, -3.0f, 6.0f, -1.0f + dyT);
            float cx2 = MathGeomGfx.MapX(ix0, iw0, -5.0f, 5.0f, 2.0f + dxT);  float cy2 = MathGeomGfx.MapY(iy0, ih0, -3.0f, 6.0f, 1.0f + dyT);
            MathGeomGfx.DrawTri(dc, ax2, ay2, bx2, by2, cx2, cy2, ParseUtil.ParseColor("#229654E8"), violet, 2.2f);
            MathGeomGfx.DrawArrow(dc, ax, ay, ax2, ay2, amber, 1.8f, 7.0f);
        }
        dc.DrawText("A", ax - 4.0f, ay - 15.0f, 14.0f, 14.0f, "Consolas", 9.6f, ink);
        dc.DrawText("B", bx - 12.0f, by + 2.0f, 14.0f, 14.0f, "Consolas", 9.6f, ink);
        dc.DrawText("C", cx + 4.0f, cy - 4.0f, 14.0f, 14.0f, "Consolas", 9.6f, ink);

        MathGeomGfx.DrawMiniCard(dc, w * 0.59f, topY + 6.0f, w * 0.37f, panelH - 12.0f, teal,
            "平移向量与割补面积账单",
            "• 拖动滑块平移 (Δx=" + (int)dxT + ", Δy=" + (int)dyT + ")\n• A(-1,4) → A'(" + (int)(-1.0f + dxT) + "," + (int)(4.0f + dyT) + ")\n• 外接矩形 6×5 = 30\n• 减三角 7.5 + 4.5 + 6 = 18\n• 精确面积 S△ABC = 12 ✓\n（切「构型②」看 3D 轴对称掀页）");
        StepReasoningPanel.Render(dc, 14.0f, h - 48.0f, w - 28.0f, 36.0f, 4, s.CurrentStage, "右加左减上加下减 · 外接矩形割补 S=12", !s.CounterExampleOn, "S = 12 ✓");
    }
}
