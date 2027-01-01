// @aero-asset guid=a91f4d28-6b13-4c8e-91a4-7e2f8b0c5319
module EnjoyClass.Studio;

import Aero.UI;
import Aero.Physics.Kit;
import Aero.Math.Kit;
import RealScript.Math;

// Unified controller for Jiangsu Grade-8 Fall & Spring Math (2024/2026 SuKe Ch1-Ch11 + RenJiao NanTong mapping):
// - G8A (Ch1-5, 19 sync lessons + 9 capstone models + 24 misconceptions, enjoyclass-math-g8a-v1)
// - G8B (Ch6-11, 23 sync lessons + 6 capstone models + 16 misconceptions, enjoyclass-math-g8b-v1)
// - Seamless "八上 | 切八下" semester switcher, 4-layer MTSDF MathDiagramStage, 9 hard gates, and 40-tag Book.
public class MathG8AWorkbenchController
{
    private MainWindow _win;
    public MathStudyStateStore Store { get; private set; }
    public MathSpringStudyStateStore StoreB { get; private set; }
    public MathMisconceptionBook Book { get; private set; }
    public MathMisconceptionBook BookB { get; private set; }
    public MathCoreClient CoreClient { get; private set; }
    public int MathTermMode { get; set; } = 0; // 0=G8A Fall (Ch1-5), 1=G8B Spring (Ch6-11), 2=G9 Zhongkao Capstones
    public int MathEditionMode { get; set; } = 0; // 0=2024 SuKe (Jiangsu 12 cities), 1=2024 RenJiao (NanTong)

    public int Chapter { get; set; } = 1;       // 1..5 (G8A), 6..11 (G8B), 12 (G9 Zhongkao)
    public int SubMode { get; set; } = 0;       // 0..4 within chapter
    public int ActiveCapstoneId { get; set; } = 0; // 0=Sync lesson, 1..9=G8A, 10..15=G8B, 16..23=G9 Zhongkao
    public int CurrentStage { get; set; } = 1;  // 1..4
    public float PoseParam { get; set; } = 0.0f;
    public bool AuxLineReveal { get; set; } = false;
    public bool CounterExampleOn { get; set; } = false;
    public int CaseIndex { get; set; } = 0;
    public string ActiveTag { get; private set; } = "M_MATH_TRI_INEQ_IGNORE";
    public bool TransferActive { get; private set; } = false;

    private int _capIdx = 0;
    private int _capStep = 0;
    private int _hintTier = 0;
    private MathTransferItem _activeTransfer;
    private string _lastTransferId = "";
    public string[] Grade9Notes;
    public string PendingSet = "";
    private bool _proofInput = false;
    private string _pendingTask = "";
    private int _submittedId = 0;
    private string _submittedRaw = "";
    private int[] _grade9Predictions;
    private string[] _grade9Evidence;

    public MathG8AWorkbenchController(MainWindow win)
    {
        _win = win;
        Store = new MathStudyStateStore();
        StoreB = new MathSpringStudyStateStore();
        Book = new MathMisconceptionBook();
        BookB = MathMisconceptionBook.CreateGrade8SpringCatalog();
        CoreClient = new MathCoreClient();
        Grade9Notes = new string[0];
        _grade9Predictions = new int[8];
        _grade9Evidence = new string[8];
        int gi = 0;
        while (gi < 8) { Grade9Notes.Push(""); _grade9Evidence[gi] = ""; gi = gi + 1; }
    }

    private void SyncTermLabels()
    {
        _win.MathCapBackLessonsCaption = MathTermMode == 2 ? "← 返回压轴册" : "← 同步课";
        bool rj = (MathEditionMode == 1);
        _win.MathEditionHeading = rj ? "初中数学 · 2024 人教版(南通)" : "初中数学 · 2024 苏科版";
        _win.MathEditionSwitchLabel = rj ? "人教 | 切苏科" : "苏科 | 切人教";

        if (MathTermMode == 2)
        {
            _win.MathTermSwitchLabel = "中考 | 回八上";
            _win.MathCapHeadingText = "★ 江苏九年级 · 中考压轴 (8大专题)";
            _win.MathCapLabel0 = "ZK-M01 · 判别式与韦达降次";
            _win.MathCapLabel1 = "ZK-M02 · 垂径/圆周角/切线证明";
            _win.MathCapLabel2 = "ZK-M03 · 隐圆判定与一箭穿心";
            _win.MathCapLabel3 = "ZK-M04 · 一线三等角相似与射影";
            _win.MathCapLabel4 = "ZK-M05 · 锐角三角双直角测高";
            _win.MathCapLabel5 = "ZK-M06 · 二次函数铅锤高面积最值";
            _win.MathCapLabel6 = "ZK-M07 · 两线一圆与平行四边形存在性";
            _win.MathCapLabel7 = "ZK-M08 · 胡不归 / 阿氏圆 / 瓜豆";
            _win.MathCapLabel8 = "";
            if (_win.BtnMathCap6 != null) { _win.BtnMathCap6.Visibility = Visibility.Visible; }
            if (_win.BtnMathCap7 != null) { _win.BtnMathCap7.Visibility = Visibility.Visible; }
            if (_win.BtnMathCap8 != null) { _win.BtnMathCap8.Visibility = Visibility.Collapsed; }
            return;
        }
        if (MathTermMode == 1)
        {
            _win.MathTermSwitchLabel = "八下 | 切八上";
            _win.MathChTabLabel0 = rj ? "10/七下  数据收集与描述" : "06  数据的收集、整理、描述";
            _win.MathChTabLabel1 = rj ? "25/九上  认识概率初步" : "07  认识概率";
            _win.MathChTabLabel2 = rj ? "18/23  平行四边形与旋转" : "08  平行四边形";
            _win.MathChTabLabel3 = rj ? "18/八上  分式与分式方程" : "09  分式";
            _win.MathChTabLabel4 = rj ? "26/九下  反比例函数" : "10  反比例函数";
            _win.MathChTabLabel5 = rj ? "16/八下  二次根式" : "11  二次根式";
            if (_win.MathChTab5 != null) { _win.MathChTab5.Visibility = Visibility.Visible; }
            _win.MathCapstoneBtnLabel = "八下江苏压轴模型 (6项)";
            _win.MathCapHeadingText = "江苏八下 · 高频压轴模型";
            _win.MathCapLabel0 = "MODEL-M09 · 统计双图联动与概率";
            _win.MathCapLabel1 = "MODEL-M10 · 特殊平行四边形与中点";
            _win.MathCapLabel2 = "MODEL-M11 · 含参分式方程无解双支";
            _win.MathCapLabel3 = "MODEL-M12 · 反比例 |k| 面积不变量";
            _win.MathCapLabel4 = "MODEL-M13 · 一次与反比例四区间";
            _win.MathCapLabel5 = "MODEL-M14 · 含参二次根式隐含符号";
            _win.MathCapLabel6 = "";
            _win.MathCapLabel7 = "";
            _win.MathCapLabel8 = "";
            if (_win.BtnMathCap6 != null) { _win.BtnMathCap6.Visibility = Visibility.Collapsed; }
            if (_win.BtnMathCap7 != null) { _win.BtnMathCap7.Visibility = Visibility.Collapsed; }
            if (_win.BtnMathCap8 != null) { _win.BtnMathCap8.Visibility = Visibility.Collapsed; }
        }
        else
        {
            _win.MathTermSwitchLabel = "八上 | 切八下";
            _win.MathChTabLabel0 = rj ? "13-15  三角形/全等/轴对称" : "01  三角形";
            _win.MathChTabLabel1 = rj ? "08/七下  实数前置巩固" : "02  实数的初步认识";
            _win.MathChTabLabel2 = rj ? "17/八下  勾股定理培优" : "03  勾股定理";
            _win.MathChTabLabel3 = rj ? "09/七下  平面直角坐标系" : "04  平面直角坐标系";
            _win.MathChTabLabel4 = rj ? "19/八下  一次函数培优" : "05  一次函数";
            _win.MathChTabLabel5 = "";
            if (_win.MathChTab5 != null) { _win.MathChTab5.Visibility = Visibility.Collapsed; }
            _win.MathCapstoneBtnLabel = "江苏压轴模型与跨学科 (9项)";
            _win.MathCapHeadingText = "江苏八上 · 压轴模型与跨学科";
            _win.MathCapLabel0 = "MODEL-M01 · 倍长中线/截长补短";
            _win.MathCapLabel1 = "MODEL-M02 · 手拉手与一线三垂直";
            _win.MathCapLabel2 = "MODEL-M03 · 将军饮马与反射光路";
            _win.MathCapLabel3 = "MODEL-M04 · 实数非负性与夹逼";
            _win.MathCapLabel4 = "MODEL-M05 · 勾股折叠与声呐测距";
            _win.MathCapLabel5 = "MODEL-M06 · 外接矩形割补与K字旋转";
            _win.MathCapLabel6 = "MODEL-M07 · 双车分段 s-t 折线图";
            _win.MathCapLabel7 = "MODEL-M08 · 两圆一线等腰存在性";
            _win.MathCapLabel8 = "PRJ-M01 · 温度计与弹簧一次函数";
            if (_win.BtnMathCap6 != null) { _win.BtnMathCap6.Visibility = Visibility.Visible; }
            if (_win.BtnMathCap7 != null) { _win.BtnMathCap7.Visibility = Visibility.Visible; }
            if (_win.BtnMathCap8 != null) { _win.BtnMathCap8.Visibility = Visibility.Visible; }
        }
    }

    private void AppendSymbol(string symbol)
    {
        if (_win.TxtMathSlotAnswer != null) { _win.TxtMathSlotAnswer.Text = _win.TxtMathSlotAnswer.Text + symbol; }
    }

