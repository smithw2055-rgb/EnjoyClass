// @aero-asset guid=a8d75e33-4c21-4f9b-9b63-1c4f8a7d2090
module EnjoyClass.Studio;

import Aero.UI;
import Aero.Physics.Kit;
import Aero.Chemistry.Kit;

// Shared 3-column Zhongkao Capstone Masterclass controller for Physics (ZK-P01..ZK-P08)
// and Chemistry (ZK-C01..ZK-C08).
// Schema v2.0 upgrade for Physics:
// - SSOT from GeneratedPhysicsPatternBank.GetZhongkaoModels() (with fallback to PhysicsZhongkaoCatalog)
// - 4-stage interactive guided checks (choice4 / fillin + scoring points)
// - >=2 4-option variant quizzes per model with per-option diagnostics, retry & 4-state wrong-book logging
// - Clear G8_SYNC vs G9_SPECIAL grade boundary badge & prerequisite concepts notice (PS-01)
// - Full persistence via MainWindow.ExportStudyStateZhongkao / ImportStudyStateZhongkao (UX-01)
// - Ch3/Ch5 SubMode routing fix (UX-06)
public class ScienceZhongkaoController
{
    private MainWindow _win;
    private PhysicsZhongkaoModel[] _phyModels;
    private ZhongkaoModelV2Entry[] _phyV2Models;
    private ChemZhongkaoModel[] _chemModels;

    public string[] PhysicsNotes;
    public string[] ChemNotes;
    public int[] PhyStepPassedMask;   // bitmask for steps 0..3
    public int[] PhySlotPassed;       // 0 or 1
    public int[] PhyQuizPassedMask;   // bitmask for variant quizzes
    public int[] PhyWrongCount;       // total wrong attempts per model
    public string[] PhyLastTs;        // compact status/timestamp tag

    public int ActiveSubject { get; private set; } = 0; // 0=Physics, 1=Chemistry
    public int ActiveIndex { get; private set; } = 0;   // 0..7
    public int ActiveStage { get; private set; } = 0;   // 0..3

    private bool _auxReveal = true;
    private int _caseIndex = 0;
    private bool _counterOn = false;
    private int _quizIndex = 0;
    private int _quizCorrectIdx = 0;
    private string _quizExplain = "";
    private string _stepCorrectKey = "";
    private int _stepCorrectIdx = -1;

    public ScienceZhongkaoController(MainWindow win)
    {
        _win = win;
        _phyModels = PhysicsZhongkaoCatalog.CreateAll();
        _phyV2Models = new ZhongkaoModelV2Entry[0];
        _chemModels = ChemZhongkaoCatalog.CreateAll();
        PhysicsNotes = new string[8];
        ChemNotes = new string[8];
        PhyStepPassedMask = new int[8];
        PhySlotPassed = new int[8];
        PhyQuizPassedMask = new int[8];
        PhyWrongCount = new int[8];
        PhyLastTs = new string[8];
        int i = 0;
        while (i < 8)
        {
            PhysicsNotes[i] = "";
            ChemNotes[i] = "";
            PhyStepPassedMask[i] = 0;
            PhySlotPassed[i] = 0;
            PhyQuizPassedMask[i] = 0;
            PhyWrongCount[i] = 0;
            PhyLastTs[i] = "";
            i = i + 1;
        }
    }

    private void EnsureV2Loaded()
    {
        if (_phyV2Models.Length == 0 && GeneratedPhysicsPatternBank.HasContent())
        {
            _phyV2Models = GeneratedPhysicsPatternBank.GetZhongkaoModels();
        }
    }

    private ZhongkaoModelV2Entry CurrentPhyV2()
    {
        EnsureV2Loaded();
        if (ActiveSubject == 0 && ActiveIndex >= 0 && ActiveIndex < _phyV2Models.Length)
        {
            return _phyV2Models[ActiveIndex];
        }
        return null;
    }

