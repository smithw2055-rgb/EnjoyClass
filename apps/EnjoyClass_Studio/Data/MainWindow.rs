// @aero-asset guid=a2978d7a-d5fd-58e5-9614-1296124d519e
module EnjoyClass.Studio;

import Aero.Native;
import Aero.UI;
import Aero.UI.Motion;
import Aero.Physics.Kit;
import Aero.Chemistry.Kit;
import Aero.Math.Kit;
import RealScript.Math;

// Unified Studio MainWindow shell: coordinates modular Ch1-Ch5 + Ch6-Ch10 lab controllers,
// App Multi-Subject Home (Route 0), SuKe Physics Knowledge Tree (Route 11),
// unified glass top chrome, live physics animations, study/lesson flow & AI Socratic Tutor.
[Observable]
public partial class MainWindow : Window
{
    public string TelemetryReadout { get; set; } = "江苏初中研学 | 物理已学 0 / 43 节";
    public string NavBreadcrumbChapter { get; set; } = "第一章 声现象";
    public string NavBreadcrumbSection { get; set; } = "1.1 声音是什么";
    public string TopProgressPillText { get; set; } = "八上 0/22 节";
    public string OverallMasteryText { get; set; } = "已掌握：0 / 5 章";
    public string MapStatusCh1 { get; set; } = "待预测 · 第 1/4 步";
    public string MapStatusCh2 { get; set; } = "待预测 · 第 1/4 步";
    public string MapStatusCh3 { get; set; } = "待预测 · 第 1/4 步";
    public string MapStatusCh4 { get; set; } = "待预测 · 第 1/4 步";
    public string MapStatusCh5 { get; set; } = "待预测 · 第 1/4 步";

    public string BookCountsSummary { get; set; } = "复发 0 | 待攻克 0 | 待验收 0 | 已掌握 0 / 15";
    public string BookMathGapSummary { get; set; } = "涵盖八上 5 章 15 项高频迷思，点击卡片即可定向反证。";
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
    public string BookFilterAllLabel { get; set; } = "全部 15 项";
    public string BookHeadingText { get; set; } = "物理迷思本 · 八上 15 项";
    public string TermSwitchLabel { get; set; } = "八上 | 切八下";

    // Right AI Socratic Sidebar bindings (G8A)
    public string MisconceptionBadge { get; set; } = "s-t 与 v-t · 待预测";
    public string RouteBadgeText { get; set; } = "本地快轨";
    public string PredictionPromptText { get; set; } = "";
    public string PredOptionALabel { get; set; } = "选项 A";
    public string PredOptionBLabel { get; set; } = "选项 B";
    public string TutorMessage { get; set; } = "先做预测，再动手验证。";
    public string QuickChip0Label { get; set; } = "位置没变";
    public string QuickChip1Label { get; set; } = "速度为 0";
    public string QuickChip2Label { get; set; } = "走停示例";
    public string StudentInputText { get; set; } = "";
    public string PresetActionLabel { get; set; } = "反例实验";
    public string SnapshotPreview { get; set; } = "";

    // Transfer Quiz Modal bindings
    public string TransferModalTitle { get; set; } = "变式迁移验收";
    public string TransferPromptText { get; set; } = "";
    public string TransferOptALabel { get; set; } = "";
    public string TransferOptBLabel { get; set; } = "";
    public string TransferOptCLabel { get; set; } = "";
    public string TransferFeedbackText { get; set; } = "选择一个选项提交验收：答对消解迷思，答错提示关联数学前置。";

    // Lab-specific labels (G8A)
    public string Ch1PlayLabel { get; set; } = "捏住停振";
    public string Ch1AudioLabel { get; set; } = "发声试听";
    public string Ch1MicLabel { get; set; } = "采集人声";
    public string Ch1CompareLabel { get; set; } = "仿真双轨";
    public string Ch1WaveFeatureText { get; set; } = "";
    public string Ch2ActionALabel { get; set; } = "拉远 240 cm";
    public string Ch2ActionBLabel { get; set; } = "拉近 80 cm";
    public string Ch2ActionCLabel { get; set; } = "标尺测高";
    public string Ch2FoldLabel { get; set; } = "折右纸板";
    public string Ch2SummaryTitle { get; set; } = "";
    public string Ch2SummaryDetail { get; set; } = "";
    public string Ch3BlockLabel { get; set; } = "遮挡半镜";
    public string Ch3RayOverlayLabel { get; set; } = "隐藏光路";
    public string Ch3RegimeText { get; set; } = "成像性质：倒立、缩小、实像（照相机原理）";
    public string Ch3DetailText { get; set; } = "";
    public string Ch4ActionALabel { get; set; } = "冰 (0°C)";
    public string Ch4ActionBLabel { get; set; } = "石蜡";
    public string Ch4ActionCLabel { get; set; } = "酒精灯";
    public string Ch4PlayLabel { get; set; } = "自动加热";
    public string Ch5PlayLabel { get; set; } = "播放";
    public string Ch5AccelLabel { get; set; } = "● 加速";
    public string Ch5UniformLabel { get; set; } = "匀速";
    public string Ch5StationaryLabel { get; set; } = "静止";
    public string Ch5StopLabel { get; set; } = "走停";
    public string Ch5DragLabel { get; set; } = "拖拽";
    public string DockPrimaryLabel { get; set; } = "播放";
    public string DockSecondaryLabel { get; set; } = "切换模式";

    // Knowledge Tree bindings (L2)
    public string TreeGroupG8ALabel { get; set; } = "八年级上册 (1-5章)";
    public string TreeGroupG8BLabel { get; set; } = "八年级下册 (6-10章)";
    public string TreeGroupG9ALabel { get; set; } = "九年级上册 (11-14章)";
    public string TreeGroupG9BLabel { get; set; } = "九年级下册 (15-18章)";
    public string TreeChLabel0 { get; set; } = "○ 1. 声现象 (0/4)";
    public string TreeChLabel1 { get; set; } = "○ 2. 光现象 (0/4)";
    public string TreeChLabel2 { get; set; } = "○ 3. 光的折射 透镜 (0/5)";
    public string TreeChLabel3 { get; set; } = "○ 4. 物态变化 (0/5)";
    public string TreeChLabel4 { get; set; } = "○ 5. 物体的运动 (0/4)";
    public string TreeChLabel5 { get; set; } = "○ 6. 物质的物理属性 (0/4)";
    public string TreeChLabel6 { get; set; } = "○ 7. 力 (0/4)";
    public string TreeChLabel7 { get; set; } = "○ 8. 力与运动 (0/3)";
    public string TreeChLabel8 { get; set; } = "○ 9. 压强和浮力 (0/5)";
    public string TreeChLabel9 { get; set; } = "○ 10. 从粒子到宇宙 (0/5)";
    public string TreeChLabel10 { get; set; } = "11. 简单机械和功";
    public string TreeChLabel11 { get; set; } = "12. 机械能和内能";
    public string TreeChLabel12 { get; set; } = "13. 简单电路";
    public string TreeChLabel13 { get; set; } = "14. 欧姆定律";
    public string TreeChLabel14 { get; set; } = "15. 电功和电热";
    public string TreeChLabel15 { get; set; } = "16. 电磁转换";
    public string TreeChLabel16 { get; set; } = "17. 电磁波与现代通信";
    public string TreeChLabel17 { get; set; } = "18. 能源与可持续发展";
    public string TreePlayLabel { get; set; } = "暂停演化";
    public string TreeSpeedLabel { get; set; } = "1.0x";
    public string TreeLaunchLabLabel { get; set; } = "进入互动实验";
    public string TreeLaunchLessonLabel { get; set; } = "进入同步课程";