    public void Wire()
    {
        _win.BtnMathProof.Click += (object s, RoutedEventArgs e) => { SubmitGeometry(true); };
        _win.BtnMathSymbol0.Click += (object s, RoutedEventArgs e) => { AppendSymbol("√"); };
        _win.BtnMathSymbol1.Click += (object s, RoutedEventArgs e) => { AppendSymbol("±"); };
        _win.BtnMathSymbol2.Click += (object s, RoutedEventArgs e) => { AppendSymbol("≤"); };
        _win.BtnMathSymbol3.Click += (object s, RoutedEventArgs e) => { AppendSymbol("≥"); };
        _win.BtnMathSymbol4.Click += (object s, RoutedEventArgs e) => { AppendSymbol("≠"); };
        _win.BtnMathSymbol5.Click += (object s, RoutedEventArgs e) => { AppendSymbol("∥"); };
        _win.BtnMathSymbol6.Click += (object s, RoutedEventArgs e) => { AppendSymbol("⊥"); };
        _win.BtnMathSymbol7.Click += (object s, RoutedEventArgs e) => { AppendSymbol("°"); };

        if (_win.BtnMathTermSwitch != null) { _win.BtnMathTermSwitch.Click += (object s, RoutedEventArgs e) => { _win.PreserveCatalogOnNextNav(); ToggleMathSemester(); }; }
        if (_win.BtnMathEditionSwitch != null) { _win.BtnMathEditionSwitch.Click += (object s, RoutedEventArgs e) => { _win.PreserveCatalogOnNextNav(); ToggleMathEdition(); }; }
        if (_win.BtnMathZhongkao != null) { _win.BtnMathZhongkao.Click += (object s, RoutedEventArgs e) => { OpenGrade9Capstone(0); }; }
        if (_win.BtnMathCapZhongkao != null) { _win.BtnMathCapZhongkao.Click += (object s, RoutedEventArgs e) => { OpenGrade9Capstone(0); }; }

        // Chapter tabs (G8A: 5 chapters; G8B: 6 chapters)
        if (_win.MathChTab0 != null) { _win.MathChTab0.Click += (object s, RoutedEventArgs e) => { _win.PreserveCatalogOnNextNav(); if (MathTermMode == 1) { OpenSpringLesson(0); } else { OpenLesson(0); } }; }
        if (_win.MathChTab1 != null) { _win.MathChTab1.Click += (object s, RoutedEventArgs e) => { _win.PreserveCatalogOnNextNav(); if (MathTermMode == 1) { OpenSpringLesson(4); } else { OpenLesson(5); } }; }
        if (_win.MathChTab2 != null) { _win.MathChTab2.Click += (object s, RoutedEventArgs e) => { _win.PreserveCatalogOnNextNav(); if (MathTermMode == 1) { OpenSpringLesson(7); } else { OpenLesson(9); } }; }
        if (_win.MathChTab3 != null) { _win.MathChTab3.Click += (object s, RoutedEventArgs e) => { _win.PreserveCatalogOnNextNav(); if (MathTermMode == 1) { OpenSpringLesson(12); } else { OpenLesson(12); } }; }
        if (_win.MathChTab4 != null) { _win.MathChTab4.Click += (object s, RoutedEventArgs e) => { _win.PreserveCatalogOnNextNav(); if (MathTermMode == 1) { OpenSpringLesson(17); } else { OpenLesson(14); } }; }
        if (_win.MathChTab5 != null) { _win.MathChTab5.Click += (object s, RoutedEventArgs e) => { _win.PreserveCatalogOnNextNav(); OpenSpringLesson(20); }; }

        // Section tabs (up to 5 sections per chapter)
        if (_win.MathSecTab0 != null) { _win.MathSecTab0.Click += (object s, RoutedEventArgs e) => { _win.CloseAllLessonOverlays(); OpenTermSectionOffset(0); }; }
        if (_win.MathSecTab1 != null) { _win.MathSecTab1.Click += (object s, RoutedEventArgs e) => { _win.CloseAllLessonOverlays(); OpenTermSectionOffset(1); }; }
        if (_win.MathSecTab2 != null) { _win.MathSecTab2.Click += (object s, RoutedEventArgs e) => { _win.CloseAllLessonOverlays(); OpenTermSectionOffset(2); }; }
        if (_win.MathSecTab3 != null) { _win.MathSecTab3.Click += (object s, RoutedEventArgs e) => { _win.CloseAllLessonOverlays(); OpenTermSectionOffset(3); }; }
        if (_win.MathSecTab4 != null) { _win.MathSecTab4.Click += (object s, RoutedEventArgs e) => { _win.CloseAllLessonOverlays(); OpenTermSectionOffset(4); }; }

        // 3 Observation cases
        if (_win.MathCase0 != null) { _win.MathCase0.Click += (object s, RoutedEventArgs e) => { SelectLessonCase(0); }; }
        if (_win.MathCase1 != null) { _win.MathCase1.Click += (object s, RoutedEventArgs e) => { SelectLessonCase(1); }; }
        if (_win.MathCase2 != null) { _win.MathCase2.Click += (object s, RoutedEventArgs e) => { SelectLessonCase(2); }; }

        // Lesson actions
        if (_win.BtnMathLessonCapstone != null)
        {
            _win.BtnMathLessonCapstone.Click += (object s, RoutedEventArgs e) => {
                if (MathTermMode == 1)
                {
                    int chB = StoreB.CurrentLesson != null ? StoreB.CurrentLesson.Chapter : 6;
                    OpenSpringCapstone(MathCapstoneModel.RecommendedSpringCapstoneForChapter(chB));
                }
                else
                {
                    int chA = Store.CurrentLesson != null ? Store.CurrentLesson.Chapter : 1;
                    OpenCapstone(MathCapstoneModel.RecommendedFallCapstoneForChapter(chA));
                }
            };
        }
        if (_win.BtnMathLessonTransfer != null) { _win.BtnMathLessonTransfer.Click += (object s, RoutedEventArgs e) => { OpenTransferModal(); }; }
        if (_win.MathChoice0 != null) { _win.MathChoice0.Click += (object s, RoutedEventArgs e) => { AnswerQuizChoice(0); }; }
        if (_win.MathChoice1 != null) { _win.MathChoice1.Click += (object s, RoutedEventArgs e) => { AnswerQuizChoice(1); }; }
        if (_win.MathChoice2 != null) { _win.MathChoice2.Click += (object s, RoutedEventArgs e) => { AnswerQuizChoice(2); }; }
        if (_win.BtnMathReason != null) { _win.BtnMathReason.Click += (object s, RoutedEventArgs e) => { SubmitHardGateRule(); }; }
        if (_win.BtnMathAdvance != null) { _win.BtnMathAdvance.Click += (object s, RoutedEventArgs e) => { AdvanceLessonPhase(); }; }

        // Capstone buttons (0..8 for G8A, 0..5 for G8B) + 4-stage analysis tabs + interactive diagram + quiz
        if (_win.BtnMathCapTermSwitch != null) { _win.BtnMathCapTermSwitch.Click += (object s, RoutedEventArgs e) => { ToggleCapstoneSemester(); }; }
        if (_win.BtnMathCapBackLessons != null) { _win.BtnMathCapBackLessons.Click += (object s, RoutedEventArgs e) => { if (MathTermMode == 2) { OpenKnowledgeMap(); } else { OpenCurrentLesson(); } }; }
        if (_win.BtnMathCap0 != null) { _win.BtnMathCap0.Click += (object s, RoutedEventArgs e) => { OpenActiveCapstone(0); }; }
        if (_win.BtnMathCap1 != null) { _win.BtnMathCap1.Click += (object s, RoutedEventArgs e) => { OpenActiveCapstone(1); }; }
        if (_win.BtnMathCap2 != null) { _win.BtnMathCap2.Click += (object s, RoutedEventArgs e) => { OpenActiveCapstone(2); }; }
        if (_win.BtnMathCap3 != null) { _win.BtnMathCap3.Click += (object s, RoutedEventArgs e) => { OpenActiveCapstone(3); }; }
        if (_win.BtnMathCap4 != null) { _win.BtnMathCap4.Click += (object s, RoutedEventArgs e) => { OpenActiveCapstone(4); }; }
        if (_win.BtnMathCap5 != null) { _win.BtnMathCap5.Click += (object s, RoutedEventArgs e) => { OpenActiveCapstone(5); }; }
        if (_win.BtnMathCap6 != null) { _win.BtnMathCap6.Click += (object s, RoutedEventArgs e) => { OpenActiveCapstone(6); }; }
        if (_win.BtnMathCap7 != null) { _win.BtnMathCap7.Click += (object s, RoutedEventArgs e) => { OpenActiveCapstone(7); }; }
        if (_win.BtnMathCap8 != null) { _win.BtnMathCap8.Click += (object s, RoutedEventArgs e) => { OpenCapstone(8); }; }
        if (_win.BtnMathCapDiagAux != null) { _win.BtnMathCapDiagAux.Click += (object s, RoutedEventArgs e) => { ToggleCapDiagramAux(); }; }
        if (_win.BtnMathCapDiagCase != null) { _win.BtnMathCapDiagCase.Click += (object s, RoutedEventArgs e) => { ToggleCapDiagramCase(); }; }
        if (_win.BtnMathCapDiagCounter != null) { _win.BtnMathCapDiagCounter.Click += (object s, RoutedEventArgs e) => { ToggleCapDiagramCounter(); }; }
        if (_win.BtnMathCapStep0 != null) { _win.BtnMathCapStep0.Click += (object s, RoutedEventArgs e) => { SelectCapstoneStep(0); }; }
        if (_win.BtnMathCapStep1 != null) { _win.BtnMathCapStep1.Click += (object s, RoutedEventArgs e) => { SelectCapstoneStep(1); }; }
        if (_win.BtnMathCapStep2 != null) { _win.BtnMathCapStep2.Click += (object s, RoutedEventArgs e) => { SelectCapstoneStep(2); }; }
        if (_win.BtnMathCapStep3 != null) { _win.BtnMathCapStep3.Click += (object s, RoutedEventArgs e) => { SelectCapstoneStep(3); }; }
        if (_win.BtnMathCapQuiz0 != null) { _win.BtnMathCapQuiz0.Click += (object s, RoutedEventArgs e) => { AnswerCapstoneQuiz(0); }; }
        if (_win.BtnMathCapQuiz1 != null) { _win.BtnMathCapQuiz1.Click += (object s, RoutedEventArgs e) => { AnswerCapstoneQuiz(1); }; }
        if (_win.BtnMathCapQuiz2 != null) { _win.BtnMathCapQuiz2.Click += (object s, RoutedEventArgs e) => { AnswerCapstoneQuiz(2); }; }
        if (_win.BtnMathCapSave != null) { _win.BtnMathCapSave.Click += (object s, RoutedEventArgs e) => { SaveCapstoneEvidence(); }; }
        if (_win.BtnMathCapCoach != null) { _win.BtnMathCapCoach.Click += (object s, RoutedEventArgs e) => { OpenCoachForActiveCapstone(); }; }

        // 3-Column Coach Workbench controls
        if (_win.BtnMathDecodeClue != null) { _win.BtnMathDecodeClue.Click += (object s, RoutedEventArgs e) => { StepDecodeClue(); }; }
        if (_win.BtnMathAuxLine != null) { _win.BtnMathAuxLine.Click += (object s, RoutedEventArgs e) => { ToggleAuxStrategy(); }; }
        if (_win.BtnMathCounterEx != null) { _win.BtnMathCounterEx.Click += (object s, RoutedEventArgs e) => { ToggleCounterExample(); }; }
        if (_win.BtnMathPosePrev != null) { _win.BtnMathPosePrev.Click += (object s, RoutedEventArgs e) => { StepPose(-0.25f); }; }
        if (_win.BtnMathPoseNext != null) { _win.BtnMathPoseNext.Click += (object s, RoutedEventArgs e) => { StepPose(0.25f); }; }
        if (_win.BtnMathCaseToggle != null) { _win.BtnMathCaseToggle.Click += (object s, RoutedEventArgs e) => { ToggleCasePose(); }; }
        if (_win.BtnMathRecordEvidence != null) { _win.BtnMathRecordEvidence.Click += (object s, RoutedEventArgs e) => { RecordCoachEvidence(); }; }
        if (_win.BtnMathBackLesson != null) { _win.BtnMathBackLesson.Click += (object s, RoutedEventArgs e) => { OpenCurrentLesson(); }; }
        if (_win.BtnMathSubPrev != null) { _win.BtnMathSubPrev.Click += (object s, RoutedEventArgs e) => { StepCoachSection(-1); }; }
        if (_win.BtnMathSubNext != null) { _win.BtnMathSubNext.Click += (object s, RoutedEventArgs e) => { StepCoachSection(1); }; }

        if (_win.BtnMathPredA != null) { _win.BtnMathPredA.Click += (object s, RoutedEventArgs e) => { LockPrediction(1); }; }
        if (_win.BtnMathPredB != null) { _win.BtnMathPredB.Click += (object s, RoutedEventArgs e) => { LockPrediction(2); }; }
        if (_win.BtnMathHintTier != null) { _win.BtnMathHintTier.Click += (object s, RoutedEventArgs e) => { RequestNextHint(); }; }
        if (_win.BtnMathSlotVerify != null) { _win.BtnMathSlotVerify.Click += (object s, RoutedEventArgs e) => { VerifyCoachSlot(); }; }
        if (_win.BtnMathSendInput != null) { _win.BtnMathSendInput.Click += (object s, RoutedEventArgs e) => { SendStudentQuestion(); }; }
        if (_win.BtnMathCoachTransfer != null) { _win.BtnMathCoachTransfer.Click += (object s, RoutedEventArgs e) => { OpenTransferModal(); }; }
        if (_win.BtnMathCrossPhysics != null) { _win.BtnMathCrossPhysics.Click += (object s, RoutedEventArgs e) => { JumpCrossPhysics(); }; }

        // Wire unified warm-paper MathDiagramStage workbench callbacks
        if (_win.MathCanvas != null)
        {
            _win.MathCanvas.OnPredictToggled = (int idx) => {
                bool any = _win.MathCanvas.HasAnyPrediction();
                if (MathTermMode == 1) { StoreB.Predictions[StoreB.Section] = any ? 1 : 0; StoreB.MarkDirty(); }
                else if (MathTermMode == 0) { Store.Predictions[Store.Section] = any ? 1 : 0; Store.MarkDirty(); }
            };
            _win.MathCanvas.OnInteractiveActivity = () => {
                if (MathTermMode == 1)
                {
                    int secB = StoreB.Section;
                    string tagB = "drag:" + MathCoreClient.Fmt2(_win.MathCanvas.DragNormX) + "," + MathCoreClient.Fmt2(_win.MathCanvas.DragNormY);
                    if (StoreB.RecordA[secB] == "") { StoreB.RecordA[secB] = tagB; }
                    else if (StoreB.RecordA[secB] != tagB) { StoreB.RecordB[secB] = tagB; }
                    StoreB.MarkDirty();
                }
                else if (MathTermMode == 0)
                {
                    int secA = Store.Section;
                    string tagA = "drag:" + MathCoreClient.Fmt2(_win.MathCanvas.DragNormX) + "," + MathCoreClient.Fmt2(_win.MathCanvas.DragNormY);
                    if (Store.RecordA[secA] == "") { Store.RecordA[secA] = tagA; }
                    else if (Store.RecordA[secA] != tagA) { Store.RecordB[secA] = tagA; }
                    Store.MarkDirty();
                }
                _win.SyncUnifiedChrome();
            };
            _win.MathCanvas.OnDecodeClue = () => { StepDecodeClue(); };
            _win.MathCanvas.OnToggleAux = () => { ToggleAuxStrategy(); };
            _win.MathCanvas.OnToggleCounter = () => { ToggleCounterExample(); };
            _win.MathCanvas.OnToggleCase = () => { ToggleCasePose(); };
            _win.MathCanvas.OnPoseChanged = (float p) => { PoseParam = p; SyncCanvas(); };
            _win.MathCanvas.OnResetClicked = () => {
                _win.MathCanvas.ResetDefaultsForCurrent();
                PoseParam = 0.0f; AuxLineReveal = false; CounterExampleOn = false; CaseIndex = 0;
                SyncCanvas();
            };
            _win.MathCanvas.OnOpenTransfer = () => { OpenTransferModal(); };
            _win.MathCanvas.OnToggleAiDrawer = () => { _win.ToggleActiveAiDrawer(); };
        }
    }

    private void OpenTermSectionOffset(int offset)
    {
        if (MathTermMode == 1) { OpenSpringLesson(StoreB.ChapterStart + offset); }
        else { OpenLesson(Store.ChapterStart + offset); }
    }

    private void OpenActiveCapstone(int idx)
    {
        if (MathTermMode == 2) { OpenGrade9Capstone(idx); }
        else if (MathTermMode == 1) { OpenSpringCapstone(idx); }
        else { OpenCapstone(idx); }
    }

    private void OpenCoachForActiveCapstone()
    {
        if (MathTermMode == 2) { OpenGrade9CoachForCapstone(_capIdx); }
        else if (MathTermMode == 1) { OpenSpringCoachForCapstone(_capIdx); }
        else { OpenCoachForCapstone(_capIdx); }
    }

    public void ToggleCapstoneSemester()
    {
        if (MathTermMode == 0) { OpenSpringCapstone(StoreB.CapstoneIndex); }
        else if (MathTermMode == 1) { OpenGrade9Capstone(0); }
        else { OpenCapstone(Store.CapstoneIndex); }
    }

    public void ToggleMathEdition()
    {
        MathEditionMode = MathEditionMode == 0 ? 1 : 0;
        SyncTermLabels();
        if (_win.PanelCourseBookshelf != null && _win.PanelCourseBookshelf.Visibility == Visibility.Visible && _win.Catalog != null)
        {
            _win.Catalog.RefreshActiveView();
            _win.SyncUnifiedChrome();
            BindingEngine.Flush();
            return;
        }
        if (_win.PanelMathG8ALessons != null && _win.PanelMathG8ALessons.Visibility == Visibility.Visible)
        {
            if (MathTermMode == 1) { RefreshSpringLessonView(); } else { RefreshLessonView(); }
        }
        _win.SyncUnifiedChrome();
        BindingEngine.Flush();
    }

    public void OpenKnowledgeMap()
    {
        if (_win.Catalog != null) { _win.Catalog.OpenSubjectShelf(2); }
    }

    private void StepCoachSection(int delta)
    {
        if (MathTermMode == 2)
        {
            OpenGrade9CoachForCapstone(_capIdx + delta); return;
        }
        if (MathTermMode == 1)
        {
            int next = StoreB.Section + delta;
            if (next < 0) { next = 0; }
            if (next > 22) { next = 22; }
            OpenSpringLesson(next);
            OpenSpringCoachForSection(next);
        }
        else
        {
            int next = Store.Section + delta;
            if (next < 0) { next = 0; }
            if (next > 18) { next = 18; }
            OpenLesson(next);
            OpenCoachForSection(next);
        }
    }

    public void ToggleMathSemester()
    {
        MathTermMode = MathTermMode == 0 ? 1 : 0;
        if (MathTermMode == 1) { OpenSpringLesson(StoreB.Section); }
        else { OpenLesson(Store.Section); }
    }