    public void Wire()
    {
        EnsureV2Loaded();

        if (_win.BtnLessonPhyZhongkao != null) { _win.BtnLessonPhyZhongkao.Click += (object s, RoutedEventArgs e) => { OpenPhysicsZhongkao(0); }; }
        if (_win.BtnG8BLessonPhyZhongkao != null) { _win.BtnG8BLessonPhyZhongkao.Click += (object s, RoutedEventArgs e) => { OpenPhysicsZhongkao(0); }; }
        if (_win.BtnChemZhongkao != null) { _win.BtnChemZhongkao.Click += (object s, RoutedEventArgs e) => { OpenChemZhongkao(0); }; }
        if (_win.BtnChemLessonZhongkao != null) { _win.BtnChemLessonZhongkao.Click += (object s, RoutedEventArgs e) => { OpenChemZhongkao(0); }; }
        if (_win.BtnChemCapZhongkao != null) { _win.BtnChemCapZhongkao.Click += (object s, RoutedEventArgs e) => { OpenChemZhongkao(0); }; }

        if (_win.BtnSciZkSwitch != null)
        {
            _win.BtnSciZkSwitch.Click += (object s, RoutedEventArgs e) => {
                if (ActiveSubject == 0) { OpenChemZhongkao(0); }
                else { OpenPhysicsZhongkao(0); }
            };
        }
        if (_win.BtnSciZkBack != null) { _win.BtnSciZkBack.Click += (object s, RoutedEventArgs e) => { BackToSubject(); }; }

        if (_win.BtnSciZk0 != null) { _win.BtnSciZk0.Click += (object s, RoutedEventArgs e) => { SelectModel(0); }; }
        if (_win.BtnSciZk1 != null) { _win.BtnSciZk1.Click += (object s, RoutedEventArgs e) => { SelectModel(1); }; }
        if (_win.BtnSciZk2 != null) { _win.BtnSciZk2.Click += (object s, RoutedEventArgs e) => { SelectModel(2); }; }
        if (_win.BtnSciZk3 != null) { _win.BtnSciZk3.Click += (object s, RoutedEventArgs e) => { SelectModel(3); }; }
        if (_win.BtnSciZk4 != null) { _win.BtnSciZk4.Click += (object s, RoutedEventArgs e) => { SelectModel(4); }; }
        if (_win.BtnSciZk5 != null) { _win.BtnSciZk5.Click += (object s, RoutedEventArgs e) => { SelectModel(5); }; }
        if (_win.BtnSciZk6 != null) { _win.BtnSciZk6.Click += (object s, RoutedEventArgs e) => { SelectModel(6); }; }
        if (_win.BtnSciZk7 != null) { _win.BtnSciZk7.Click += (object s, RoutedEventArgs e) => { SelectModel(7); }; }

        if (_win.BtnSciZkAux != null)
        {
            _win.BtnSciZkAux.Click += (object s, RoutedEventArgs e) => {
                _auxReveal = !_auxReveal;
                _win.BtnSciZkAux.Opacity = _auxReveal ? 1.0f : 0.62f;
                SyncCanvasState();
            };
        }
        if (_win.BtnSciZkCase != null)
        {
            _win.BtnSciZkCase.Click += (object s, RoutedEventArgs e) => {
                _caseIndex = _caseIndex == 0 ? 1 : 0;
                SyncCanvasState();
            };
        }
        if (_win.BtnSciZkCounter != null)
        {
            _win.BtnSciZkCounter.Click += (object s, RoutedEventArgs e) => {
                _counterOn = !_counterOn;
                SyncCanvasState();
            };
        }

        if (_win.BtnSciZkStep0 != null) { _win.BtnSciZkStep0.Click += (object s, RoutedEventArgs e) => { SelectStage(0); }; }
        if (_win.BtnSciZkStep1 != null) { _win.BtnSciZkStep1.Click += (object s, RoutedEventArgs e) => { SelectStage(1); }; }
        if (_win.BtnSciZkStep2 != null) { _win.BtnSciZkStep2.Click += (object s, RoutedEventArgs e) => { SelectStage(2); }; }
        if (_win.BtnSciZkStep3 != null) { _win.BtnSciZkStep3.Click += (object s, RoutedEventArgs e) => { SelectStage(3); }; }

        if (_win.BtnSciZkStepOpt0 != null) { _win.BtnSciZkStepOpt0.Click += (object s, RoutedEventArgs e) => { AnswerStepChoice(0); }; }
        if (_win.BtnSciZkStepOpt1 != null) { _win.BtnSciZkStepOpt1.Click += (object s, RoutedEventArgs e) => { AnswerStepChoice(1); }; }
        if (_win.BtnSciZkStepOpt2 != null) { _win.BtnSciZkStepOpt2.Click += (object s, RoutedEventArgs e) => { AnswerStepChoice(2); }; }
        if (_win.BtnSciZkStepOpt3 != null) { _win.BtnSciZkStepOpt3.Click += (object s, RoutedEventArgs e) => { AnswerStepChoice(3); }; }

        if (_win.BtnSciZkSlotVerify != null) { _win.BtnSciZkSlotVerify.Click += (object s, RoutedEventArgs e) => { VerifySlot(); }; }

        if (_win.BtnSciZkQuizPrev != null) { _win.BtnSciZkQuizPrev.Click += (object s, RoutedEventArgs e) => { SwitchQuiz(-1); }; }
        if (_win.BtnSciZkQuizNext != null) { _win.BtnSciZkQuizNext.Click += (object s, RoutedEventArgs e) => { SwitchQuiz(1); }; }
        if (_win.BtnSciZkQuiz0 != null) { _win.BtnSciZkQuiz0.Click += (object s, RoutedEventArgs e) => { AnswerQuiz(0); }; }
        if (_win.BtnSciZkQuiz1 != null) { _win.BtnSciZkQuiz1.Click += (object s, RoutedEventArgs e) => { AnswerQuiz(1); }; }
        if (_win.BtnSciZkQuiz2 != null) { _win.BtnSciZkQuiz2.Click += (object s, RoutedEventArgs e) => { AnswerQuiz(2); }; }
        if (_win.BtnSciZkQuiz3 != null) { _win.BtnSciZkQuiz3.Click += (object s, RoutedEventArgs e) => { AnswerQuiz(3); }; }

        if (_win.BtnSciZkSaveNote != null) { _win.BtnSciZkSaveNote.Click += (object s, RoutedEventArgs e) => { SaveNote(); }; }
        if (_win.BtnSciZkOpenLab != null) { _win.BtnSciZkOpenLab.Click += (object s, RoutedEventArgs e) => { OpenRelatedLab(); }; }
    }

