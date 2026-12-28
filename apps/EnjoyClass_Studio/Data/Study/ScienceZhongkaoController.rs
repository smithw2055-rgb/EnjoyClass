// @aero-asset guid=a8d75e33-4c21-4f9b-9b63-1c4f8a7d2090
module EnjoyClass.Studio;

import Aero.UI;
import Aero.Physics.Kit;
import Aero.Chemistry.Kit;

// Shared 3-column Zhongkao Capstone Masterclass controller for Physics (ZK-P01..ZK-P08)
// and Chemistry (ZK-C01..ZK-C08), driving PanelScienceZhongkao with dedicated MTSDF canvases,
// 4-stage deep analysis, deterministic Step-3 slot verification, isomorphic Zhongkao quizzes,
// personal review notes, and direct jump-to-lab links.
public class ScienceZhongkaoController
{
    private MainWindow _win;
    private PhysicsZhongkaoModel[] _phyModels;
    private ChemZhongkaoModel[] _chemModels;
    private string[] _phyNotes;
    private string[] _chemNotes;

    public int ActiveSubject { get; private set; } = 0; // 0=Physics, 1=Chemistry
    public int ActiveIndex { get; private set; } = 0;   // 0..7
    public int ActiveStage { get; private set; } = 0;   // 0..3

    private bool _auxReveal = true;
    private int _caseIndex = 0;
    private bool _counterOn = false;
    private int _quizCorrectIdx = 0;
    private string _quizExplain = "";

    public ScienceZhongkaoController(MainWindow win)
    {
        _win = win;
        _phyModels = PhysicsZhongkaoCatalog.CreateAll();
        _chemModels = ChemZhongkaoCatalog.CreateAll();
        _phyNotes = new string[8];
        _chemNotes = new string[8];
        int i = 0;
        while (i < 8)
        {
            _phyNotes[i] = "";
            _chemNotes[i] = "";
            i = i + 1;
        }
    }