    public void OpenCurrentLesson()
    {
        if (MathTermMode == 2)
        {
            OpenGrade9Capstone(_capIdx); return;
        }
        if (MathTermMode == 1) { OpenSpringLesson(StoreB.Section); }
        else { OpenLesson(Store.Section); }
    }

    public void OpenCurrentCoach()
    {
        if (MathTermMode == 2)
        {
            OpenGrade9CoachForCapstone(_capIdx); return;
        }
        if (MathTermMode == 1) { OpenSpringCoachForSection(StoreB.Section); }
        else { OpenCoachForSection(Store.Section); }
        var stage = _win.MathLessonStage;
        if (stage != null && _win.MathCanvas != null && stage.Chapter == Chapter && stage.SubMode == SubMode)
        {
            stage.AutoPlay = false;
            CaseIndex = stage.CaseIndex;
            PoseParam = stage.PoseParam;
            AuxLineReveal = stage.AuxLineReveal;
            _win.MathCanvas.AutoPlay = false;
            _win.MathCanvas.HasCustomDrag = false;
            SyncCanvas();
        }
    }

    public void StepLesson(int delta)
    {
        if (MathTermMode == 1)
        {
            int nextB = StoreB.Section + delta;
            if (nextB >= 0 && nextB < 23) { OpenSpringLesson(nextB); }
        }
        else
        {
            int nextA = Store.Section + delta;
            if (nextA >= 0 && nextA < 19) { OpenLesson(nextA); }
        }
    }

    public void OpenLesson(int sec)
    {
        MathTermMode = 0;
        _win.SubjectMode = 2;
        SyncTermLabels();
        Store.SelectSection(sec);
        _win.HideAllPanels();
        if (_win.PanelMathG8ALessons != null) { _win.PanelMathG8ALessons.Visibility = Visibility.Visible; }
        if (_win.MathStudyFeedback != null) { _win.MathStudyFeedback.Text = "选择上方任一选项即可检验理解并查看解析。"; }
        RefreshLessonView();
        _win.SyncUnifiedChrome();
        BindingEngine.Flush();
    }

    public void OpenSpringLesson(int sec)
    {
        MathTermMode = 1;
        _win.SubjectMode = 2;
        SyncTermLabels();
        StoreB.SelectSection(sec);
        _win.HideAllPanels();
        if (_win.PanelMathG8ALessons != null) { _win.PanelMathG8ALessons.Visibility = Visibility.Visible; }
        if (_win.MathStudyFeedback != null) { _win.MathStudyFeedback.Text = "选择上方任一选项即可检验理解并查看解析。"; }
        RefreshSpringLessonView();
        _win.SyncUnifiedChrome();
        BindingEngine.Flush();
    }

    public void OpenCapstone(int idx)
    {
        MathTermMode = 0;
        _win.SubjectMode = 2;
        SyncTermLabels();
        if (idx < 0) { idx = 0; }
        if (idx > 8) { idx = 8; }
        _capIdx = idx;
        _capStep = 0;
        Store.CapstoneIndex = idx;
        ActiveCapstoneId = idx + 1;
        MathCapstoneModel m = MathCapstoneModel.ForFall(idx);
        _win.HideAllPanels();
        if (_win.PanelMathG8ACapstone != null) { _win.PanelMathG8ACapstone.Visibility = Visibility.Visible; }
        PopulateCapstoneView(m, Store.CapstoneEvidence[idx], "四维压轴素养自评：审题译码 → 辅助线/模型构造 → 规范推理 → 分类完备安检", "已存档八上压轴复盘笔记 ✓", "待记录八上压轴解题复盘与安检结论");
        _win.SyncUnifiedChrome();
        BindingEngine.Flush();
    }

    public void OpenSpringCapstone(int idx)
    {
        MathTermMode = 1;
        _win.SubjectMode = 2;
        SyncTermLabels();
        if (idx < 0) { idx = 0; }
        if (idx > 5) { idx = 5; }
        _capIdx = idx;
        _capStep = 0;
        StoreB.CapstoneIndex = idx;
        ActiveCapstoneId = 10 + idx;
        MathCapstoneModel m = MathCapstoneModel.ForSpring(idx);
        _win.HideAllPanels();
        if (_win.PanelMathG8ACapstone != null) { _win.PanelMathG8ACapstone.Visibility = Visibility.Visible; }
        PopulateCapstoneView(m, StoreB.CapstoneEvidence[idx], "八下压轴四维复盘：审题译码 → 模型/双分支破局 → 规范步骤 → 增根/象限/符号完备安检", "已存档八下压轴笔记 ✓", "待记录八下压轴解题复盘");
        _win.SyncUnifiedChrome();
        BindingEngine.Flush();
    }

    private void PopulateCapstoneView(MathCapstoneModel m, string savedNote, string submitGuide, string savedText, string emptyText)
    {
        if (m == null) { return; }
        if (_win.MathCapTitle != null) { _win.MathCapTitle.Text = m.Title; }
        if (_win.BtnMathCap0 != null) { _win.BtnMathCap0.Opacity = _capIdx == 0 ? 1.0f : 0.68f; }
        if (_win.BtnMathCap1 != null) { _win.BtnMathCap1.Opacity = _capIdx == 1 ? 1.0f : 0.68f; }
        if (_win.BtnMathCap2 != null) { _win.BtnMathCap2.Opacity = _capIdx == 2 ? 1.0f : 0.68f; }
        if (_win.BtnMathCap3 != null) { _win.BtnMathCap3.Opacity = _capIdx == 3 ? 1.0f : 0.68f; }
        if (_win.BtnMathCap4 != null) { _win.BtnMathCap4.Opacity = _capIdx == 4 ? 1.0f : 0.68f; }
        if (_win.BtnMathCap5 != null) { _win.BtnMathCap5.Opacity = _capIdx == 5 ? 1.0f : 0.68f; }
        if (_win.BtnMathCap6 != null) { _win.BtnMathCap6.Opacity = _capIdx == 6 ? 1.0f : 0.68f; }
        if (_win.BtnMathCap7 != null) { _win.BtnMathCap7.Opacity = _capIdx == 7 ? 1.0f : 0.68f; }
        if (_win.BtnMathCap8 != null) { _win.BtnMathCap8.Opacity = _capIdx == 8 ? 1.0f : 0.68f; }
        if (_win.MathCapExamTag != null) { _win.MathCapExamTag.Text = m.ExamTag; }
        if (_win.MathCapTask != null) { _win.MathCapTask.Text = m.ProblemStem; }
        if (_win.MathCapCrossLink != null) { _win.MathCapCrossLink.Text = "知识脉络与跨科联动：" + m.CrossLink; }
        if (_win.MathCapSubmit != null) { _win.MathCapSubmit.Text = submitGuide; }
        if (_win.MathCapInput != null) { _win.MathCapInput.Text = savedNote; }
        if (_win.MathCapStatus != null) { _win.MathCapStatus.Text = savedNote != "" ? savedText : emptyText; }

        if (_win.MathCapDiagramStage != null)
        {
            _win.MathCapDiagramStage.Chapter = m.Chapter;
            _win.MathCapDiagramStage.CapstoneId = m.CapstoneId;
            _win.MathCapDiagramStage.CurrentStage = 2;
            _win.MathCapDiagramStage.AuxLineReveal = true;
            _win.MathCapDiagramStage.CounterExampleOn = false;
            _win.MathCapDiagramStage.CaseIndex = 0;
            _win.MathCapDiagramStage.PoseParam = 0.25f;
            _win.MathCapDiagramStage.CounterExampleLabel = "";
            _win.MathCapDiagramStage.InvalidateDraw();
        }
        if (m.Quiz.Length >= 6)
        {
            if (_win.MathCapQuizStem != null) { _win.MathCapQuizStem.Text = m.Quiz[0]; }
            _win.MathCapQuizLabel0 = "A. " + m.Quiz[1];
            _win.MathCapQuizLabel1 = "B. " + m.Quiz[2];
            _win.MathCapQuizLabel2 = "C. " + m.Quiz[3];
            if (_win.MathCapQuizFeedback != null) { _win.MathCapQuizFeedback.Text = "选出答案后立即显示同源压轴变式完整解析！"; }
        }
        SelectCapstoneStep(0);
    }

    public void SelectCapstoneStep(int step)
    {
        if (step < 0 || step > 3) { step = 0; }
        _capStep = step;
        if (_win.BtnMathCapStep0 != null) { _win.BtnMathCapStep0.Opacity = step == 0 ? 1.0f : 0.68f; }
        if (_win.BtnMathCapStep1 != null) { _win.BtnMathCapStep1.Opacity = step == 1 ? 1.0f : 0.68f; }
        if (_win.BtnMathCapStep2 != null) { _win.BtnMathCapStep2.Opacity = step == 2 ? 1.0f : 0.68f; }
        if (_win.BtnMathCapStep3 != null) { _win.BtnMathCapStep3.Opacity = step == 3 ? 1.0f : 0.68f; }
        MathCapstoneModel m = ActiveCapstoneId > 0 ? MathCapstoneModel.ById(ActiveCapstoneId) : MathCapstoneModel.ForFall(_capIdx);
        if (_win.MathCapAnalysisText != null && m != null)
        {
            if (step == 0) { _win.MathCapAnalysisText.Text = m.StepDecode; }
            else if (step == 1) { _win.MathCapAnalysisText.Text = m.StepStrategy; }
            else if (step == 2) { _win.MathCapAnalysisText.Text = m.StepSolution; }
            else { _win.MathCapAnalysisText.Text = m.StepPitfall; }
        }
        if (_win.MathCapDiagramStage != null)
        {
            _win.MathCapDiagramStage.CurrentStage = step + 1;
            _win.MathCapDiagramStage.AuxLineReveal = step >= 1;
            _win.MathCapDiagramStage.CounterExampleOn = step == 3;
            _win.MathCapDiagramStage.CounterExampleLabel = step == 3 ? "压轴避坑与死胡同安检模式：核对高危扣分点！" : "";
            _win.MathCapDiagramStage.InvalidateDraw();
        }
        BindingEngine.Flush();
    }

    public void ToggleCapDiagramAux()
    {
        if (_win.MathCapDiagramStage == null) { return; }
        _win.MathCapDiagramStage.AuxLineReveal = !_win.MathCapDiagramStage.AuxLineReveal;
        _win.MathCapDiagramStage.CounterExampleOn = false;
        _win.MathCapDiagramStage.InvalidateDraw();
        BindingEngine.Flush();
    }

    public void ToggleCapDiagramCase()
    {
        if (_win.MathCapDiagramStage == null) { return; }
        _win.MathCapDiagramStage.CaseIndex = _win.MathCapDiagramStage.CaseIndex == 0 ? 1 : 0;
        _win.MathCapDiagramStage.PoseParam = _win.MathCapDiagramStage.CaseIndex == 1 ? 0.8f : 0.2f;
        _win.MathCapDiagramStage.InvalidateDraw();
        BindingEngine.Flush();
    }

    public void ToggleCapDiagramCounter()
    {
        if (_win.MathCapDiagramStage == null) { return; }
        _win.MathCapDiagramStage.CounterExampleOn = !_win.MathCapDiagramStage.CounterExampleOn;
        _win.MathCapDiagramStage.CounterExampleLabel = _win.MathCapDiagramStage.CounterExampleOn ? "压轴死胡同 / 高频漏解警示已开启！" : "";
        _win.MathCapDiagramStage.InvalidateDraw();
        BindingEngine.Flush();
    }

    public void AnswerCapstoneQuiz(int choiceIdx)
    {
        MathCapstoneModel m = ActiveCapstoneId > 0 ? MathCapstoneModel.ById(ActiveCapstoneId) : MathCapstoneModel.ForFall(_capIdx);
        if (m == null || m.Quiz.Length < 6) { return; }
        int passIdx = m.Quiz[4] == "0" ? 0 : (m.Quiz[4] == "1" ? 1 : 2);
        if (_win.MathCapQuizFeedback != null)
        {
            _win.MathCapQuizFeedback.Text = choiceIdx == passIdx
                ? ("✓ 压轴变式答对了！解析：" + m.Quiz[5])
                : ("✘ 落入压轴易错坑！正确解析：" + m.Quiz[5]);
        }
        BindingEngine.Flush();
    }

    public void OpenGrade9Capstone(int idx)
    {
        MathTermMode = 2;
        _win.SubjectMode = 2;
        SyncTermLabels();
        if (idx < 0) { idx = 0; }
        if (idx > 7) { idx = 7; }
        _capIdx = idx;
        _capStep = 0;
        ActiveCapstoneId = 16 + idx;
        MathCapstoneModel m = MathCapstoneModel.ForGrade9(idx);
        _win.HideAllPanels();
        if (_win.PanelMathG8ACapstone != null) { _win.PanelMathG8ACapstone.Visibility = Visibility.Visible; }
        PopulateCapstoneView(m, Grade9Notes[idx], "九年级中考压轴四维自评：审题译码 → 辅助线/轨迹构造 → 中考满分步骤 → 分类与定义域安检", "已存档九年级中考压轴笔记", "待记录中考压轴解题复盘");
        _win.SyncUnifiedChrome();
        BindingEngine.Flush();
    }

    public void OpenGrade9CoachForCapstone(int capIdx)
    {
        if (capIdx < 0) { capIdx = 0; }
        if (capIdx > 7) { capIdx = 7; }
        _capIdx = capIdx;
        MathCapstoneModel m = MathCapstoneModel.ForGrade9(capIdx);
        MathTermMode = 2;
        _win.SubjectMode = 2;
        Chapter = 12;
        SubMode = 0;
        ActiveCapstoneId = m.CapstoneId;
        ResetCoachInteractiveState();
        AuxLineReveal = true;
        CoreClient.SwitchCoach(m.CoachId, 12);
        ActiveTag = m.CoachId;
        ShowCoachPanel();
        if (_win.MathTutorMsg != null) { _win.MathTutorMsg.Text = m.StepDecode; }
        BindingEngine.Flush();
    }

    public void SaveCapstoneEvidence()
    {
        string text = _win.MathCapInput != null ? _win.MathCapInput.Text : "";
        if (MathTermMode == 2)
        {
            Grade9Notes[_capIdx] = text;
            if (_win.MathCapStatus != null) { _win.MathCapStatus.Text = "已保存九年级中考压轴复盘笔记 ✓"; }
        }
        else if (MathTermMode == 1)
        {
            StoreB.CapstoneEvidence[_capIdx] = text;
            StoreB.MarkDirty();
            if (_win.MathCapStatus != null) { _win.MathCapStatus.Text = "已保存至 enjoyclass-math-g8b-v1 ✓"; }
        }
        else
        {
            Store.CapstoneEvidence[_capIdx] = text;
            Store.MarkDirty();
            if (_win.MathCapStatus != null) { _win.MathCapStatus.Text = "已保存至 enjoyclass-math-g8a-v1 ✓"; }
        }
        BindingEngine.Flush();
    }