    public void OpenPhysicsZhongkao(int idx)
    {
        ActiveSubject = 0;
        _win.SubjectMode = 0;
        EnsureV2Loaded();
        ShowPanelAndSelect(idx);
    }

    public void OpenChemZhongkao(int idx)
    {
        ActiveSubject = 1;
        _win.SubjectMode = 1;
        ShowPanelAndSelect(idx);
    }

    private void ShowPanelAndSelect(int idx)
    {
        _win.HideAllPanels();
        if (_win.PanelScienceZhongkao != null) { _win.PanelScienceZhongkao.Visibility = Visibility.Visible; }
        SyncSidebarLabels();
        SelectModel(idx);
        _win.SyncUnifiedChrome();
        BindingEngine.Flush();
    }

    private void SyncSidebarLabels()
    {
        if (ActiveSubject == 0)
        {
            _win.SciZkHeadingText = "★ 物理中考核心压轴（8 大专题）";
            _win.SciZkSwitchLabel = "当前：物理中考 | 切化学中考";
            _win.SciZkLabel0 = "ZK-P01 · 浮力与液面变化综合";
            _win.SciZkLabel1 = "ZK-P02 · 固体切割与柱体压强";
            _win.SciZkLabel2 = "ZK-P03 · 滑轮组与浮力机械效率";
            _win.SciZkLabel3 = "ZK-P04 · 动态电路安全极值范围";
            _win.SciZkLabel4 = "ZK-P05 · 电功率多挡位家电电路";
            _win.SciZkLabel5 = "ZK-P06 · 特殊法测电阻/额定功率";
            _win.SciZkLabel6 = "ZK-P07 · 力电综合传感器报警";
            _win.SciZkLabel7 = "ZK-P08 · 能量转化与多阶段效率";
        }
        else
        {
            _win.SciZkHeadingText = "★ 化学中考核心压轴（8 大专题）";
            _win.SciZkSwitchLabel = "当前：化学中考 | 切物理中考";
            _win.SciZkLabel0 = "ZK-C01 · 工业流程与粗盐提纯";
            _win.SciZkLabel1 = "ZK-C02 · 气体制备净化与万能瓶";
            _win.SciZkLabel2 = "ZK-C03 · 框图推断与“题眼”三角";
            _win.SciZkLabel3 = "ZK-C04 · 金属混合盐分步置换";
            _win.SciZkLabel4 = "ZK-C05 · 溶解度曲线与结晶定量";
            _win.SciZkLabel5 = "ZK-C06 · NaOH 变质与溶质探究";
            _win.SciZkLabel6 = "ZK-C07 · 数字化传感与产气曲线";
            _win.SciZkLabel7 = "ZK-C08 · 差量法与溶液质量分数";
        }
    }