    public void Wire()
    {
        // Entry points across Physics & Chemistry views
        if (_win.BtnTreePhyZhongkao != null) { _win.BtnTreePhyZhongkao.Click += (object s, RoutedEventArgs e) => { OpenPhysicsZhongkao(0); }; }
        if (_win.BtnLessonPhyZhongkao != null) { _win.BtnLessonPhyZhongkao.Click += (object s, RoutedEventArgs e) => { OpenPhysicsZhongkao(0); }; }
        if (_win.BtnG8BLessonPhyZhongkao != null) { _win.BtnG8BLessonPhyZhongkao.Click += (object s, RoutedEventArgs e) => { OpenPhysicsZhongkao(0); }; }
        if (_win.BtnChemZhongkao != null) { _win.BtnChemZhongkao.Click += (object s, RoutedEventArgs e) => { OpenChemZhongkao(0); }; }
        if (_win.BtnChemCapZhongkao != null) { _win.BtnChemCapZhongkao.Click += (object s, RoutedEventArgs e) => { OpenChemZhongkao(0); }; }

        // Subject switch & navigation inside PanelScienceZhongkao
        if (_win.BtnSciZkSwitch != null)
        {
            _win.BtnSciZkSwitch.Click += (object s, RoutedEventArgs e) => {
                if (ActiveSubject == 0) { OpenChemZhongkao(0); }
                else { OpenPhysicsZhongkao(0); }
            };
        }
        if (_win.BtnSciZkBack != null)
        {
            _win.BtnSciZkBack.Click += (object s, RoutedEventArgs e) => { BackToSubject(); };
        }

        // Model selector buttons 0..7
        if (_win.BtnSciZk0 != null) { _win.BtnSciZk0.Click += (object s, RoutedEventArgs e) => { SelectModel(0); }; }
        if (_win.BtnSciZk1 != null) { _win.BtnSciZk1.Click += (object s, RoutedEventArgs e) => { SelectModel(1); }; }
        if (_win.BtnSciZk2 != null) { _win.BtnSciZk2.Click += (object s, RoutedEventArgs e) => { SelectModel(2); }; }
        if (_win.BtnSciZk3 != null) { _win.BtnSciZk3.Click += (object s, RoutedEventArgs e) => { SelectModel(3); }; }
        if (_win.BtnSciZk4 != null) { _win.BtnSciZk4.Click += (object s, RoutedEventArgs e) => { SelectModel(4); }; }
        if (_win.BtnSciZk5 != null) { _win.BtnSciZk5.Click += (object s, RoutedEventArgs e) => { SelectModel(5); }; }
        if (_win.BtnSciZk6 != null) { _win.BtnSciZk6.Click += (object s, RoutedEventArgs e) => { SelectModel(6); }; }
        if (_win.BtnSciZk7 != null) { _win.BtnSciZk7.Click += (object s, RoutedEventArgs e) => { SelectModel(7); }; }

        // Diagram controls
        if (_win.BtnSciZkAux != null)
        {
            _win.BtnSciZkAux.Click += (object s, RoutedEventArgs e) => {
                _auxReveal = !_auxReveal;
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

        // 4-stage analysis tabs
        if (_win.BtnSciZkStep0 != null) { _win.BtnSciZkStep0.Click += (object s, RoutedEventArgs e) => { SelectStage(0); }; }
        if (_win.BtnSciZkStep1 != null) { _win.BtnSciZkStep1.Click += (object s, RoutedEventArgs e) => { SelectStage(1); }; }
        if (_win.BtnSciZkStep2 != null) { _win.BtnSciZkStep2.Click += (object s, RoutedEventArgs e) => { SelectStage(2); }; }
        if (_win.BtnSciZkStep3 != null) { _win.BtnSciZkStep3.Click += (object s, RoutedEventArgs e) => { SelectStage(3); }; }

        // Step-3 quantitative verification slot
        if (_win.BtnSciZkSlotVerify != null) { _win.BtnSciZkSlotVerify.Click += (object s, RoutedEventArgs e) => { VerifySlot(); }; }

        // Isomorphic Zhongkao quiz buttons
        if (_win.BtnSciZkQuiz0 != null) { _win.BtnSciZkQuiz0.Click += (object s, RoutedEventArgs e) => { AnswerQuiz(0); }; }
        if (_win.BtnSciZkQuiz1 != null) { _win.BtnSciZkQuiz1.Click += (object s, RoutedEventArgs e) => { AnswerQuiz(1); }; }
        if (_win.BtnSciZkQuiz2 != null) { _win.BtnSciZkQuiz2.Click += (object s, RoutedEventArgs e) => { AnswerQuiz(2); }; }

        // Notes & related lab jump
        if (_win.BtnSciZkSaveNote != null) { _win.BtnSciZkSaveNote.Click += (object s, RoutedEventArgs e) => { SaveNote(); }; }
        if (_win.BtnSciZkOpenLab != null) { _win.BtnSciZkOpenLab.Click += (object s, RoutedEventArgs e) => { OpenRelatedLab(); }; }
    }

    public void OpenPhysicsZhongkao(int idx)
    {
        ActiveSubject = 0;
        _win.SubjectMode = 0;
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
        ActiveStage = 0;
        _auxReveal = true;
        _caseIndex = 0;
        _counterOn = false;

        if (ActiveSubject == 0)
        {
            PhysicsZhongkaoModel m = _phyModels[idx];
            if (_win.SciZkTitle != null) { _win.SciZkTitle.Text = m.Code + "  " + m.Title; }
            if (_win.SciZkExamTag != null) { _win.SciZkExamTag.Text = m.ExamTag; }
            if (_win.SciZkProblemStem != null) { _win.SciZkProblemStem.Text = m.ProblemStem; }
            if (_win.SciZkSlotPrompt != null) { _win.SciZkSlotPrompt.Text = m.SlotPrompt; }
            if (_win.TxtSciZkNote != null) { _win.TxtSciZkNote.Text = _phyNotes[idx]; }
            _win.SciZkOpenLabLabel = m.RelatedLabLabel;
            LoadQuiz(m.Quiz);
        }
        else
        {
            ChemZhongkaoModel m = _chemModels[idx];
            if (_win.SciZkTitle != null) { _win.SciZkTitle.Text = m.Code + "  " + m.Title; }
            if (_win.SciZkExamTag != null) { _win.SciZkExamTag.Text = m.ExamTag; }
            if (_win.SciZkProblemStem != null) { _win.SciZkProblemStem.Text = m.ProblemStem; }
            if (_win.SciZkSlotPrompt != null) { _win.SciZkSlotPrompt.Text = m.SlotPrompt; }
            if (_win.TxtSciZkNote != null) { _win.TxtSciZkNote.Text = _chemNotes[idx]; }
            _win.SciZkOpenLabLabel = m.RelatedLabLabel;
            LoadQuiz(m.Quiz);
        }

        if (_win.TxtSciZkSlotAnswer != null) { _win.TxtSciZkSlotAnswer.Text = ""; }
        if (_win.SciZkSlotFeedback != null) { _win.SciZkSlotFeedback.Text = "输入 ③ 步关键结论并点击「核验」，即时校验中考得分点。"; }
        if (_win.SciZkNoteStatus != null) { _win.SciZkNoteStatus.Text = ""; }

        SelectStage(0);
        SyncCanvasState();
        _win.SyncUnifiedChrome();
        BindingEngine.Flush();
    }

    private void LoadQuiz(string rawQuiz)
    {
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
        if (stage == 3) { _counterOn = true; }

        string text = "";
        if (ActiveSubject == 0)
        {
            PhysicsZhongkaoModel m = _phyModels[ActiveIndex];
            text = stage == 0 ? m.StepDecode : (stage == 1 ? m.StepModel : (stage == 2 ? m.StepSolution : m.StepPitfall));
        }
        else
        {
            ChemZhongkaoModel m = _chemModels[ActiveIndex];
            text = stage == 0 ? m.StepDecode : (stage == 1 ? m.StepModel : (stage == 2 ? m.StepSolution : m.StepPitfall));
        }
        if (_win.SciZkStageBody != null) { _win.SciZkStageBody.Text = text; }
        SyncCanvasState();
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
                : ("✗ 答案尚未匹配核心采分点，请点击「③ 满分规范步骤」核对公式与单位，或重试。\n提示：" + sol);
        }
    }

    public void AnswerQuiz(int choice)
    {
        if (_win.SciZkQuizFeedback == null) { return; }
        if (choice == _quizCorrectIdx)
        {
            _win.SciZkQuizFeedback.Text = "✓ 变式通关！" + _quizExplain;
        }
        else
        {
            _win.SciZkQuizFeedback.Text = "✗ 掉进中考命题陷阱啦！先点「④ 高频避坑」看红线警示，再核对解析：\n" + _quizExplain;
            _counterOn = true;
            SyncCanvasState();
        }
    }

    public void SaveNote()
    {
        string txt = _win.TxtSciZkNote != null ? _win.TxtSciZkNote.Text : "";
        if (ActiveSubject == 0) { _phyNotes[ActiveIndex] = txt; }
        else { _chemNotes[ActiveIndex] = txt; }
        if (_win.SciZkNoteStatus != null)
        {
            string code = ActiveSubject == 0 ? _phyModels[ActiveIndex].Code : _chemModels[ActiveIndex].Code;
            _win.SciZkNoteStatus.Text = "✓ 已保存 " + code + " 压轴复盘笔记（" + txt.Length + " 字）。";
        }
    }

    public void BackToSubject()
    {
        if (ActiveSubject == 0)
        {
            _win.SwitchRoute(11);
        }
        else if (_win.ChemG9A != null)
        {
            _win.ChemG9A.OpenCurrentLesson();
        }
    }

    public void OpenRelatedLab()
    {
        if (ActiveSubject == 0)
        {
            PhysicsZhongkaoModel m = _phyModels[ActiveIndex];
            if (m.RelatedTerm == 1 && _win.G8B != null)
            {
                _win.SetSemesterSilent(1);
                _win.G8B.OpenLab(m.RelatedChapter, m.RelatedSubMode);
            }
            else
            {
                _win.SetSemesterSilent(0);
                _win.SwitchRoute(m.RelatedChapter >= 1 && m.RelatedChapter <= 5 ? m.RelatedChapter : 4);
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