    public void OpenCoachForSection(int sec)
    {
        MathTermMode = 0;
        Store.SelectSection(sec);
        int ch = Store.CurrentLesson.Chapter;
        int sub = sec - Store.ChapterStartFor(sec);
        OpenCoach(ch, sub);
    }

    public void OpenSpringCoachForSection(int sec)
    {
        MathTermMode = 1;
        StoreB.SelectSection(sec);
        int ch = StoreB.CurrentLesson.Chapter;
        int sub = sec - StoreB.ChapterStartFor(sec);
        OpenSpringCoach(ch, sub);
    }

    public void OpenCoachForCapstone(int capIdx)
    {
        if (capIdx < 0) { capIdx = 0; }
        if (capIdx > 8) { capIdx = 8; }
        _capIdx = capIdx;
        MathCapstoneModel m = MathCapstoneModel.ForFall(capIdx);
        MathTermMode = 0;
        _win.SubjectMode = 2;
        Chapter = m.Chapter;
        SubMode = 0;
        ActiveCapstoneId = m.CapstoneId;
        ResetCoachInteractiveState();
        AuxLineReveal = true;
        CoreClient.SwitchCoach(m.CoachId, Chapter);
        ActiveTag = PrimaryTagFor(Chapter, 0);
        ShowCoachPanel();
        if (_win.MathTutorMsg != null) { _win.MathTutorMsg.Text = m.StepDecode; }
        BindingEngine.Flush();
    }

    public void OpenSpringCoachForCapstone(int capIdx)
    {
        if (capIdx < 0) { capIdx = 0; }
        if (capIdx > 5) { capIdx = 5; }
        _capIdx = capIdx;
        MathCapstoneModel m = MathCapstoneModel.ForSpring(capIdx);
        MathTermMode = 1;
        _win.SubjectMode = 2;
        Chapter = m.Chapter;
        SubMode = 0;
        ActiveCapstoneId = m.CapstoneId;
        ResetCoachInteractiveState();
        AuxLineReveal = true;
        CoreClient.SwitchCoach(m.CoachId, Chapter);
        ActiveTag = PrimaryTagForSpring(Chapter, 0);
        ShowCoachPanel();
        if (_win.MathTutorMsg != null) { _win.MathTutorMsg.Text = m.StepDecode; }
        BindingEngine.Flush();
    }

    public void OpenCoach(int ch, int sub)
    {
        MathTermMode = 0;
        _win.SubjectMode = 2;
        Chapter = ch < 1 ? 1 : (ch > 5 ? 5 : ch);
        SubMode = sub < 0 ? 0 : sub;
        int sec = 0;
        while (sec < 19)
        {
            MathFallLesson fl = MathFallLesson.At(sec);
            if (fl != null && fl.Chapter == Chapter) { int idx = sec + SubMode; if (idx < 19 && MathFallLesson.At(idx).Chapter == Chapter) { sec = idx; } break; }
            sec = sec + 1;
        }
        Store.SelectSection(sec);
        ActiveCapstoneId = 0;
        ResetCoachInteractiveState();
        string cid = Store.CurrentLesson != null ? Store.CurrentLesson.CoachId : "math_ch01_tri_seg_angle";
        CoreClient.SwitchCoach(cid, Chapter);
        ActiveTag = PrimaryTagFor(Chapter, SubMode);
        ShowCoachPanel();
    }

    public void OpenSpringCoach(int ch, int sub)
    {
        MathTermMode = 1;
        _win.SubjectMode = 2;
        Chapter = ch < 6 ? 6 : (ch > 11 ? 11 : ch);
        SubMode = sub < 0 ? 0 : sub;
        int sec = 0;
        while (sec < 23)
        {
            MathSpringLesson sl = MathSpringLesson.At(sec);
            if (sl != null && sl.Chapter == Chapter) { int idx = sec + SubMode; if (idx < 23 && MathSpringLesson.At(idx).Chapter == Chapter) { sec = idx; } break; }
            sec = sec + 1;
        }
        StoreB.SelectSection(sec);
        ActiveCapstoneId = 0;
        ResetCoachInteractiveState();
        string cid = StoreB.CurrentLesson != null ? StoreB.CurrentLesson.CoachId : "math_ch06_stat_survey";
        CoreClient.SwitchCoach(cid, Chapter);
        ActiveTag = PrimaryTagForSpring(Chapter, SubMode);
        ShowCoachPanel();
    }

    private void ResetCoachInteractiveState()
    {
        PendingSet = "";
        if (_win.TxtMathSlotAnswer != null) { _win.TxtMathSlotAnswer.Text = ""; }
        CurrentStage = 1;
        PoseParam = 0.0f;
        AuxLineReveal = false;
        CounterExampleOn = false;
        CaseIndex = 0;
        _hintTier = 0;
    }

    private void ShowCoachPanel()
    {
        string task = ProofTask();
        _win.MathProofPanel.Visibility = task == "" ? Visibility.Collapsed : Visibility.Visible;
        _win.MathProofInput.Text = "";
        _win.MathProofFeedback.Text = "";
        _win.MathProofFormat.Text = "格式  条件等式（逗号分隔）；顶点关系；判定依据。角用 ∠ 或 @，全等用 =，相似用 ~。";
        if (task == "fold") { _win.MathProofTask.Text = "在射线 AD 上取 AE=AB，用公共边 AC 和角平分线证明 BC=EC。"; }
        if (task == "cut") { _win.MathProofTask.Text = "截长补短，在 AC 上取 AE=AB，利用公共边 AD 证明 BD=ED。"; }
        if (task == "mirror") { _win.MathProofTask.Text = "X 是 A 的镜像，AX 交镜面于 H。利用公共边 HP 和直角证明 AP=XP。"; }
        if (task == "midpoint")
        {
            _win.MathProofTask.Text = "用中位线定理证明 EFGH 是平行四边形，并写出周长。";
            _win.MathProofFormat.Text = "格式  对边平行式（用 //）；同组对边等式；周长表达式。";
        }
        if (task == "tangent")
        {
            _win.MathProofTask.Text = "D 在圆上，利用等腰 △AOD 与角平分线证明 DE 为切线。";
            _win.MathProofFormat.Text = "格式  内错角等式（角用 @）；平行式（用 //）；垂直式（用 # 或 ⊥）。";
        }
        if (task == "included") { _win.MathProofTask.Text = "补一对夹角，写出两个三角形全等的三项条件与证明。"; }
        if (task == "median") { _win.MathProofTask.Text = "倍长中线至 E，证明含 AC 和 EB 的两个三角形全等。推进姿态可练习翻折。"; }
        if (task == "rotation") { _win.MathProofTask.Text = "手拉手构型，利用公共顶点 O 证明 AC 与 BD 所在三角形全等。"; }
        if (task == "perpendicular") { _win.MathProofTask.Text = "一线三垂直，写出 D、E 处直角相等、A 处锐角对应关系与等长斜边。"; }
        if (task == "altitude") { _win.MathProofTask.Text = "射影定理，写出 D 处两直角及 ∠ACD 的对应角，证明两个小三角形相似。"; }
        if (task == "inversion") { _win.MathProofTask.Text = "阿氏圆，在 OB 上取 Q，利用 OP/OB 与夹角证明两个三角形相似。"; }
        _win.MathBackLessonCaption = MathTermMode == 2 ? "返回当前专题" : "返回本节课程";
        _win.MathSubPrevCaption = MathTermMode == 2 ? "← 上一题" : "← 上一课";
        _win.MathSubNextCaption = MathTermMode == 2 ? "下一题 →" : "下一课 →";
        _win.MathCoachTransferCaption = MathTermMode == 2 ? "进入本专题变式自测 →" : "同源变式题库验收（消解迷思）→";
        _win.HideAllPanels();
        if (_win.PanelMathG8ACoach != null) { _win.PanelMathG8ACoach.Visibility = Visibility.Visible; }
        if (_win.MathAiDrawerPanel != null) { _win.MathAiDrawerPanel.Visibility = Visibility.Collapsed; }
        SyncCoachChrome();
        SyncCanvas();
        _win.SyncUnifiedChrome();
        BindingEngine.Flush();
    }

    private string PrimaryTagFor(int ch, int sub)
    {
        if (ch == 1)
        {
            if (sub == 0) { return "M_MATH_TRI_ALTITUDE_OUT"; }
            if (sub == 1) { return "M_MATH_CONG_VERTEX_ORDER"; }
            if (sub == 2) { return "M_MATH_CONG_SSA_AAA"; }
            if (sub == 3) { return "M_MATH_SHORTEST_PATH_SAME"; }
            return "M_MATH_ISO_CASE_OMIT";
        }
        if (ch == 2)
        {
            if (sub == 0) { return "M_MATH_SQRT_ARITH_CONFUSE"; }
            if (sub == 1) { return "M_MATH_CBRT_SIGN_CONFUSE"; }
            if (sub == 2) { return "M_MATH_IRRATIONAL_FRAC_PI"; }
            return "M_MATH_APPROX_TRAILING_ZERO";
        }
        if (ch == 3)
        {
            if (sub == 0) { return "M_MATH_PYTH_HYPOT_ASSUME"; }
            if (sub == 1) { return "M_MATH_PYTH_MAX_SIDE_CHECK"; }
            return "M_MATH_PYTH_FOLD_EQ_MISS";
        }
        if (ch == 4) { return sub == 0 ? "M_MATH_COORD_AXIS_DIST_SWAP" : "M_MATH_COORD_SYM_SHIFT_SIGN"; }
        if (sub == 0) { return "M_MATH_FUNC_MULTI_Y_DOMAIN"; }
        if (sub == 1) { return "M_MATH_LINEAR_K_ZERO_MISS"; }
        if (sub == 2) { return "M_MATH_LINEAR_KB_SHIFT_RULE"; }
        if (sub == 3) { return "M_MATH_PIECEWISE_SLOPE_ORIGIN"; }
        return "M_MATH_INEQ_GRAPH_ABOVE_X";
    }

    private string PrimaryTagForSpring(int ch, int sub)
    {
        if (ch == 6) { return sub == 3 ? "M_MATH_STAT_HIST_BOUND" : (sub == 0 ? "M_MATH_STAT_SAMPLE_SIZE" : ""); }
        if (ch == 7) { return sub == 2 ? "M_MATH_PROB_SMALL_TRIAL" : ""; }
        if (ch == 8)
        {
            if (sub == 0) { return "M_MATH_ROT_ANGLE_MISIDENT"; }
            if (sub == 2) { return "M_MATH_PARA_DIAG_CRIT"; }
            if (sub == 3) { return "M_MATH_RECT_RHOMB_PREM"; }
            if (sub == 4) { return "M_MATH_MIDLINE_AUX_MISS"; }
            return "";
        }
        if (ch == 9)
        {
            if (sub == 0) { return "M_MATH_FRAC_ZERO_DENOM"; }
            if (sub == 2) { return "M_MATH_FRAC_DROP_DENOM"; }
            if (sub == 4) { return "M_MATH_FRAC_EQ_NO_SOL_2CASE"; }
            return "";
        }
        if (ch == 10) { return sub == 1 ? "M_MATH_INV_LIN_4INTERVALS" : ""; }
        if (sub == 0) { return "M_MATH_RAD_HIDDEN_SIGN"; }
        if (sub == 2) { return "M_MATH_RAD_ADD_UNDER_ROOT"; }
        return "";
    }

    private MathMisconceptionBook ActiveBook()
    {
        return MathTermMode == 1 ? BookB : Book;
    }

    private MathLessonCoachSpec ActiveCoachSpec()
    {
        if (ActiveCapstoneId > 0) { return MathLessonCoachSpec.ForCapstone(ActiveCapstoneId); }
        if (MathTermMode == 1) { return MathLessonCoachSpec.ForSpring(StoreB.Section); }
        return MathLessonCoachSpec.ForFall(Store.Section);
    }