    public void SelectModel(int idx)
    {
        if (idx < 0) { idx = 0; }
        if (idx > 7) { idx = 7; }
        ActiveIndex = idx;
        if (_win.BtnSciZk0 != null) { _win.BtnSciZk0.Opacity = idx == 0 ? 1.0f : 0.68f; }
        if (_win.BtnSciZk1 != null) { _win.BtnSciZk1.Opacity = idx == 1 ? 1.0f : 0.68f; }
        if (_win.BtnSciZk2 != null) { _win.BtnSciZk2.Opacity = idx == 2 ? 1.0f : 0.68f; }
        if (_win.BtnSciZk3 != null) { _win.BtnSciZk3.Opacity = idx == 3 ? 1.0f : 0.68f; }
        if (_win.BtnSciZk4 != null) { _win.BtnSciZk4.Opacity = idx == 4 ? 1.0f : 0.68f; }
        if (_win.BtnSciZk5 != null) { _win.BtnSciZk5.Opacity = idx == 5 ? 1.0f : 0.68f; }
        if (_win.BtnSciZk6 != null) { _win.BtnSciZk6.Opacity = idx == 6 ? 1.0f : 0.68f; }
        if (_win.BtnSciZk7 != null) { _win.BtnSciZk7.Opacity = idx == 7 ? 1.0f : 0.68f; }
        ActiveStage = 0;
        _auxReveal = true;
        _caseIndex = 0;
        _counterOn = false;
        _quizIndex = 0;

        if (ActiveSubject == 0)
        {
            PhysicsZhongkaoModel m = _phyModels[idx];
            ZhongkaoModelV2Entry v2 = CurrentPhyV2();
            if (_win.SciZkTitle != null) { _win.SciZkTitle.Text = (v2 != null ? v2.Code : m.Code) + "  " + (v2 != null ? v2.Title : m.Title); }
            if (_win.SciZkExamTag != null) { _win.SciZkExamTag.Text = v2 != null ? v2.ExamTag : m.ExamTag; }
            string stem = v2 != null ? v2.ProblemStem : m.ProblemStem;
            if (v2 != null && v2.ExplicitG != "" && !stem.Contains(v2.ExplicitG)) { stem = stem + "（" + v2.ExplicitG + "）"; }
            if (_win.SciZkProblemStem != null) { _win.SciZkProblemStem.Text = stem; }

            bool isG8Sync = v2 != null ? (v2.GradeBoundary == "G8_SYNC") : (idx <= 1);
            if (_win.SciZkBoundaryBadge != null)
            {
                _win.SciZkBoundaryBadge.Text = isG8Sync ? "G8 同步直连" : "G9 专题边界 · 含九年级前置";
            }
            if (_win.SciZkBoundaryPill != null)
            {
                _win.SciZkBoundaryPill.Background = new SolidColorBrush(ParseUtil.ParseColor(isG8Sync ? "#FFE6F7EF" : "#FFFBEAE6"));
                _win.SciZkBoundaryPill.BorderBrush = new SolidColorBrush(ParseUtil.ParseColor(isG8Sync ? "#FF9CD9BE" : "#FFE2A499"));
            }
            if (_win.SciZkPrereqNotice != null)
            {
                if (!isG8Sync && v2 != null && v2.PrereqG9Csv != "")
                {
                    _win.SciZkPrereqNotice.Text = "九年级前置概念提示：" + v2.PrereqG9Csv.Replace("\n", " / ") + "（本页电路/原理图支持就地交互演练）";
                    _win.SciZkPrereqNotice.Visibility = Visibility.Visible;
                }
                else
                {
                    _win.SciZkPrereqNotice.Visibility = Visibility.Collapsed;
                }
            }

            string slotPrompt = m.SlotPrompt;
            if (v2 != null && v2.Steps != null && v2.Steps.Length > 2 && v2.Steps[2].CheckMode == "fillin" && v2.Steps[2].CheckPrompt != "")
            {
                slotPrompt = v2.Steps[2].CheckPrompt;
            }
            if (_win.SciZkSlotPrompt != null) { _win.SciZkSlotPrompt.Text = slotPrompt; }
            if (_win.TxtSciZkNote != null) { _win.TxtSciZkNote.Text = PhysicsNotes[idx]; }
            _win.SciZkOpenLabLabel = v2 != null && v2.LabLabel != "" ? v2.LabLabel : m.RelatedLabLabel;
            LoadActiveQuiz();
        }
        else
        {
            ChemZhongkaoModel m = _chemModels[idx];
            if (_win.SciZkTitle != null) { _win.SciZkTitle.Text = m.Code + "  " + m.Title; }
            if (_win.SciZkExamTag != null) { _win.SciZkExamTag.Text = m.ExamTag; }
            if (_win.SciZkBoundaryBadge != null) { _win.SciZkBoundaryBadge.Text = "G9 化学中考专题"; }
            if (_win.SciZkPrereqNotice != null) { _win.SciZkPrereqNotice.Visibility = Visibility.Collapsed; }
            if (_win.SciZkProblemStem != null) { _win.SciZkProblemStem.Text = m.ProblemStem; }
            if (_win.SciZkSlotPrompt != null) { _win.SciZkSlotPrompt.Text = m.SlotPrompt; }
            if (_win.TxtSciZkNote != null) { _win.TxtSciZkNote.Text = ChemNotes[idx]; }
            _win.SciZkOpenLabLabel = m.RelatedLabLabel;
            LoadQuizLegacy(m.Quiz);
        }

        if (_win.TxtSciZkSlotAnswer != null) { _win.TxtSciZkSlotAnswer.Text = ""; }
        if (_win.SciZkSlotFeedback != null)
        {
            _win.SciZkSlotFeedback.Text = (ActiveSubject == 0 && PhySlotPassed[idx] == 1)
                ? "✓ 历史记录：本题定量采分点已核验通过！"
                : "输入 ③ 步关键结论并点击「核验」，即时校验中考得分点。";
        }
        if (_win.SciZkNoteStatus != null) { _win.SciZkNoteStatus.Text = ""; }

        SelectStage(0);
        SyncCanvasState();
        _win.SyncUnifiedChrome();
        BindingEngine.Flush();
    }

    private void SwitchQuiz(int delta)
    {
        if (ActiveSubject != 0) { return; }
        ZhongkaoModelV2Entry v2 = CurrentPhyV2();
        if (v2 == null || v2.VariantQuizzes == null || v2.VariantQuizzes.Length == 0) { return; }
        _quizIndex = _quizIndex + delta;
        if (_quizIndex < 0) { _quizIndex = v2.VariantQuizzes.Length - 1; }
        if (_quizIndex >= v2.VariantQuizzes.Length) { _quizIndex = 0; }
        LoadActiveQuiz();
        BindingEngine.Flush();
    }

