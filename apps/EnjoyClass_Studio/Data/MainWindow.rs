// @aero-asset guid=e11064af-63a2-5b2b-bc16-b60c75101ec5
module EnjoyClass.Studio;

import Aero.Native;
import Aero.UI;
import Aero.UI.Motion;
import Aero.Physics.Kit;

// ============================================================================
// Unified Studio MainWindow Shell (thin host wiring Kit & Studio controllers)
// ============================================================================
[Observable]
public partial class MainWindow : Window
{
    public string TelemetryReadout { get; set; } = "苏科版八上 · 5 章总览";
    public string OverallMasteryText { get; set; } = "已掌握：0 / 5 章";
    public string MapStatusCh1 { get; set; } = "待预测 · 1/4";
    public string MapStatusCh2 { get; set; } = "待预测 · 1/4";
    public string MapStatusCh3 { get; set; } = "待预测 · 1/4";
    public string MapStatusCh4 { get; set; } = "待预测 · 1/4";
    public string MapStatusCh5 { get; set; } = "待预测 · 1/4";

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
    public string MisconceptionBadge { get; set; } = "s-t 与 v-t · 待预测";
    public string RouteBadgeText { get; set; } = "本地快轨";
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
    public string Ch1PlayLabel { get; set; } = "捏住停振";
    public string Ch1AudioLabel { get; set; } = "发声试听";
    public string Ch1MicLabel { get; set; } = "采集人声";
    public string Ch1CompareLabel { get; set; } = "仿真双轨";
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
    public string Ch4PlayLabel { get; set; } = "自动加热";
    public string Ch5PlayLabel { get; set; } = "播放";
    public string Ch5AccelLabel { get; set; } = "● 加速";
    public string Ch5UniformLabel { get; set; } = "匀速";
    public string Ch5StationaryLabel { get; set; } = "静止";
    public string Ch5StopLabel { get; set; } = "走停";
    public string Ch5DragLabel { get; set; } = "拖拽";
    public string DockPrimaryLabel { get; set; } = "抽气/泄压";
    public string DockSecondaryLabel { get; set; } = "切换模式";

    // Optional legacy canvas references (null in unified rig layout; kept for controller compatibility)
    public StudioSoundSourceCanvas SourceCanvas = null;
    public MotionView SourceDevice = null;
    public StudioOpticalBenchCanvas BenchCanvas = null;
    public StudioScreenPreviewCanvas ScreenPreview = null;
    public MotionView BenchDevice = null;
    public MotionView ThermalDevice = null;
    public InteractiveChartElement ChartTT = null;
    public StudioMotionTrackCanvas TrackCanvas = null;
    public MotionView TrackDevice = null;
    public InteractiveChartElement ChartST = null;
    public InteractiveChartElement ChartVT = null;
    public InquiryStageStepperElement StageStepper = null;
    public StudioLightPhenomenaCanvas AltLightCanvas { get { return LightCanvas; } }
    public StudioThermalPhaseCanvas AltThermalCanvas { get { return ThermalCanvas; } }

    // Synchronized lesson & extra bench labels
    public string SolutionLabel { get; set; } = "";
    public string ExtraPredA { get; set; } = "";
    public string ExtraPredB { get; set; } = "";
    public string SectionLabel0 { get; set; } = "";
    public string SectionLabel1 { get; set; } = "";
    public string SectionLabel2 { get; set; } = "";
    public string SectionLabel3 { get; set; } = "";
    public string SectionLabel4 { get; set; } = "";
    public string BookFilterAllLabel { get; set; } = "全部 15 项";
    public string BookHeadingText { get; set; } = "物理迷思本 · 八上 15 项";
    public string TermSwitchLabel { get; set; } = "八上 | 切八下";
    public string G8BSecLabel0 { get; set; } = "";
    public string G8BSecLabel1 { get; set; } = "";
    public string G8BSecLabel2 { get; set; } = "";
    public string G8BSecLabel3 { get; set; } = "";
    public string G8BSecLabel4 { get; set; } = "";
    public string G8BCaseLabel0 { get; set; } = "";
    public string G8BCaseLabel1 { get; set; } = "";
    public string G8BCaseLabel2 { get; set; } = "";
    public string G8BChoiceLabel0 { get; set; } = "";
    public string G8BChoiceLabel1 { get; set; } = "";
    public string G8BChoiceLabel2 { get; set; } = "";
    public string G8BSolutionLabel { get; set; } = "查看参考思路";
    public string G8BAdvanceLabel { get; set; } = "完成观察并作答";
    public string G8BToggleGLabel { get; set; } = "g = 10.0 N/kg";
    public string CaseLabel0 { get; set; } = "";
    public string CaseLabel1 { get; set; } = "";
    public string CaseLabel2 { get; set; } = "";
    public string ChoiceLabel0 { get; set; } = "";
    public string ChoiceLabel1 { get; set; } = "";
    public string ChoiceLabel2 { get; set; } = "";
    public string StudyLabLabel { get; set; } = "";
    public string StudyAdvanceLabel { get; set; } = "";