    // Legacy optional canvas references (null in v2 rigged stage; preserved for controller safety)
    public StudioSoundSourceCanvas SourceCanvas { get; set; } = null;
    public MotionView SourceDevice { get; set; } = null;
    public StudioOpticalBenchCanvas BenchCanvas { get; set; } = null;
    public StudioScreenPreviewCanvas ScreenPreview { get; set; } = null;
    public MotionView BenchDevice { get; set; } = null;
    public MotionView ThermalDevice { get; set; } = null;
    public InteractiveChartElement ChartTT { get; set; } = null;
    public StudioMotionTrackCanvas TrackCanvas { get; set; } = null;
    public MotionView TrackDevice { get; set; } = null;
    public InteractiveChartElement ChartST { get; set; } = null;
    public InteractiveChartElement ChartVT { get; set; } = null;
    public InquiryStageStepperElement StageStepper { get; set; } = null;
    public StudioLightPhenomenaCanvas AltLightCanvas { get; set; } = null;
    public StudioThermalPhaseCanvas AltThermalCanvas { get; set; } = null;

    // Synchronized lesson & FreeBench bindings (G8A + G8B)
    public string SolutionLabel { get; set; } = "思路与随堂答疑";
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
    public string ExtraPredA { get; set; } = "";
    public string ExtraPredB { get; set; } = "";
    public string StudyLabLabel { get; set; } = "进入互动实验 →";
    public string StudyAdvanceLabel { get; set; } = "做迁移题 →";
    public string StudyPitfallText { get; set; } = "";
    public string StudyQaChip0 { get; set; } = "";
    public string StudyQaChip1 { get; set; } = "";
    public string StudyQaChip2 { get; set; } = "";
    public string StudyQaAnswerText { get; set; } = "点击上方任一高频问题芯片，获取本节苏格拉底解析与反证思路。";

    // G8B synchronized lesson & interactive workbench bindings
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
    public string G8BSolutionLabel { get; set; } = "思路与随堂答疑";
    public string G8BAdvanceLabel { get; set; } = "做迁移题 →";
    public string G8BStudyPitfallText { get; set; } = "";
    public string G8BQaChip0 { get; set; } = "";
    public string G8BQaChip1 { get; set; } = "";
    public string G8BQaChip2 { get; set; } = "";
    public string G8BQaAnswerText { get; set; } = "点击上方任一高频问题芯片，获取本节苏格拉底解析与反证思路。";
    public string G8BToggleGLabel { get; set; } = "g = 10.0 N/kg";
    public string G8BToggleALabel { get; set; } = "切换对照条件";
    public string G8BToggleBLabel { get; set; } = "辅助对照切换";
    public string G8BModeCycleLabel { get; set; } = "切换档位/模式";
    public string G8BPredPromptText { get; set; } = "";
    public string G8BPredALabel { get; set; } = "预测 A";
    public string G8BPredBLabel { get; set; } = "预测 B";
    public string G8BChip0Label { get; set; } = "对比关键量";
    public string G8BChip1Label { get; set; } = "控制变量";
    public string G8BChip2Label { get; set; } = "查看误差";
    public string G8BStudentInputText { get; set; } = "";

    // G9A/G9B Chemistry synchronized lesson & workbench bindings
    public string ChemChTabLabel0 { get; set; } = "01  开启化学之门";
    public string ChemChTabLabel1 { get; set; } = "02  空气与水资源";
    public string ChemChTabLabel2 { get; set; } = "03  物质构成的奥秘";
    public string ChemChTabLabel3 { get; set; } = "04  认识化学反应";
    public string ChemChTabLabel4 { get; set; } = "05  奇妙的二氧化碳";
    public string ChemCapstoneBtnLabel { get; set; } = "进阶与跨学科实践 (9项)";
    public string ChemCapHeadingText { get; set; } = "九上化学 · 进阶与实践";
    public string ChemCapLabel0 { get; set; } = "INTRO-C · 新物质判据";
    public string ChemCapLabel1 { get; set; } = "CAP-C01 · 量筒俯仰视误差";
    public string ChemCapLabel2 { get; set; } = "CAP-C02 · 红磷测氧故障案";
    public string ChemCapLabel3 { get; set; } = "CAP-C03 · 蒸发vs电解微账本";
    public string ChemCapLabel4 { get; set; } = "CAP-C04 · 气球守恒与浮力";
    public string ChemCapLabel5 { get; set; } = "CAP-C05 · 稀硫酸钝化哑火";
    public string ChemCapLabel6 { get; set; } = "PRJ-C01 · 制作简易供氧器";
    public string ChemCapLabel7 { get; set; } = "PRJ-C02 · 水质检测与净水器";
    public string ChemCapLabel8 { get; set; } = "PRJ-C03 · 碳中和低碳方案";
    public string ChemSecLabel0 { get; set; } = "";
    public string ChemSecLabel1 { get; set; } = "";
    public string ChemSecLabel2 { get; set; } = "";
    public string ChemSecLabel3 { get; set; } = "";
    public string ChemCaseLabel0 { get; set; } = "";
    public string ChemCaseLabel1 { get; set; } = "";
    public string ChemCaseLabel2 { get; set; } = "";
    public string ChemChoiceLabel0 { get; set; } = "";
    public string ChemChoiceLabel1 { get; set; } = "";
    public string ChemChoiceLabel2 { get; set; } = "";
    public string ChemMicroLensLabel { get; set; } = "微观透视镜";
    public string ChemTermSwitchLabel { get; set; } = "九上 | 切九下";
    public string ChemParamALabel { get; set; } = "参数 A";
    public string ChemParamBLabel { get; set; } = "参数 B";
    public string ChemToggleALabel { get; set; } = "切换主对照";
    public string ChemToggleBLabel { get; set; } = "切换可逆故障";
    public string ChemModeCycleLabel { get; set; } = "切换装置 / 场景";
    public string ChemPredPromptText { get; set; } = "请先锁存课前直觉预测：";
    public string ChemPredALabel { get; set; } = "预测 A";
    public string ChemPredBLabel { get; set; } = "预测 B";

