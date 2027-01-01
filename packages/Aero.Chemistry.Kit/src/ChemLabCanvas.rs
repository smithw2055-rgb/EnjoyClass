module Aero.Chemistry.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// 统一暖纸质化学互动实验台壳（全部 29 节共用同一套左卡 + 舞台 + 底栏）
// - 5 大精装核心场景由 ChemInteractiveBenchRenderer 全手绘渲染（默认 6.2 Zn+CuSO4）
// - 其余 24 节无缝接入暖纸质化后的 ChemCh1..Ch9 渲染器
// - 宽松探索模式：不锁微观镜、不阻断操作，完成预测+操作即盖朱红「挑战完成」圆印
public class ChemLabCanvas : CustomDrawElement
{
    public int Chapter { get; set; } = 6;     // 1..9
    public int SubMode { get; set; } = 1;     // 0..3 within chapter
    public float ParamA { get; set; } = 2.0f;
    public float ParamB { get; set; } = 0.0f;
    public bool ToggleA { get; set; } = false;
    public bool ToggleB { get; set; } = false;
    public int ModeTag { get; set; } = 0;
    public bool MicroLensOn { get; set; } = true;
    public float ReactionProgress { get; set; } = 0.0f;
    public string FaultState { get; set; } = "none";
    public string ControlHint { get; set; } = "";
    public string LessonTitle { get; set; } = "Zn + CuSO_4 → ZnSO_4 + Cu";
    public string LessonSubtitle { get; set; } = "锌 + 硫酸铜 → 硫酸锌 + 铜";
    public float AnimClock { get; private set; } = 0.0f;

    public bool FlapOpen { get; set; } = false;
    public bool Playing { get; set; } = false;
    public bool[] PredictChecked { get; private set; }
    public bool ChallengeCompleted { get; set; } = false;

    // 回写控制器回调
    public Action<int> OnPredictToggled;
    public Action<float> OnProgressChanged;
    public Action<bool> OnMicroToggled;
    public Action OnResetClicked;
    public Action OnStepPrev;
    public Action OnStepNext;
    public Action OnOpenTransfer;
    public Action OnToggleAiDrawer;

    private float _flapAnim = 0.0f;
    private bool _draggingProgress = false;
    private float _dropX = 0.0f; private float _dropY = 0.0f; private float _dropW = 0.0f; private float _dropH = 0.0f;
    private float _focusCx = 0.0f; private float _focusCy = 0.0f; private float _focusR = 26.0f;

    private float _cardX = 18.0f; private float _cardY = 14.0f; private float _cardW = 304.0f; private float _cardH = 680.0f;
    private float _flapX = 34.0f; private float _flapY = 306.0f; private float _flapW = 272.0f; private float _flapH = 144.0f;
    private float _chY = 470.0f; private float _chH = 140.0f;
    private float _dockX = 0.0f; private float _dockY = 0.0f; private float _dockW = 684.0f; private float _dockH = 44.0f;
    private float _barX = 0.0f; private float _barW = 160.0f;

    public ChemLabCanvas() : base()
    {
        this.Focusable = true;
        PredictChecked = new bool[4];
    }

    public override string GetTypeName() { return "ChemLabCanvas"; }
    public int UnlockStage() { return 3; } // 宽松探索模式：默认全开放微观与符号
    public void SetDropperHit(float x, float y, float w, float h) { _dropX = x; _dropY = y; _dropW = w; _dropH = h; }
    public void SetFocusHit(float cx, float cy, float r) { _focusCx = cx; _focusCy = cy; _focusR = r; }

    public bool IsCorrectPrediction(int idx) { return idx != 2; }

    public void StepAnim(float dt)
    {
        float d = dt > 0.1f ? 0.05f : dt;
        AnimClock = AnimClock + d;
        if (AnimClock > 628.3185f) { AnimClock = AnimClock - 628.3185f; }
        float target = FlapOpen ? 1.0f : 0.0f;
        if (Math.Absf(_flapAnim - target) > 0.005f)
        {
            if (_flapAnim < target) { _flapAnim = Math.Clampf(_flapAnim + d * 5.2f, 0.0f, 1.0f); }
            else { _flapAnim = Math.Clampf(_flapAnim - d * 5.2f, 0.0f, 1.0f); }
        }
        if (Playing)
        {
            SeekObservation(ReactionProgress + d * 0.14f);
            if (ReactionProgress >= 1.0f) { Playing = false; }
        }
        InvalidateDraw();
    }