    private void SyncCoachChrome()
    {
        MathLessonCoachSpec spec = ActiveCoachSpec();
        if (_win.MathCoachProblemStem != null && spec != null) { _win.MathCoachProblemStem.Text = spec.ProblemStem; }
        if (_win.MathCoachSlotPrompt != null && spec != null) { _win.MathCoachSlotPrompt.Text = spec.SlotPrompt; }

        if (ActiveCapstoneId > 0)
        {
            MathCapstoneModel cm = MathCapstoneModel.ById(ActiveCapstoneId);
            if (_win.MathCoachHeader != null) { _win.MathCoachHeader.Text = cm.Title; }
            if (_win.MathTheoremToolbox != null) { _win.MathTheoremToolbox.Text = cm.ExamTag + "\n" + cm.CrossLink; }
            if (_win.MathTagBadge != null) { _win.MathTagBadge.Text = cm.CoachId + " · 压轴四阶教练"; }
            if (_win.BtnMathCrossPhysics != null) { _win.BtnMathCrossPhysics.Visibility = Visibility.Collapsed; }
            _win.MathPredPromptText = "压轴专题四阶拆解（先做预判，再按①译码→②辅助线→③核验终值通关）：";
            _win.MathPredALabel = "直觉速答（测坑）";
            _win.MathPredBLabel = "分步模型破局";
            return;
        }
        if (_win.MathCoachHeader != null)
        {
            _win.MathCoachHeader.Text = MathTermMode == 1
                ? (StoreB.CurrentLesson != null ? StoreB.CurrentLesson.Title : "八下数学教练台")
                : (Store.CurrentLesson != null ? Store.CurrentLesson.Title : "八上数学教练台");
        }
        if (_win.MathTheoremToolbox != null)
        {
            if (MathTermMode == 1)
            {
                if (Chapter <= 7) { _win.MathTheoremToolbox.Text = "【八下 Stage 6-7】普查抽样 · 样本容量纯数字 · 直方图上限不在内 [a,b) · 大数频率收敛"; }
                else if (Chapter == 8) { _win.MathTheoremToolbox.Text = "【八下 Stage 8】旋转中心射线角 · 中心对称 · 平行四边形五判定 · 矩形菱形必先平行 · 中位线折半平行"; }
                else if (Chapter == 9) { _win.MathTheoremToolbox.Text = "【八下 Stage 9】分式有意义/值为0 · 通分保值禁丢分母 · 分式方程验增根 · 含参无解双分支"; }
                else if (Chapter == 10) { _win.MathTheoremToolbox.Text = "【八下 Stage 10】反比例 xy=k · 象限内单调性 · 矩形|k|与三角形|k|/2 · 含 y 轴四区间不等式"; }
                else { _win.MathTheoremToolbox.Text = "【八下 Stage 11】二次根式双非负 · 隐含符号留负号 -√(-a) · 分母有理化 · 同类二次根式合并"; }
            }
            else
            {
                int stage = MathCoreClient.UnlockStageForChapter(Chapter);
                if (stage == 1) { _win.MathTheoremToolbox.Text = "【已解锁 Stage 1】三边不等式 · 内外角 · 全等五判定(禁SSA) · 中垂线/角平分线 · 等腰三线合一\n【锁定】勾股定理(第3章) · 坐标系(第4章) · 一次函数(第5章)"; }
                else if (stage == 2) { _win.MathTheoremToolbox.Text = "【已解锁 Stage 1-2】三角形全等 + 平方根/算术平方根 · 立方根 · 实数数轴 · 近似值"; }
                else if (stage == 3) { _win.MathTheoremToolbox.Text = "【已解锁 1–3 章】三角形 + 实数 + 勾股定理/逆定理/弦图/折叠方程"; }
                else if (stage == 4) { _win.MathTheoremToolbox.Text = "【已解锁 Stage 1-4】三角形 + 实数 + 勾股 + 平面直角坐标系/对称平移/外接矩形割补"; }
                else { _win.MathTheoremToolbox.Text = "【已解锁 Stage 1-5】八上全册定理箱：全等 · 实数 · 勾股 · 坐标 · 一次函数与两圆一线"; }
            }
        }
        MathMisconceptionEntry entry = ActiveBook().Find(ActiveTag);
        if (_win.MathTagBadge != null && ActiveCapstoneId == 0)
        {
            string stCn = entry != null ? (entry.Status == "CLEARED" ? "已掌握" : (entry.Status == "ACTIVE" ? "待攻克" : (entry.Status == "COUNTER_EVIDENCE_OBSERVED" ? "待验收" : (entry.Status == "RELAPSED" ? "复发" : "探索中")))) : "探索中";
            _win.MathTagBadge.Text = entry != null ? (entry.ShortTitle + " · " + stCn) : "四阶拆解教练";
        }
        if (_win.BtnMathCrossPhysics != null)
        {
            bool hasPhy = entry != null && entry.PhysicsLinkId != "";
            _win.BtnMathCrossPhysics.Visibility = hasPhy ? Visibility.Visible : Visibility.Collapsed;
        }
        SyncPredictionPrompt();
    }

    private void SyncPredictionPrompt()
    {
        if (ActiveCapstoneId > 0) { return; }
        if (MathTermMode == 1)
        {
            if (StoreB.Section == 10)
            {
                _win.MathPredPromptText = "8.4 ★ 硬门禁盲测：对角线互相垂直的四边形一定是菱形吗？";
                _win.MathPredALabel = "一定是菱形";
                _win.MathPredBLabel = "不一定（普通筝形反例）";
            }
            else if (StoreB.Section == 16)
            {
                _win.MathPredPromptText = "9.5 ★ 硬门禁盲测：含参分式方程 (m-1)x=2（公分母 x-1）无解，参数 m 有几种情况？";
                _win.MathPredALabel = "仅增根 1 种 (m=3)";
                _win.MathPredBLabel = "双分支 2 种 (m=1 或 3)";
            }
            else if (StoreB.Section == 18)
            {
                _win.MathPredPromptText = "10.2 ★ 硬门禁盲测：A(-2,y1), B(3,y2) 在 y=-6/x 上，因 k<0 所以 y1 < y2 对吗？";
                _win.MathPredALabel = "对，y 随 x 增大而增大";
                _win.MathPredBLabel = "错，跨象限 y1>0>y2";
            }
            else if (StoreB.Section == 20)
            {
                _win.MathPredPromptText = "11.1 ★ 硬门禁盲测：把 a√(-1/a) 移入根号化简的结果带不带负号？";
                _win.MathPredALabel = "不带负号 √(-a)";
                _win.MathPredBLabel = "必带负号 -√(-a)";
            }
            else
            {
                _win.MathPredPromptText = "八下四阶拆解：先做直觉预判，再译码条件并验证反例图层：";
                _win.MathPredALabel = "直觉速判";
                _win.MathPredBLabel = "分步译码验真";
            }
            return;
        }
        if (Store.Section == 2)
        {
            _win.MathPredPromptText = "1.3 ★ 硬门禁盲测：两边和一边的对角（SSA）分别相等的两个三角形一定全等吗？";
            _win.MathPredALabel = "一定全等";
            _win.MathPredBLabel = "不一定（有反例）";
        }
        else if (Store.Section == 4)
        {
            _win.MathPredPromptText = "1.5 ★ 硬门禁盲测：等腰三角形两边长为 3 和 7，其周长有几个合法解？";
            _win.MathPredALabel = "2 个解 (13 或 17)";
            _win.MathPredBLabel = "仅 1 个解 (17)";
        }
        else if (Store.Section == 5)
        {
            _win.MathPredPromptText = "2.1 ★ 硬门禁盲测：√16 的平方根等于多少？";
            _win.MathPredALabel = "±4";
            _win.MathPredBLabel = "±2 (先算√16=4)";
        }
        else if (Store.Section == 9)
        {
            _win.MathPredPromptText = "3.1 ★ 硬门禁盲测：直角三角形两边长为 3 和 4，第三边长是？";
            _win.MathPredALabel = "只能是 5";
            _win.MathPredBLabel = "5 或 √7（双解）";
        }
        else if (Store.Section == 18)
        {
            _win.MathPredPromptText = "5.5 ★ 硬门禁盲测：交点 P(-1,2) 左侧 l1 高于 l2，kx+b > mx+n 解集？";
            _win.MathPredALabel = "y > 2";
            _win.MathPredBLabel = "x < -1（看 x 轴）";
        }
        else
        {
            _win.MathPredPromptText = "先做直觉预判，再按 ①审题译码 → ②破题策略 → ③推理填空 完成拆解：";
            _win.MathPredALabel = "直接套直觉";
            _win.MathPredBLabel = "分步译码验真";
        }
    }

    public void SyncCanvas()
    {
        if (_win.MathCanvas == null) { return; }
        _win.MathCanvas.WorkbenchMode = true;
        _win.MathCanvas.Chapter = Chapter;
        _win.MathCanvas.SubMode = SubMode;
        _win.MathCanvas.CapstoneId = ActiveCapstoneId;
        _win.MathCanvas.CurrentStage = CurrentStage;
        _win.MathCanvas.PoseParam = PoseParam;
        _win.MathCanvas.ClueHighlight = CurrentStage >= 1;
        _win.MathCanvas.AuxLineReveal = AuxLineReveal;
        _win.MathCanvas.CounterExampleOn = CounterExampleOn;
        _win.MathCanvas.CaseIndex = CaseIndex;
        if (MathTermMode == 2)
        {
            MathCapstoneModel gm = MathCapstoneModel.ForGrade9(_capIdx);
            _win.MathCanvas.LessonTitle = gm != null ? gm.Title : "中考压轴专题";
            _win.MathCanvas.LessonSubtitle = "九年级中考压轴 · 互动探索画板";
        }
        else if (MathTermMode == 1)
        {
            _win.MathCanvas.LessonTitle = StoreB.CurrentLesson != null ? EditionTitle(StoreB.CurrentLesson.CoachId, StoreB.CurrentLesson.Title) : "八下数学";
            _win.MathCanvas.LessonSubtitle = "八年级下册 · 参数与几何直操";
        }
        else
        {
            _win.MathCanvas.LessonTitle = Store.CurrentLesson != null ? EditionTitle(Store.CurrentLesson.CoachId, Store.CurrentLesson.Title) : "八上数学";
            _win.MathCanvas.LessonSubtitle = "八年级上册 · 参数与几何直操";
        }
        _win.MathCanvas.CounterExampleLabel = CounterExampleOn
            ? (ActiveCapstoneId > 0 ? "压轴避坑反例层：请核对典型漏解、超纲或死胡同构造！" : ("已触发 " + ActiveTag + " 反例证伪层，请对照配图修正策略！"))
            : "";
        _win.MathCanvas.InvalidateDraw();
    }

    public void StepDecodeClue()
    {
        if (CurrentStage < 2) { CurrentStage = 2; }
        CoreClient.DispatchAction(CoreClient.ActiveCoachId, Chapter, "clue_primary", "decode_clue", 1.0f, "译码题干关键等量/约束条件");
        MathLessonCoachSpec spec = ActiveCoachSpec();
        if (_win.MathTutorMsg != null && spec != null) { _win.MathTutorMsg.Text = spec.DecodeCue; }
        SyncCanvas();
        BindingEngine.Flush();
    }

    public void ToggleAuxStrategy()
    {
        AuxLineReveal = !AuxLineReveal;
        CounterExampleOn = false;
        if (AuxLineReveal && CurrentStage < 3) { CurrentStage = 3; }
        CoreClient.DispatchAction(CoreClient.ActiveCoachId, Chapter, "aux_line", "select_strategy", 1.0f, "valid_aux_strategy");
        MathLessonCoachSpec spec = ActiveCoachSpec();
        if (_win.MathTutorMsg != null && spec != null)
        {
            _win.MathTutorMsg.Text = AuxLineReveal ? spec.StrategyCue : spec.SolutionText;
        }
        SyncCanvas();
        BindingEngine.Flush();
    }

    public void ToggleCounterExample()
    {
        CounterExampleOn = !CounterExampleOn;
        MathLessonCoachSpec spec = ActiveCoachSpec();
        if (CounterExampleOn)
        {
            if (ActiveTag != "") { ActiveBook().Trigger(ActiveTag); ActiveBook().MarkVisualObserved(ActiveTag); }
            string counterToken = (Chapter == 1 && SubMode == 2 && ActiveCapstoneId == 0) ? "add_ssa" : ("counter_ch" + Chapter + "_" + SubMode);
            CoreClient.DispatchAction(CoreClient.ActiveCoachId, Chapter, "counter_ex", "select_strategy", 0.0f, counterToken);
            if (_win.MathTutorMsg != null && spec != null) { _win.MathTutorMsg.Text = spec.PitfallCue; }
        }
        else if (_win.MathTutorMsg != null)
        {
            _win.MathTutorMsg.Text = "已退出反例态，请结合配图在下方 ③ 推理检验槽提交你的答案。";
        }
        SyncCoachChrome();
        SyncCanvas();
        BindingEngine.Flush();
    }

    private string ProofTask()
    {
        if (ActiveCapstoneId == 1) { return CaseIndex == 1 ? "cut" : (PoseParam >= 0.5f ? "fold" : "median"); }
        if (CaseIndex == 1 && ActiveCapstoneId == 3) { return "mirror"; }
        if (CaseIndex == 1 && ActiveCapstoneId == 11) { return "midpoint"; }
        if (CaseIndex == 1 && ActiveCapstoneId == 17) { return "tangent"; }
        if (ActiveCapstoneId == 2) { return CaseIndex == 0 ? "rotation" : "perpendicular"; }
        if (ActiveCapstoneId == 19) { return "altitude"; }
        if (ActiveCapstoneId == 23 && CaseIndex == 1) { return "inversion"; }
        if (ActiveCapstoneId == 0 && Chapter == 1 && SubMode == 2) { return "included"; }
        return "";
    }

    private string GeometrySlot()
    {
        if (ActiveCapstoneId != 0) { return ""; }
        if (Chapter == 1 && SubMode == 1) { return "order"; }
        if (Chapter == 1 && SubMode == 2) { return "right-criterion"; }
        if (Chapter == 1 && SubMode == 4) { return "iso"; }
        if (Chapter == 3 && SubMode == 0) { return "right-sides"; }
        if (Chapter == 8 && SubMode == 2) { return "parallel"; }
        if (Chapter == 8 && SubMode == 3) { return "bisect"; }
        return "";
    }

    public void SubmitGeometry(bool proof)
    {
        _pendingTask = proof ? ProofTask() : GeometrySlot();
        if (_pendingTask == "") { return; }
        _proofInput = proof;
        _submittedId = ActiveCapstoneId;
        _submittedRaw = proof ? _win.MathProofInput.Text : _win.TxtMathSlotAnswer.Text;
        PendingSet = "proof:" + _pendingTask + "\t" + _submittedRaw.Replace("，", ",").Replace("或", ",").Replace("；", ";");
    }

    public void ApplyGeometryResult(bool passed, string message)
    {
        if (_submittedId != ActiveCapstoneId) { return; }
        if (_proofInput)
        {
            if (ProofTask() != _pendingTask || _win.MathProofInput.Text != _submittedRaw) { return; }
            _win.MathProofFeedback.Text = (passed ? "证明通过。 " : "请修正。 ") + message;
            CounterExampleOn = !passed;
            AuxLineReveal = true;
            if (passed && CurrentStage < 3) { CurrentStage = 3; }
            SyncCanvas();
        }
        else
        {
            if (_win.TxtMathSlotAnswer.Text != _submittedRaw || GeometrySlot() != _pendingTask) { return; }
            ApplySlotResult(ActiveCoachSpec(), _submittedRaw, passed);
            if (!passed) { _win.MathTutorMsg.Text = message; }
        }
        BindingEngine.Flush();
    }

    public void VerifyCoachSlot()
    {
        MathLessonCoachSpec spec = ActiveCoachSpec();
        if (spec == null) { return; }
        string raw = _win.TxtMathSlotAnswer != null ? _win.TxtMathSlotAnswer.Text : "";
        if (raw == null || raw.Trim() == "")
        {
            if (_win.MathTutorMsg != null) { _win.MathTutorMsg.Text = "请先在 ③ 检验框中输入你的推导结果再点击「核验」。"; }
            BindingEngine.Flush();
            return;
        }
        PendingSet = "";
        if (GeometrySlot() != "") { SubmitGeometry(false); return; }
        int id = ActiveCapstoneId;
        if ((id == 4 || id == 5 || id == 7 || id == 8 || id == 11 || id == 12 || id == 14 || id == 17 || id == 18 || id == 20 || id == 23) && raw.Length < 100)
        {
            _submittedId = id;
            _submittedRaw = raw;
            string exp0 = id == 4 ? "2sqrt(2),-2sqrt(2)" : spec.Accepted[0].Split("|")[0];
            PendingSet = exp0 + "\t" + raw.Replace("，", ",").Replace("或", ",").Replace("°", "").Replace("±2√2", "2sqrt(2),-2sqrt(2)").Replace("±√8", "sqrt(8),-sqrt(8)");
            return;
        }
        if (id == 0 && ((Chapter == 5 && SubMode == 4) || (Chapter == 10 && SubMode == 1)) && raw.Length < 60 && raw.Contains("x"))
        {
            _submittedId = id;
            _submittedRaw = raw;
            string expIneq = Chapter == 5 ? "x<-1" : "x<-2或0<x<3";
            PendingSet = "ineq:" + expIneq + "\t" + raw;
            return;
        }
        ApplySlotResult(spec, raw, spec.CheckAnswer(raw));
    }

