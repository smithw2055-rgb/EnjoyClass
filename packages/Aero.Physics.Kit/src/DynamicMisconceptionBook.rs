module Aero.Physics.Kit;

import Aero.Native;
import Aero.UI;
import RealScript.Math;

// Dynamic priority-sorted Misconception Book entry & scrollable view (Issue #40).
// Replaces the hardcoded 5-slot (BookSlot0..4) ceiling so Studio scales cleanly across all
// 15 Grade-8 Fall tags and future Grade-8 Spring / Grade-9 tags (48 total).
public class MisconceptionBookEntry
{
    public string TagId { get; set; } = "";
    public string TitleCn { get; set; } = "";
    public int ChapterId { get; set; } = 1;
    public string LabId { get; set; } = "";
    public int SubMode { get; set; } = 0;                // Ch2 / Ch4 sub-mode index
    public int FreeBenchLessonIndex { get; set; } = -1;  // >=0 routes to FallLesson + FreeBench
    public string State { get; set; } = "UNSEEN";        // RELAPSED | ACTIVE | VERIFYING | RESOLVED | UNSEEN
    public int TriggerCount { get; set; } = 0;
    public int RelapseCount { get; set; } = 0;
    public string MathLinkId { get; set; } = "";
    public string MathProbeCue { get; set; } = "";

    public int PriorityRank()
    {
        if (State == "RELAPSED") { return 0; }
        if (State == "ACTIVE") { return 1; }
        if (State == "VERIFYING") { return 2; }
        if (State == "RESOLVED") { return 3; }
        return 4;
    }

    public string StateLabelCn()
    {
        if (State == "RELAPSED") { return "复发高优"; }
        if (State == "ACTIVE") { return "待攻克"; }
        if (State == "VERIFYING") { return "待验收"; }
        if (State == "RESOLVED") { return "已消解"; }
        return "待诊断";
    }
}

public class DynamicMisconceptionBook
{
    private MisconceptionBookEntry[] _entries;

    public DynamicMisconceptionBook()
    {
        _entries = new MisconceptionBookEntry[0];
    }

    public void Clear()
    {
        _entries = new MisconceptionBookEntry[0];
    }

    private static MisconceptionBookEntry MakeEntry(
        string tagId,
        string titleCn,
        int chapterId,
        string labId,
        int subMode,
        int freeBenchLesson,
        string mathLinkId,
        string mathCue)
    {
        MisconceptionBookEntry e = new MisconceptionBookEntry();
        e.TagId = tagId;
        e.TitleCn = titleCn;
        e.ChapterId = chapterId;
        e.LabId = labId;
        e.SubMode = subMode;
        e.FreeBenchLessonIndex = freeBenchLesson;
        e.State = "UNSEEN";
        e.MathLinkId = mathLinkId;
        e.MathProbeCue = mathCue;
        return e;
    }