    // G8A/G8B/G9 Math (2024 SuKe + RenJiao NanTong mapping) synchronized lesson & problem-coach bindings
    public string MathEditionHeading { get; set; } = "初中数学 · 2024 苏科版";
    public string MathEditionSwitchLabel { get; set; } = "苏科 | 切人教";
    public string MathTermSwitchLabel { get; set; } = "八上 | 切八下";
    public string MathCapHeadingText { get; set; } = "江苏八上 · 压轴模型与跨学科";
    public string MathChTabLabel0 { get; set; } = "01  三角形";
    public string MathChTabLabel1 { get; set; } = "02  实数的初步认识";
    public string MathChTabLabel2 { get; set; } = "03  勾股定理";
    public string MathChTabLabel3 { get; set; } = "04  平面直角坐标系";
    public string MathChTabLabel4 { get; set; } = "05  一次函数";
    public string MathChTabLabel5 { get; set; } = "11  二次根式";
    public string MathCapstoneBtnLabel { get; set; } = "江苏压轴模型与跨学科 (9项)";
    public string MathCapLabel0 { get; set; } = "MODEL-M01 · 倍长中线/截长补短";
    public string MathCapLabel1 { get; set; } = "MODEL-M02 · 手拉手与一线三垂直";
    public string MathCapLabel2 { get; set; } = "MODEL-M03 · 将军饮马与反射光路";
    public string MathCapLabel3 { get; set; } = "MODEL-M04 · 实数非负性与夹逼";
    public string MathCapLabel4 { get; set; } = "MODEL-M05 · 勾股折叠与声呐测距";
    public string MathCapLabel5 { get; set; } = "MODEL-M06 · 外接矩形割补与K字旋转";
    public string MathCapLabel6 { get; set; } = "MODEL-M07 · 双车分段 s-t 折线图";
    public string MathCapLabel7 { get; set; } = "MODEL-M08 · 两圆一线等腰存在性";
    public string MathCapLabel8 { get; set; } = "PRJ-M01 · 温度计与弹簧一次函数";
    public string MathSecLabel0 { get; set; } = "";
    public string MathSecLabel1 { get; set; } = "";
    public string MathSecLabel2 { get; set; } = "";
    public string MathSecLabel3 { get; set; } = "";
    public string MathSecLabel4 { get; set; } = "";
    public string MathCaseLabel0 { get; set; } = "";
    public string MathCaseLabel1 { get; set; } = "";
    public string MathCaseLabel2 { get; set; } = "";
    public string MathChoiceLabel0 { get; set; } = "";
    public string MathChoiceLabel1 { get; set; } = "";
    public string MathChoiceLabel2 { get; set; } = "";
    public string MathCapQuizLabel0 { get; set; } = "";
    public string MathCapQuizLabel1 { get; set; } = "";
    public string MathCapQuizLabel2 { get; set; } = "";
    public string MathPredPromptText { get; set; } = "先做直觉预判，再分步拆解取证：";
    public string MathPredALabel { get; set; } = "预判 A";
    public string MathPredBLabel { get; set; } = "预判 B";

    // Physics & Chemistry Zhongkao Capstone Masterclass bindings (ZK-P01..P08 & ZK-C01..C08)
    public string SciZkHeadingText { get; set; } = "★ 物理中考核心压轴（8 大专题）";
    public string SciZkSwitchLabel { get; set; } = "当前：物理中考 | 切化学中考";
    public string SciZkLabel0 { get; set; } = "";
    public string SciZkLabel1 { get; set; } = "";
    public string SciZkLabel2 { get; set; } = "";
    public string SciZkLabel3 { get; set; } = "";
    public string SciZkLabel4 { get; set; } = "";
    public string SciZkLabel5 { get; set; } = "";
    public string SciZkLabel6 { get; set; } = "";
    public string SciZkLabel7 { get; set; } = "";
    public string SciZkQuizLabel0 { get; set; } = "";
    public string SciZkQuizLabel1 { get; set; } = "";
    public string SciZkQuizLabel2 { get; set; } = "";
    public string SciZkOpenLabLabel { get; set; } = "进入关联实验台 →";

    public int ActiveRoute { get; set; } = 0; // 0=SubjectHome, 1..5=G8A Labs, 7=Extra, 8=G8ALesson, 9=Book, 10=Capstone, 11=KnowledgeTree, 12=LegacyMap
    public int TermMode { get; set; } = 0;    // 0=G8A Fall, 1=G8B Spring
    public int SubjectMode { get; set; } = 0; // 0=Physics, 1=Chemistry G9A/B, 2=Math G8A

    public InquiryLabState StateCh1 { get; private set; }
    public InquiryLabState StateCh2 { get; private set; }
    public InquiryLabState StateCh3 { get; private set; }
    public InquiryLabState StateCh4 { get; private set; }
    public InquiryLabState StateCh5 { get; private set; }

    public Ch1SoundController Ch1 { get; private set; }
    public Ch2LightController Ch2 { get; private set; }
    public Ch3OpticsController Ch3 { get; private set; }
    public Ch4ThermalController Ch4 { get; private set; }
    public Ch5MotionController Ch5 { get; private set; }
    public WorkbenchStageController Stage { get; private set; }
    public BookAndMapCoordinator BookMap { get; private set; }
    public SocraticTutorController Tutor { get; private set; }
    public StudyStateStore Study { get; private set; }
    public LessonFlowController Lessons { get; private set; }
    public CapstoneBenchController Capstone { get; private set; }
    public InstrumentDockController Instruments { get; private set; }
    public G8BWorkbenchController G8B { get; private set; }
    public ChemG9AWorkbenchController ChemG9A { get; private set; }
    public MathG8AWorkbenchController MathG8A { get; private set; }
    public ScienceZhongkaoController SciZhongkao { get; private set; }
    public KnowledgeTreeController Tree { get; private set; }