    private void LoadActiveQuiz()
    {
        ZhongkaoModelV2Entry v2 = CurrentPhyV2();
        if (v2 != null && v2.VariantQuizzes != null && v2.VariantQuizzes.Length > 0)
        {
            if (_quizIndex < 0 || _quizIndex >= v2.VariantQuizzes.Length) { _quizIndex = 0; }
            PatternBankVariant q = v2.VariantQuizzes[_quizIndex];
            if (_win.SciZkQuizPager != null) { _win.SciZkQuizPager.Text = (_quizIndex + 1) + "/" + v2.VariantQuizzes.Length; }
            if (_win.BtnSciZkQuizPrev != null) { _win.BtnSciZkQuizPrev.Visibility = v2.VariantQuizzes.Length > 1 ? Visibility.Visible : Visibility.Collapsed; }
            if (_win.BtnSciZkQuizNext != null) { _win.BtnSciZkQuizNext.Visibility = v2.VariantQuizzes.Length > 1 ? Visibility.Visible : Visibility.Collapsed; }
            string stem = q.Stem;
            if (q.ExplicitG != "" && !stem.Contains(q.ExplicitG)) { stem = stem + "（" + q.ExplicitG + "）"; }
            if (_win.SciZkQuizPrompt != null) { _win.SciZkQuizPrompt.Text = stem; }
            if (q.Options != null)
            {
                int i = 0;
                while (i < q.Options.Length && i < 4)
                {
                    string lbl = q.Options[i].Key + ". " + q.Options[i].Text;
                    if (i == 0) { _win.SciZkQuizLabel0 = lbl; }
                    else if (i == 1) { _win.SciZkQuizLabel1 = lbl; }
                    else if (i == 2) { _win.SciZkQuizLabel2 = lbl; }
                    else if (i == 3) { _win.SciZkQuizLabel3 = lbl; }
                    if (q.Options[i].IsPass) { _quizCorrectIdx = i; }
                    i = i + 1;
                }
            }
            if (_win.BtnSciZkQuiz3 != null) { _win.BtnSciZkQuiz3.Visibility = (q.Options != null && q.Options.Length >= 4) ? Visibility.Visible : Visibility.Collapsed; }
            _quizExplain = q.SolutionSummary;
            if (_win.SciZkQuizFeedback != null)
            {
                _win.SciZkQuizFeedback.Text = "请选择 A/B/C/D 作答（可点击 ← / → 切换同源变式题）。";
            }
            return;
        }
        LoadQuizLegacy(_phyModels[ActiveIndex].Quiz);
    }

    private void LoadQuizLegacy(string rawQuiz)
    {
        if (_win.SciZkQuizPager != null) { _win.SciZkQuizPager.Text = "1/1"; }
        if (_win.BtnSciZkQuizPrev != null) { _win.BtnSciZkQuizPrev.Visibility = Visibility.Collapsed; }
        if (_win.BtnSciZkQuizNext != null) { _win.BtnSciZkQuizNext.Visibility = Visibility.Collapsed; }
        if (_win.BtnSciZkQuiz3 != null) { _win.BtnSciZkQuiz3.Visibility = Visibility.Collapsed; }
        string[] parts = rawQuiz.Split("|");
        if (parts.Length >= 6)
        {
            if (_win.SciZkQuizPrompt != null) { _win.SciZkQuizPrompt.Text = parts[0]; }
            _win.SciZkQuizLabel0 = "A. " + parts[1];
            _win.SciZkQuizLabel1 = "B. " + parts[2];
            _win.SciZkQuizLabel2 = "C. " + parts[3];
            _quizCorrectIdx = parts[4] == "1" ? 1 : (parts[4] == "2" ? 2 : 0);
            _quizExplain = parts[5];
        }
        if (_win.SciZkQuizFeedback != null) { _win.SciZkQuizFeedback.Text = "请完成上方同源中考变式自测，检验是否真正掌握本模型！"; }
    }