    // Complete 15-tag Grade-8 Fall catalog aligned 1:1 with C++ MisconceptionEngine & CurriculumGraph.
    public static DynamicMisconceptionBook CreateGrade8FallCatalog()
    {
        DynamicMisconceptionBook b = new DynamicMisconceptionBook();
        // Chapter 1: Sound
        b.Upsert(MakeEntry("M_SOUND_PITCH_LOUDNESS", "音调与响度混淆", 1, "ch01_oscilloscope", 2, -1,
            "math_wave_axes", "横轴看周期疏密(频率→音调)，纵轴看最大振幅(响度)。"));
        b.Upsert(MakeEntry("M_SOUND_SPEED_LOUDNESS", "误以为响度越大声速越快", 1, "ch01_echo_vacuum", 0, 0,
            "math_ratio_svt", "用 v = s/t 检查：两列波走过相同距离用时相等，声速只取决于介质与温度。"));
        b.Upsert(MakeEntry("M_SOUND_STOP_VIBRATION", "误以为停振声音立即消失", 1, "ch01_echo_vacuum", 0, 0,
            "", "停振只停止继续发声，已经发出的声波仍在介质中向前传播。"));
        // Chapter 2: Light Phenomena
        b.Upsert(MakeEntry("M_OPT_MIRROR_SIZE", "平面镜离远像变小", 2, "ch02_plane_mirror", 0, -1,
            "math_symmetry_visual_angle", "区分轴对称成像的几何像高(恒等物高)与人眼视角夹角(近大远小)。"));
        b.Upsert(MakeEntry("M_OPT_REFLECT_ANGLE", "把光线与镜面夹角当入射角", 2, "ch02_reflection_protractor", 1, -1,
            "math_complementary_angle", "法线垂直镜面，入射角与光线-镜面夹角互余(之和 90°)。"));
        b.Upsert(MakeEntry("M_OPT_SHADOW_IMAGE", "混淆小孔成像与影子成因", 2, "ch02_pinhole_shadow", 2, -1,
            "math_similar_triangle", "小孔成像是直线选束形成的倒立实像(与孔形无关)，影子是挡光暗区。"));
        b.Upsert(MakeEntry("M_OPT_COLOR_DISPERSION", "单色光下物体颜色判断错", 2, "ch02_dispersion_color", 0, 4,
            "math_rgb_set_filter", "不透明物体只反射匹配色光；红裙在纯蓝光下反射交集为空呈黑色。"));
        // Chapter 3: Refraction & Lenses
        b.Upsert(MakeEntry("M_LENS_HALF_BLOCK", "遮挡半块透镜以为像缺一半", 3, "ch03_convex_lens", 0, -1,
            "math_ray_bundle", "物点发出的无数光线构成光束，遮挡半镜只减少进光量(变暗)，像仍完整。"));
        b.Upsert(MakeEntry("M_LENS_VIRTUAL_UNSEEN", "焦距内反复移动光屏找虚像", 3, "ch03_convex_lens", 0, -1,
            "math_interval_reverse_ray", "u < f 时折射光线发散，光屏接不到实像，须透过透镜看反向延长线虚像。"));
        b.Upsert(MakeEntry("M_OPT_REFRACT_ALWAYS_NORMAL", "误以为折射总向法线靠拢", 3, "ch03_refraction", 0, 8,
            "math_angle_inequality", "光路可逆：无论光从哪侧射入，空气中的角度总是大于水或玻璃中的角度。"));
        // Chapter 4: Phase Changes
        b.Upsert(MakeEntry("M_PHASE_TEMP_RISE", "误以为晶体吸热温度必升高", 4, "ch04_crystal_melt", 0, -1,
            "math_piecewise_plateau", "T-t 分段函数水平平台段表示持续吸热拆散晶格而温度锁在熔点不变。"));
        b.Upsert(MakeEntry("M_PHASE_BOIL_AT_100", "误以为到 100°C 就必然沸腾", 4, "ch04_double_cup", 1, -1,
            "math_temp_diff_zero", "判断温差 ΔT = T外 - T内 = 0，套杯同温净热流归零故无法沸腾。"));
        b.Upsert(MakeEntry("M_PHASE_WHITE_GAS", "误把可见白气当成水蒸气", 4, "ch04_white_gas", 2, -1,
            "", "水蒸气无色透明看不见，白气是水蒸气遇冷放热液化成的小水滴。"));
        // Chapter 5: Motion of Objects
        b.Upsert(MakeEntry("M_MOTION_GRAPH_CONFUSE", "混淆 s-t 与 v-t 水平线含义", 5, "ch05_dual_graph", 0, -1,
            "math_coord_slope", "先读纵轴(s 或 v)再判斜率：s-t 水平线为静止，v-t 非零水平线为匀速。"));
        b.Upsert(MakeEntry("M_MOTION_AVG_SPEED", "把平均速度当速度算术平均", 5, "ch05_avg_speed_race", 0, 19,
            "math_weighted_ratio", "两段路程相等但用时不等时，必须用总路程除以含停留的总时间。"));
        return b;
    }