    public MainWindow()
    {
        this.InitializeComponent();
        this.DataContext = this;
        AltLightCanvas = LightCanvas;
        AltThermalCanvas = ThermalCanvas;
        InitStates();

        Study = new StudyStateStore();
        Ch1 = new Ch1SoundController(this);
        Ch2 = new Ch2LightController(this);
        Ch3 = new Ch3OpticsController(this);
        Ch4 = new Ch4ThermalController(this);
        Ch5 = new Ch5MotionController(this);
        Stage = new WorkbenchStageController(this);
        BookMap = new BookAndMapCoordinator(this, Study);
        Tutor = new SocraticTutorController(this);
        Lessons = new LessonFlowController(this, Study);
        Capstone = new CapstoneBenchController(this, Study);
        Instruments = new InstrumentDockController(this);
        G8B = new G8BWorkbenchController(this);
        ChemG9A = new ChemG9AWorkbenchController(this);
        MathG8A = new MathG8AWorkbenchController(this);
        SciZhongkao = new ScienceZhongkaoController(this);
        Tree = new KnowledgeTreeController(this);

        Ch5.ConfigureCharts();
        Ch4.ConfigureChart();
        BookMap.WireNavigationEvents();
        BookMap.WireBookEvents();
        Ch1.Wire();
        Ch2.Wire();
        Ch3.Wire();
        Ch4.Wire();
        Ch5.Wire();
        Stage.Wire();
        Tutor.Wire();
        Lessons.Wire();
        Capstone.Wire();
        Instruments.Wire();
        G8B.Wire();
        ChemG9A.Wire();
        MathG8A.Wire();
        SciZhongkao.Wire();
        Tree.Wire();
        WireUnifiedTopChrome();

        Lessons.StudySummary();
        Ch5.ApplyMode(2);
        Ch4.Sync();
        Ch3.Sync(true);
        Ch2.Sync();
        Ch1.Sync();
        SwitchRoute(0);

        BindingEngine.AddFrameTickHook((float dt) => {
            Instruments.PositionDevice();
            if (ActiveRoute >= 1 && ActiveRoute <= 5) { StepGame(dt); }
            if (PanelSubjectHome != null && PanelSubjectHome.Visibility == Visibility.Visible) { Tree.StepAnim(dt); }
            if (PanelKnowledgeTree != null && PanelKnowledgeTree.Visibility == Visibility.Visible) { Tree.StepAnim(dt); }
            if (PanelLessons != null && PanelLessons.Visibility == Visibility.Visible && StudyDiagram != null) { StudyDiagram.StepAnim(dt); }
            if (PanelG8BLessons != null && PanelG8BLessons.Visibility == Visibility.Visible && G8BDiagram != null) { G8BDiagram.StepAnim(dt); }
            if (PanelG8BWorkbench != null && PanelG8BWorkbench.Visibility == Visibility.Visible && G8BCanvas != null) { G8BCanvas.StepAnim(dt); }
            if (PanelChemG9ALessons != null && PanelChemG9ALessons.Visibility == Visibility.Visible && ChemDiagram != null) { ChemDiagram.StepAnim(dt); }
            if (PanelChemG9AWorkbench != null && PanelChemG9AWorkbench.Visibility == Visibility.Visible && ChemCanvas != null) { ChemCanvas.StepAnim(dt); }
            if (PanelMathG8ALessons != null && PanelMathG8ALessons.Visibility == Visibility.Visible && MathLessonStage != null) { MathLessonStage.StepAnim(dt); }
            if (PanelMathG8ACapstone != null && PanelMathG8ACapstone.Visibility == Visibility.Visible && MathCapDiagramStage != null) { MathCapDiagramStage.StepAnim(dt); }
            if (PanelMathG8ACoach != null && PanelMathG8ACoach.Visibility == Visibility.Visible && MathCanvas != null) { MathCanvas.StepAnim(dt); }
            if (PanelScienceZhongkao != null && PanelScienceZhongkao.Visibility == Visibility.Visible && SciZhongkao != null) { SciZhongkao.StepAnim(dt); }
        });
    }

    private void WireUnifiedTopChrome()
    {
        if (BtnTopBackTree != null)
        {
            BtnTopBackTree.Click += (object s, RoutedEventArgs e) => {
                if (SubjectMode == 2 && MathG8A != null) { MathG8A.OpenKnowledgeMap(); }
                else { SwitchRoute(11); }
            };
        }
        if (BtnTopHome != null) { BtnTopHome.Click += (object s, RoutedEventArgs e) => { SwitchRoute(0); }; }
        if (BtnTopBook != null) { BtnTopBook.Click += (object s, RoutedEventArgs e) => { SwitchRoute(9); }; }

        if (BtnLessonCollapseNav != null)
        {
            BtnLessonCollapseNav.Click += (object s, RoutedEventArgs e) => {
                if (LessonSidebarPanel != null)
                {
                    LessonSidebarPanel.Visibility = LessonSidebarPanel.Visibility == Visibility.Visible ? Visibility.Collapsed : Visibility.Visible;
                }
            };
        }
        if (BtnG8BLessonCollapseNav != null)
        {
            BtnG8BLessonCollapseNav.Click += (object s, RoutedEventArgs e) => {
                if (G8BLessonSidebarPanel != null)
                {
                    G8BLessonSidebarPanel.Visibility = G8BLessonSidebarPanel.Visibility == Visibility.Visible ? Visibility.Collapsed : Visibility.Visible;
                }
            };
        }
        if (BtnExtraCollapseNav != null)
        {
            BtnExtraCollapseNav.Click += (object s, RoutedEventArgs e) => {
                if (ExtraOutlinerPanel != null)
                {
                    ExtraOutlinerPanel.Visibility = ExtraOutlinerPanel.Visibility == Visibility.Visible ? Visibility.Collapsed : Visibility.Visible;
                }
            };
        }

        if (BtnModeLesson != null)
        {
            BtnModeLesson.Click += (object s, RoutedEventArgs e) => {
                if (SubjectMode == 2 && MathG8A != null)
                {
                    MathG8A.OpenCurrentLesson();
                }
                else if (SubjectMode == 1 && ChemG9A != null)
                {
                    ChemG9A.OpenCurrentLesson();
                }
                else if (TermMode == 1 && G8B != null)
                {
                    int target = (PanelG8BWorkbench != null && PanelG8BWorkbench.Visibility == Visibility.Visible)
                        ? G8B.LessonSectionForLab(G8B.Chapter, G8B.SubMode)
                        : G8B.Store.Section;
                    G8B.OpenLesson(target);
                }
                else
                {
                    Lessons.OpenLesson(Study.Section);
                }
            };
        }
        if (BtnModeLab != null)
        {
            BtnModeLab.Click += (object s, RoutedEventArgs e) => {
                if (SubjectMode == 2 && MathG8A != null)
                {
                    MathG8A.OpenCurrentCoach();
                }
                else if (SubjectMode == 1 && ChemG9A != null)
                {
                    ChemG9A.OpenCurrentLab();
                }
                else if (TermMode == 1 && G8B != null)
                {
                    G8B.OpenLabForLesson(G8B.Store.Section);
                }
                else
                {
                    Lessons.GoToLessonLab();
                }
            };
        }
    }