    public int TermMode { get; private set; } = 0; // 0=G8A (Ch1-5), 1=G8B (Ch6-10)
    public int ActiveRoute { get; private set; } = 0; // 0=Map, 1..5=Ch1..5, 7=Extra, 8=Lessons, 9=Book, 10=Capstone
    public InquiryLabState StateCh1 { get; private set; }
    public InquiryLabState StateCh2 { get; private set; }
    public InquiryLabState StateCh3 { get; private set; }
    public InquiryLabState StateCh4 { get; private set; }
    public InquiryLabState StateCh5 { get; private set; }

    public StudyStateStore Study { get; private set; }
    public LessonFlowController Lessons { get; private set; }
    public CapstoneBenchController Capstones { get; private set; }
    public InstrumentDockController Instruments { get; private set; }
    public WorkbenchStageController Stage { get; private set; }
    public Ch1SoundController Ch1 { get; private set; }
    public Ch2LightController Ch2 { get; private set; }
    public Ch3OpticsController Ch3 { get; private set; }
    public Ch4ThermalController Ch4 { get; private set; }
    public Ch5MotionController Ch5 { get; private set; }
    public SocraticTutorController Tutor { get; private set; }
    public BookAndMapCoordinator BookMap { get; private set; }
    public G8BWorkbenchController G8B { get; private set; }

    public MainWindow()
    {
        this.InitializeComponent();
        this.DataContext = this;

        StateCh1 = LabPresetsCatalog.CreateCh1State();
        StateCh2 = LabPresetsCatalog.CreateCh2State();
        StateCh3 = LabPresetsCatalog.CreateCh3State();
        StateCh4 = LabPresetsCatalog.CreateCh4State();
        StateCh5 = LabPresetsCatalog.CreateCh5State();

        Study = new StudyStateStore();
        Lessons = new LessonFlowController(this, Study);
        Capstones = new CapstoneBenchController(this, Study);
        Instruments = new InstrumentDockController(this);
        Stage = new WorkbenchStageController(this);
        Ch1 = new Ch1SoundController(this);
        Ch2 = new Ch2LightController(this);
        Ch3 = new Ch3OpticsController(this);
        Ch4 = new Ch4ThermalController(this);
        Ch5 = new Ch5MotionController(this);
        Tutor = new SocraticTutorController(this);
        BookMap = new BookAndMapCoordinator(this, Study);
        G8B = new G8BWorkbenchController(this);

        Instruments.Wire();
        Stage.Wire();
        BindingEngine.AddFrameTickHook((float dt) => { Instruments.PositionDevice(); Stage.StepFrame(dt); });
        Ch5.ConfigureCharts();
        Ch4.ConfigureChart();
        Lessons.Wire();
        Capstones.Wire();
        BookMap.WireNavigationEvents();
        BookMap.WireBookEvents();
        Ch1.Wire();
        Ch2.Wire();
        Ch3.Wire();
        Ch4.Wire();
        Ch5.Wire();
        Tutor.Wire();
        G8B.Wire();

        Ch5.ApplyMode(0);
        Ch4.Sync();
        Ch3.Sync(true);
        Ch2.Sync();
        Ch1.Sync();
        SwitchRoute(0);
    }

    public InquiryLabState ActiveState()
    {
        if (ActiveRoute == 1) { return StateCh1; }
        if (ActiveRoute == 2) { return StateCh2; }
        if (ActiveRoute == 3) { return StateCh3; }
        if (ActiveRoute == 4) { return StateCh4; }
        return StateCh5;
    }

    public string ExportStudyState() { return Study.ExportState(); }