    public void SelectStage(int stage)
    {
        if (stage < 0) { stage = 0; }
        if (stage > 3) { stage = 3; }
        ActiveStage = stage;
        if (_win.BtnSciZkStep0 != null) { _win.BtnSciZkStep0.Opacity = stage == 0 ? 1.0f : 0.68f; }
        if (_win.BtnSciZkStep1 != null) { _win.BtnSciZkStep1.Opacity = stage == 1 ? 1.0f : 0.68f; }
        if (_win.BtnSciZkStep2 != null) { _win.BtnSciZkStep2.Opacity = stage == 2 ? 1.0f : 0.68f; }
        if (_win.BtnSciZkStep3 != null) { _win.BtnSciZkStep3.Opacity = stage == 3 ? 1.0f : 0.68f; }
        _counterOn = stage == 3;
        _auxReveal = true;
        if (_win.BtnSciZkAux != null) { _win.BtnSciZkAux.Opacity = 1.0f; }
        if (ActiveSubject == 1 && ActiveIndex == 2) { _caseIndex = stage >= 2 ? 1 : 0; }

        string text = "";
        if (ActiveSubject == 0)
        {
            ZhongkaoModelV2Entry v2 = CurrentPhyV2();
            if (v2 != null && v2.Steps != null && stage < v2.Steps.Length)
            {
                ZhongkaoStepEntry st = v2.Steps[stage];
                text = st.Title + "\n" + st.Body;
                BindStepInteractiveCheck(st);
            }
            else
            {
                PhysicsZhongkaoModel m = _phyModels[ActiveIndex];
                text = stage == 0 ? m.StepDecode : (stage == 1 ? m.StepModel : (stage == 2 ? m.StepSolution : m.StepPitfall));
                if (_win.SciZkStepCheckCard != null) { _win.SciZkStepCheckCard.Visibility = Visibility.Collapsed; }
            }
        }
        else
        {
            ChemZhongkaoModel m = _chemModels[ActiveIndex];
            text = stage == 0 ? m.StepDecode : (stage == 1 ? m.StepModel : (stage == 2 ? m.StepSolution : m.StepPitfall));
            if (_win.SciZkStepCheckCard != null) { _win.SciZkStepCheckCard.Visibility = Visibility.Collapsed; }
        }
        if (_win.SciZkStageBody != null) { _win.SciZkStageBody.Text = text; }
        SyncCanvasState();
    }

    private bool HasBit(int mask, int bit)
    {
        return ((mask / bit) % 2) == 1;
    }

    private int SetBit(int mask, int bit)
    {
        return HasBit(mask, bit) ? mask : (mask + bit);
    }

    private void BindStepInteractiveCheck(ZhongkaoStepEntry st)
    {
        if (_win.SciZkStepCheckCard == null) { return; }
        if (st == null || st.CheckMode != "choice4" || st.CheckOptions == null || st.CheckOptions.Length < 4)
        {
            _win.SciZkStepCheckCard.Visibility = Visibility.Collapsed;
            return;
        }
        _win.SciZkStepCheckCard.Visibility = Visibility.Visible;
        if (_win.SciZkStepCheckPrompt != null) { _win.SciZkStepCheckPrompt.Text = "本步引导检查：" + st.CheckPrompt; }
        _stepCorrectKey = st.CorrectKey;
        _stepCorrectIdx = _stepCorrectKey == "A" ? 0 : (_stepCorrectKey == "B" ? 1 : (_stepCorrectKey == "C" ? 2 : 3));
        _win.SciZkStepOptLabel0 = st.CheckOptions[0].Key + ". " + st.CheckOptions[0].Text;
        _win.SciZkStepOptLabel1 = st.CheckOptions[1].Key + ". " + st.CheckOptions[1].Text;
        _win.SciZkStepOptLabel2 = st.CheckOptions[2].Key + ". " + st.CheckOptions[2].Text;
        _win.SciZkStepOptLabel3 = st.CheckOptions[3].Key + ". " + st.CheckOptions[3].Text;
        if (_win.SciZkStepCheckFeedback != null)
        {
            int bit = ActiveStage == 0 ? 1 : (ActiveStage == 1 ? 2 : (ActiveStage == 2 ? 4 : 8));
            bool done = HasBit(PhyStepPassedMask[ActiveIndex], bit);
            _win.SciZkStepCheckFeedback.Text = done
                ? ("✓ 已完成本步核验！得分点：" + st.ScoringPoint)
                : ("请选择正确选项解锁本步采分点（" + st.ScoringPoint + "）");
        }
    }

    public void AnswerStepChoice(int idx)
    {
        ZhongkaoModelV2Entry v2 = CurrentPhyV2();
        if (v2 == null || v2.Steps == null || ActiveStage >= v2.Steps.Length) { return; }
        ZhongkaoStepEntry st = v2.Steps[ActiveStage];
        if (idx == _stepCorrectIdx)
        {
            int bit = ActiveStage == 0 ? 1 : (ActiveStage == 1 ? 2 : (ActiveStage == 2 ? 4 : 8));
            PhyStepPassedMask[ActiveIndex] = SetBit(PhyStepPassedMask[ActiveIndex], bit);
            if (_win.SciZkStepCheckFeedback != null)
            {
                _win.SciZkStepCheckFeedback.Text = "✓ 引导检查通过！" + st.Explanation + "\n【采分点】" + st.ScoringPoint;
            }
        }
        else
        {
            PhyWrongCount[ActiveIndex] = PhyWrongCount[ActiveIndex] + 1;
            string diag = (st.CheckOptions != null && idx < st.CheckOptions.Length) ? st.CheckOptions[idx].Diagnostic : "";
            if (_win.SciZkStepCheckFeedback != null)
            {
                _win.SciZkStepCheckFeedback.Text = "× 再想想：" + (diag != "" ? diag : "对照上方题眼/模型要点再选一次！") + "\n（可重新选择）";
            }
        }
        BindingEngine.Flush();
    }