    public void SyncUnifiedChrome()
    {
        bool showUnified =
            (PanelLessons != null && PanelLessons.Visibility == Visibility.Visible) ||
            (PanelG8BLessons != null && PanelG8BLessons.Visibility == Visibility.Visible) ||
            (PanelWorkbench != null && PanelWorkbench.Visibility == Visibility.Visible) ||
            (PanelExtra != null && PanelExtra.Visibility == Visibility.Visible) ||
            (PanelG8BWorkbench != null && PanelG8BWorkbench.Visibility == Visibility.Visible) ||
            (PanelMisconceptionBook != null && PanelMisconceptionBook.Visibility == Visibility.Visible) ||
            (PanelCapstone != null && PanelCapstone.Visibility == Visibility.Visible) ||
            (PanelG8BCapstone != null && PanelG8BCapstone.Visibility == Visibility.Visible) ||
            (PanelChemG9ALessons != null && PanelChemG9ALessons.Visibility == Visibility.Visible) ||
            (PanelChemG9AWorkbench != null && PanelChemG9AWorkbench.Visibility == Visibility.Visible) ||
            (PanelChemG9ACapstone != null && PanelChemG9ACapstone.Visibility == Visibility.Visible) ||
            (PanelMathG8ALessons != null && PanelMathG8ALessons.Visibility == Visibility.Visible) ||
            (PanelMathG8ACoach != null && PanelMathG8ACoach.Visibility == Visibility.Visible) ||
            (PanelMathG8ACapstone != null && PanelMathG8ACapstone.Visibility == Visibility.Visible) ||
            (PanelMathKnowledgeMap != null && PanelMathKnowledgeMap.Visibility == Visibility.Visible) ||
            (PanelScienceZhongkao != null && PanelScienceZhongkao.Visibility == Visibility.Visible);
        if (UnifiedTopBar != null) { UnifiedTopBar.Visibility = showUnified ? Visibility.Visible : Visibility.Collapsed; }
        if (!showUnified) { return; }

        bool onLesson =
            (PanelLessons != null && PanelLessons.Visibility == Visibility.Visible) ||
            (PanelG8BLessons != null && PanelG8BLessons.Visibility == Visibility.Visible) ||
            (PanelChemG9ALessons != null && PanelChemG9ALessons.Visibility == Visibility.Visible) ||
            (PanelMathG8ALessons != null && PanelMathG8ALessons.Visibility == Visibility.Visible);
        bool onLab =
            (PanelWorkbench != null && PanelWorkbench.Visibility == Visibility.Visible) ||
            (PanelExtra != null && PanelExtra.Visibility == Visibility.Visible) ||
            (PanelG8BWorkbench != null && PanelG8BWorkbench.Visibility == Visibility.Visible) ||
            (PanelChemG9AWorkbench != null && PanelChemG9AWorkbench.Visibility == Visibility.Visible) ||
            (PanelMathG8ACoach != null && PanelMathG8ACoach.Visibility == Visibility.Visible);
        if (ModeLessonBg != null) { ModeLessonBg.Visibility = onLesson ? Visibility.Visible : Visibility.Collapsed; }
        if (ModeLabBg != null) { ModeLabBg.Visibility = onLab ? Visibility.Visible : Visibility.Collapsed; }

        if (PanelScienceZhongkao != null && PanelScienceZhongkao.Visibility == Visibility.Visible && SciZhongkao != null)
        {
            TopProgressPillText = SciZhongkao.ActiveSubject == 0 ? "物理中考压轴 · 8 大专题" : "化学中考压轴 · 8 大专题";
            NavBreadcrumbChapter = SciZhongkao.ActiveSubject == 0 ? "江苏初中物理 · 中考压轴专题" : "江苏初中化学 · 中考压轴专题";
            NavBreadcrumbSection = SciZhongkao.CurrentBreadcrumbTitle();
            BindingEngine.Flush();
            return;
        }

        if (SubjectMode == 2 && MathG8A != null)
        {
            if (PanelMathKnowledgeMap != null && PanelMathKnowledgeMap.Visibility == Visibility.Visible)
            {
                TopProgressPillText = "数学全学段 " + (MathG8A.Store.PassedCount() + MathG8A.StoreB.PassedCount()) + "/42 节 · 23 压轴";
                NavBreadcrumbChapter = MathG8A.MathEditionMode == 1 ? "2024 人教版（南通适配）" : "2024 苏科版（江苏全覆盖）";
                NavBreadcrumbSection = "全学段知识图谱与中考压轴总览";
                if (TopBookAlertDot != null) { TopBookAlertDot.Visibility = (MathG8A.Book.OpenCount() + MathG8A.BookB.OpenCount()) > 0 ? Visibility.Visible : Visibility.Collapsed; }
                BindingEngine.Flush();
                return;
            }
            if (MathG8A.MathTermMode == 2)
            {
                TopProgressPillText = "九年级中考压轴 · 8 大专题";
                NavBreadcrumbChapter = "九年级中考压轴冲刺（Stage 12）";
                NavBreadcrumbSection = (PanelMathG8ACoach != null && PanelMathG8ACoach.Visibility == Visibility.Visible)
                    ? "中考压轴专属教练台" : "江苏中考核心压轴精讲";
                if (TopBookAlertDot != null) { TopBookAlertDot.Visibility = (MathG8A.Book.OpenCount() + MathG8A.BookB.OpenCount()) > 0 ? Visibility.Visible : Visibility.Collapsed; }
                BindingEngine.Flush();
                return;
            }
            if (MathG8A.MathTermMode == 1)
            {
                TopProgressPillText = "数学八下 " + MathG8A.StoreB.PassedCount() + "/23 节";
                int chMB = (PanelMathG8ACoach != null && PanelMathG8ACoach.Visibility == Visibility.Visible)
                    ? MathG8A.Chapter
                    : (MathG8A.StoreB.CurrentLesson != null ? MathG8A.StoreB.CurrentLesson.Chapter : 6);
                NavBreadcrumbChapter = chMB == 6 ? "第六章 数据的收集、整理、描述"
                    : (chMB == 7 ? "第七章 认识概率"
                    : (chMB == 8 ? "第八章 中心对称图形——平行四边形"
                    : (chMB == 9 ? "第九章 分式"
                    : (chMB == 10 ? "第十章 反比例函数" : "第十一章 二次根式"))));
                if (PanelMisconceptionBook != null && PanelMisconceptionBook.Visibility == Visibility.Visible) { NavBreadcrumbSection = "八下数学迷思本"; }
                else if (PanelMathG8ACapstone != null && PanelMathG8ACapstone.Visibility == Visibility.Visible) { NavBreadcrumbSection = "八下江苏压轴模型"; }
                else { NavBreadcrumbSection = MathG8A.StoreB.CurrentLesson != null ? MathG8A.StoreB.CurrentLesson.Title : "同步课程"; }
                if (TopBookAlertDot != null) { TopBookAlertDot.Visibility = MathG8A.BookB.OpenCount() > 0 ? Visibility.Visible : Visibility.Collapsed; }
            }
            else
            {
                TopProgressPillText = "数学八上 " + MathG8A.Store.PassedCount() + "/19 节";
                int chM = (PanelMathG8ACoach != null && PanelMathG8ACoach.Visibility == Visibility.Visible)
                    ? MathG8A.Chapter
                    : (MathG8A.Store.CurrentLesson != null ? MathG8A.Store.CurrentLesson.Chapter : 1);
                NavBreadcrumbChapter = chM == 1 ? "第一章 三角形"
                    : (chM == 2 ? "第二章 实数的初步认识"
                    : (chM == 3 ? "第三章 勾股定理"
                    : (chM == 4 ? "第四章 平面直角坐标系" : "第五章 一次函数")));
                if (PanelMisconceptionBook != null && PanelMisconceptionBook.Visibility == Visibility.Visible) { NavBreadcrumbSection = "八上数学迷思本"; }
                else if (PanelMathG8ACapstone != null && PanelMathG8ACapstone.Visibility == Visibility.Visible) { NavBreadcrumbSection = "江苏压轴模型与跨学科"; }
                else { NavBreadcrumbSection = MathG8A.Store.CurrentLesson != null ? MathG8A.Store.CurrentLesson.Title : "同步课程"; }
                if (TopBookAlertDot != null) { TopBookAlertDot.Visibility = MathG8A.Book.OpenCount() > 0 ? Visibility.Visible : Visibility.Collapsed; }
            }
            BindingEngine.Flush();
            return;
        }

        if (SubjectMode == 1 && ChemG9A != null)
        {
            if (ChemG9A.ChemTermMode == 1)
            {
                TopProgressPillText = "化学九下 " + ChemG9A.StoreB.PassedCount() + "/13 节";
                int chB = (PanelChemG9AWorkbench != null && PanelChemG9AWorkbench.Visibility == Visibility.Visible)
                    ? ChemG9A.Chapter
                    : (ChemG9A.StoreB.CurrentLesson != null ? ChemG9A.StoreB.CurrentLesson.Chapter : 6);
                NavBreadcrumbChapter = chB == 6 ? "第六章 金属资源综合利用"
                    : (chB == 7 ? "第七章 溶液"
                    : (chB == 8 ? "第八章 常见的酸、碱、盐" : "第九章 化学与社会发展"));
                if (PanelMisconceptionBook != null && PanelMisconceptionBook.Visibility == Visibility.Visible) { NavBreadcrumbSection = "九下化学迷思本"; }
                else if (PanelChemG9ACapstone != null && PanelChemG9ACapstone.Visibility == Visibility.Visible) { NavBreadcrumbSection = "进阶与跨学科实践"; }
                else { NavBreadcrumbSection = ChemG9A.StoreB.CurrentLesson != null ? ChemG9A.StoreB.CurrentLesson.Title : "同步课程"; }
                if (TopBookAlertDot != null) { TopBookAlertDot.Visibility = ChemG9A.BookB.OpenCount() > 0 ? Visibility.Visible : Visibility.Collapsed; }
            }
            else
            {
                TopProgressPillText = "化学九上 " + ChemG9A.Store.PassedCount() + "/16 节";
                int chC = (PanelChemG9AWorkbench != null && PanelChemG9AWorkbench.Visibility == Visibility.Visible)
                    ? ChemG9A.Chapter
                    : (ChemG9A.Store.CurrentLesson != null ? ChemG9A.Store.CurrentLesson.Chapter : 1);
                NavBreadcrumbChapter = chC == 1 ? "第一章 开启化学之门"
                    : (chC == 2 ? "第二章 空气与水资源"
                    : (chC == 3 ? "第三章 物质构成的奥秘"
                    : (chC == 4 ? "第四章 认识化学反应" : "第五章 奇妙的二氧化碳")));
                if (PanelMisconceptionBook != null && PanelMisconceptionBook.Visibility == Visibility.Visible) { NavBreadcrumbSection = "九上化学迷思本"; }
                else if (PanelChemG9ACapstone != null && PanelChemG9ACapstone.Visibility == Visibility.Visible) { NavBreadcrumbSection = "进阶与跨学科实践"; }
                else { NavBreadcrumbSection = ChemG9A.Store.CurrentLesson != null ? ChemG9A.Store.CurrentLesson.Title : "同步课程"; }
                if (TopBookAlertDot != null) { TopBookAlertDot.Visibility = ChemG9A.Book.OpenCount() > 0 ? Visibility.Visible : Visibility.Collapsed; }
            }
            BindingEngine.Flush();
            return;
        }

        if (TermMode == 1 && G8B != null)
        {
            int doneB = G8B.Store.PassedCount();
            TopProgressPillText = "八下 " + doneB + "/21 节";
            int chB = (PanelG8BWorkbench != null && PanelG8BWorkbench.Visibility == Visibility.Visible)
                ? G8B.Chapter
                : (G8B.Store.CurrentLesson != null ? G8B.Store.CurrentLesson.Chapter : 6);
            NavBreadcrumbChapter = chB == 6 ? "第六章 物质的物理属性"
                : (chB == 7 ? "第七章 力"
                : (chB == 8 ? "第八章 力与运动"
                : (chB == 9 ? "第九章 压强和浮力" : "第十章 从粒子到宇宙")));
            if (PanelMisconceptionBook != null && PanelMisconceptionBook.Visibility == Visibility.Visible) { NavBreadcrumbSection = "八下迷思本"; }
            else if (PanelG8BCapstone != null && PanelG8BCapstone.Visibility == Visibility.Visible) { NavBreadcrumbSection = "进阶与跨学科实践"; }
            else if (PanelG8BWorkbench != null && PanelG8BWorkbench.Visibility == Visibility.Visible) { NavBreadcrumbSection = G8BLabHeader != null ? G8BLabHeader.Text : "互动实验台"; }
            else { NavBreadcrumbSection = G8B.Store.CurrentLesson != null ? G8B.Store.CurrentLesson.Title : "同步课程"; }
            if (TopBookAlertDot != null && G8B.Book != null)
            {
                TopBookAlertDot.Visibility = G8B.Book.FilteredSortedEntries(1).Length > 0 ? Visibility.Visible : Visibility.Collapsed;
            }
        }
        else
        {
            int doneA = Study != null ? Study.PassedCount() : 0;
            TopProgressPillText = "八上 " + doneA + "/22 节";
            int chA = (ActiveRoute >= 1 && ActiveRoute <= 5) ? ActiveRoute : (Study.Section < 4 ? 1 : (Study.Section < 8 ? 2 : (Study.Section < 13 ? 3 : (Study.Section < 18 ? 4 : 5))));
            NavBreadcrumbChapter = chA == 1 ? "第一章 声现象"
                : (chA == 2 ? "第二章 光现象"
                : (chA == 3 ? "第三章 光的折射 透镜"
                : (chA == 4 ? "第四章 物态变化" : "第五章 物体的运动")));
            if (PanelMisconceptionBook != null && PanelMisconceptionBook.Visibility == Visibility.Visible) { NavBreadcrumbSection = "八上迷思本"; }
            else if (PanelCapstone != null && PanelCapstone.Visibility == Visibility.Visible) { NavBreadcrumbSection = "进阶与跨学科实践"; }
            else if (PanelExtra != null && PanelExtra.Visibility == Visibility.Visible) { NavBreadcrumbSection = Study.CurrentLesson != null ? (Study.CurrentLesson.Title + " · 实验") : "互动实验"; }
            else if (ActiveRoute >= 1 && ActiveRoute <= 5) { NavBreadcrumbSection = "互动实验台"; }
            else { NavBreadcrumbSection = Study.CurrentLesson != null ? Study.CurrentLesson.Title : "同步课程"; }
            if (TopBookAlertDot != null)
            {
                bool hasOpen = (StateCh1.MisconceptionStatus == "ACTIVE" || StateCh1.MisconceptionStatus == "RELAPSED" ||
                    StateCh2.MisconceptionStatus == "ACTIVE" || StateCh2.MisconceptionStatus == "RELAPSED" ||
                    StateCh3.MisconceptionStatus == "ACTIVE" || StateCh3.MisconceptionStatus == "RELAPSED" ||
                    StateCh4.MisconceptionStatus == "ACTIVE" || StateCh4.MisconceptionStatus == "RELAPSED" ||
                    StateCh5.MisconceptionStatus == "ACTIVE" || StateCh5.MisconceptionStatus == "RELAPSED");
                TopBookAlertDot.Visibility = hasOpen ? Visibility.Visible : Visibility.Collapsed;
            }
        }
        BindingEngine.Flush();
    }