    // Complete 18-tag Grade-8 Spring catalog (SuKe 2025 Chapters 6-10) aligned 1:1 with C++ MisconceptionEngine.
    public static DynamicMisconceptionBook CreateGrade8SpringCatalog()
    {
        DynamicMisconceptionBook b = new DynamicMisconceptionBook();
        b.Upsert(MakeEntry("M_PROP_MASS_INVARIANT", "误以为质量随形状状态位置改变", 6, "ch06_balance_measure", 0, -1,
            "math_mass_unit_scale", "1 kg = 1000 g；捏扁、化水或移到月球不改变质量，重力会变。"));
        b.Upsert(MakeEntry("M_PROP_DENSITY_FORMULA", "误以为切半后密度跟着减半", 6, "ch06_density_cut", 1, -1,
            "math_linear_slope_density", "同一物质 m-V 图过原点，切半时 m 与 V 同减半，斜率 ρ 不变。"));
        b.Upsert(MakeEntry("M_PROP_DENSITY_ERROR", "颠倒顺序测密度判错误差方向", 6, "ch06_density_error", 2, -1,
            "math_fraction_error_dir", "先排后称挂水膜使分子 m 偏大 → ρ 偏大；粘气泡使分母 V 偏大 → ρ 偏小。"));
        b.Upsert(MakeEntry("M_FORCE_GRAVITY_PERP", "把重力方向画成垂直斜面向下", 7, "ch07_gravity_slope", 1, -1,
            "math_vector_angle_decomp", "重力始终竖直向下（铅垂线方向），与斜面法向夹角等于斜面倾角 θ。"));
        b.Upsert(MakeEntry("M_FORCE_FRIC_RESIST", "误以为摩擦力总是阻力", 7, "ch07_friction_bench", 2, -1,
            "math_piecewise_friction", "人蹬地起步时鞋底向后趋势，静摩擦力向前充当动力。"));
        b.Upsert(MakeEntry("M_FORCE_FRIC_SPEED", "误以为拉得越快滑动摩擦力越大", 7, "ch07_friction_bench", 2, -1,
            "math_piecewise_friction", "滑动摩擦锁定 f = μN，加速时多余拉力用于产生加速度。"));
        b.Upsert(MakeEntry("M_FORCE_BALANCE_PAIR", "混淆平衡力与相互作用力", 8, "ch08_balance_pair", 0, -1,
            "math_net_force_zero", "平衡力作用在同一物体；相互作用力异体且撤桌时同步消失。"));
        b.Upsert(MakeEntry("M_MOTION_FORCE_KEEP", "亚里士多德迷思：有力才运动", 8, "ch08_galileo_track", 1, -1,
            "math_limit_extrapolation", "μ→0 减速度趋于 0，无外力时保持匀速直线运动。"));
        b.Upsert(MakeEntry("M_MOTION_INERTIA_FORCE", "把惯性当力或认为速度大惯性大", 8, "ch08_inertia_brake", 2, -1,
            "math_accel_inverse_mass", "惯性是属性非力，同制动力下 |a|=F/m 只看质量不看初速度。"));
        b.Upsert(MakeEntry("M_PRES_FORCE_EQUALS_G", "误以为压力大小恒等于重力", 9, "ch09_solid_pressure", 0, -1,
            "math_pressure_ratio", "斜面压力 F = G cosθ，手按压力 F = G + F外，压墙与重力无关。"));
        b.Upsert(MakeEntry("M_PRES_SHAPE_WEIGHT", "误以为容器装水越多底部压强越大", 9, "ch09_liquid_vessels", 1, -1,
            "math_hydrostatic_linear", "p = ρgh 只取决于密度和竖直深度，与容器形状及总水重无关。"));
        b.Upsert(MakeEntry("M_PRES_ATMOS_SUCK", "误以为吸管/吸盘靠“吸力”拉住", 9, "ch09_atmos_pressure", 2, -1,
            "math_pressure_diff_balance", "只有 p外 > p内 时外界大气压才把液柱或吸盘压上去/压紧。"));
        b.Upsert(MakeEntry("M_BUOY_DEPTH_INCREASE", "误以为浸没越深浮力越大", 9, "ch09_buoyancy_depth", 3, -1,
            "math_buoyancy_piecewise", "完全浸没后 V排 不变，上下表面压强差恒定，F浮-h 曲线走平。"));
        b.Upsert(MakeEntry("M_BUOY_FLOAT_BIGGER", "误以为漂浮物体浮力一定大于沉底", 9, "ch09_float_boat", 4, -1,
            "math_equivalent_volume", "比较浮力大小看 ρ液 与 V排，不看浮沉状态。"));
        b.Upsert(MakeEntry("M_BUOY_STONE_BOAT", "误以为船上石头扔入水池水面不变", 9, "ch09_float_boat", 4, -1,
            "math_equivalent_volume", "船载按等重排液 m/ρ液，沉底按体积排液 m/ρ石，水面下降。"));
        b.Upsert(MakeEntry("M_ATOM_DUST_MOLECULE", "把阳光下灰尘飞舞当分子运动", 10, "ch10_molecule_zoom", 0, -1,
            "math_scientific_notation", "灰尘(~10^-5 m)比水分子(~10^-10 m)大十万倍，关气流即沉降。"));
        b.Upsert(MakeEntry("M_ATOM_FRIC_CREATE", "误以为摩擦起电创造了新电荷", 10, "ch10_electrostatic", 1, -1,
            "math_charge_conservation", "摩擦只发生电子转移，总质子与总电子数严格守恒。"));
        b.Upsert(MakeEntry("M_ATOM_ATTRACT_OPPOSITE", "误以为两物体相吸一定带异种电荷", 10, "ch10_electrostatic", 1, -1,
            "math_charge_conservation", "带电体能吸引中性轻小物体（静电感应近端聚异种电荷）。"));
        return b;
    }