    private void SyncCanvasState()
    {
        if (_win.PhyZkCanvas != null)
        {
            _win.PhyZkCanvas.Visibility = ActiveSubject == 0 ? Visibility.Visible : Visibility.Collapsed;
            _win.PhyZkCanvas.ModelIndex = ActiveIndex;
            _win.PhyZkCanvas.CurrentStage = ActiveStage;
            _win.PhyZkCanvas.AuxReveal = _auxReveal;
            _win.PhyZkCanvas.CaseIndex = _caseIndex;
            _win.PhyZkCanvas.CounterExampleOn = _counterOn;
            _win.PhyZkCanvas.InvalidateDraw();
        }
        if (_win.ChemZkCanvas != null)
        {
            _win.ChemZkCanvas.Visibility = ActiveSubject == 1 ? Visibility.Visible : Visibility.Collapsed;
            _win.ChemZkCanvas.ModelIndex = ActiveIndex;
            _win.ChemZkCanvas.CurrentStage = ActiveStage;
            _win.ChemZkCanvas.AuxReveal = _auxReveal;
            _win.ChemZkCanvas.CaseIndex = _caseIndex;
            _win.ChemZkCanvas.CounterExampleOn = _counterOn;
            _win.ChemZkCanvas.InvalidateDraw();
        }
    }

    public void VerifySlot()
    {
        string ans = _win.TxtSciZkSlotAnswer != null ? _win.TxtSciZkSlotAnswer.Text : "";
        bool ok = false;
        string sol = "";
        if (ActiveSubject == 0)
        {
            PhysicsZhongkaoModel m = _phyModels[ActiveIndex];
            ok = m.CheckSlot(ans);
            sol = m.SlotSolution;
            if (!ok)
            {
                ZhongkaoModelV2Entry v2 = CurrentPhyV2();
                if (v2 != null && v2.Steps != null && v2.Steps.Length > 2 && v2.Steps[2].Accepted != "")
                {
                    string[] accs = v2.Steps[2].Accepted.Split("|");
                    string norm = ans.Trim().Replace(" ", "").ToLower();
                    int ai = 0;
                    while (ai < accs.Length)
                    {
                        if (norm != "" && norm == accs[ai].Trim().Replace(" ", "").ToLower()) { ok = true; break; }
                        ai = ai + 1;
                    }
                    if (ok) { sol = "✓ 核验通过！" + v2.Steps[2].Explanation + "（" + v2.Steps[2].ScoringPoint + "）"; }
                }
            }
            if (ok) { PhySlotPassed[ActiveIndex] = 1; PhyStepPassedMask[ActiveIndex] = SetBit(PhyStepPassedMask[ActiveIndex], 4); }
            else { PhyWrongCount[ActiveIndex] = PhyWrongCount[ActiveIndex] + 1; }
        }
        else
        {
            ChemZhongkaoModel m = _chemModels[ActiveIndex];
            ok = m.CheckSlot(ans);
            sol = m.SlotSolution;
        }
        if (_win.SciZkSlotFeedback != null)
        {
            _win.SciZkSlotFeedback.Text = ok
                ? sol
                : ("答案尚未匹配核心采分点，请点击「③ 满分规范步骤」核对公式与单位，或重试。");
        }
    }

    public void AnswerQuiz(int choice)
    {
        if (_win.SciZkQuizFeedback == null) { return; }
        if (ActiveSubject == 0)
        {
            ZhongkaoModelV2Entry v2 = CurrentPhyV2();
            if (v2 != null && v2.VariantQuizzes != null && _quizIndex < v2.VariantQuizzes.Length)
            {
                PatternBankVariant q = v2.VariantQuizzes[_quizIndex];
                if (q.Options != null && choice >= 0 && choice < q.Options.Length)
                {
                    PatternBankOption picked = q.Options[choice];
                    if (picked.IsPass)
                    {
                        int bit = _quizIndex == 0 ? 1 : (_quizIndex == 1 ? 2 : 4);
                        PhyQuizPassedMask[ActiveIndex] = SetBit(PhyQuizPassedMask[ActiveIndex], bit);
                        _win.SciZkQuizFeedback.Text = "✓ 变式通关！" + picked.Diagnostic + "\n" + q.SolutionSummary;
                    }
                    else
                    {
                        PhyWrongCount[ActiveIndex] = PhyWrongCount[ActiveIndex] + 1;
                        _win.Study.UpsertWrongItem(q.Id, v2.Code, v2.Code, picked.MisconceptionTag,
                            v2.LabTerm + ":" + v2.LabChapterId + ":" + v2.LabSubMode, picked.Key, 0, true);
                        _win.SciZkQuizFeedback.Text = "× 掉进命题陷阱（已记入错题本「待补学」）！\n【错因提示】" + picked.Diagnostic + "\n先看左侧「④ 高频避坑」红线，再重试！";
                        _counterOn = true;
                        SyncCanvasState();
                    }
                    BindingEngine.Flush();
                    return;
                }
            }
        }
        if (choice == _quizCorrectIdx)
        {
            _win.SciZkQuizFeedback.Text = "✓ 变式通关！" + _quizExplain;
        }
        else
        {
            _win.SciZkQuizFeedback.Text = "✗ 掉进中考命题陷阱啦！先点「④ 高频避坑」看红线警示，再重试或切下一步。";
            _counterOn = true;
            SyncCanvasState();
        }
    }