    public void HideAllPanels()
    {
        if (PanelSubjectHome != null) { PanelSubjectHome.Visibility = Visibility.Collapsed; }
        if (PanelKnowledgeTree != null) { PanelKnowledgeTree.Visibility = Visibility.Collapsed; }
        if (PanelCourseMap != null) { PanelCourseMap.Visibility = Visibility.Collapsed; }
        if (PanelMisconceptionBook != null) { PanelMisconceptionBook.Visibility = Visibility.Collapsed; }
        if (PanelWorkbench != null) { PanelWorkbench.Visibility = Visibility.Collapsed; }
        if (PanelExtra != null) { PanelExtra.Visibility = Visibility.Collapsed; }
        if (PanelLessons != null) { PanelLessons.Visibility = Visibility.Collapsed; }
        if (PanelCapstone != null) { PanelCapstone.Visibility = Visibility.Collapsed; }
        if (PanelG8BMap != null) { PanelG8BMap.Visibility = Visibility.Collapsed; }
        if (PanelG8BLessons != null) { PanelG8BLessons.Visibility = Visibility.Collapsed; }
        if (PanelG8BCapstone != null) { PanelG8BCapstone.Visibility = Visibility.Collapsed; }
        if (PanelG8BWorkbench != null) { PanelG8BWorkbench.Visibility = Visibility.Collapsed; }
        if (PanelChemG9ALessons != null) { PanelChemG9ALessons.Visibility = Visibility.Collapsed; }
        if (PanelChemG9ACapstone != null) { PanelChemG9ACapstone.Visibility = Visibility.Collapsed; }
        if (PanelChemG9AWorkbench != null) { PanelChemG9AWorkbench.Visibility = Visibility.Collapsed; }
        if (PanelMathG8ALessons != null) { PanelMathG8ALessons.Visibility = Visibility.Collapsed; }
        if (PanelMathG8ACapstone != null) { PanelMathG8ACapstone.Visibility = Visibility.Collapsed; }
        if (PanelMathG8ACoach != null) { PanelMathG8ACoach.Visibility = Visibility.Collapsed; }
        if (PanelMathKnowledgeMap != null) { PanelMathKnowledgeMap.Visibility = Visibility.Collapsed; }
        if (PanelScienceZhongkao != null) { PanelScienceZhongkao.Visibility = Visibility.Collapsed; }
    }