    public void ApplySetResult(bool passed)
    {
        if (ActiveCapstoneId != _submittedId || _win.TxtMathSlotAnswer.Text != _submittedRaw) { return; }
        ApplySlotResult(ActiveCoachSpec(), _submittedRaw, passed);
    }

    private void ApplySlotResult(MathLessonCoachSpec spec, string raw, bool passed)
    {
        if (passed)
        {
            CurrentStage = 4;
            CounterExampleOn = false;
            ActiveBook().MarkVisualObserved(ActiveTag);
            CoreClient.DispatchAction(CoreClient.ActiveCoachId, Chapter, "slot_submit", "submit_slot", 1.0f, "pass");
            if (_win.MathTutorMsg != null) { _win.MathTutorMsg.Text = spec.SolutionText; }
        }
        else
        {
            CounterExampleOn = true;
            ActiveBook().Trigger(ActiveTag);
            ActiveBook().MarkVisualObserved(ActiveTag);
            if (_win.MathTutorMsg != null)
            {
                _win.MathTutorMsg.Text = "✘ 核验未通过（答案 \"" + raw.Trim() + "\" 存在漏解、符号或前提偏差）！\n" + spec.PitfallCue;
            }
        }
        SyncCanvas();
        BindingEngine.Flush();
    }

    public void StepPose(float delta)
    {
        string previousTask = ProofTask();
        PoseParam = Math.Clampf(PoseParam + delta, 0.0f, 1.0f);
        if (ProofTask() != previousTask) { ShowCoachPanel(); }
        CoreClient.DispatchAction(CoreClient.ActiveCoachId, Chapter, "pose", "pose_param", PoseParam, "");
        if (PoseParam >= 0.5f) { ActiveBook().MarkVisualObserved(ActiveTag); }
        SyncCanvas();
        BindingEngine.Flush();
    }

    public void ToggleCasePose()
    {
        CaseIndex = CaseIndex == 0 ? 1 : 0;
        PoseParam = CaseIndex == 1 ? 0.8f : 0.2f;
        if (ActiveCapstoneId == 1 || ActiveCapstoneId == 2 || ActiveCapstoneId == 3 || ActiveCapstoneId == 11 || ActiveCapstoneId == 17 || ActiveCapstoneId == 23) { ShowCoachPanel(); }
        CoreClient.DispatchAction(CoreClient.ActiveCoachId, Chapter, "case_pose", "pose_param", PoseParam, "");
        ActiveBook().MarkVisualObserved(ActiveTag);
        SyncCanvas();
        BindingEngine.Flush();
    }

    public void LockPrediction(int choice)
    {
        if (MathTermMode == 2)
        {
            _grade9Predictions[_capIdx] = choice; if (_win.MathTutorMsg != null) { _win.MathTutorMsg.Text = choice == 1 ? "已记录直觉预判，请用反例检验。" : "已记录分步策略，请构造辅助线。"; } return;
        }
        if (MathTermMode == 1)
        {
            StoreB.Predictions[StoreB.Section] = choice;
            StoreB.MarkDirty();
        }
        else
        {
            Store.Predictions[Store.Section] = choice;
            Store.MarkDirty();
        }
        if (choice == 1)
        {
            ActiveBook().Trigger(ActiveTag);
            if (_win.MathTutorMsg != null) { _win.MathTutorMsg.Text = "已锁存直觉预判！这个选项正是高频陷阱——请点「触发反例层」或推姿态滑块亲手证伪！"; }
        }
        else if (_win.MathTutorMsg != null)
        {
            _win.MathTutorMsg.Text = "直觉很敏锐！已锁存预判，请记录两组配图证据以解除硬门禁。";
        }
        SyncCoachChrome();
        BindingEngine.Flush();
    }

    public void RecordCoachEvidence()
    {
        if (MathTermMode == 2)
        {
            string record = "姿态 " + MathCoreClient.Fmt1(PoseParam) + " / 情形 " + CaseIndex;
            if (_grade9Evidence[_capIdx] == "") { _grade9Evidence[_capIdx] = record; }
            else if (_grade9Evidence[_capIdx] != record) { CurrentStage = 4; }
            if (_win.MathTutorMsg != null) { _win.MathTutorMsg.Text = "已记录：" + _grade9Evidence[_capIdx] + "。本次：" + record; }
            SyncCanvas();
            return;
        }
        if (MathTermMode == 1)
        {
            int sec = StoreB.Section;
            string ev = CoreClient.ActiveCoachId + ":p=" + MathCoreClient.Fmt2(PoseParam) + ":c=" + CaseIndex + ":x=" + (CounterExampleOn ? "1" : "0") + ":a=" + (AuxLineReveal ? "1" : "0");
            if (StoreB.RecordA[sec] == "") { StoreB.RecordA[sec] = ev; }
            else if (StoreB.RecordA[sec] != ev) { StoreB.RecordB[sec] = ev; CurrentStage = 4; if (ActiveTag != "") { ActiveBook().MarkVisualObserved(ActiveTag); } }
            else if (_win.MathTutorMsg != null) { _win.MathTutorMsg.Text = "两组证据状态完全相同！请先切换姿态滑块、辅助线或反例状态，再记录第 2 组证据。"; SyncCanvas(); BindingEngine.Flush(); return; }
            StoreB.MarkDirty();
        }
        else
        {
            int sec = Store.Section;
            string ev = CoreClient.ActiveCoachId + ":p=" + MathCoreClient.Fmt2(PoseParam) + ":c=" + CaseIndex + ":x=" + (CounterExampleOn ? "1" : "0") + ":a=" + (AuxLineReveal ? "1" : "0");
            if (Store.RecordA[sec] == "") { Store.RecordA[sec] = ev; }
            else if (Store.RecordA[sec] != ev) { Store.RecordB[sec] = ev; CurrentStage = 4; if (ActiveTag != "") { ActiveBook().MarkVisualObserved(ActiveTag); } }
            else if (_win.MathTutorMsg != null) { _win.MathTutorMsg.Text = "两组证据状态完全相同！请先切换姿态滑块、辅助线或反例状态，再记录第 2 组证据。"; SyncCanvas(); BindingEngine.Flush(); return; }
            Store.MarkDirty();
        }
        if (_win.MathTutorMsg != null) { _win.MathTutorMsg.Text = CurrentStage >= 4 ? "两组取证证据已齐全！返回本节课程提交防错判据即可解锁变式过关。" : "已记录第 1 组证据，请切换姿态或辅助线再记第 2 组证据。"; }
        SyncCanvas();
        BindingEngine.Flush();
    }

    public void RequestNextHint()
    {
        if (_hintTier < 3) { _hintTier = _hintTier + 1; }
        MathLessonCoachSpec spec = ActiveCoachSpec();
        if (spec != null && spec.Hints.Length >= 3)
        {
            string tip = _hintTier == 1 ? spec.Hints[0] : (_hintTier == 2 ? spec.Hints[1] : spec.Hints[2]);
            if (_win.MathTutorMsg != null) { _win.MathTutorMsg.Text = tip; }
            BindingEngine.Flush();
            return;
        }
        BindingEngine.Flush();
    }

    public void SendStudentQuestion()
    {
        string q = _win.TxtMathStudentInput != null ? _win.TxtMathStudentInput.Text : "";
        if (q == null || q == "") { return; }
        string blocked = CoreClient.CheckStudentInput(q);
        MathLessonCoachSpec spec = ActiveCoachSpec();
        if (_win.MathTutorMsg != null)
        {
            if (blocked != "")
            {
                _win.MathTutorMsg.Text = "【四重护栏拦截】" + blocked;
            }
            else if (spec != null)
            {
                string reply = q.Contains("为什么") || q.Contains("错") || q.Contains("坑") || q.Contains("反例")
                    ? spec.PitfallCue
                    : (q.Contains("辅助线") || q.Contains("怎么") || q.Contains("思路") ? spec.StrategyCue : spec.DecodeCue);
                _win.MathTutorMsg.Text = "【AI 数学教练 · Stage " + Chapter + "】\n" + reply;
            }
        }
        if (_win.TxtMathStudentInput != null) { _win.TxtMathStudentInput.Text = ""; }
        BindingEngine.Flush();
    }

    // Isomorphic 40-tag transfer verification modal (integrated with shared PanelTransferModal)
    public void OpenTransferModal()
    {
        if (MathTermMode == 2)
        {
            OpenGrade9Capstone(_capIdx); return;
        }
        string tag = ActiveTag;
        if (MathTermMode == 1 && StoreB.CurrentLesson != null)
        {
            tag = PrimaryTagForSpring(StoreB.CurrentLesson.Chapter, StoreB.Section - StoreB.ChapterStartFor(StoreB.Section));
        }
        else if (MathTermMode == 0 && Store.CurrentLesson != null)
        {
            tag = PrimaryTagFor(Store.CurrentLesson.Chapter, Store.Section - Store.ChapterStartFor(Store.Section));
        }
        ActiveTag = tag;
        ActiveBook().MarkVisualObserved(tag);
        _activeTransfer = MathTransferCatalog.NextItem(tag, _lastTransferId);
        _lastTransferId = _activeTransfer.Id;
        TransferActive = true;
        _win.TransferModalTitle = "数学同源变式迁移验收 | 靶向迷思：" + _activeTransfer.TargetTag;
        _win.TransferPromptText = _activeTransfer.Prompt;
        _win.TransferOptALabel = _activeTransfer.OptA;
        _win.TransferOptBLabel = _activeTransfer.OptB;
        _win.TransferOptCLabel = _activeTransfer.OptC;
        _win.TransferFeedbackText = "请作答：答对后展示完整分步解析并推进迷思消解（连续答对 2 题彻底清零）；答错自动轮换同源变式复测。";
        if (_win.PanelTransferModal != null) { _win.PanelTransferModal.Visibility = Visibility.Visible; }
        BindingEngine.Flush();
    }

    public void SubmitTransferChoice(int selectedIdx)
    {
        if (!TransferActive || _activeTransfer == null) { return; }
        bool passed = (selectedIdx == _activeTransfer.PassIndex);
        bool cleared = ActiveBook().TryResolve(_activeTransfer.TargetTag, passed);
        if (passed)
        {
            string badge = cleared ? "【迷思已彻底消解 CLEARED ✓】" : "【已答对 1/2，再做 1 道同源变式即可彻底消解】";
            _win.TransferFeedbackText = "✓ 答对了！" + badge + "\n解析：" + _activeTransfer.Explanation;
            if (!cleared)
            {
                _activeTransfer = MathTransferCatalog.NextItem(_activeTransfer.TargetTag, _activeTransfer.Id);
                _lastTransferId = _activeTransfer.Id;
                _win.TransferPromptText = _activeTransfer.Prompt;
                _win.TransferOptALabel = _activeTransfer.OptA;
                _win.TransferOptBLabel = _activeTransfer.OptB;
                _win.TransferOptCLabel = _activeTransfer.OptC;
            }
        }
        else
        {
            ActiveBook().Trigger(_activeTransfer.TargetTag);
            ActiveBook().MarkVisualObserved(_activeTransfer.TargetTag);
            _win.TransferFeedbackText = "✘ 落入迷思陷阱！已记入数学迷思本并为你切换同源变式重测：\n解析：" + _activeTransfer.Explanation;
            _activeTransfer = MathTransferCatalog.NextItem(_activeTransfer.TargetTag, _activeTransfer.Id);
            _lastTransferId = _activeTransfer.Id;
            _win.TransferPromptText = _activeTransfer.Prompt;
            _win.TransferOptALabel = _activeTransfer.OptA;
            _win.TransferOptBLabel = _activeTransfer.OptB;
            _win.TransferOptCLabel = _activeTransfer.OptC;
        }
        _win.SyncUnifiedChrome();
        BindingEngine.Flush();
    }

    public void CloseTransferModal()
    {
        TransferActive = false;
        if (_win.PanelTransferModal != null) { _win.PanelTransferModal.Visibility = Visibility.Collapsed; }
        BindingEngine.Flush();
    }

    public void JumpCrossPhysics()
    {
        MathMisconceptionEntry entry = ActiveBook().Find(ActiveTag);
        if (entry == null || entry.PhysicsLinkId == "") { return; }
        _win.SubjectMode = 0;
        if (entry.PhysicsLinkId == "phy_opt_plane_mirror" || entry.PhysicsLinkId == "phy_opt_reflection") { _win.SwitchRoute(2); }
        else if (entry.PhysicsLinkId == "phy_sound_propagation") { _win.SwitchRoute(1); }
        else if (entry.PhysicsLinkId == "phy_phase_melting") { _win.SwitchRoute(4); }
        else if (entry.PhysicsLinkId == "phy_pres_solid" && _win.G8B != null) { _win.G8B.OpenLab(9, 0); }
        else { _win.SwitchRoute(5); }
    }