    public void Upsert(MisconceptionBookEntry entry)
    {
        if (entry == null || entry.TagId == "") { return; }
        int i = 0;
        while (i < _entries.Length)
        {
            if (_entries[i].TagId == entry.TagId)
            {
                _entries[i] = entry;
                return;
            }
            i = i + 1;
        }
        _entries.Push(entry);
    }

    public MisconceptionBookEntry Find(string tagId)
    {
        int i = 0;
        while (i < _entries.Length)
        {
            if (_entries[i].TagId == tagId) { return _entries[i]; }
            i = i + 1;
        }
        return null;
    }

    public void UpdateStatus(string tagId, string state, int triggerCount, int relapseCount)
    {
        MisconceptionBookEntry e = Find(tagId);
        if (e == null) { return; }
        e.State = state;
        e.TriggerCount = triggerCount;
        e.RelapseCount = relapseCount;
    }

    public int Count()
    {
        return _entries.Length;
    }

    public MisconceptionBookEntry[] SortedEntries()
    {
        MisconceptionBookEntry[] copy = new MisconceptionBookEntry[0];
        int i = 0;
        while (i < _entries.Length)
        {
            copy.Push(_entries[i]);
            i = i + 1;
        }

        int a = 0;
        while (a < copy.Length)
        {
            int b = a + 1;
            while (b < copy.Length)
            {
                int ra = copy[a].PriorityRank();
                int rb = copy[b].PriorityRank();
                bool swap = (rb < ra)
                    || (rb == ra && copy[b].RelapseCount > copy[a].RelapseCount)
                    || (rb == ra && copy[b].RelapseCount == copy[a].RelapseCount && copy[b].ChapterId < copy[a].ChapterId);
                if (swap)
                {
                    MisconceptionBookEntry tmp = copy[a];
                    copy[a] = copy[b];
                    copy[b] = tmp;
                }
                b = b + 1;
            }
            a = a + 1;
        }
        return copy;
    }