    public void ImportStudyState(string state)
    {
        if (Study.ImportState(state))
        {
            StudySummary();
        }
    }

    public string ExportStudyStateG8B() { return G8B != null ? G8B.Store.ExportState() : ""; }

    public void ImportStudyStateG8B(string state)
    {
        if (G8B != null && G8B.Store.ImportState(state))
        {
            if (TermMode == 1 && PanelG8BMap != null && PanelG8BMap.Visibility == Visibility.Visible)
            {
                G8B.OpenMap();
            }
        }
    }

    public void HideAllPanels()
    {
        if (PanelCourseMap != null) { PanelCourseMap.Visibility = Visibility.Collapsed; }
        if (PanelExtra != null) { PanelExtra.Visibility = Visibility.Collapsed; }
        if (PanelLessons != null) { PanelLessons.Visibility = Visibility.Collapsed; }
        if (PanelCapstone != null) { PanelCapstone.Visibility = Visibility.Collapsed; }
        if (PanelMisconceptionBook != null) { PanelMisconceptionBook.Visibility = Visibility.Collapsed; }
        if (PanelWorkbench != null) { PanelWorkbench.Visibility = Visibility.Collapsed; }
        if (PanelG8BMap != null) { PanelG8BMap.Visibility = Visibility.Collapsed; }
        if (PanelG8BLessons != null) { PanelG8BLessons.Visibility = Visibility.Collapsed; }
        if (PanelG8BCapstone != null) { PanelG8BCapstone.Visibility = Visibility.Collapsed; }
        if (PanelG8BWorkbench != null) { PanelG8BWorkbench.Visibility = Visibility.Collapsed; }
    }

    public void ToggleSemester()
    {
        TermMode = 1 - TermMode;
        if (NavStripG8A != null) { NavStripG8A.Visibility = TermMode == 0 ? Visibility.Visible : Visibility.Collapsed; }
        if (NavStripG8B != null) { NavStripG8B.Visibility = TermMode == 1 ? Visibility.Visible : Visibility.Collapsed; }
        if (BtnBookFilterAll != null) { BookFilterAllLabel = TermMode == 1 ? "全部 18 项" : "全部 15 项"; }
        BookHeadingText = TermMode == 1 ? "物理迷思本 · 八下 18 项" : "物理迷思本 · 八上 15 项";
        TermSwitchLabel = TermMode == 1 ? "八下 | 切八上" : "八上 | 切八下";
        if (TermMode == 1)
        {
            if (Ch1 != null) { Ch1.StopAudioAndMicSilent(); }
            if (G8B != null) { G8B.OpenMap(); }
        }
        else
        {
            if (G8B != null) { G8B.CloseTransferModal(); }
            this.SwitchRoute(0);
        }
    }

    public void StudySummary() { Lessons.StudySummary(); }

    public void OnNativeAudioTelemetry(string payload)
    {
        if (Ch1 != null) { Ch1.OnNativeAudioTelemetry(payload); }
    }

    public void OpenReferenceLab()
    {
        int lab = Study.CurrentLesson.Lab;
        if (lab == 0 || lab >= 100) { return; }
        if (lab >= 40)
        {
            if (lab == 40) { Ch4.Substance = 0; Ch4.TimeSec = 60.0f; Ch4.HeaterOn = true; }
            SwitchRoute(4);
            Ch4.SetSubMode(lab - 40);
        }
        else if (lab >= 20)
        {
            if (lab == 21) { Ch2.MirrorRotDeg = 0.0f; Ch2.ReflectSurfDeg = 70.0f; Ch2.PaperFolded = false; }
            if (lab == 22) { Ch2.ShadowCompare = false; Ch2.PinholeApMm = 2.0f; Ch2.PinholeShape = 0; }
            SwitchRoute(2);
            Ch2.SetSubMode(lab - 20);
        }
        else
        {
            if (lab == 1) { Ch1.Timbre = 0; Ch1.FreqHz = 220.0f; }
            if (lab == 3) { Ch3.FCm = 10.0f; Ch3.UCm = 30.0f; Ch3.ScreenCm = 15.0f; Ch3.BlockUpper = false; }
            SwitchRoute(lab);
            if (lab == 1) { Ch1.SetSubMode(2); }
            if (lab == 5) { Ch5.ApplyMode(4); }
        }
    }