    public void SetSemesterSilent(int mode)
    {
        TermMode = mode == 1 ? 1 : 0;
        TermSwitchLabel = TermMode == 0 ? "八上 | 切八下" : "八下 | 切八上";
        BookHeadingText = TermMode == 0 ? "物理迷思本 · 八上 15 项" : "物理迷思本 · 八下 18 项";
        BookFilterAllLabel = TermMode == 0 ? "全部 15 项" : "全部 18 项";
        if (G8AFallNavBar != null) { G8AFallNavBar.Visibility = TermMode == 0 ? Visibility.Visible : Visibility.Collapsed; }
        if (G8BSpringNavBar != null) { G8BSpringNavBar.Visibility = TermMode == 1 ? Visibility.Visible : Visibility.Collapsed; }
    }

    public void ToggleSemester()
    {
        Host_PlaySound("ec-audio:stop", 0.0f);
        SetSemesterSilent(TermMode == 0 ? 1 : 0);
        if (TermMode == 1 && G8B != null) { G8B.OpenMap(); }
        else { SwitchRoute(12); }
    }

    public string ExportStudyState() { return Study.ExportState(); }
    public void ImportStudyState(string state) { Study.ImportState(state); Lessons.StudySummary(); SyncUnifiedChrome(); }
    public string ExportStudyStateG8B() { return G8B != null ? G8B.Store.ExportState() : ""; }
    public void ImportStudyStateG8B(string state) { if (G8B != null) { G8B.Store.ImportState(state); SyncUnifiedChrome(); } }
    public string ExportStudyStateChemG9A() { return ChemG9A != null ? ChemG9A.Store.ExportText() : ""; }
    public void ImportStudyStateChemG9A(string state) { if (ChemG9A != null) { ChemG9A.Store.ImportText(state); SyncUnifiedChrome(); } }
    public string ExportStudyStateChemG9B() { return ChemG9A != null ? ChemG9A.StoreB.ExportText() : ""; }
    public void ImportStudyStateChemG9B(string state) { if (ChemG9A != null) { ChemG9A.StoreB.ImportText(state); SyncUnifiedChrome(); } }
    public string ExportStudyStateMathG8A() { return MathG8A != null ? MathG8A.Store.ExportText() : ""; }
    public void ImportStudyStateMathG8A(string state) { if (MathG8A != null) { MathG8A.Store.ImportText(state); if (Tree != null) { Tree.RefreshHome(); } SyncUnifiedChrome(); } }
    public string ExportStudyStateMathG8B() { return MathG8A != null ? MathG8A.StoreB.ExportText() : ""; }
    public void ImportStudyStateMathG8B(string state) { if (MathG8A != null) { MathG8A.StoreB.ImportText(state); if (Tree != null) { Tree.RefreshHome(); } SyncUnifiedChrome(); } }
    public void OnNativeAudioTelemetry(string payload) { if (Ch1 != null) { Ch1.OnNativeAudioTelemetry(payload); } }

    public void OpenReferenceLab()
    {
        if (Lessons != null) { Lessons.OpenReferenceLabSafe(); }
    }

    private void InitStates()
    {
        StateCh1 = LabPresetsCatalog.CreateCh1State();
        StateCh2 = LabPresetsCatalog.CreateCh2State();
        StateCh3 = LabPresetsCatalog.CreateCh3State();
        StateCh4 = LabPresetsCatalog.CreateCh4State();
        StateCh5 = LabPresetsCatalog.CreateCh5State();
    }

    public InquiryLabState ActiveState()
    {
        if (ActiveRoute == 1) { return StateCh1; }
        if (ActiveRoute == 2) { return StateCh2; }
        if (ActiveRoute == 3) { return StateCh3; }
        if (ActiveRoute == 4) { return StateCh4; }
        return StateCh5;
    }