    // filterMode: 0=All, 1=Open(RELAPSED/ACTIVE/VERIFYING), 2=Resolved
    public MisconceptionBookEntry[] FilteredSortedEntries(int filterMode)
    {
        MisconceptionBookEntry[] all = SortedEntries();
        if (filterMode == 0) { return all; }
        MisconceptionBookEntry[] filtered = new MisconceptionBookEntry[0];
        int i = 0;
        while (i < all.Length)
        {
            string s = all[i].State;
            bool match = false;
            if (filterMode == 1)
            {
                match = (s == "RELAPSED" || s == "ACTIVE" || s == "VERIFYING");
            }
            else if (filterMode == 2)
            {
                match = (s == "RESOLVED");
            }
            if (match) { filtered.Push(all[i]); }
            i = i + 1;
        }
        return filtered;
    }

    public string CountsSummaryText()
    {
        int relapsed = 0;
        int active = 0;
        int verifying = 0;
        int resolved = 0;
        int i = 0;
        while (i < _entries.Length)
        {
            string s = _entries[i].State;
            if (s == "RELAPSED") { relapsed = relapsed + 1; }
            else if (s == "ACTIVE") { active = active + 1; }
            else if (s == "VERIFYING") { verifying = verifying + 1; }
            else if (s == "RESOLVED") { resolved = resolved + 1; }
            i = i + 1;
        }
        return "复发 " + ("" + relapsed) + " | 待攻克 " + ("" + active)
            + " | 待验收 " + ("" + verifying) + " | 已消解 " + ("" + resolved)
            + " | 共 " + ("" + _entries.Length) + " 项";
    }
}

// Scrollable multi-column Misconception Book grid rendered on CustomDrawElement.
// Supports arbitrary tag counts (15 Grade-8 Fall -> 48 full middle school), drag/scrollbar scrolling,
// priority color coding, and direct click-to-launch into exact chapter / sub-mode / FreeBench labs.
public class MisconceptionBookCanvas : CustomDrawElement
{
    public Action<MisconceptionBookEntry> OnEntryClicked;

    private MisconceptionBookEntry[] _entries;
    private float _scrollY = 0.0f;
    private bool _draggingThumb = false;
    private bool _draggingContent = false;
    private float _dragStartY = 0.0f;
    private float _dragStartScroll = 0.0f;
    private bool _movedEnough = false;
    private int _pressedIndex = -1;

    private uint _colBg = 0u;
    private uint _colCard = 0u;
    private uint _colTrack = 0u;
    private uint _colThumb = 0u;
    private uint _colInk = 0u;
    private uint _colMuted = 0u;
    private uint _colBtnFill = 0u;
    private uint _colBtnStroke = 0u;
    private uint _colRelapsed = 0u;
    private uint _colActive = 0u;
    private uint _colVerifying = 0u;
    private uint _colResolved = 0u;
    private uint _colUnseen = 0u;

    public MisconceptionBookCanvas() : base()
    {
        this.Focusable = true;
        _entries = new MisconceptionBookEntry[0];
        _colBg = ParseUtil.ParseColor("#FFF6F2E9");
        _colCard = ParseUtil.ParseColor("#FFFEFDFB");
        _colTrack = ParseUtil.ParseColor("#FFEAE3D5");
        _colThumb = ParseUtil.ParseColor("#FFB7B0A4");
        _colInk = ParseUtil.ParseColor("#FF1F252B");
        _colMuted = ParseUtil.ParseColor("#FF5C6670");
        _colBtnFill = ParseUtil.ParseColor("#FFE2F4F7");
        _colBtnStroke = ParseUtil.ParseColor("#FF157A8E");
        _colRelapsed = ParseUtil.ParseColor("#FFB63B32");
        _colActive = ParseUtil.ParseColor("#FFD47E1E");
        _colVerifying = ParseUtil.ParseColor("#FF1D9CB5");
        _colResolved = ParseUtil.ParseColor("#FF1EA872");
        _colUnseen = ParseUtil.ParseColor("#FF4A5560");
    }