    public void SwitchRoute(int route)
    {
        if (route != 1 && Ch1 != null)
        {
            Ch1.StopAudioAndMicSilent();
        }
        ActiveRoute = route;
        HideAllPanels();
        PanelExtra.Visibility = route == 7 ? Visibility.Visible : Visibility.Collapsed;
        PanelLessons.Visibility = route == 8 ? Visibility.Visible : Visibility.Collapsed;
        PanelCapstone.Visibility = route == 10 ? Visibility.Visible : Visibility.Collapsed;
        Instruments.Channel = 0;
        if (route >= 1 && route <= 5) { LabPart.Source = "lab" + route + ".amob"; }
        Tutor.ReverseErrorMode = false;
        Tutor.CloseTransferModal();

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

        if (route == 7) { TelemetryReadout = "自由实验"; return; }
        if (route == 10) { TelemetryReadout = "八上 · 探究任务"; BindingEngine.Flush(); return; }
        if (route == 8) { TelemetryReadout = "八上   ·   同步课程"; return; }
        if (route == 0)
        {
            Lessons.StudySummary();
            BookMap.RefreshCourseMapSummary();
            TelemetryReadout = "八年级上册 | 全 5 章课程总览";
            BindingEngine.Flush();
            return;
        }
        if (route == 9)
        {
            BookMap.RefreshMisconceptionBookView();
            TelemetryReadout = TermMode == 1 ? "我的物理迷思本 | 八下 18 项优先级排序" : "我的物理迷思本 | 全 5 章优先级排序";
            BindingEngine.Flush();
            return;
        }

        if (route == 1)
        {
            PredictionPromptText = "用力敲音叉变响，波形会怎样？";
            PredOptionALabel = "波峰变密";
            PredOptionBLabel = "波峰变高";
            Ch1.OnRouteEntered();
        }
        else if (route == 2)
        {
            if (Ch2.SubMode == 1)
            {
                PredictionPromptText = "平面镜转 10°，反射光线偏转多少？";
                PredOptionALabel = "偏转 10°";
                PredOptionBLabel = "偏转 20°";
            }
            else if (Ch2.SubMode == 2)
            {
                PredictionPromptText = "圆孔改三角孔，倒立像会变三角吗？";
                PredOptionALabel = "变三角形";
                PredOptionBLabel = "仍是烛焰像";
            }
            else
            {
                PredictionPromptText = "人从镜前 0.8m 退到 2.4m，像高变吗？";
                PredOptionALabel = "会变小";
                PredOptionBLabel = "高度不变";
            }
            Ch2.Sync();
        }
        else if (route == 3)
        {
            PredictionPromptText = "挡住凸透镜上半部，屏上像会怎样？";
            PredOptionALabel = "只剩半截";
            PredOptionBLabel = "完整但变暗";
            Ch3.Sync(false);
        }
        else if (route == 4)
        {
            PredictionPromptText = "冰水混合物加热熔化前，示数怎么变？";
            PredOptionALabel = "持续上升";
            PredOptionBLabel = "保持 0°C";
            Ch4.Sync();
        }
        else if (route == 5)
        {
            PredictionPromptText = "s-t 图是水平线时，小车在做什么？";
            PredOptionALabel = "匀速运动";
            PredOptionBLabel = "静止不动";
            Ch5.SyncAtTime(Ch5.TSec);
        }

        BookMap.SyncSidebarFromActiveState();
        Stage.OnRouteChanged(route);
    }

    public void RefreshAllSnapshots()
    {
        Ch5.RefreshSnapshot();
        Ch4.RefreshSnapshot();
        Ch3.RefreshSnapshot();
        Ch2.RefreshSnapshot();
        Ch1.RefreshSnapshot();
    }

    public void StepGame(float dt)
    {
        if (ActiveRoute == 0 || ActiveRoute == 7 || ActiveRoute == 8 || ActiveRoute == 9 || ActiveRoute == 10) { return; }

        InquiryLabState st = ActiveState();
        if (st.StepStream(dt))
        {
            TutorMessage = st.TutorMessage;
            BindingEngine.Flush();
        }
        if (st.StepHighlight(dt))
        {
            BookMap.ApplyHighlightToCanvases();
        }

        if (ActiveRoute == 5) { Ch5.Step(dt); }
        else if (ActiveRoute == 1) { Ch1.Step(dt, st); }
    }
}

public MainWindow CreateMainWindow()
{
    return new MainWindow();
}