    // G8A Lesson View Sync
    // Section numbers follow Resources/curriculum/editions/renjiao_2024_math_g8{a,b}.json.
    public string EditionTitle(string coach, string original)
    {
        if (MathEditionMode == 0) { return original; }
        if (coach == "math_ch01_tri_seg_angle") { return "人教 13.1-13.3  三角形的边、中线、高与内外角"; }
        if (coach == "math_ch01_cong_corresp") { return "人教 14.1  全等三角形"; }
        if (coach == "math_ch01_cong_criteria") { return "人教 14.2  三角形全等的判定"; }
        if (coach == "math_ch01_bisectors") { return "人教 14.3  角的平分线的性质"; }
        if (coach == "math_ch01_isosceles") { return "人教 15.1-15.3  等腰三角形与最短路径"; }
        if (coach == "math_ch02_sqrt") { return "人教 8.1  平方根"; }
        if (coach == "math_ch02_cbrt") { return "人教 8.2  立方根"; }
        if (coach == "math_ch02_real_number_line") { return "人教 8.3  实数"; }
        if (coach == "math_ch02_approx_precision") { return "人教 7上 2.3  近似数（跨册衔接）"; }
        if (coach == "math_ch04_coord_quadrant") { return "人教 9.1  用坐标描述平面内点的位置"; }
        if (coach == "math_ch04_coord_transform") { return "人教 9.2  坐标方法的简单应用（对称与平移）"; }
        if (coach == "math_ch03_pyth_explore") { return "人教 17.1  勾股定理"; }
        if (coach == "math_ch03_pyth_converse") { return "人教 17.2  勾股定理的逆定理"; }
        if (coach == "math_ch03_pyth_fold_app") { return "人教 17.3  勾股定理的综合应用"; }
        if (coach == "math_ch05_func_domain") { return "人教 19.1  函数"; }
        if (coach == "math_ch05_linear_param") { return "人教 19.2.1  一次函数的概念"; }
        if (coach == "math_ch05_linear_kb_graph") { return "人教 19.2.2  一次函数的图象与性质"; }
        if (coach == "math_ch05_linear_piecewise") { return "人教 19.2.3  一次函数与实际分段建模"; }
        if (coach == "math_ch05_linear_eq_ineq") { return "人教 19.2.4  一次函数与方程、不等式"; }
        if (coach == "math_ch11_rad_def") { return "人教 16.1  二次根式"; }
        if (coach == "math_ch11_rad_mul_div") { return "人教 16.2  二次根式的乘除"; }
        if (coach == "math_ch11_rad_add_sub") { return "人教 16.3  二次根式的加减"; }
        if (coach == "math_ch08_rotation") { return "人教 23.1  图形的旋转"; }
        if (coach == "math_ch08_central_sym") { return "人教 23.2  中心对称"; }
        if (coach == "math_ch08_parallelogram") { return "人教 18.1  平行四边形"; }
        if (coach == "math_ch08_special_quad") { return "人教 18.2  特殊的平行四边形"; }
        if (coach == "math_ch08_midline") { return "人教 18.1.2  三角形的中位线"; }
        if (coach == "math_ch09_frac_zero") { return "人教 15.1.1  分式"; }
        if (coach == "math_ch09_frac_prop") { return "人教 15.1.2  分式的基本性质"; }
        if (coach == "math_ch09_frac_add_sub") { return "人教 15.2.2  分式的加减"; }
        if (coach == "math_ch09_frac_mul_div") { return "人教 15.2.1  分式的乘除"; }
        if (coach == "math_ch09_frac_eq") { return "人教 15.3  分式方程"; }
        if (coach == "math_ch10_inv_def") { return "人教 26.1.1  反比例函数"; }
        if (coach == "math_ch10_inv_graph") { return "人教 26.1.2  反比例函数的图象和性质"; }
        if (coach == "math_ch10_inv_model") { return "人教 26.2  实际问题与反比例函数"; }
        if (coach == "math_ch06_stat_survey") { return "人教 10.1  统计调查"; }
        if (coach == "math_ch06_stat_charts") { return "人教 10.1.2  统计图选用"; }
        if (coach == "math_ch06_stat_freq") { return "人教 10.2.1  频数与频率"; }
        if (coach == "math_ch06_stat_hist") { return "人教 10.2.2  直方图"; }
        if (coach == "math_ch07_prob_events") { return "人教 25.1  随机事件"; }
        if (coach == "math_ch07_prob_chance") { return "人教 25.1.2  概率"; }
        if (coach == "math_ch07_prob_freq") { return "人教 25.3  用频率估计概率"; }
        return original;
    }

    private void SetMathPairVis(Border a, Border b, bool active)
    {
        Visibility v = active ? Visibility.Visible : Visibility.Collapsed;
        if (a != null) { a.Visibility = v; }
        if (b != null) { b.Visibility = v; }
    }

    private void SyncCatalogHighlights(int chIdx, int secOff)
    {
        if (_win.MathChSel0 != null) { _win.MathChSel0.Visibility = chIdx == 0 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.MathChSel1 != null) { _win.MathChSel1.Visibility = chIdx == 1 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.MathChSel2 != null) { _win.MathChSel2.Visibility = chIdx == 2 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.MathChSel3 != null) { _win.MathChSel3.Visibility = chIdx == 3 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.MathChSel4 != null) { _win.MathChSel4.Visibility = chIdx == 4 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.MathChSel5 != null) { _win.MathChSel5.Visibility = (MathTermMode == 1 && chIdx == 5) ? Visibility.Visible : Visibility.Collapsed; }
        SetMathPairVis(_win.MathSecSel0, _win.MathSecBar0, secOff == 0);
        SetMathPairVis(_win.MathSecSel1, _win.MathSecBar1, secOff == 1);
        SetMathPairVis(_win.MathSecSel2, _win.MathSecBar2, secOff == 2);
        SetMathPairVis(_win.MathSecSel3, _win.MathSecBar3, secOff == 3);
        SetMathPairVis(_win.MathSecSel4, _win.MathSecBar4, secOff == 4);
    }

    private string CurrentChapterTitle(int chapter)
    {
        bool rj = (MathEditionMode == 1);
        if (chapter == 1) { return rj ? "13-15 · 三角形/全等/轴对称" : "第 1 章 · 三角形"; }
        if (chapter == 2) { return rj ? "08/七下 · 实数前置巩固" : "第 2 章 · 实数的初步认识"; }
        if (chapter == 3) { return rj ? "17/八下 · 勾股定理培优" : "第 3 章 · 勾股定理"; }
        if (chapter == 4) { return rj ? "09/七下 · 平面直角坐标系" : "第 4 章 · 平面直角坐标系"; }
        if (chapter == 5) { return rj ? "19/八下 · 一次函数培优" : "第 5 章 · 一次函数"; }
        if (chapter == 6) { return rj ? "10/七下 · 数据收集与描述" : "第 6 章 · 数据的收集、整理、描述"; }
        if (chapter == 7) { return rj ? "25/九上 · 认识概率初步" : "第 7 章 · 认识概率"; }
        if (chapter == 8) { return rj ? "18/23 · 平行四边形与旋转" : "第 8 章 · 平行四边形"; }
        if (chapter == 9) { return rj ? "18/八上 · 分式与分式方程" : "第 9 章 · 分式"; }
        if (chapter == 10) { return rj ? "26/九下 · 反比例函数" : "第 10 章 · 反比例函数"; }
        return rj ? "16/八下 · 二次根式" : "第 11 章 · 二次根式";
    }

    private void RefreshLessonView()
    {
        MathFallLesson l = Store.CurrentLesson;
        if (l == null) { return; }
        int start = Store.ChapterStart;
        int count = Store.ChapterSectionCount(l.Chapter);
        if (_win.MathCurrentChapterHeading != null) { _win.MathCurrentChapterHeading.Text = CurrentChapterTitle(l.Chapter); }
        if (_win.MathStudyProgress != null) { _win.MathStudyProgress.Text = "本章已通关：" + Store.ChapterPassedCount(l.Chapter) + "/" + count + " 节"; }
        _win.MathSecLabel0 = count > 0 ? EditionTitle(MathFallLesson.At(start + 0).CoachId, MathFallLesson.At(start + 0).Title) : "";
        SyncCatalogHighlights(l.Chapter - 1, Store.Section - start);
        if (_win.MathSecTab0 != null) { _win.MathSecTab0.Opacity = Store.Section - start == 0 ? 1.0f : 0.85f; }
        if (_win.MathSecTab1 != null) { _win.MathSecTab1.Opacity = Store.Section - start == 1 ? 1.0f : 0.85f; }
        if (_win.MathSecTab2 != null) { _win.MathSecTab2.Opacity = Store.Section - start == 2 ? 1.0f : 0.85f; }
        if (_win.MathSecTab3 != null) { _win.MathSecTab3.Opacity = Store.Section - start == 3 ? 1.0f : 0.85f; }
        if (_win.MathSecTab4 != null) { _win.MathSecTab4.Opacity = Store.Section - start == 4 ? 1.0f : 0.85f; }
        _win.MathSecLabel1 = count > 1 ? EditionTitle(MathFallLesson.At(start + 1).CoachId, MathFallLesson.At(start + 1).Title) : "";
        _win.MathSecLabel2 = count > 2 ? EditionTitle(MathFallLesson.At(start + 2).CoachId, MathFallLesson.At(start + 2).Title) : "";
        _win.MathSecLabel3 = count > 3 ? EditionTitle(MathFallLesson.At(start + 3).CoachId, MathFallLesson.At(start + 3).Title) : "";
        _win.MathSecLabel4 = count > 4 ? EditionTitle(MathFallLesson.At(start + 4).CoachId, MathFallLesson.At(start + 4).Title) : "";
        if (_win.MathSecTab2 != null) { _win.MathSecTab2.Visibility = count > 2 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.MathSecTab3 != null) { _win.MathSecTab3.Visibility = count > 3 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.MathSecTab4 != null) { _win.MathSecTab4.Visibility = count > 4 ? Visibility.Visible : Visibility.Collapsed; }

        if (_win.MathLessonTitle != null) { _win.MathLessonTitle.Text = EditionTitle(l.CoachId, l.Title); }
        if (_win.MathLessonGoal != null) { _win.MathLessonGoal.Text = l.Goal; }
        if (_win.MathLessonRule != null) { _win.MathLessonRule.Text = "核心定理与防错铁律：" + l.Rule; }
        if (_win.MathLessonPractice != null) { _win.MathLessonPractice.Text = "教练台拆解任务：" + (l.Practice.Length > 0 ? l.Practice[0] : ""); }

        _win.MathCaseLabel0 = l.Cases.Length > 0 ? l.Cases[0] : "拆解一";
        _win.MathCaseLabel1 = l.Cases.Length > 2 ? l.Cases[2] : "拆解二";
        _win.MathCaseLabel2 = l.Cases.Length > 4 ? l.Cases[4] : "拆解三";
        SelectLessonCase(Store.LastCase[Store.Section]);

        if (_win.MathLessonStage != null)
        {
            _win.MathLessonStage.Chapter = l.Chapter;
            _win.MathLessonStage.SubMode = Store.Section - Store.ChapterStartFor(Store.Section);
            _win.MathLessonStage.CapstoneId = 0;
            _win.MathLessonStage.CurrentStage = Store.Phase[Store.Section] + 1;
            _win.MathLessonStage.HasCustomDrag = false;
            _win.MathLessonStage.DragLocalX = -1.0f;
            _win.MathLessonStage.DragLocalY = -1.0f;
            _win.MathLessonStage.InvalidateDraw();
        }
        RefreshQuizPanel();
    }

    // G8B Lesson View Sync
    private void RefreshSpringLessonView()
    {
        MathSpringLesson l = StoreB.CurrentLesson;
        if (l == null) { return; }
        int start = StoreB.ChapterStart;
        int count = StoreB.ChapterSectionCount(l.Chapter);
        int chPassed = 0;
        int pi = 0;
        while (pi < count)
        {
            if (StoreB.Phase[start + pi] == 3) { chPassed = chPassed + 1; }
            pi = pi + 1;
        }
        if (_win.MathCurrentChapterHeading != null) { _win.MathCurrentChapterHeading.Text = CurrentChapterTitle(l.Chapter); }
        if (_win.MathStudyProgress != null) { _win.MathStudyProgress.Text = "本章已通关：" + chPassed + "/" + count + " 节"; }
        _win.MathSecLabel0 = count > 0 ? EditionTitle(MathSpringLesson.At(start + 0).CoachId, MathSpringLesson.At(start + 0).Title) : "";
        SyncCatalogHighlights(l.Chapter - 6, StoreB.Section - start);
        if (_win.MathSecTab0 != null) { _win.MathSecTab0.Opacity = StoreB.Section - start == 0 ? 1.0f : 0.85f; }
        if (_win.MathSecTab1 != null) { _win.MathSecTab1.Opacity = StoreB.Section - start == 1 ? 1.0f : 0.85f; }
        if (_win.MathSecTab2 != null) { _win.MathSecTab2.Opacity = StoreB.Section - start == 2 ? 1.0f : 0.85f; }
        if (_win.MathSecTab3 != null) { _win.MathSecTab3.Opacity = StoreB.Section - start == 3 ? 1.0f : 0.85f; }
        if (_win.MathSecTab4 != null) { _win.MathSecTab4.Opacity = StoreB.Section - start == 4 ? 1.0f : 0.85f; }
        _win.MathSecLabel1 = count > 1 ? EditionTitle(MathSpringLesson.At(start + 1).CoachId, MathSpringLesson.At(start + 1).Title) : "";
        _win.MathSecLabel2 = count > 2 ? EditionTitle(MathSpringLesson.At(start + 2).CoachId, MathSpringLesson.At(start + 2).Title) : "";
        _win.MathSecLabel3 = count > 3 ? EditionTitle(MathSpringLesson.At(start + 3).CoachId, MathSpringLesson.At(start + 3).Title) : "";
        _win.MathSecLabel4 = count > 4 ? EditionTitle(MathSpringLesson.At(start + 4).CoachId, MathSpringLesson.At(start + 4).Title) : "";
        if (_win.MathSecTab2 != null) { _win.MathSecTab2.Visibility = count > 2 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.MathSecTab3 != null) { _win.MathSecTab3.Visibility = count > 3 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.MathSecTab4 != null) { _win.MathSecTab4.Visibility = count > 4 ? Visibility.Visible : Visibility.Collapsed; }

        if (_win.MathLessonTitle != null) { _win.MathLessonTitle.Text = EditionTitle(l.CoachId, l.Title); }
        if (_win.MathLessonGoal != null) { _win.MathLessonGoal.Text = l.Goal; }
        if (_win.MathLessonRule != null) { _win.MathLessonRule.Text = "核心定理与防错铁律：" + l.Rule; }
        if (_win.MathLessonPractice != null) { _win.MathLessonPractice.Text = "教练台拆解任务：" + (l.Practice.Length > 0 ? l.Practice[0] : ""); }

        _win.MathCaseLabel0 = l.Cases.Length > 0 ? l.Cases[0] : "拆解一";
        _win.MathCaseLabel1 = l.Cases.Length > 2 ? l.Cases[2] : "拆解二";
        _win.MathCaseLabel2 = l.Cases.Length > 4 ? l.Cases[4] : "拆解三";
        SelectLessonCase(StoreB.LastCase[StoreB.Section]);

        if (_win.MathLessonStage != null)
        {
            _win.MathLessonStage.Chapter = l.Chapter;
            _win.MathLessonStage.SubMode = StoreB.Section - StoreB.ChapterStartFor(StoreB.Section);
            _win.MathLessonStage.CapstoneId = 0;
            _win.MathLessonStage.CurrentStage = StoreB.Phase[StoreB.Section] + 1;
            _win.MathLessonStage.HasCustomDrag = false;
            _win.MathLessonStage.DragLocalX = -1.0f;
            _win.MathLessonStage.DragLocalY = -1.0f;
            _win.MathLessonStage.InvalidateDraw();
        }
        RefreshQuizPanel();
    }