    public override string GetTypeName()
    {
        return "MisconceptionBookCanvas";
    }

    public void SetEntries(MisconceptionBookEntry[] entries)
    {
        _entries = entries != null ? entries : new MisconceptionBookEntry[0];
        ClampScroll();
        InvalidateDraw();
    }

    public void ScrollBy(float deltaY)
    {
        _scrollY = _scrollY + deltaY;
        ClampScroll();
        InvalidateDraw();
    }

    public void ScrollToTop()
    {
        _scrollY = 0.0f;
        InvalidateDraw();
    }

    private float ViewportW()
    {
        return this.ActualWidth > 260.0f ? this.ActualWidth : 1200.0f;
    }

    private float ViewportH()
    {
        return this.ActualHeight > 160.0f ? this.ActualHeight : 460.0f;
    }

    private int ColumnCount(float w)
    {
        return w >= 920.0f ? 3 : 2;
    }

    private float CardHeight()
    {
        return 142.0f;
    }

    private float ContentHeight(float w)
    {
        int cols = ColumnCount(w);
        int count = _entries.Length;
        if (count <= 0) { return 120.0f; }
        int rows = (count + cols - 1) / cols;
        return 12.0f + (float)rows * (CardHeight() + 10.0f) + 8.0f;
    }

    private float MaxScroll(float w, float h)
    {
        float extra = ContentHeight(w) - h;
        return extra > 0.0f ? extra : 0.0f;
    }

    private void ClampScroll()
    {
        float maxS = MaxScroll(ViewportW(), ViewportH());
        _scrollY = Math.Clampf(_scrollY, 0.0f, maxS);
    }

    private int HitTestCard(float localX, float localY)
    {
        float w = ViewportW();
        float scrollBarW = 16.0f;
        float contentW = w - scrollBarW - 12.0f;
        if (localX < 8.0f || localX > contentW + 8.0f) { return -1; }
        int cols = ColumnCount(w);
        float gap = 10.0f;
        float cardW = (contentW - gap * (float)(cols - 1)) / (float)cols;
        float cardH = CardHeight();

        int i = 0;
        while (i < _entries.Length)
        {
            int row = i / cols;
            int col = i - row * cols;
            float cx = 8.0f + (float)col * (cardW + gap);
            float cy = 10.0f + (float)row * (cardH + gap) - _scrollY;
            if (localX >= cx && localX <= cx + cardW && localY >= cy && localY <= cy + cardH)
            {
                return i;
            }
            i = i + 1;
        }
        return -1;
    }

    public override void OnMouseLeftButtonDown(MouseButtonEventArgs e)
    {
        this.Focus();
        float lx = e.X - this.LayoutX;
        float ly = e.Y - this.LayoutY;
        float w = ViewportW();
        float h = ViewportH();
        float maxS = MaxScroll(w, h);

        _movedEnough = false;
        _dragStartY = ly;
        _dragStartScroll = _scrollY;

        if (maxS > 0.0f && lx >= w - 22.0f)
        {
            _draggingThumb = true;
            this.CaptureMouse();
            float frac = Math.Clampf((ly - 12.0f) / (h - 24.0f), 0.0f, 1.0f);
            _scrollY = frac * maxS;
            InvalidateDraw();
            e.Handled = true;
            return;
        }

        _pressedIndex = HitTestCard(lx, ly);
        _draggingContent = true;
        this.CaptureMouse();
        e.Handled = true;
    }

    public override void OnMouseMove(MouseEventArgs e)
    {
        float ly = e.Y - this.LayoutY;
        float w = ViewportW();
        float h = ViewportH();
        float maxS = MaxScroll(w, h);

        if (_draggingThumb)
        {
            float frac = Math.Clampf((ly - 12.0f) / (h - 24.0f), 0.0f, 1.0f);
            _scrollY = frac * maxS;
            InvalidateDraw();
            e.Handled = true;
            return;
        }
        if (_draggingContent)
        {
            float dy = ly - _dragStartY;
            if (Math.Absf(dy) > 6.0f) { _movedEnough = true; }
            if (_movedEnough && maxS > 0.0f)
            {
                _scrollY = Math.Clampf(_dragStartScroll - dy, 0.0f, maxS);
                InvalidateDraw();
            }
            e.Handled = true;
        }
    }