    public void SwitchRoute(int route)
    {
        if (route != 1 && route != 7) { Host_PlaySound("ec-audio:stop", 0.0f); }
        if (route == 11 || route == 12 || route == 7 || route == 8 || route == 10 || (route >= 1 && route <= 5))
        {
            SubjectMode = 0;
        }
        ActiveRoute = route;
        Tutor.ReverseErrorMode = false;
        Tutor.CloseTransferModal();

        HideAllPanels();
        if (route == 0 && PanelSubjectHome != null) { PanelSubjectHome.Visibility = Visibility.Visible; }
        else if (route == 11 && PanelKnowledgeTree != null) { PanelKnowledgeTree.Visibility = Visibility.Visible; }
        else if (route == 12 && PanelCourseMap != null) { PanelCourseMap.Visibility = Visibility.Visible; }
        else if (route == 9 && PanelMisconceptionBook != null) { PanelMisconceptionBook.Visibility = Visibility.Visible; }
        else if (route == 7 && PanelExtra != null) { PanelExtra.Visibility = Visibility.Visible; }
        else if (route == 8 && PanelLessons != null) { PanelLessons.Visibility = Visibility.Visible; }
        else if (route == 10 && PanelCapstone != null) { PanelCapstone.Visibility = Visibility.Visible; }
        else if (route >= 1 && route <= 5 && PanelWorkbench != null) { PanelWorkbench.Visibility = Visibility.Visible; }

        if (ToolbarCh1 != null) { ToolbarCh1.Visibility = (route == 1) ? Visibility.Visible : Visibility.Collapsed; }
        if (ToolbarCh2 != null) { ToolbarCh2.Visibility = (route == 2) ? Visibility.Visible : Visibility.Collapsed; }
        if (ToolbarCh3 != null) { ToolbarCh3.Visibility = (route == 3) ? Visibility.Visible : Visibility.Collapsed; }
        if (ToolbarCh4 != null) { ToolbarCh4.Visibility = (route == 4) ? Visibility.Visible : Visibility.Collapsed; }
        if (ToolbarCh5 != null) { ToolbarCh5.Visibility = (route == 5) ? Visibility.Visible : Visibility.Collapsed; }

        if (route == 0)
        {
            if (Tree != null) { Tree.RefreshHome(); }
            SyncUnifiedChrome();
            BindingEngine.Flush();
            return;
        }
        if (route == 11)
        {
            if (Tree != null) { Tree.RefreshTree(); }
            SyncUnifiedChrome();
            BindingEngine.Flush();
            return;
        }
        if (route == 12)
        {
            BookMap.RefreshCourseMapSummary();
            TelemetryReadout = "八年级上册 | 全 5 章课程总览";
            SyncUnifiedChrome();
            BindingEngine.Flush();
            return;
        }
        if (route == 9)
        {
            BookMap.RefreshMisconceptionBookView();
            if (SubjectMode == 2 && MathG8A != null)
            {
                TelemetryReadout = MathG8A.MathTermMode == 1 ? "我的数学迷思本 | 八下 16 项优先级排序" : "我的数学迷思本 | 八上 24 项优先级排序";
            }
            else if (SubjectMode == 1 && ChemG9A != null)
            {
                TelemetryReadout = ChemG9A.ChemTermMode == 1 ? "我的化学迷思本 | 九下 16 项优先级排序" : "我的化学迷思本 | 九上 21 项优先级排序";
            }
            else
            {
                TelemetryReadout = TermMode == 1 ? "我的物理迷思本 | 八下 18 项优先级排序" : "我的物理迷思本 | 八上 15 项优先级排序";
            }
            SyncUnifiedChrome();
            BindingEngine.Flush();
            return;
        }
        if (route == 7 || route == 8 || route == 10)
        {
            SyncUnifiedChrome();
            BindingEngine.Flush();
            return;
        }

        if (route == 1)
        {
            Tutor.CoreClient.SwitchLab("ch01_oscilloscope");
            PredictionPromptText = "用力敲击音叉让声音变响时，示波器波形怎么变？";
            PredOptionALabel = "波峰变密 (频率变高)";
            PredOptionBLabel = "波峰变高 (振幅变大)";
            Ch1.OnRouteEntered();
        }
        else if (route == 2)
        {
            Tutor.CoreClient.SwitchLab(Ch2.SubMode == 0 ? "ch02_plane_mirror" : (Ch2.SubMode == 1 ? "ch02_reflection_protractor" : "ch02_pinhole_shadow"));
            if (Ch2.SubMode == 1)
            {
                PredictionPromptText = "保持入射激光不动，平面镜转过 10°，反射光线会偏转多少度？";
                PredOptionALabel = "也偏转 10°";
                PredOptionBLabel = "偏转 20° (法线同步转)";
            }
            else if (Ch2.SubMode == 2)
            {
                PredictionPromptText = "把小圆孔换成小三角孔，光屏上的倒立烛焰像会变成三角形吗？";
                PredOptionALabel = "变成三角形";
                PredOptionBLabel = "仍是倒立烛焰像";
            }
            else
            {
                PredictionPromptText = "同学从距平面镜 0.8 m 后退到 2.4 m 处，镜中像的实际高度会变小吗？";
                PredOptionALabel = "会变小 (离远像小)";
                PredOptionBLabel = "高度不变 (仅视角小)";
            }
            Ch2.Sync();
        }
        else if (route == 3)
        {
            Tutor.CoreClient.SwitchLab("ch03_convex_lens");
            PredictionPromptText = "用黑纸遮住凸透镜上半部分后，光屏上的烛焰像会怎么变？";
            PredOptionALabel = "只剩半截像";
            PredOptionBLabel = "像仍完整但变暗";
            Ch3.Sync(false);
        }
        else if (route == 4)
        {
            Tutor.CoreClient.SwitchLab(Ch4.SubMode == 0 ? "ch04_crystal_melt" : (Ch4.SubMode == 1 ? "ch04_double_cup" : "ch04_white_gas"));
            PredictionPromptText = "酒精灯持续加热 0°C 冰水混合物，在冰全部熔化前温度计示数怎么变？";
            PredOptionALabel = "持续上升 (吸热必升温)";
            PredOptionBLabel = "保持 0°C (水平平台)";
            Ch4.Sync();
        }
        else if (route == 5)
        {
            Tutor.CoreClient.SwitchLab("ch05_dual_graph");
            PredictionPromptText = "当 s-t 图像是一条平行于时间轴的水平线时，小车正在做什么运动？";
            PredOptionALabel = "匀速直线运动";
            PredOptionBLabel = "静止不动 (v = 0)";
            Ch5.SyncAtTime(Ch5.TSec);
        }

        if (Stage != null) { Stage.OnRouteChanged(route); }
        if (Instruments != null) { Instruments.PositionDevice(); }
        BookMap.SyncSidebarFromActiveState();
        SyncUnifiedChrome();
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
        if (ActiveRoute < 1 || ActiveRoute > 5) { return; }
        InquiryLabState st = ActiveState();
        bool needFlush = false;

        if (st.StepStream(dt))
        {
            TutorMessage = st.TutorMessage;
            needFlush = true;
        }
        if (st.StepHighlight(dt))
        {
            BookMap.ApplyHighlightToCanvases();
        }
        if (ActiveRoute == 5) { Ch5.Step(dt); }
        if (ActiveRoute == 1) { Ch1.Step(dt, st); }
        // Note: Ch4.Step(dt) is driven exclusively inside Stage.StepFrame(dt) to avoid 2x speed double-stepping.
        if (Stage != null) { Stage.StepFrame(dt); }
        if (needFlush) { BindingEngine.Flush(); }
    }
}