    public void SyncChallengeState()
    {
        bool predsOk = PredictChecked[0] && PredictChecked[1] && !PredictChecked[2] && PredictChecked[3];
        if (predsOk && ReactionProgress >= 0.25f) { ChallengeCompleted = true; }
    }

    public void ResetInteractive()
    {
        Playing = false;
        ReactionProgress = 0.0f;
        FlapOpen = false;
        _flapAnim = 0.0f;
        PredictChecked[0] = false; PredictChecked[1] = false; PredictChecked[2] = false; PredictChecked[3] = false;
        ChallengeCompleted = false;
        InvalidateDraw();
    }

    private string DisplayTitle()
    {
        if (Chapter == 6 && SubMode == 1) { return ToggleA ? "Fe + 2HCl → FeCl_2 + H_2↑" : "Zn + CuSO_4 → ZnSO_4 + Cu"; }
        if (Chapter == 8 && SubMode == 1) { return "HCl + NaOH → NaCl + H_2O"; }
        if (Chapter == 5 && SubMode == 1) { return "CaCO_3 + 2HCl → CaCl_2 + H_2O + CO_2↑"; }
        if (Chapter == 2 && SubMode == 3) { return "2H_2O → 2H_2↑ + O_2↑"; }
        if (Chapter == 2 && SubMode == 0) { return "4P + 5O_2 → 2P_2O_5"; }
        if (Chapter == 4 && SubMode == 1) { return "质量守恒定律 · 托盘天平"; }
        return LessonTitle != "" ? LessonTitle : ("第 " + Chapter + " 章互动实验");
    }

    private string DisplaySubtitle()
    {
        if (Chapter == 6 && SubMode == 1) { return ToggleA ? "铁 + 稀盐酸 → 氯化亚铁 + 氢气" : "锌 + 硫酸铜 → 硫酸锌 + 铜"; }
        if (Chapter == 8 && SubMode == 1) { return "盐酸 + 氢氧化钠 → 氯化钠 + 水"; }
        if (Chapter == 5 && SubMode == 1) { return "碳酸钙 + 稀盐酸 → 氯化钙 + 水 + 二氧化碳"; }
        if (Chapter == 2 && SubMode == 3) { return "水的电解：氢气与氧气体积比 2 : 1"; }
        if (Chapter == 2 && SubMode == 0) { return "红磷燃烧测定空气中氧气含量"; }
        if (Chapter == 4 && SubMode == 1) { return "敞口/密闭容器质量对比与原子账本"; }
        return LessonSubtitle != "" ? LessonSubtitle : "宏—微—符 三重表征互动探索";
    }