    public override void OnMouseLeftButtonUp(MouseButtonEventArgs e)
    {
        float lx = e.X - this.LayoutX;
        float ly = e.Y - this.LayoutY;
        bool wasClick = _draggingContent && !_movedEnough;
        int releasedIdx = wasClick ? HitTestCard(lx, ly) : -1;

        _draggingThumb = false;
        _draggingContent = false;
        this.ReleaseMouseCapture();

        if (wasClick && releasedIdx >= 0 && releasedIdx == _pressedIndex && releasedIdx < _entries.Length)
        {
            var cb = this.OnEntryClicked;
            if (cb != null) { cb(_entries[releasedIdx]); }
        }
        _pressedIndex = -1;
        e.Handled = true;
    }

    private uint StateAccentColor(string state)
    {
        if (state == "RELAPSED") { return _colRelapsed; }
        if (state == "ACTIVE") { return _colActive; }
        if (state == "VERIFYING") { return _colVerifying; }
        if (state == "RESOLVED") { return _colResolved; }
        return _colUnseen;
    }

    public override void OnRender(DrawingContext dc)
    {
        float w = ViewportW();
        float h = ViewportH();
        ClampScroll();

        dc.FillRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, _colBg);
        dc.StrokeRoundedRect(0.0f, 0.0f, w, h, 8.0f, 8.0f, ParseUtil.ParseColor("#FFD8D1C4"), 1.0f);

        if (_entries.Length == 0)
        {
            dc.DrawText("当前筛选条件下暂无迷思卡片，可切换「全部」查看完整诊断档案。", 24.0f, 36.0f, w - 48.0f, 24.0f, "Droid Sans Fallback", 13.5f, _colMuted);
            return;
        }

        float scrollBarW = 16.0f;
        float contentW = w - scrollBarW - 12.0f;
        int cols = ColumnCount(w);
        float gap = 10.0f;
        float cardW = (contentW - gap * (float)(cols - 1)) / (float)cols;
        float cardH = CardHeight();