    private void SelectLessonCase(int idx)
    {
        if (idx < 0 || idx > 2) { idx = 0; }
        string[] cases = MathTermMode == 1 ? StoreB.CurrentLesson.Cases : Store.CurrentLesson.Cases;
        bool reqEv = MathTermMode == 1 ? StoreB.RequiresEvidence() : Store.RequiresEvidence();
        if (MathTermMode == 1) { StoreB.LastCase[StoreB.Section] = idx; }
        else { Store.LastCase[Store.Section] = idx; }
        if (_win.MathCaseSel0 != null) { _win.MathCaseSel0.Visibility = idx == 0 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.MathCaseSel1 != null) { _win.MathCaseSel1.Visibility = idx == 1 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.MathCaseSel2 != null) { _win.MathCaseSel2.Visibility = idx == 2 ? Visibility.Visible : Visibility.Collapsed; }

        if (_win.MathCaseDetail != null)
        {
            int detailIdx = idx * 2 + 1;
            _win.MathCaseDetail.Text = detailIdx < cases.Length ? cases[detailIdx] : "";
        }
        if (_win.MathLessonStage != null)
        {
            bool triangle = MathTermMode == 0 && Store.Section == 0;
            _win.MathLessonStage.AutoPlay = false;
            _win.MathLessonStage.CaseIndex = idx == (triangle ? 0 : 1) ? 1 : 0;
            _win.MathLessonStage.PoseParam = triangle ? (idx == 0 ? 0.5f : (idx == 1 ? 0.15f : 0.70f))
                : (idx == 0 ? 0.2f : (idx == 1 ? 0.75f : 0.95f));
            if (MathTermMode == 0 && Store.Section == 5)
            {
                _win.MathLessonStage.PoseParam = idx == 0 ? 1.0f : (idx == 1 ? 0.45f : 0.65f);
            }
            if (MathTermMode == 0 && Store.Section == 12)
            {
                _win.MathLessonStage.PoseParam = idx == 0 ? 0.2f : (idx == 1 ? 0.5f : 0.8f);
            }
            if (MathTermMode == 0 && Store.Section == 14)
            {
                _win.MathLessonStage.PoseParam = idx == 0 ? 5.0f / 5.2f : (idx == 1 ? 0.4f : 0.95f);
            }
            _win.MathLessonStage.AuxLineReveal = idx == 2;
            _win.MathLessonStage.CounterExampleOn = false;
            _win.MathLessonStage.HasCustomDrag = false;
            _win.MathLessonStage.DragLocalX = -1.0f;
            _win.MathLessonStage.DragLocalY = -1.0f;
            _win.MathLessonStage.InvalidateDraw();
        }
        BindingEngine.Flush();
    }

    private void RefreshQuizPanel()
    {
        int ph = MathTermMode == 1 ? StoreB.Phase[StoreB.Section] : Store.Phase[Store.Section];
        string[] q = MathTermMode == 1
            ? (ph >= 2 ? StoreB.CurrentLesson.Transfer : StoreB.CurrentLesson.Check)
            : (ph >= 2 ? Store.CurrentLesson.Transfer : Store.CurrentLesson.Check);
        bool reqEv = MathTermMode == 1 ? StoreB.RequiresEvidence() : Store.RequiresEvidence();
        bool hasEv = MathTermMode == 1 ? StoreB.HasLessonEvidence() : Store.HasLessonEvidence();
        bool hasExp = MathTermMode == 1 ? StoreB.HasLessonExplanation() : Store.HasLessonExplanation();

        if (_win.MathStudyPhase != null)
        {
            _win.MathStudyPhase.Text = ph == 0 ? "第 1 步 · 概念与辨析快检"
                : (ph == 1 ? "第 2 步 · 教练台反例取证与规则归纳"
                : (ph == 2 ? "第 3 步 · 同构变式过关题" : "已通关 ✓ · 本节已掌握"));
        }
        if (_win.MathStudyQuestion != null && q.Length >= 5)
        {
            _win.MathStudyQuestion.Text = q[0];
            _win.MathChoiceLabel0 = "A. " + q[1];
            _win.MathChoiceLabel1 = "B. " + q[2];
            _win.MathChoiceLabel2 = "C. " + q[3];
        }
        if (_win.MathReasonPanel != null) { _win.MathReasonPanel.Visibility = reqEv ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.MathReasonInput != null) { _win.MathReasonInput.Text = MathTermMode == 1 ? StoreB.Reason[StoreB.Section] : Store.Reason[Store.Section]; }
        if (_win.MathEvidenceStatus != null)
        {
            if (!reqEv)
            {
                _win.MathEvidenceStatus.Text = "";
                _win.MathEvidenceStatus.Visibility = Visibility.Collapsed;
            }
            else if (hasEv && hasExp)
            {
                _win.MathEvidenceStatus.Visibility = Visibility.Visible;
                _win.MathEvidenceStatus.Text = "★ 探索记录已齐备：预判、反例取证与防错铁律均已达标 ✓";
            }
            else
            {
                _win.MathEvidenceStatus.Visibility = Visibility.Visible;
                _win.MathEvidenceStatus.Text = "★ 硬门禁协议：请先在教练台锁定预判、切换姿态/反例记录两组不同证据，并填写防错铁律。";
            }
        }
        if (_win.MathStudyFeedback != null && (_win.MathStudyFeedback.Text == null || _win.MathStudyFeedback.Text == ""))
        {
            _win.MathStudyFeedback.Text = "选择上方任一选项即可检验理解并查看解析。";
        }
        _win.MathQuizPillLabel = ph >= 3 ? "随堂快检 · ✓ 已通关"
            : (ph == 2 ? "随堂快检 · 2/2 变式"
            : (ph == 1 ? "随堂快检 · 1/2 进行中" : "随堂快检 · 未完成"));
        int curSec = MathTermMode == 1 ? StoreB.Section : Store.Section;
        int maxSec = MathTermMode == 1 ? 22 : 18;
        if (_win.BtnMathPrevLesson != null) { _win.BtnMathPrevLesson.IsEnabled = curSec > 0; _win.BtnMathPrevLesson.Opacity = curSec > 0 ? 1.0f : 0.4f; }
        if (_win.BtnMathNextLesson != null) { _win.BtnMathNextLesson.IsEnabled = curSec < maxSec; _win.BtnMathNextLesson.Opacity = curSec < maxSec ? 1.0f : 0.4f; }
    }

    private void AnswerQuizChoice(int idx)
    {
        int ph = MathTermMode == 1 ? StoreB.Phase[StoreB.Section] : Store.Phase[Store.Section];
        string[] q = MathTermMode == 1
            ? (ph >= 2 ? StoreB.CurrentLesson.Transfer : StoreB.CurrentLesson.Check)
            : (ph >= 2 ? Store.CurrentLesson.Transfer : Store.CurrentLesson.Check);
        int passIdx = q.Length >= 5 ? (q[4] == "0" ? 0 : (q[4] == "1" ? 1 : 2)) : 0;
        if (idx == passIdx)
        {
            bool reqEv = MathTermMode == 1 ? StoreB.RequiresEvidence() : Store.RequiresEvidence();
            bool hasEv = MathTermMode == 1 ? StoreB.HasLessonEvidence() : Store.HasLessonEvidence();
            if (reqEv && !hasEv && ph >= 2)
            {
                if (_win.MathStudyFeedback != null)
                {
                    _win.MathStudyFeedback.Text = "答对了！本节为硬门禁课，请先前往「四阶教练台」完成预判与两组不同状态反例取证，即可正式通关。";
                }
                BindingEngine.Flush();
                return;
            }
            if (MathTermMode == 1) { StoreB.Phase[StoreB.Section] = ph < 2 ? 2 : 3; StoreB.MarkDirty(); }
            else { Store.Phase[Store.Section] = ph < 2 ? 2 : 3; Store.MarkDirty(); }
            if (_win.MathStudyFeedback != null) { _win.MathStudyFeedback.Text = "答对了 ✓ " + (q.Length >= 6 ? q[5] : ""); }
        }
        else
        {
            if (MathTermMode == 1)
            {
                StoreB.Misses[StoreB.Section] = StoreB.Misses[StoreB.Section] + 1;
                StoreB.MarkDirty();
                BookB.Trigger(PrimaryTagForSpring(StoreB.CurrentLesson.Chapter, StoreB.Section - StoreB.ChapterStartFor(StoreB.Section)));
            }
            else
            {
                Store.Misses[Store.Section] = Store.Misses[Store.Section] + 1;
                Store.MarkDirty();
                Book.Trigger(PrimaryTagFor(Store.CurrentLesson.Chapter, Store.Section - Store.ChapterStartFor(Store.Section)));
            }
            if (_win.MathStudyFeedback != null) { _win.MathStudyFeedback.Text = "落入高频迷思陷阱！已记入数学迷思本，请进入教练台观察反例图层后再试。"; }
        }
        if (MathTermMode == 1) { RefreshSpringLessonView(); } else { RefreshLessonView(); }
        _win.SyncUnifiedChrome();
        BindingEngine.Flush();
    }

    private void SubmitHardGateRule()
    {
        string text = _win.MathReasonInput != null ? _win.MathReasonInput.Text : "";
        if (text == null || text.Length < 4)
        {
            if (_win.MathStudyFeedback != null) { _win.MathStudyFeedback.Text = "请至少写出一句防错判据。"; }
            BindingEngine.Flush();
            return;
        }
        if (MathTermMode == 1) { StoreB.Reason[StoreB.Section] = text; StoreB.MarkDirty(); }
        else { Store.Reason[Store.Section] = text; Store.MarkDirty(); }
        if (_win.MathStudyFeedback != null) { _win.MathStudyFeedback.Text = "防错铁律已存档！现在可以完成同构变式过关题。"; }
        RefreshQuizPanel();
        BindingEngine.Flush();
    }

    private void AdvanceLessonPhase()
    {
        if (MathTermMode == 1)
        {
            if (StoreB.Phase[StoreB.Section] >= 3) { _win.CloseAllLessonOverlays(); OpenSpringLesson(StoreB.Section < 22 ? StoreB.Section + 1 : 0); return; }
            OpenSpringCoachForSection(StoreB.Section);
        }
        else
        {
            if (Store.Phase[Store.Section] >= 3) { _win.CloseAllLessonOverlays(); OpenLesson(Store.Section < 18 ? Store.Section + 1 : 0); return; }
            OpenCoachForSection(Store.Section);
        }
    }

    // Misconception Book integration (G8A 24 tags or G8B 16 tags)
    public void RefreshMisconceptionBookView(int filterMode)
    {
        MathMisconceptionBook activeBook = ActiveBook();
        int total = activeBook.Entries.Length;
        _win.BookHeadingText = MathTermMode == 1 ? "数学迷思本 · 八下 16 项" : "数学迷思本 · 八上 24 项";
        _win.BookFilterAllLabel = "全部 " + total + " 项";
        if (_win.BookListCanvas == null) { return; }

        int relapsed = 0;
        int active = 0;
        int verifying = 0;
        int resolved = 0;
        MisconceptionBookEntry[] viewEntries = new MisconceptionBookEntry[0];
        int i = 0;
        while (i < total)
        {
            MathMisconceptionEntry m = activeBook.Entries[i];
            if (m.Status == "RELAPSED") { relapsed = relapsed + 1; }
            else if (m.Status == "ACTIVE") { active = active + 1; }
            else if (m.Status == "COUNTER_EVIDENCE_OBSERVED") { verifying = verifying + 1; }
            else if (m.Status == "CLEARED") { resolved = resolved + 1; }

            bool keep = filterMode == 0
                || (filterMode == 1 && (m.Status == "ACTIVE" || m.Status == "RELAPSED" || m.Status == "COUNTER_EVIDENCE_OBSERVED"))
                || (filterMode == 2 && m.Status == "CLEARED");
            if (keep)
            {
                MisconceptionBookEntry be = new MisconceptionBookEntry();
                be.TagId = m.TagId;
                be.TitleCn = m.ShortTitle;
                be.ChapterId = m.Chapter;
                be.LabId = m.CoachId;
                be.SubMode = 0;
                be.FreeBenchLessonIndex = -1;
                be.State = m.Status == "CLEARED" ? "RESOLVED" : (m.Status == "COUNTER_EVIDENCE_OBSERVED" ? "VERIFYING" : m.Status);
                be.TriggerCount = m.Status == "UNSEEN" ? 0 : 1;
                be.RelapseCount = m.RelapseCount;
                be.MathLinkId = m.PhysicsLinkId != "" ? m.PhysicsLinkId : m.ChemLinkId;
                viewEntries.Push(be);
            }
            i = i + 1;
        }
        _win.BookCountsSummary = "复发 " + relapsed + " | 待攻克 " + active + " | 待验收 " + verifying + " | 已消解 " + resolved + " | 共 " + total + " 项";
        _win.BookMathGapSummary = MathTermMode == 1
            ? "涵盖新版苏科版八下 6 章 16 项高频失分迷思，点击卡片直达对应「题—理」教练台观察反例层。"
            : "涵盖 2024 苏科版八上 5 章 24 项高频失分迷思，点击卡片直达对应「题—理」教练台观察反例层。";
        _win.BookListCanvas.SetEntries(viewEntries);
        BindingEngine.Flush();
    }

    public void NavigateToBookEntry(MisconceptionBookEntry entry)
    {
        if (entry == null) { return; }
        if (entry.ChapterId >= 6)
        {
            int sec = 0;
            while (sec < 23)
            {
                if (MathSpringLesson.At(sec).CoachId == entry.LabId) { break; }
                sec = sec + 1;
            }
            if (sec >= 23) { sec = 0; }
            OpenSpringLesson(sec);
            OpenSpringCoachForSection(sec);
            return;
        }
        int s = 0;
        while (s < 19)
        {
            if (MathFallLesson.At(s).CoachId == entry.LabId) { break; }
            s = s + 1;
        }
        if (s >= 19) { s = 0; }
        OpenLesson(s);
        OpenCoachForSection(s);
    }
}