    private string PredictText(int idx)
    {
        if (Chapter == 6 && SubMode == 1)
        {
            if (ToggleA)
            {
                if (idx == 0) { return "溶液变为浅绿色 (Fe^{2+})"; }
                if (idx == 1) { return "铁表面产生无色 H_2 气泡"; }
                if (idx == 2) { return "生成黄色 FeCl_3"; }
                return "反应伴有温和放热";
            }
            if (idx == 0) { return "Cu^{2+} 被还原析出红色铜"; }
            if (idx == 1) { return "Zn 被氧化进入溶液成 Zn^{2+}"; }
            if (idx == 2) { return "产生白色沉淀"; }
            return "放热反应使温度计示数上升";
        }
        if (Chapter == 8 && SubMode == 1)
        {
            if (idx == 0) { return "酚酞粉红随滴加逐渐褪色"; }
            if (idx == 1) { return "本质为 H^+ + OH^- → H_2O"; }
            if (idx == 2) { return "生成白色不溶沉淀"; }
            return "酸碱中和伴随放热升温";
        }
        if (Chapter == 5 && SubMode == 1)
        {
            if (idx == 0) { return "大理石表面产生大量 CO_2"; }
            if (idx == 1) { return "固体逐渐溶解，pH 升高"; }
            if (idx == 2) { return "溶液变蓝如 CuSO_4"; }
            return "用稀盐酸避免 CaSO_4 钝化";
        }
        if (Chapter == 2)
        {
            if (idx == 0) { return SubMode == 3 ? "负极产 H_2，正极产 O_2" : "耗氧后瓶内压强减小"; }
            if (idx == 1) { return SubMode == 3 ? "体积比约 H_2 : O_2 = 2 : 1" : "水倒吸约占集气瓶 1/5"; }
            if (idx == 2) { return SubMode == 3 ? "水分子分解时原子会裂开" : "用木炭替代现象完全相同"; }
            return SubMode == 3 ? "化学变化前后原子种类不变" : "需待冷却至室温再开止水夹";
        }
        if (Chapter == 4 && SubMode == 1)
        {
            if (idx == 0) { return "密闭容器反应前后天平平衡"; }
            if (idx == 1) { return "原子种类与数目严格守恒"; }
            if (idx == 2) { return "敞口逸气说明不守恒"; }
            return "产生气体时须防气球浮力误差";
        }
        if (idx == 0) { return "观察宏观颜色/状态/气体变化"; }
        if (idx == 1) { return "开启微观透视查看微粒过程"; }
        if (idx == 2) { return "现象改变时原子会凭空消失"; }
        return "拖动底栏进度观察完整变化";
    }

    private string FlapLine1()
    {
        if (Chapter == 6 && SubMode == 1) { return ToggleA ? "铁单质置换只生成 +2 价" : "注意锌原子失去 2 个电子"; }
        if (Chapter == 8 && SubMode == 1) { return "Na^+ 和 Cl^- 是旁观离子"; }
        if (Chapter == 5 && SubMode == 1) { return "制 CO_2 选稀盐酸不选稀硫酸"; }
        if (Chapter == 2) { return SubMode == 3 ? "分子裂为原子再重组为新分子" : "木炭产 CO_2 会抵消压强差"; }
        if (Chapter == 4 && SubMode == 1) { return "天平不平是气体进出所致"; }
        return "切换微观视角对照反应前后";
    }

    private string FlapLine2()
    {
        if (Chapter == 6 && SubMode == 1) { return ToggleA ? "浅绿 Fe^{2+}，非黄色 Fe^{3+}" : "转移给 Cu^{2+} 析出铜"; }
        if (Chapter == 8 && SubMode == 1) { return "真正结合的是 H^+ 与 OH^-"; }
        if (Chapter == 5 && SubMode == 1) { return "防止 CaSO_4 钝化膜包裹"; }
        if (Chapter == 2) { return SubMode == 3 ? "牢记：负氢正氧 2 : 1" : "冷却后再开夹读数更准确"; }
        if (Chapter == 4 && SubMode == 1) { return "密封后质量守恒必然成立"; }
        return "掀开查看核心方程与要点";
    }

    private string FlapRevealBody()
    {
        if (Chapter == 6 && SubMode == 1)
        {
            return ToggleA ? "Fe → Fe^{2+} + 2e^-\n2H^+ + 2e^- → H_2↑\n颜色：无色 → 浅绿" : "氧化：Zn → Zn^{2+} + 2e^-\n还原：Cu^{2+} + 2e^- → Cu\n放热：ΔH = -21.4 kJ/mol";
        }
        if (Chapter == 8 && SubMode == 1) { return "离子本质：H^+ + OH^- → H_2O\n酚酞：粉红 → 无色（恰好完全）\n中和热约 -57.3 kJ/mol"; }
        if (Chapter == 5 && SubMode == 1) { return "CaCO_3 + 2HCl → CaCl_2 + H_2O + CO_2↑\n澄清石灰水变浑浊验 CO_2"; }
        if (Chapter == 2) { return SubMode == 3 ? "2H_2O =(通电)= 2H_2↑ + O_2↑\n正极助燃木条复燃，负极点燃淡蓝焰" : "4P + 5O_2 =(点燃)= 2P_2O_5\n耗氧约占空气总体积 21%"; }
        if (Chapter == 4 && SubMode == 1) { return "原子种类、数目、质量三不变\n验证有气体参与的反应须密闭！"; }
        return "宏观现象 ↔ 微观粒子 ↔ 符号方程\n点击底栏「AI 导学」可展开追问";
    }