        int i = 0;
        while (i < _entries.Length)
        {
            int row = i / cols;
            int col = i - row * cols;
            float cx = 8.0f + (float)col * (cardW + gap);
            float cy = 10.0f + (float)row * (cardH + gap) - _scrollY;

            if (cy + cardH >= 0.0f && cy <= h)
            {
                MisconceptionBookEntry item = _entries[i];
                uint accent = StateAccentColor(item.State);
                float strokeW = (item.State == "RELAPSED" || item.State == "ACTIVE") ? 1.8f : 1.0f;

                dc.FillRoundedRect(cx, cy, cardW, cardH, 9.0f, 9.0f, _colCard);
                dc.StrokeRoundedRect(cx, cy, cardW, cardH, 9.0f, 9.0f, accent, strokeW);

                // Priority rank + Chapter + Chinese Title
                string header = "#" + ("" + (i + 1)) + " 第" + ("" + item.ChapterId) + "章 · " + item.TitleCn;
                dc.DrawText(header, cx + 12.0f, cy + 10.0f, cardW - 96.0f, 20.0f, "Droid Sans Fallback", 13.0f, accent);

                // Status pill on top right
                float pillW = 74.0f;
                dc.FillRoundedRect(cx + cardW - pillW - 10.0f, cy + 8.0f, pillW, 20.0f, 5.0f, 5.0f, ParseUtil.ParseColor("#FFF4EFE5"));
                dc.StrokeRoundedRect(cx + cardW - pillW - 10.0f, cy + 8.0f, pillW, 20.0f, 5.0f, 5.0f, accent, 1.0f);
                dc.DrawText(item.StateLabelCn(), cx + cardW - pillW - 2.0f, cy + 11.0f, pillW - 8.0f, 16.0f, "Droid Sans Fallback", 10.5f, accent);

                // Counters (hide raw internal M_* tag ID from student view)
                string meta = "触发 " + ("" + item.TriggerCount) + " 次 · 复发 " + ("" + item.RelapseCount) + " 次";
                dc.DrawText(meta, cx + 12.0f, cy + 34.0f, cardW - 24.0f, 17.0f, "Droid Sans Fallback", 10.5f, _colMuted);

                // Math / physics probe cue (split safely on Chinese punctuation so UTF-8 never breaks and cards never clip)
                string cuePrefix = item.MathLinkId != "" ? "前置：" : "要点：";
                string fullCue = cuePrefix + item.MathProbeCue;
                string[] parts = fullCue.Split("；");
                if (parts.Length >= 2)
                {
                    dc.DrawText(parts[0] + "；", cx + 12.0f, cy + 56.0f, cardW - 24.0f, 19.0f, "Droid Sans Fallback", 11.0f, _colMuted);
                    dc.DrawText(parts[1], cx + 12.0f, cy + 75.0f, cardW - 24.0f, 19.0f, "Droid Sans Fallback", 11.0f, _colMuted);
                }
                else
                {
                    string[] sub = fullCue.Split("，");
                    if (sub.Length >= 2)
                    {
                        dc.DrawText(sub[0] + "，", cx + 12.0f, cy + 56.0f, cardW - 24.0f, 19.0f, "Droid Sans Fallback", 11.0f, _colMuted);
                        dc.DrawText(sub[1], cx + 12.0f, cy + 75.0f, cardW - 24.0f, 19.0f, "Droid Sans Fallback", 11.0f, _colMuted);
                    }
                    else
                    {
                        dc.DrawText(fullCue, cx + 12.0f, cy + 56.0f, cardW - 24.0f, 40.0f, "Droid Sans Fallback", 11.0f, _colMuted);
                    }
                }

                // Action button strip at card bottom
                float btnY = cy + cardH - 34.0f;
                dc.FillRoundedRect(cx + 12.0f, btnY, cardW - 24.0f, 24.0f, 5.0f, 5.0f, _colBtnFill);
                dc.StrokeRoundedRect(cx + 12.0f, btnY, cardW - 24.0f, 24.0f, 5.0f, 5.0f, _colBtnStroke, 1.0f);
                string actionTxt = item.FreeBenchLessonIndex >= 0
                    ? ("直达第" + ("" + item.ChapterId) + "章拓展实验台 →")
                    : ("直达第" + ("" + item.ChapterId) + "章反证实验台 →");
                dc.DrawText(actionTxt, cx + 20.0f, btnY + 4.0f, cardW - 40.0f, 17.0f, "Droid Sans Fallback", 11.0f, _colBtnStroke);
            }
            i = i + 1;
        }

        // Right scrollbar track & thumb
        float trackX = w - scrollBarW + 2.0f;
        float trackY = 8.0f;
        float trackH = h - 16.0f;
        dc.FillRoundedRect(trackX, trackY, 10.0f, trackH, 5.0f, 5.0f, _colTrack);

        float contentH = ContentHeight(w);
        float maxS = MaxScroll(w, h);
        if (maxS > 0.0f && contentH > 0.0f)
        {
            float thumbH = Math.Clampf((h / contentH) * trackH, 34.0f, trackH);
            float thumbY = trackY + (_scrollY / maxS) * (trackH - thumbH);
            dc.FillRoundedRect(trackX + 1.0f, thumbY, 8.0f, thumbH, 4.0f, 4.0f, _colThumb);
        }
        else
        {
            dc.FillRoundedRect(trackX + 1.0f, trackY + 2.0f, 8.0f, trackH - 4.0f, 4.0f, 4.0f, ParseUtil.ParseColor("#FFD6CEC0"));
        }
    }
}