    public void SaveNote()
    {
        string txt = _win.TxtSciZkNote != null ? _win.TxtSciZkNote.Text : "";
        if (ActiveSubject == 0)
        {
            PhysicsNotes[ActiveIndex] = txt;
            PhyLastTs[ActiveIndex] = "saved:" + txt.Length;
        }
        else { ChemNotes[ActiveIndex] = txt; }
        if (_win.SciZkNoteStatus != null)
        {
            string code = ActiveSubject == 0 ? _phyModels[ActiveIndex].Code : _chemModels[ActiveIndex].Code;
            _win.SciZkNoteStatus.Text = "✓ 已保存 " + code + " 压轴复盘笔记（" + txt.Length + " 字）。";
        }
    }

    public void BackToSubject()
    {
        if (_win.Catalog != null)
        {
            if (ActiveSubject == 0) { _win.Catalog.OpenBookDirect(0, 4, ActiveIndex); }
            else { _win.Catalog.OpenBookDirect(1, 2, ActiveIndex); }
            return;
        }
        if (ActiveSubject == 0) { _win.SwitchRoute(11); }
        else if (_win.ChemG9A != null) { _win.ChemG9A.OpenCurrentLesson(); }
    }

    public void OpenRelatedLab()
    {
        if (ActiveSubject == 0)
        {
            ZhongkaoModelV2Entry v2 = CurrentPhyV2();
            int relTerm = v2 != null ? v2.LabTerm : _phyModels[ActiveIndex].RelatedTerm;
            int relCh = v2 != null ? v2.LabChapterId : _phyModels[ActiveIndex].RelatedChapter;
            int relSub = v2 != null ? v2.LabSubMode : _phyModels[ActiveIndex].RelatedSubMode;
            string linkKind = v2 != null ? v2.LabLinkKind : (ActiveIndex <= 1 ? "G8_DIRECT" : "G8_PREREQ");

            if (linkKind == "G9_TOPIC")
            {
                if (_win.SciZkPrereqNotice != null)
                {
                    _win.SciZkPrereqNotice.Text = "【九年级专题边界】本专题核心电路/热机实验台规划中；已为你开启当前画板交互演练与「切换双状态/工况」。";
                    _win.SciZkPrereqNotice.Visibility = Visibility.Visible;
                }
                _caseIndex = _caseIndex == 0 ? 1 : 0;
                _auxReveal = true;
                SyncCanvasState();
                BindingEngine.Flush();
                return;
            }

            if (relTerm == 1 && _win.G8B != null)
            {
                _win.SetSemesterSilent(1);
                _win.G8B.OpenLab(relCh, relSub);
            }
            else
            {
                _win.SetSemesterSilent(0);
                _win.SwitchRoute(relCh >= 1 && relCh <= 5 ? relCh : 4);
                if (relCh == 1 && _win.Ch1 != null) { _win.Ch1.SetSubMode(relSub); }
                else if (relCh == 2 && _win.Ch2 != null) { _win.Ch2.SetSubMode(relSub); }
                else if (relCh == 3 && _win.Ch3 != null) { _win.Ch3.Sync(false); }
                else if (relCh == 4 && _win.Ch4 != null) { _win.Ch4.SetSubMode(relSub); }
                else if (relCh == 5 && _win.Ch5 != null) { _win.Ch5.ApplyMode(relSub); }
            }
        }
        else if (_win.ChemG9A != null)
        {
            ChemZhongkaoModel m = _chemModels[ActiveIndex];
            _win.ChemG9A.ChemTermMode = m.RelatedTerm == 1 ? 1 : 0;
            _win.ChemG9A.OpenLab(m.RelatedChapter, m.RelatedSubMode);
        }
    }

    public void StepAnim(float dt)
    {
        if (ActiveSubject == 0 && _win.PhyZkCanvas != null) { _win.PhyZkCanvas.StepAnim(dt); }
        else if (ActiveSubject == 1 && _win.ChemZkCanvas != null) { _win.ChemZkCanvas.StepAnim(dt); }
    }

    public string CurrentBreadcrumbTitle()
    {
        if (ActiveSubject == 0) { return _phyModels[ActiveIndex].Code + " " + _phyModels[ActiveIndex].Title; }
        return _chemModels[ActiveIndex].Code + " " + _chemModels[ActiveIndex].Title;
    }
}