    // 暖纸质背景绘制供 ChemCh1..Ch9 子渲染器调用
    public void DrawBackdrop(DrawingContext dc, float w, float h, string badge)
    {
        uint bg = ChemPaperTheme.BgWall();
        uint grid = ParseUtil.ParseColor("#FFECE5D7");
        uint border = ChemPaperTheme.CardBorder();
        dc.FillRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, bg);
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 10.0f, 10.0f, border, 1.1f);
        float gx = 40.0f; while (gx < w) { dc.DrawLine(gx, 0.0f, gx, h, grid, 0.65f); gx = gx + 40.0f; }
        float gy = 40.0f; while (gy < h) { dc.DrawLine(0.0f, gy, w, gy, grid, 0.65f); gy = gy + 40.0f; }

        dc.FillRoundedRect(14.0f, 12.0f, w - 188.0f, 26.0f, 6.0f, 6.0f, ChemPaperTheme.CardBg());
        dc.StrokeRoundedRect(14.0f, 12.0f, w - 188.0f, 26.0f, 6.0f, 6.0f, ChemPaperTheme.CardBorder(), 1.0f);
        dc.DrawText(badge, 24.0f, 16.5f, w - 208.0f, 18.0f, "Droid Sans Fallback", 12.2f, ChemPaperTheme.Ink());

        dc.FillRoundedRect(w - 164.0f, 12.0f, 150.0f, 26.0f, 6.0f, 6.0f, ChemPaperTheme.TealSoft());
        dc.StrokeRoundedRect(w - 164.0f, 12.0f, 150.0f, 26.0f, 6.0f, 6.0f, ChemPaperTheme.Teal(), 1.0f);
        dc.DrawText("自由探索 · 全开放微观", w - 156.0f, 16.5f, 134.0f, 18.0f, "Droid Sans Fallback", 10.8f, ChemPaperTheme.TealDark(), HorizontalAlignment.Center, VerticalAlignment.Top);

        if (FaultState != null && FaultState != "" && FaultState != "none")
        {
            dc.FillRoundedRect(14.0f, 44.0f, w - 28.0f, 24.0f, 6.0f, 6.0f, ChemPaperTheme.CrimsonSoft());
            dc.StrokeRoundedRect(14.0f, 44.0f, w - 28.0f, 24.0f, 6.0f, 6.0f, ChemPaperTheme.Crimson(), 1.1f);
            dc.DrawText("反例警示态：" + FaultState + "（可在 AI 导学抽屉中一键修正）", 24.0f, 48.0f, w - 48.0f, 16.0f, "Droid Sans Fallback", 11.2f, ChemPaperTheme.Crimson());
        }
    }

    private void ComputeLayout(float w, float h)
    {
        _cardX = 16.0f;
        _cardY = 14.0f;
        _cardW = Math.Clampf(w * 0.22f, 290.0f, 336.0f);
        _cardH = h - 28.0f;
        if (_cardH > 720.0f) { _cardH = 720.0f; }

        _flapX = _cardX + 16.0f;
        _flapY = _cardY + 294.0f;
        _flapW = _cardW - 32.0f;
        _flapH = Math.Clampf(_cardH * 0.22f, 128.0f, 158.0f);
        _chY = _flapY + _flapH + 18.0f;
        _chH = (_cardY + _cardH - 16.0f) - _chY;
        if (_chH < 96.0f) { _chH = 96.0f; }

        _dockW = Math.Clampf(w - _cardW - 60.0f, 470.0f, 600.0f);
        _dockH = 44.0f;
        _dockX = w - _dockW - 22.0f;
        _dockY = h - _dockH - 18.0f;
        _barX = _dockX + 358.0f;
        _barW = _dockW - 380.0f;
    }

    private bool HitRect(float lx, float ly, float x, float y, float w, float h)
    {
        return lx >= x && lx <= x + w && ly >= y && ly <= y + h;
    }

    // Discrete comparison labs use the timeline to switch their actual scenarios.
    public void SeekObservation(float t)
    {
        ReactionProgress = Math.Clampf(t, 0.0f, 1.0f);
        if ((Chapter == 1 && SubMode == 1) || (Chapter == 9 && SubMode == 0))
        {
            ToggleA = ReactionProgress >= 0.5f;
        }
        else if (Chapter == 3 && SubMode == 0)
        {
            ModeTag = (int)Math.Clampf(ReactionProgress * 4.0f, 0.0f, 3.0f);
        }
        else { ParamA = ReactionProgress * 6.0f; }
        SyncChallengeState();
        var cb = OnProgressChanged;
        if (cb != null) { cb(ReactionProgress); }
        InvalidateDraw();
    }

    private void UpdateProgressFromX(float lx)
    {
        float t = Math.Clampf((lx - _barX) / _barW, 0.0f, 1.0f);
        Playing = false;
        SeekObservation(t);
    }

    public override void OnMouseLeftButtonDown(MouseButtonEventArgs e)
    {
        float w = this.ActualWidth;
        float h = this.ActualHeight;
        if (w < 400.0f || h < 260.0f) { return; }
        ComputeLayout(w, h);
        float lx = e.X - this.LayoutX;
        float ly = e.Y - this.LayoutY;

        // 左侧直觉预测 4 项勾选
        int ci = 0;
        while (ci < 4)
        {
            float rowY = _cardY + 132.0f + (float)ci * 33.0f;
            if (HitRect(lx, ly, _cardX + 14.0f, rowY, _cardW - 28.0f, 30.0f))
            {
                PredictChecked[ci] = !PredictChecked[ci];
                SyncChallengeState();
                var pc = OnPredictToggled;
                if (pc != null) { pc(ci); }
                InvalidateDraw();
                e.Handled = true;
                return;
            }
            ci = ci + 1;
        }

        // 掀开解析折页
        if (HitRect(lx, ly, _flapX, _flapY, _flapW, _flapH))
        {
            FlapOpen = !FlapOpen;
            InvalidateDraw();
            e.Handled = true;
            return;
        }

        // 挑战达成印章区 -> 打开变式验收弹窗
        if (ChallengeCompleted && HitRect(lx, ly, _cardX + 16.0f, _chY, _cardW - 32.0f, _chH))
        {
            var tr = OnOpenTransfer;
            if (tr != null) { tr(); }
            e.Handled = true;
            return;
        }

        // 底部悬浮控制栏
        if (HitRect(lx, ly, _dockX, _dockY, _dockW, _dockH))
        {
            if (lx <= _dockX + 150.0f)
            {
                MicroLensOn = !MicroLensOn;
                var mc = OnMicroToggled;
                if (mc != null) { mc(MicroLensOn); }
                InvalidateDraw();
                e.Handled = true;
                return;
            }
            if (lx >= _dockX + 154.0f && lx <= _dockX + 216.0f)
            {
                ResetInteractive();
                var rs = OnResetClicked;
                if (rs != null) { rs(); }
                e.Handled = true;
                return;
            }
            if (lx >= _dockX + 220.0f && lx <= _dockX + 252.0f)
            {
                if (ReactionProgress >= 0.99f) { ReactionProgress = 0.0f; }
                Playing = !Playing;
                InvalidateDraw();
                e.Handled = true;
                return;
            }
            if (lx >= _dockX + 258.0f && lx <= _dockX + 298.0f)
            {
                var sp = OnStepPrev; if (sp != null) { sp(); } e.Handled = true; return;
            }
            if (lx >= _dockX + 302.0f && lx <= _dockX + 344.0f)
            {
                var sn = OnStepNext; if (sn != null) { sn(); } e.Handled = true; return;
            }
            if (lx >= _barX - 6.0f && lx <= _barX + _barW + 6.0f)
            {
                _draggingProgress = true;
                this.CaptureMouse();
                UpdateProgressFromX(lx);
                e.Handled = true;
                return;
            }
            e.Handled = true; return;
        }

        // 精装舞台胶头滴管 & 聚焦圆圈点击
        if (ChemInteractiveBenchRenderer.IsHeroScene(Chapter, SubMode))
        {
            if (HitRect(lx, ly, _dropX, _dropY, _dropW, _dropH))
            {
                ReactionProgress = Math.Clampf(ReactionProgress + 0.12f, 0.0f, 1.0f);
                ParamA = ReactionProgress * 6.0f;
                SyncChallengeState();
                var cb = OnProgressChanged; if (cb != null) { cb(ReactionProgress); }
                InvalidateDraw();
                e.Handled = true;
                return;
            }
            float fdx = lx - _focusCx; float fdy = ly - _focusCy;
            if (fdx * fdx + fdy * fdy <= _focusR * _focusR)
            {
                MicroLensOn = !MicroLensOn;
                var mc = OnMicroToggled; if (mc != null) { mc(MicroLensOn); }
                InvalidateDraw();
                e.Handled = true;
                return;
            }
        }
    }

    public override void OnMouseMove(MouseEventArgs e)
    {
        if (!_draggingProgress) { return; }
        UpdateProgressFromX(e.X - this.LayoutX);
        e.Handled = true;
    }

    public override void OnMouseLeftButtonUp(MouseButtonEventArgs e)
    {
        if (_draggingProgress)
        {
            _draggingProgress = false;
            this.ReleaseMouseCapture();
            e.Handled = true;
        }
    }

    private void DrawLeftCard(DrawingContext dc)
    {
        uint ink = ChemPaperTheme.Ink();
        uint muted = ChemPaperTheme.Muted();
        uint div = ChemPaperTheme.LineDivider();
        float x = _cardX; float y = _cardY; float w = _cardW; float h = _cardH;

        ChemPaperTheme.DrawShadowCard(dc, x, y, w, h, 14.0f, ChemPaperTheme.CardBg(), ChemPaperTheme.CardBorder());
        string t = DisplayTitle();
        float eqSize = t.Length > 26 ? 15.0f : (t.Length > 18 ? 17.5f : 19.5f);
        ChemPaperTheme.DrawTextMid(dc, t, x + 16.0f, y + 18.0f, w - 32.0f, 34.0f, "Droid Sans Fallback", eqSize, ink, HorizontalAlignment.Center);
        ChemPaperTheme.DrawTextMid(dc, DisplaySubtitle(), x + 14.0f, y + 52.0f, w - 28.0f, 20.0f, "Droid Sans Fallback", 10.6f, muted, HorizontalAlignment.Center);
        dc.DrawLine(x + 16.0f, y + 84.0f, x + w - 16.0f, y + 84.0f, div, 1.1f);

        float predY = y + 98.0f;
        float predH = 178.0f;
        dc.FillRoundedRect(x + 16.0f, predY, w - 32.0f, predH, 10.0f, 10.0f, ChemPaperTheme.CardInsetBg());
        dc.StrokeRoundedRect(x + 16.0f, predY, w - 32.0f, predH, 10.0f, 10.0f, div, 1.0f);
        dc.DrawText("直觉预测", x + 30.0f, predY + 11.0f, w - 60.0f, 18.0f, "Droid Sans Fallback", 12.2f, ink);

        int i = 0;
        while (i < 4)
        {
            float ry = predY + 34.0f + (float)i * 33.0f;
            bool chk = PredictChecked[i];
            bool wrongHint = ReactionProgress >= 0.25f && chk && !IsCorrectPrediction(i);
            ChemPaperTheme.DrawCheckbox(dc, x + 30.0f, ry + 5.0f, 17.5f, chk, wrongHint);
            ChemPaperTheme.DrawTextMid(dc, PredictText(i), x + 56.0f, ry, w - 76.0f, 27.0f, "Droid Sans Fallback", 12.0f, wrongHint ? ChemPaperTheme.Amber() : ink, HorizontalAlignment.Left);
            i = i + 1;
        }

        ChemPaperTheme.DrawLiftTheFlap(dc, _flapX, _flapY, _flapW, _flapH, _flapAnim,
            FlapLine1(), FlapLine2(), "核心原理解析与方程", FlapRevealBody());

        dc.FillRoundedRect(x + 16.0f, _chY, w - 32.0f, _chH, 10.0f, 10.0f, ChemPaperTheme.CardInsetBg());
        dc.StrokeRoundedRect(x + 16.0f, _chY, w - 32.0f, _chH, 10.0f, 10.0f, div, 1.0f);
        dc.DrawText("实验挑战", x + 30.0f, _chY + 11.0f, 120.0f, 18.0f, "Droid Sans Fallback", 12.2f, ink);
        string hint = ReactionProgress < 0.25f ? "拖动进度至≥25%" : "勾选正确预测项";
        ChemPaperTheme.DrawCompletedStamp(dc, x + w * 0.52f, _chY + _chH * 0.54f, 0.94f, ChallengeCompleted, hint);
        if (ChallengeCompleted)
        {
            ChemPaperTheme.DrawPlainMid(dc, "实验已完成 · 返回课程快检 →", x + 22.0f, _chY + _chH - 22.0f, w - 44.0f, 18.0f, "Droid Sans Fallback", 10.0f, ChemPaperTheme.TealDark(), HorizontalAlignment.Center);
        }
    }

    private void DrawBottomDock(DrawingContext dc)
    {
        float x = _dockX; float y = _dockY; float w = _dockW; float h = _dockH;
        uint ink = ChemPaperTheme.Ink(); uint muted = ChemPaperTheme.Muted(); uint div = ChemPaperTheme.LineDivider();

        ChemPaperTheme.DrawShadowCard(dc, x, y, w, h, 10.0f, ParseUtil.ParseColor("#F5FCFBF7"), ChemPaperTheme.CardBorder());
        ChemPaperTheme.DrawPlainMid(dc, "微观透视", x + 12.0f, y, 60.0f, h, "Droid Sans Fallback", 12.0f, ink, HorizontalAlignment.Left);
        ChemPaperTheme.DrawPillToggle(dc, x + 76.0f, y + 10.0f, 58.0f, 24.0f, MicroLensOn);
        dc.DrawLine(x + 144.0f, y + 9.0f, x + 144.0f, y + h - 9.0f, div, 1.1f);

        ChemPaperTheme.DrawPlainMid(dc, "重置", x + 154.0f, y, 36.0f, h, "Droid Sans Fallback", 12.0f, ink, HorizontalAlignment.Left);
        dc.DrawPath("M 78 24 A 34 34 0 1 0 82 58 M 62 24 L 82 24 L 82 6", x + 190.0f, y + 14.0f, 16.0f, 16.0f, 0u, ink, 1.45f);
        dc.DrawLine(x + 214.0f, y + 9.0f, x + 214.0f, y + h - 9.0f, div, 1.1f);

        float px = x + 222.0f; float py = y + 9.0f;
        dc.FillRoundedRect(px, py, 26.0f, 26.0f, 6.0f, 6.0f, Playing ? ChemPaperTheme.TealSoft() : ParseUtil.ParseColor("#FFF1ECE2"));
        dc.StrokeRoundedRect(px, py, 26.0f, 26.0f, 6.0f, 6.0f, Playing ? ChemPaperTheme.Teal() : ChemPaperTheme.CardBorder(), 1.0f);
        if (Playing)
        {
            dc.FillRect(px + 8.5f, py + 7.5f, 3.2f, 11.0f, ChemPaperTheme.TealDark());
            dc.FillRect(px + 14.3f, py + 7.5f, 3.2f, 11.0f, ChemPaperTheme.TealDark());
        }
        else { dc.DrawPath("M 26 16 L 82 50 L 26 84 Z", px + 8.0f, py + 6.5f, 11.0f, 13.0f, ChemPaperTheme.InkSoft(), 0u, 0.0f); }

        // 上一 / 下一实验切换
        dc.FillRoundedRect(x + 258.0f, py, 38.0f, 26.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FFF4EFE5"));
        dc.StrokeRoundedRect(x + 258.0f, py, 38.0f, 26.0f, 6.0f, 6.0f, ChemPaperTheme.CardBorder(), 1.0f);
        ChemPaperTheme.DrawPlainMid(dc, "←上", x + 258.0f, py, 38.0f, 26.0f, "Droid Sans Fallback", 10.6f, ink, HorizontalAlignment.Center);

        dc.FillRoundedRect(x + 302.0f, py, 38.0f, 26.0f, 6.0f, 6.0f, ParseUtil.ParseColor("#FFF4EFE5"));
        dc.StrokeRoundedRect(x + 302.0f, py, 38.0f, 26.0f, 6.0f, 6.0f, ChemPaperTheme.CardBorder(), 1.0f);
        ChemPaperTheme.DrawPlainMid(dc, "下→", x + 302.0f, py, 38.0f, 26.0f, "Droid Sans Fallback", 10.6f, ink, HorizontalAlignment.Center);

        dc.DrawLine(x + 348.0f, y + 9.0f, x + 348.0f, y + h - 9.0f, div, 1.1f);

        int pct = (int)(ReactionProgress * 100.0f + 0.5f);
        ChemPaperTheme.DrawPlainMid(dc, "观察进度 " + pct + "%", _barX, y + 3.0f, _barW, 18.0f, "Droid Sans Fallback", 11.0f, ink, HorizontalAlignment.Left);
        float trkY = y + 26.0f;
        dc.FillRoundedRect(_barX, trkY, _barW, 9.0f, 4.5f, 4.5f, ParseUtil.ParseColor("#FFE4DDD0"));
        dc.StrokeRoundedRect(_barX, trkY, _barW, 9.0f, 4.5f, 4.5f, ParseUtil.ParseColor("#FFC8BFB0"), 0.9f);
        float fw = _barW * Math.Clampf(ReactionProgress, 0.0f, 1.0f);
        if (fw > 4.0f) { dc.FillRoundedRect(_barX, trkY, fw, 9.0f, 4.5f, 4.5f, ChemPaperTheme.Teal()); }
        float kx = Math.Clampf(_barX + fw, _barX + 4.0f, _barX + _barW - 4.0f);
        dc.FillEllipse(kx, trkY + 4.5f, 5.5f, 5.5f, muted);
        dc.FillEllipse(kx, trkY + 4.5f, 2.8f, 2.8f, ParseUtil.ParseColor("#FFFFFFFF"));


    }

    public override void OnRender(DrawingContext dc)
    {
        float w = this.ActualWidth;
        float h = this.ActualHeight;
        if (w < 400.0f || h < 260.0f) { return; }
        ComputeLayout(w, h);

        dc.FillRect(0.0f, 0.0f, w, h, ChemPaperTheme.BgCream());

        float stageX = _cardX + _cardW + 12.0f;
        float stageW = w - stageX;

        if (ChemInteractiveBenchRenderer.IsHeroScene(Chapter, SubMode))
        {
            ChemInteractiveBenchRenderer.RenderStage(dc, this, stageX, 0.0f, stageW, h);
        }
        else
        {
            float sx = stageX + 4.0f;
            float sy = 14.0f;
            float sw = stageW - 22.0f;
            float sh = h - 82.0f;
            dc.PushClip(sx, sy, sw, sh);
            dc.PushTransform(sx, sy, 1.0f, 1.0f, 0.0f);
            if (Chapter == 1) { ChemCh1IntroRenderer.Render(dc, this, sw, sh); }
            else if (Chapter == 2) { ChemCh2AirWaterRenderer.Render(dc, this, sw, sh); }
            else if (Chapter == 3) { ChemCh3MicroRenderer.Render(dc, this, sw, sh); }
            else if (Chapter == 4) { ChemCh4ReactionRenderer.Render(dc, this, sw, sh); }
            else if (Chapter == 5) { ChemCh5CarbonRenderer.Render(dc, this, sw, sh); }
            else if (Chapter == 6) { ChemCh6MetalRenderer.Render(dc, this, sw, sh); }
            else if (Chapter == 7) { ChemCh7SolutionRenderer.Render(dc, this, sw, sh); }
            else if (Chapter == 8) { ChemCh8AcidBaseRenderer.Render(dc, this, sw, sh); }
            else { ChemCh9SocietyRenderer.Render(dc, this, sw, sh); }
            dc.PopTransform();
            dc.PopClip();
        }

        // 左侧学习卡与分隔线
        dc.FillRect(0.0f, 0.0f, stageX, h, ChemPaperTheme.BgCream());
        dc.DrawLine(stageX, 0.0f, stageX, h, ParseUtil.ParseColor("#FFDCD4C7"), 1.0f);
        DrawLeftCard(dc);
        DrawBottomDock(dc);
    }
}
