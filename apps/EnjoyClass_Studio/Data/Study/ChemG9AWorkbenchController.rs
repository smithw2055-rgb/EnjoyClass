// @aero-asset guid=c7d41e92-83a1-4b5f-9e22-6a3c0f8d9104
module EnjoyClass.Studio;

import Aero.UI;
import Aero.Physics.Kit;
import Aero.Chemistry.Kit;
import RealScript.Math;

// Unified controller for Jiangsu Grade-9 Fall & Spring Chemistry (2024/2025 HuJiao Ch1-Ch9 + RenJiao mapping):
// - G9A (Ch1-5, 16 lessons + 9 capstones + 21 misconceptions) & G9B (Ch6-9, 13 lessons + 6 capstones + 16 misconceptions)
// - Synchronized lesson reader with 29-section ChemFallLessonDiagram, 3 observation cases, Check+Transfer quizzes & hard gates
// - 3-column interactive Macro-Micro-Symbolic workbench driving lifelike 2.5D ChemLabCanvas + MicroLensOverlay + SymbolicBar
// - Semantic C++ controlId dispatch, Stage-1 no-formula discipline, all 37 misconception tags reachable, & 3-tier Socratic tutor.
public class ChemG9AWorkbenchController
{
    private MainWindow _win;
    public ChemStudyStateStore Store { get; private set; }
    public ChemSpringStudyStateStore StoreB { get; private set; }
    public ChemMisconceptionBook Book { get; private set; }
    public ChemMisconceptionBook BookB { get; private set; }
    public ChemCoreClient CoreClient { get; private set; }
    public int ChemTermMode { get; set; } = 0; // 0=G9A Fall (Ch1-5), 1=G9B Spring (Ch6-9)

    public int Chapter { get; set; } = 2;     // 1..5 (G9A) or 6..9 (G9B)
    public int SubMode { get; set; } = 0;     // 0..3 within chapter
    public float ParamA { get; set; } = 1.0f;
    public float ParamB { get; set; } = 0.0f;
    public bool ToggleA { get; set; } = false;
    public bool ToggleB { get; set; } = false;
    public int ModeTag { get; set; } = 0;
    public bool MicroLensOn { get; set; } = true;
    public string ActiveTag { get; private set; } = "M_CHEM_AIR_O2_ERR";

    private int _capIdx = 0;
    private bool _predLocked = false;
    private int _socraticTier = 1;

    public ChemG9AWorkbenchController(MainWindow win)
    {
        _win = win;
        Store = new ChemStudyStateStore();
        StoreB = new ChemSpringStudyStateStore();
        Book = new ChemMisconceptionBook();
        BookB = ChemMisconceptionBook.CreateGrade9SpringCatalog();
        CoreClient = new ChemCoreClient();
    }

    private void SyncTermLabels()
    {
        if (ChemTermMode == 1)
        {
            _win.ChemTermSwitchLabel = "九下 | 切九上";
            _win.ChemChTabLabel0 = "06  金属资源综合利用";
            _win.ChemChTabLabel1 = "07  溶液";
            _win.ChemChTabLabel2 = "08  常见的酸、碱、盐";
            _win.ChemChTabLabel3 = "09  化学与社会发展";
            _win.ChemChTabLabel4 = "";
            if (_win.ChemChTab4 != null) { _win.ChemChTab4.Visibility = Visibility.Collapsed; }
            _win.ChemCapstoneBtnLabel = "进阶与跨学科实践 (6项)";
            _win.ChemCapHeadingText = "九下化学 · 进阶与实践";
            _win.ChemCapLabel0 = "CAP-C06 · 混合盐分步置换";
            _win.ChemCapLabel1 = "CAP-C07 · 溶解度析晶与误差";
            _win.ChemCapLabel2 = "CAP-C08 · 中和滴定与除杂";
            _win.ChemCapLabel3 = "PRJ-C04 · 土壤酸碱性改良";
            _win.ChemCapLabel4 = "PRJ-C05 · 海洋资源与粗盐提纯";
            _win.ChemCapLabel5 = "PRJ-C06 · 垃圾分类与废金属回收";
            _win.ChemCapLabel6 = "";
            _win.ChemCapLabel7 = "";
            _win.ChemCapLabel8 = "";
            if (_win.BtnChemCap6 != null) { _win.BtnChemCap6.Visibility = Visibility.Collapsed; }
            if (_win.BtnChemCap7 != null) { _win.BtnChemCap7.Visibility = Visibility.Collapsed; }
            if (_win.BtnChemCap8 != null) { _win.BtnChemCap8.Visibility = Visibility.Collapsed; }
        }
        else
        {
            _win.ChemTermSwitchLabel = "九上 | 切九下";
            _win.ChemChTabLabel0 = "01  开启化学之门";
            _win.ChemChTabLabel1 = "02  空气与水资源";
            _win.ChemChTabLabel2 = "03  物质构成的奥秘";
            _win.ChemChTabLabel3 = "04  认识化学反应";
            _win.ChemChTabLabel4 = "05  奇妙的二氧化碳";
            if (_win.ChemChTab4 != null) { _win.ChemChTab4.Visibility = Visibility.Visible; }
            _win.ChemCapstoneBtnLabel = "进阶与跨学科实践 (9项)";
            _win.ChemCapHeadingText = "九上化学 · 进阶与实践";
            _win.ChemCapLabel0 = "INTRO-C · 新物质判据";
            _win.ChemCapLabel1 = "CAP-C01 · 量筒俯仰视误差";
            _win.ChemCapLabel2 = "CAP-C02 · 红磷测氧故障案";
            _win.ChemCapLabel3 = "CAP-C03 · 蒸发vs电解微账本";
            _win.ChemCapLabel4 = "CAP-C04 · 气球守恒与浮力";
            _win.ChemCapLabel5 = "CAP-C05 · 稀硫酸钝化哑火";
            _win.ChemCapLabel6 = "PRJ-C01 · 制作简易供氧器";
            _win.ChemCapLabel7 = "PRJ-C02 · 水质检测与净水器";
            _win.ChemCapLabel8 = "PRJ-C03 · 碳中和低碳方案";
            if (_win.BtnChemCap6 != null) { _win.BtnChemCap6.Visibility = Visibility.Visible; }
            if (_win.BtnChemCap7 != null) { _win.BtnChemCap7.Visibility = Visibility.Visible; }
            if (_win.BtnChemCap8 != null) { _win.BtnChemCap8.Visibility = Visibility.Visible; }
        }
    }

    public void OpenKnowledgeMap()
    {
        if (_win.Catalog != null) { _win.Catalog.OpenSubjectShelf(1); }
    }

    public void OpenCurrentLesson()
    {
        if (ChemTermMode == 1) { OpenSpringLesson(StoreB.Section); }
        else { OpenLesson(Store.Section); }
    }

    public void OpenCurrentLab()
    {
        if (ChemTermMode == 1) { OpenSpringLabForSection(StoreB.Section); }
        else { OpenLabForSection(Store.Section); }
    }

    public void ToggleChemSemester()
    {
        ChemTermMode = ChemTermMode == 0 ? 1 : 0;
        if (ChemTermMode == 1) { OpenSpringLesson(StoreB.Section); }
        else { OpenLesson(Store.Section); }
    }

    public void OpenSpringLesson(int sec)
    {
        ChemTermMode = 1;
        _win.SubjectMode = 1;
        SyncTermLabels();
        StoreB.SelectSection(sec);
        _win.HideAllPanels();
        if (_win.PanelChemG9ALessons != null) { _win.PanelChemG9ALessons.Visibility = Visibility.Visible; }
        RefreshSpringLessonView();
        _win.SyncUnifiedChrome();
        BindingEngine.Flush();
    }

    public void OpenSpringLabForSection(int sec)
    {
        StoreB.SelectSection(sec);
        int ch = StoreB.CurrentLesson.Chapter;
        int sub = sec - StoreB.ChapterStartFor(sec);
        OpenSpringLab(ch, sub);
    }

    public void OpenSpringLab(int ch, int sub)
    {
        ChemTermMode = 1;
        _win.SubjectMode = 1;
        SyncTermLabels();
        Chapter = ch < 6 ? 6 : (ch > 9 ? 9 : ch);
        int maxSub = Chapter == 9 ? 3 : 2;
        SubMode = sub < 0 ? 0 : (sub > maxSub ? maxSub : sub);
        ToggleA = false;
        ToggleB = false;
        ModeTag = 0;
        ParamA = Chapter == 6 ? 1.0f : (Chapter == 7 ? 6.0f : (Chapter == 8 ? (SubMode == 0 ? 2.0f : 0.0f) : 1.0f));
        ParamB = 0.0f;
        _predLocked = false;
        _socraticTier = 1;
        int sec = SpringSectionForLab(Chapter, SubMode);
        StoreB.SelectSection(sec);
        if (_win.ChemCanvas != null)
        {
            _win.ChemCanvas.ResetInteractive();
            _win.ChemCanvas.ChallengeCompleted = StoreB.LabDone[sec] == 1;
        }
        ActiveTag = SpringTagFor(Chapter, SubMode);
        CoreClient.SwitchLab(StoreB.CurrentLesson.LabId, Chapter);
        _win.HideAllPanels();
        if (_win.PanelChemG9AWorkbench != null) { _win.PanelChemG9AWorkbench.Visibility = Visibility.Visible; }
        if (_win.ChemAiDrawerPanel != null) { _win.ChemAiDrawerPanel.Visibility = Visibility.Collapsed; }
        if (_win.ChemTutorMsg != null) { _win.ChemTutorMsg.Text = CoreClient.GetSocraticReply(ActiveTag, 1); }
        SyncCanvas();
        _win.SyncUnifiedChrome();
        BindingEngine.Flush();
    }

    public void OpenSpringCapstone(int idx)
    {
        ChemTermMode = 1;
        _win.SubjectMode = 1;
        SyncTermLabels();
        int ci = idx < 0 ? 0 : (idx > 5 ? 5 : idx);
        _capIdx = ci;
        StoreB.CapstoneIndex = ci;
        _win.HideAllPanels();
        if (_win.PanelChemG9ACapstone != null) { _win.PanelChemG9ACapstone.Visibility = Visibility.Visible; }
        string[] cap = ChemG9BCapstone.At(ci);
        if (_win.ChemCapTitle != null) { _win.ChemCapTitle.Text = cap[0]; }
        if (_win.ChemCapTask != null) { _win.ChemCapTask.Text = cap[1]; }
        if (_win.ChemCapSubmit != null) { _win.ChemCapSubmit.Text = cap[2]; }
        if (_win.ChemCapInput != null) { _win.ChemCapInput.Text = StoreB.CapstoneEvidence[ci]; }
        if (_win.ChemCapRef != null) { _win.ChemCapRef.Text = StoreB.CapstoneEvidence[ci] != "" ? cap[4] : "提交九下实践证据后显示参考自评。"; }
        if (_win.ChemCapStatus != null) { _win.ChemCapStatus.Text = StoreB.CapstoneEvidence[ci] != "" ? "已保存九下实践记录（独立存档 enjoyclass-chem-g9b-v1）" : "尚未记录本项实践证据"; }
        _win.SyncUnifiedChrome();
        BindingEngine.Flush();
    }

    private void SetChemPairVis(Border a, Border b, bool active)
    {
        Visibility v = active ? Visibility.Visible : Visibility.Collapsed;
        if (a != null) { a.Visibility = v; }
        if (b != null) { b.Visibility = v; }
    }

    private void SyncLessonCatalogAndCaseHighlights(int chIdx, int secOff, int activeCase)
    {
        if (_win.ChemChSel0 != null) { _win.ChemChSel0.Visibility = chIdx == 0 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.ChemChSel1 != null) { _win.ChemChSel1.Visibility = chIdx == 1 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.ChemChSel2 != null) { _win.ChemChSel2.Visibility = chIdx == 2 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.ChemChSel3 != null) { _win.ChemChSel3.Visibility = chIdx == 3 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.ChemChSel4 != null) { _win.ChemChSel4.Visibility = chIdx == 4 ? Visibility.Visible : Visibility.Collapsed; }
        SetChemPairVis(_win.ChemSecSel0, _win.ChemSecBar0, secOff == 0);
        SetChemPairVis(_win.ChemSecSel1, _win.ChemSecBar1, secOff == 1);
        SetChemPairVis(_win.ChemSecSel2, _win.ChemSecBar2, secOff == 2);
        SetChemPairVis(_win.ChemSecSel3, _win.ChemSecBar3, secOff == 3);
        if (_win.ChemCaseSel0 != null) { _win.ChemCaseSel0.Visibility = activeCase == 0 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.ChemCaseSel1 != null) { _win.ChemCaseSel1.Visibility = activeCase == 1 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.ChemCaseSel2 != null) { _win.ChemCaseSel2.Visibility = activeCase == 2 ? Visibility.Visible : Visibility.Collapsed; }
    }

    private string CurrentChapterTitle(int chapter)
    {
        if (chapter == 1) { return "第 1 章 · 开启化学之门"; }
        if (chapter == 2) { return "第 2 章 · 空气与水资源"; }
        if (chapter == 3) { return "第 3 章 · 物质构成的奥秘"; }
        if (chapter == 4) { return "第 4 章 · 认识化学反应"; }
        if (chapter == 5) { return "第 5 章 · 奇妙的二氧化碳"; }
        if (chapter == 6) { return "第 6 章 · 金属资源综合利用"; }
        if (chapter == 7) { return "第 7 章 · 溶液"; }
        if (chapter == 8) { return "第 8 章 · 常见的酸、碱、盐"; }
        return "第 9 章 · 化学与社会发展";
    }

    private void RefreshSpringLessonView()
    {
        ChemSpringLesson l = StoreB.CurrentLesson;
        int sec = StoreB.Section;
        int cs = StoreB.ChapterStart;
        int cnt = StoreB.ChapterSectionCount(l.Chapter);
        int chDone = 0;
        int pi = 0;
        while (pi < cnt)
        {
            if (StoreB.Phase[cs + pi] == 3) { chDone = chDone + 1; }
            pi = pi + 1;
        }
        if (_win.ChemCurrentChapterHeading != null) { _win.ChemCurrentChapterHeading.Text = CurrentChapterTitle(l.Chapter); }
        if (_win.ChemStudyProgress != null) { _win.ChemStudyProgress.Text = "本章已通关：" + chDone + "/" + cnt + " 节"; }
        if (_win.ChemStudyFeedback != null && _win.ChemStudyFeedback.Text == "") { _win.ChemStudyFeedback.Text = "选择上方任一选项即可查看解析提示。"; }
        if (_win.ChemLessonTitle != null) { _win.ChemLessonTitle.Text = l.Title; }
        if (_win.ChemLessonGoal != null) { _win.ChemLessonGoal.Text = l.Goal; }
        if (_win.ChemLessonRule != null) { _win.ChemLessonRule.Text = l.Rule; }
        if (_win.ChemLessonPractice != null) { _win.ChemLessonPractice.Text = l.Practice[0]; }
        if (_win.ChemDiagram != null)
        {
            _win.ChemDiagram.TermMode = 1;
            _win.ChemDiagram.Section = sec;
            _win.ChemDiagram.ActiveCase = StoreB.LastCase[sec];
            _win.ChemDiagram.InvalidateDraw();
        }

        _win.ChemSecLabel0 = ChemSpringLesson.At(cs + 0).Title;
        _win.ChemSecLabel1 = ChemSpringLesson.At(cs + 1).Title;
        _win.ChemSecLabel2 = ChemSpringLesson.At(cs + 2).Title;
        _win.ChemSecLabel3 = cnt > 3 ? ChemSpringLesson.At(cs + 3).Title : "";
        if (_win.ChemSecTab3 != null) { _win.ChemSecTab3.Visibility = cnt > 3 ? Visibility.Visible : Visibility.Collapsed; }

        _win.ChemCaseLabel0 = l.Cases.Length > 0 ? l.Cases[0] : "对照 1";
        _win.ChemCaseLabel1 = l.Cases.Length > 2 ? l.Cases[2] : "对照 2";
        _win.ChemCaseLabel2 = l.Cases.Length > 4 ? l.Cases[4] : "对照 3";
        int ac = StoreB.LastCase[sec];
        SyncLessonCatalogAndCaseHighlights(l.Chapter - 6, sec - cs, ac);
        if (_win.ChemCaseDetail != null && l.Cases.Length > ac * 2 + 1)
        {
            _win.ChemCaseDetail.Text = l.Cases[ac * 2 + 1];
        }

        bool inTransfer = StoreB.Phase[sec] >= 2;
        string[] q = inTransfer ? l.Transfer : l.Check;
        if (_win.ChemStudyPhase != null)
        {
            _win.ChemStudyPhase.Text = StoreB.Phase[sec] == 3 ? "本节已通过验收 ✓" : (inTransfer ? "第 2/2 步 · 变式迁移应用" : "第 1/2 步 · 证据概念判断");
        }
        if (_win.ChemStudyQuestion != null && q.Length >= 6)
        {
            _win.ChemStudyQuestion.Text = q[0];
            _win.ChemChoiceLabel0 = "A. " + q[1];
            _win.ChemChoiceLabel1 = "B. " + q[2];
            _win.ChemChoiceLabel2 = "C. " + q[3];
        }
        if (_win.ChemEvidenceStatus != null)
        {
            if (StoreB.RequiresEvidence())
            {
                bool hasEv = StoreB.HasLessonEvidence();
                bool hasEx = StoreB.HasLessonExplanation();
                _win.ChemEvidenceStatus.Visibility = Visibility.Visible;
                _win.ChemEvidenceStatus.Text = (hasEv && hasEx)
                    ? "探索记录已就绪 ✓（已锁定预测、两组实验证据与解释）"
                    : "宽松探索模式：可自由实验与作答，推荐记录两组对照证据强化理解。";
            }
            else
            {
                _win.ChemEvidenceStatus.Text = "";
                _win.ChemEvidenceStatus.Visibility = Visibility.Collapsed;
            }
        }
        int phB = StoreB.Phase[sec];
        _win.ChemQuizPillLabel = phB >= 3 ? "随堂快检 · ✓ 已通关"
            : (phB == 2 ? "随堂快检 · 2/2 迁移"
            : (phB == 1 ? "随堂快检 · 1/2 进行中" : "随堂快检 · 未完成"));
        if (_win.BtnChemPrevLesson != null) { _win.BtnChemPrevLesson.IsEnabled = sec > 0; _win.BtnChemPrevLesson.Opacity = sec > 0 ? 1.0f : 0.4f; }
        if (_win.BtnChemNextLesson != null) { _win.BtnChemNextLesson.IsEnabled = sec < 12; _win.BtnChemNextLesson.Opacity = sec < 12 ? 1.0f : 0.4f; }
        if (_win.ChemReasonPanel != null)
        {
            _win.ChemReasonPanel.Visibility = StoreB.RequiresEvidence() ? Visibility.Visible : Visibility.Collapsed;
        }
        if (_win.ChemReasonInput != null)
        {
            _win.ChemReasonInput.Text = StoreB.Reason[sec];
        }
    }

    private string SpringTagFor(int ch, int sub)
    {
        if (ch == 6) { return sub == 0 ? "M_CHEM_ALLOY_PURE_HARD" : (sub == 1 ? "M_CHEM_METAL_PRIORITY" : "M_CHEM_RUST_WATER_ONLY"); }
        if (ch == 7) { return sub == 0 ? "M_CHEM_SOLUTION_COLORLESS" : (sub == 1 ? "M_CHEM_PREP_SOL_ERR" : "M_CHEM_SOLUBILITY_UNITS"); }
        if (ch == 8) { return sub == 0 ? "M_CHEM_PH_ACID_STRENGTH" : (sub == 1 ? "M_CHEM_NEUTRAL_NO_SIGN" : "M_CHEM_METATHESIS_COND"); }
        return "M_CHEM_ORGANIC_CO2";
    }

    public int SpringSectionForLab(int ch, int sub)
    {
        if (ch == 6) { return sub < 0 ? 0 : (sub > 2 ? 2 : sub); }
        if (ch == 7) { return 3 + (sub < 0 ? 0 : (sub > 2 ? 2 : sub)); }
        if (ch == 8) { return 6 + (sub < 0 ? 0 : (sub > 2 ? 2 : sub)); }
        return 9 + (sub < 0 ? 0 : (sub > 3 ? 3 : sub));
    }

    public int SpringCapstoneForSection(int sec)
    {
        if (sec < 3) { return 0; }
        if (sec < 6) { return 1; }
        if (sec == 6) { return 3; }
        if (sec < 9) { return 2; }
        return 5;
    }

    private void SyncDynamicActiveTag()
    {
        string next = ChemTermMode == 1 ? SpringTagFor(Chapter, SubMode) : PrimaryTagFor(Chapter, SubMode);
        // Surface secondary misconception tags dynamically when student explores corresponding contrast/fault states
        if (Chapter == 1 && SubMode == 1 && (ModeTag % 2 == 1)) { next = "M_CHEM_PROP_VS_CHANGE"; }
        else if (Chapter == 2 && SubMode == 0 && !ToggleA && !ToggleB && (ModeTag % 2 == 1)) { next = "M_CHEM_AIR_MASS_VOL"; }
        else if (Chapter == 2 && SubMode == 1 && ToggleA) { next = "M_CHEM_O2_FUEL"; }
        else if (Chapter == 2 && SubMode == 2 && ToggleB) { next = "M_CHEM_SUCKBACK_ORDER"; }
        else if (Chapter == 3 && SubMode == 0 && (ModeTag % 4 >= 2)) { next = "M_CHEM_MACRO_MICRO_MIX"; }
        else if (Chapter == 4 && SubMode == 1 && ToggleA) { next = "M_CHEM_MASS_PHYS_APPLY"; }
        else if (Chapter == 5 && SubMode == 1 && (ToggleB || (ModeTag % 4 == 1) || (ModeTag % 4 == 2))) { next = "M_CHEM_CO2_COLLECT_METHOD"; }
        else if (Chapter == 6 && SubMode == 1 && ToggleA) { next = "M_CHEM_FE_HCL_FECL3"; }
        else if (Chapter == 7 && SubMode == 2 && ToggleB) { next = "M_CHEM_EVAP_DRY_STOP"; }
        else if (Chapter == 7 && SubMode == 2 && (ModeTag % 3 == 2)) { next = "M_CHEM_SATURATED_CONC"; }
        else if (Chapter == 8 && SubMode == 0 && ToggleB) { next = "M_CHEM_CONC_H2SO4_DILUTE"; }
        else if (Chapter == 8 && SubMode == 2 && (ModeTag % 3 != 0)) { next = "M_CHEM_PURIFY_NEW_IMPURITY"; }
        else if (Chapter == 8 && SubMode == 2 && ToggleB) { next = "M_CHEM_NA2CO3_ALKALI"; }
        if (next != ActiveTag)
        {
            ActiveTag = next;
            _socraticTier = 1;
        }
    }

    private int ModeCycleModulo()
    {
        if (Chapter == 1 && SubMode == 1) { return 2; }
        if (Chapter == 2 && SubMode == 0) { return 2; }
        if (Chapter == 2 && SubMode == 1) { return 4; }
        if (Chapter == 2 && SubMode == 2) { return 2; }
        if (Chapter == 3 && (SubMode == 0 || SubMode == 2)) { return 4; }
        if (Chapter == 4 && SubMode == 2) { return 4; }
        if (Chapter == 5 && SubMode == 1) { return 4; }
        if (Chapter == 7 && SubMode == 0) { return 5; }
        if (Chapter == 9 && SubMode == 2) { return 4; }
        return 3;
    }

    public void Wire()
    {
        // Wire unified warm-paper ChemLabCanvas callbacks
        if (_win.ChemCanvas != null)
        {
            _win.ChemCanvas.OnPredictToggled = (int idx) => { SaveLabChallenge(); };
            _win.ChemCanvas.OnProgressChanged = (float p) => {
                ParamA = _win.ChemCanvas.ParamA;
                ToggleA = _win.ChemCanvas.ToggleA;
                ModeTag = _win.ChemCanvas.ModeTag;
                SaveLabChallenge();
            };
            _win.ChemCanvas.OnMicroToggled = (bool on) => {
                MicroLensOn = on;
                DispatchCore("toggle_micro_lens", on ? 1.0f : 0.0f, "");
                SyncCanvas();
            };
            _win.ChemCanvas.OnResetClicked = () => {
                if (ChemTermMode == 1) { OpenSpringLab(Chapter, SubMode); }
                else { OpenLab(Chapter, SubMode); }
            };
            _win.ChemCanvas.OnStepPrev = () => { CycleSubMode(-1); };
            _win.ChemCanvas.OnStepNext = () => { CycleSubMode(1); };
            _win.ChemCanvas.OnOpenTransfer = () => { OpenCurrentLesson(); };
            _win.ChemCanvas.OnToggleAiDrawer = () => { _win.ToggleActiveAiDrawer(); };
        }

        // Lesson chapter & section tabs + G9A/G9B semester switch
        if (_win.BtnChemTermSwitch != null) { _win.BtnChemTermSwitch.Click += (object s, RoutedEventArgs e) => { _win.PreserveCatalogOnNextNav(); ToggleChemSemester(); }; }
        if (_win.ChemChTab0 != null) { _win.ChemChTab0.Click += (object s, RoutedEventArgs e) => { _win.PreserveCatalogOnNextNav(); if (ChemTermMode == 1) { OpenSpringLesson(0); } else { OpenLesson(0); } }; }
        if (_win.ChemChTab1 != null) { _win.ChemChTab1.Click += (object s, RoutedEventArgs e) => { _win.PreserveCatalogOnNextNav(); if (ChemTermMode == 1) { OpenSpringLesson(3); } else { OpenLesson(3); } }; }
        if (_win.ChemChTab2 != null) { _win.ChemChTab2.Click += (object s, RoutedEventArgs e) => { _win.PreserveCatalogOnNextNav(); if (ChemTermMode == 1) { OpenSpringLesson(6); } else { OpenLesson(7); } }; }
        if (_win.ChemChTab3 != null) { _win.ChemChTab3.Click += (object s, RoutedEventArgs e) => { _win.PreserveCatalogOnNextNav(); if (ChemTermMode == 1) { OpenSpringLesson(9); } else { OpenLesson(10); } }; }
        if (_win.ChemChTab4 != null) { _win.ChemChTab4.Click += (object s, RoutedEventArgs e) => { _win.PreserveCatalogOnNextNav(); if (ChemTermMode == 0) { OpenLesson(13); } }; }

        if (_win.ChemSecTab0 != null) { _win.ChemSecTab0.Click += (object s, RoutedEventArgs e) => { _win.CloseAllLessonOverlays(); if (ChemTermMode == 1) { OpenSpringLesson(StoreB.ChapterStart + 0); } else { OpenLesson(Store.ChapterStart + 0); } }; }
        if (_win.ChemSecTab1 != null) { _win.ChemSecTab1.Click += (object s, RoutedEventArgs e) => { _win.CloseAllLessonOverlays(); if (ChemTermMode == 1) { OpenSpringLesson(StoreB.ChapterStart + 1); } else { OpenLesson(Store.ChapterStart + 1); } }; }
        if (_win.ChemSecTab2 != null) { _win.ChemSecTab2.Click += (object s, RoutedEventArgs e) => { _win.CloseAllLessonOverlays(); if (ChemTermMode == 1) { OpenSpringLesson(StoreB.ChapterStart + 2); } else { OpenLesson(Store.ChapterStart + 2); } }; }
        if (_win.ChemSecTab3 != null) { _win.ChemSecTab3.Click += (object s, RoutedEventArgs e) => { _win.CloseAllLessonOverlays(); if (ChemTermMode == 1) { if (StoreB.ChapterStart == 9) { OpenSpringLesson(12); } } else { if (Store.ChapterStart == 3) { OpenLesson(6); } } }; }

        if (_win.ChemCase0 != null) { _win.ChemCase0.Click += (object s, RoutedEventArgs e) => { ObserveCase(0); }; }
        if (_win.ChemCase1 != null) { _win.ChemCase1.Click += (object s, RoutedEventArgs e) => { ObserveCase(1); }; }
        if (_win.ChemCase2 != null) { _win.ChemCase2.Click += (object s, RoutedEventArgs e) => { ObserveCase(2); }; }

        if (_win.ChemChoice0 != null) { _win.ChemChoice0.Click += (object s, RoutedEventArgs e) => { AnswerLesson(0); }; }
        if (_win.ChemChoice1 != null) { _win.ChemChoice1.Click += (object s, RoutedEventArgs e) => { AnswerLesson(1); }; }
        if (_win.ChemChoice2 != null) { _win.ChemChoice2.Click += (object s, RoutedEventArgs e) => { AnswerLesson(2); }; }

        if (_win.BtnChemLessonCapstone != null) { _win.BtnChemLessonCapstone.Click += (object s, RoutedEventArgs e) => { if (ChemTermMode == 1) { OpenSpringCapstone(SpringCapstoneForSection(StoreB.Section)); } else { OpenCapstone(CapstoneForSection(Store.Section)); } }; }
        if (_win.BtnChemAdvance != null) { _win.BtnChemAdvance.Click += (object s, RoutedEventArgs e) => { AdvanceLesson(); }; }
        if (_win.BtnChemReason != null) { _win.BtnChemReason.Click += (object s, RoutedEventArgs e) => { SaveReason(); }; }

        // Workbench buttons
        if (_win.BtnChemSubPrev != null) { _win.BtnChemSubPrev.Click += (object s, RoutedEventArgs e) => { CycleSubMode(-1); }; }
        if (_win.BtnChemSubNext != null) { _win.BtnChemSubNext.Click += (object s, RoutedEventArgs e) => { CycleSubMode(1); }; }
        if (_win.BtnChemParamAMinus != null) { _win.BtnChemParamAMinus.Click += (object s, RoutedEventArgs e) => { StepParamA(-1.0f); }; }
        if (_win.BtnChemParamAPlus != null) { _win.BtnChemParamAPlus.Click += (object s, RoutedEventArgs e) => { StepParamA(1.0f); }; }
        if (_win.BtnChemParamBMinus != null) { _win.BtnChemParamBMinus.Click += (object s, RoutedEventArgs e) => { StepParamB(-1.0f); }; }
        if (_win.BtnChemParamBPlus != null) { _win.BtnChemParamBPlus.Click += (object s, RoutedEventArgs e) => { StepParamB(1.0f); }; }
        if (_win.BtnChemToggleA != null)
        {
            _win.BtnChemToggleA.Click += (object s, RoutedEventArgs e) => {
                ToggleA = !ToggleA;
                if (Chapter == 3 && SubMode == 1)
                {
                    int p = (int)Math.Clampf(ParamA, 1.0f, 18.0f);
                    int ionE = p <= 2 ? p : (p <= 4 ? 2 : (p <= 10 ? 10 : (p <= 13 ? 10 : 18)));
                    ParamB = ToggleA ? (float)ionE : (float)p;
                }
                SyncDynamicActiveTag();
                DispatchSemanticToggleA();
                SyncCanvas();
            };
        }
        if (_win.BtnChemToggleB != null)
        {
            _win.BtnChemToggleB.Click += (object s, RoutedEventArgs e) => {
                ToggleB = !ToggleB;
                SyncDynamicActiveTag();
                DispatchSemanticToggleB();
                SyncCanvas();
            };
        }
        if (_win.BtnChemModeCycle != null)
        {
            _win.BtnChemModeCycle.Click += (object s, RoutedEventArgs e) => {
                int mod = ModeCycleModulo();
                ModeTag = (ModeTag + 1) % mod;
                // Reset coefficients to unbalanced state when cycling 4.3 reaction or 3.3 valence pair
                if ((Chapter == 4 && SubMode == 2) || (Chapter == 3 && SubMode == 2))
                {
                    ParamA = 1.0f;
                    ParamB = 1.0f;
                    ToggleB = false;
                }
                SyncDynamicActiveTag();
                DispatchSemanticModeCycle();
                SyncCanvas();
            };
        }
        if (_win.BtnChemMicroLens != null) { _win.BtnChemMicroLens.Click += (object s, RoutedEventArgs e) => { MicroLensOn = !MicroLensOn; DispatchCore("toggle_micro_lens", MicroLensOn ? 1.0f : 0.0f, ""); SyncCanvas(); }; }
        if (_win.BtnChemRecordEvidence != null) { _win.BtnChemRecordEvidence.Click += (object s, RoutedEventArgs e) => { RecordEvidence(); }; }
        if (_win.BtnChemPredA != null) { _win.BtnChemPredA.Click += (object s, RoutedEventArgs e) => { LockPrediction(1); }; }
        if (_win.BtnChemPredB != null) { _win.BtnChemPredB.Click += (object s, RoutedEventArgs e) => { LockPrediction(2); }; }
        if (_win.BtnChemSendInput != null) { _win.BtnChemSendInput.Click += (object s, RoutedEventArgs e) => { HandleStudentInput(); }; }
        if (_win.BtnChemCrossPhysics != null) { _win.BtnChemCrossPhysics.Click += (object s, RoutedEventArgs e) => { JumpToLinkedPhysics(); }; }
        if (_win.BtnChemBackLesson != null) { _win.BtnChemBackLesson.Click += (object s, RoutedEventArgs e) => { if (ChemTermMode == 1) { OpenSpringLesson(SpringSectionForLab(Chapter, SubMode)); } else { OpenLesson(SectionForLab(Chapter, SubMode)); } }; }

        // Capstone buttons (0..8 for G9A, 0..5 for G9B)
        if (_win.BtnChemCap0 != null) { _win.BtnChemCap0.Click += (object s, RoutedEventArgs e) => { OpenCapstoneForActiveTerm(0); }; }
        if (_win.BtnChemCap1 != null) { _win.BtnChemCap1.Click += (object s, RoutedEventArgs e) => { OpenCapstoneForActiveTerm(1); }; }
        if (_win.BtnChemCap2 != null) { _win.BtnChemCap2.Click += (object s, RoutedEventArgs e) => { OpenCapstoneForActiveTerm(2); }; }
        if (_win.BtnChemCap3 != null) { _win.BtnChemCap3.Click += (object s, RoutedEventArgs e) => { OpenCapstoneForActiveTerm(3); }; }
        if (_win.BtnChemCap4 != null) { _win.BtnChemCap4.Click += (object s, RoutedEventArgs e) => { OpenCapstoneForActiveTerm(4); }; }
        if (_win.BtnChemCap5 != null) { _win.BtnChemCap5.Click += (object s, RoutedEventArgs e) => { OpenCapstoneForActiveTerm(5); }; }
        if (_win.BtnChemCap6 != null) { _win.BtnChemCap6.Click += (object s, RoutedEventArgs e) => { OpenCapstoneForActiveTerm(6); }; }
        if (_win.BtnChemCap7 != null) { _win.BtnChemCap7.Click += (object s, RoutedEventArgs e) => { OpenCapstoneForActiveTerm(7); }; }
        if (_win.BtnChemCap8 != null) { _win.BtnChemCap8.Click += (object s, RoutedEventArgs e) => { OpenCapstoneForActiveTerm(8); }; }
        if (_win.BtnChemCapSave != null) { _win.BtnChemCapSave.Click += (object s, RoutedEventArgs e) => { SaveCapstone(); }; }
        if (_win.BtnChemCapLab != null) { _win.BtnChemCapLab.Click += (object s, RoutedEventArgs e) => { LaunchCapstoneLab(_capIdx); }; }
    }

    private void OpenCapstoneForActiveTerm(int idx)
    {
        if (ChemTermMode == 1) { OpenSpringCapstone(idx); }
        else { OpenCapstone(idx); }
    }

    public int SectionForLab(int ch, int sub)
    {
        if (ch == 1) { return sub < 0 ? 0 : (sub > 2 ? 2 : sub); }
        if (ch == 2) { return 3 + (sub < 0 ? 0 : (sub > 3 ? 3 : sub)); }
        if (ch == 3) { return 7 + (sub < 0 ? 0 : (sub > 2 ? 2 : sub)); }
        if (ch == 4) { return 10 + (sub < 0 ? 0 : (sub > 2 ? 2 : sub)); }
        return 13 + (sub < 0 ? 0 : (sub > 2 ? 2 : sub));
    }

    public int CapstoneForSection(int sec)
    {
        if (sec < 3) { return 1; }
        if (sec == 5) { return 6; }
        if (sec == 6) { return 7; }
        if (sec < 7) { return 2; }
        if (sec < 10) { return 3; }
        if (sec < 13) { return 4; }
        if (sec == 15) { return 8; }
        return 5;
    }

    public void StepLesson(int delta)
    {
        if (ChemTermMode == 1)
        {
            int nextB = StoreB.Section + delta;
            if (nextB >= 0 && nextB < 13) { OpenSpringLesson(nextB); }
        }
        else
        {
            int nextA = Store.Section + delta;
            if (nextA >= 0 && nextA < 16) { OpenLesson(nextA); }
        }
    }

    public void OpenLesson(int sec)
    {
        ChemTermMode = 0;
        _win.SubjectMode = 1;
        SyncTermLabels();
        Store.SelectSection(sec);
        _win.HideAllPanels();
        if (_win.PanelChemG9ALessons != null) { _win.PanelChemG9ALessons.Visibility = Visibility.Visible; }
        RefreshLessonView();
        _win.SyncUnifiedChrome();
        BindingEngine.Flush();
    }

    public void OpenLabForSection(int sec)
    {
        Store.SelectSection(sec);
        int ch = Store.CurrentLesson.Chapter;
        int sub = sec - Store.ChapterStartFor(sec);
        OpenLab(ch, sub);
    }

    public void OpenLab(int ch, int sub)
    {
        ChemTermMode = 0;
        _win.SubjectMode = 1;
        SyncTermLabels();
        Chapter = ch < 1 ? 1 : (ch > 5 ? 5 : ch);
        int maxSub = Chapter == 2 ? 3 : 2;
        SubMode = sub < 0 ? 0 : (sub > maxSub ? maxSub : sub);
        ToggleA = false;
        ToggleB = false;
        ModeTag = 0;
        // Start 3.3 valence builder & 4.3 equation balancer UNBALANCED (1, 1) so students actively solve them!
        ParamA = Chapter == 1 ? 0.0f : (Chapter == 3 && SubMode == 1 ? 11.0f : (Chapter == 3 && SubMode == 2 ? 1.0f : (Chapter == 4 && SubMode == 2 ? 1.0f : (Chapter == 5 && SubMode == 2 ? 6.0f : 1.0f))));
        ParamB = Chapter == 1 ? 50.0f : (Chapter == 3 && SubMode == 1 ? 11.0f : (Chapter == 3 && SubMode == 2 ? 1.0f : (Chapter == 4 && SubMode == 2 ? 1.0f : (Chapter == 5 && SubMode == 2 ? 4.5f : 0.0f))));
        _predLocked = false;
        _socraticTier = 1;
        int sec = SectionForLab(Chapter, SubMode);
        Store.SelectSection(sec);
        if (_win.ChemCanvas != null)
        {
            _win.ChemCanvas.ResetInteractive();
            _win.ChemCanvas.ChallengeCompleted = Store.LabDone[sec] == 1;
        }
        ActiveTag = PrimaryTagFor(Chapter, SubMode);
        CoreClient.SwitchLab(Store.CurrentLesson.LabId, Chapter);

        _win.HideAllPanels();
        if (_win.PanelChemG9AWorkbench != null) { _win.PanelChemG9AWorkbench.Visibility = Visibility.Visible; }
        if (_win.ChemAiDrawerPanel != null) { _win.ChemAiDrawerPanel.Visibility = Visibility.Collapsed; }
        if (_win.ChemTutorMsg != null) { _win.ChemTutorMsg.Text = CoreClient.GetSocraticReply(ActiveTag, 1); }
        SyncCanvas();
        _win.SyncUnifiedChrome();
        BindingEngine.Flush();
    }

    public void OpenCapstone(int idx)
    {
        ChemTermMode = 0;
        _win.SubjectMode = 1;
        SyncTermLabels();
        _capIdx = idx < 0 ? 0 : (idx > 8 ? 8 : idx);
        Store.CapstoneIndex = _capIdx;
        _win.HideAllPanels();
        if (_win.PanelChemG9ACapstone != null) { _win.PanelChemG9ACapstone.Visibility = Visibility.Visible; }
        string[] cap = ChemG9ACapstone.At(_capIdx);
        if (_win.ChemCapTitle != null) { _win.ChemCapTitle.Text = cap[0]; }
        if (_win.ChemCapTask != null) { _win.ChemCapTask.Text = cap[1]; }
        if (_win.ChemCapSubmit != null) { _win.ChemCapSubmit.Text = cap[2]; }
        if (_win.ChemCapInput != null) { _win.ChemCapInput.Text = Store.CapstoneEvidence[_capIdx]; }
        if (_win.ChemCapRef != null) { _win.ChemCapRef.Text = Store.CapstoneEvidence[_capIdx] != "" ? cap[4] : "提交探究证据后显示参考自评。"; }
        if (_win.ChemCapStatus != null) { _win.ChemCapStatus.Text = Store.CapstoneEvidence[_capIdx] != "" ? "已保存本项实践记录（独立存档 enjoyclass-chem-g9a-v1）" : "尚未记录本项实践证据"; }
        _win.SyncUnifiedChrome();
        BindingEngine.Flush();
    }

    private void SaveCapstone()
    {
        if (_win.ChemCapInput == null) { return; }
        string txt = _win.ChemCapInput.Text;
        if (txt == null || txt == "") { return; }
        if (ChemTermMode == 1)
        {
            int ci = _capIdx < 0 ? 0 : (_capIdx > 5 ? 5 : _capIdx);
            StoreB.CapstoneEvidence[ci] = txt;
            StoreB.MarkDirty();
            OpenSpringCapstone(ci);
        }
        else
        {
            Store.CapstoneEvidence[_capIdx] = txt;
            Store.MarkDirty();
            OpenCapstone(_capIdx);
        }
    }

    private void LaunchCapstoneLab(int idx)
    {
        if (ChemTermMode == 1)
        {
            if (idx == 0) { OpenSpringLab(6, 1); }
            else if (idx == 1) { OpenSpringLab(7, 2); }
            else if (idx == 2) { OpenSpringLab(8, 1); }
            else if (idx == 3) { OpenSpringLab(8, 0); }
            else if (idx == 4) { OpenSpringLab(7, 2); }
            else { OpenSpringLab(9, 1); }
            return;
        }
        if (idx == 0) { OpenLab(1, 1); }
        else if (idx == 1) { OpenLab(1, 2); }
        else if (idx == 2) { OpenLab(2, 0); }
        else if (idx == 3) { OpenLab(3, 0); }
        else if (idx == 4) { OpenLab(4, 1); }
        else if (idx == 5) { OpenLab(5, 1); }
        else if (idx == 6) { OpenLab(2, 2); }
        else if (idx == 7) { OpenLab(2, 3); }
        else { OpenLab(5, 2); }
    }

    private void RefreshLessonView()
    {
        ChemFallLesson l = Store.CurrentLesson;
        int sec = Store.Section;
        int cs = Store.ChapterStart;
        int cnt = Store.ChapterSectionCount(l.Chapter);
        int chDone = 0;
        int pi = 0;
        while (pi < cnt)
        {
            if (Store.Phase[cs + pi] == 3) { chDone = chDone + 1; }
            pi = pi + 1;
        }
        if (_win.ChemCurrentChapterHeading != null) { _win.ChemCurrentChapterHeading.Text = CurrentChapterTitle(l.Chapter); }
        if (_win.ChemStudyProgress != null) { _win.ChemStudyProgress.Text = "本章已通关：" + chDone + "/" + cnt + " 节"; }
        if (_win.ChemStudyFeedback != null && _win.ChemStudyFeedback.Text == "") { _win.ChemStudyFeedback.Text = "选择上方任一选项即可查看解析提示。"; }
        if (_win.ChemLessonTitle != null) { _win.ChemLessonTitle.Text = l.Title; }
        if (_win.ChemLessonGoal != null) { _win.ChemLessonGoal.Text = l.Goal; }
        if (_win.ChemLessonRule != null) { _win.ChemLessonRule.Text = l.Rule; }
        if (_win.ChemLessonPractice != null) { _win.ChemLessonPractice.Text = l.Practice[0]; }
        if (_win.ChemDiagram != null)
        {
            _win.ChemDiagram.TermMode = 0;
            _win.ChemDiagram.Section = sec;
            _win.ChemDiagram.ActiveCase = Store.LastCase[sec];
            _win.ChemDiagram.InvalidateDraw();
        }

        _win.ChemSecLabel0 = ChemFallLesson.At(cs + 0).Title;
        _win.ChemSecLabel1 = ChemFallLesson.At(cs + 1).Title;
        _win.ChemSecLabel2 = ChemFallLesson.At(cs + 2).Title;
        _win.ChemSecLabel3 = cnt > 3 ? ChemFallLesson.At(cs + 3).Title : "";
        if (_win.ChemSecTab3 != null) { _win.ChemSecTab3.Visibility = cnt > 3 ? Visibility.Visible : Visibility.Collapsed; }

        _win.ChemCaseLabel0 = l.Cases.Length > 0 ? l.Cases[0] : "对照 1";
        _win.ChemCaseLabel1 = l.Cases.Length > 2 ? l.Cases[2] : "对照 2";
        _win.ChemCaseLabel2 = l.Cases.Length > 4 ? l.Cases[4] : "对照 3";
        int ac = Store.LastCase[sec];
        SyncLessonCatalogAndCaseHighlights(l.Chapter - 1, sec - cs, ac);
        if (_win.ChemCaseDetail != null && l.Cases.Length > ac * 2 + 1)
        {
            _win.ChemCaseDetail.Text = l.Cases[ac * 2 + 1];
        }

        bool inTransfer = Store.Phase[sec] >= 2;
        string[] q = inTransfer ? l.Transfer : l.Check;
        if (_win.ChemStudyPhase != null)
        {
            _win.ChemStudyPhase.Text = Store.Phase[sec] == 3 ? "本节已通过验收 ✓" : (inTransfer ? "第 2/2 步 · 变式迁移应用" : "第 1/2 步 · 证据概念判断");
        }
        if (_win.ChemStudyQuestion != null && q.Length >= 6)
        {
            _win.ChemStudyQuestion.Text = q[0];
            _win.ChemChoiceLabel0 = "A. " + q[1];
            _win.ChemChoiceLabel1 = "B. " + q[2];
            _win.ChemChoiceLabel2 = "C. " + q[3];
        }
        if (_win.ChemEvidenceStatus != null)
        {
            if (Store.RequiresEvidence())
            {
                bool hasEv = Store.HasLessonEvidence();
                bool hasEx = Store.HasLessonExplanation();
                _win.ChemEvidenceStatus.Visibility = Visibility.Visible;
                _win.ChemEvidenceStatus.Text = (hasEv && hasEx)
                    ? "探索记录已就绪 ✓（已锁定预测、两组实验证据与解释）"
                    : "宽松探索模式：可自由实验与作答，推荐记录两组对照证据强化理解。";
            }
            else
            {
                _win.ChemEvidenceStatus.Text = "";
                _win.ChemEvidenceStatus.Visibility = Visibility.Collapsed;
            }
        }
        int phA = Store.Phase[sec];
        _win.ChemQuizPillLabel = phA >= 3 ? "随堂快检 · ✓ 已通关"
            : (phA == 2 ? "随堂快检 · 2/2 迁移"
            : (phA == 1 ? "随堂快检 · 1/2 进行中" : "随堂快检 · 未完成"));
        if (_win.BtnChemPrevLesson != null) { _win.BtnChemPrevLesson.IsEnabled = sec > 0; _win.BtnChemPrevLesson.Opacity = sec > 0 ? 1.0f : 0.4f; }
        if (_win.BtnChemNextLesson != null) { _win.BtnChemNextLesson.IsEnabled = sec < 15; _win.BtnChemNextLesson.Opacity = sec < 15 ? 1.0f : 0.4f; }
        if (_win.ChemReasonPanel != null)
        {
            _win.ChemReasonPanel.Visibility = Store.RequiresEvidence() ? Visibility.Visible : Visibility.Collapsed;
        }
        if (_win.ChemReasonInput != null)
        {
            _win.ChemReasonInput.Text = Store.Reason[sec];
        }
    }

    private void ObserveCase(int idx)
    {
        int bit = idx == 0 ? 1 : (idx == 1 ? 2 : 4);
        if (ChemTermMode == 1)
        {
            int sec = StoreB.Section;
            StoreB.LastCase[sec] = idx;
            if ((StoreB.Observed[sec] / bit) % 2 == 0) { StoreB.Observed[sec] = StoreB.Observed[sec] + bit; }
            StoreB.MarkDirty();
            RefreshSpringLessonView();
            BindingEngine.Flush();
            return;
        }
        int secA = Store.Section;
        Store.LastCase[secA] = idx;
        if ((Store.Observed[secA] / bit) % 2 == 0) { Store.Observed[secA] = Store.Observed[secA] + bit; }
        Store.MarkDirty();
        RefreshLessonView();
        BindingEngine.Flush();
    }

    private void AnswerLesson(int choice)
    {
        if (ChemTermMode == 1)
        {
            int secB = StoreB.Section;
            ChemSpringLesson lb = StoreB.CurrentLesson;
            bool inTransferB = StoreB.Phase[secB] >= 2;
            string[] qb = inTransferB ? lb.Transfer : lb.Check;
            int correctB = qb[4] == "0" ? 0 : (qb[4] == "1" ? 1 : 2);
            string tagB = SpringTagFor(lb.Chapter, secB - StoreB.ChapterStart);
            if (choice == correctB)
            {
                StoreB.Phase[secB] = inTransferB ? 3 : 1;
                if (_win.ChemStudyFeedback != null) { _win.ChemStudyFeedback.Text = "回答正确！" + qb[5]; }
                if (inTransferB)
                {
                    BookB.MarkVisualObserved(tagB);
                    BookB.TryResolve(tagB, true);
                }
            }
            else
            {
                StoreB.Misses[secB] = StoreB.Misses[secB] + 1;
                BookB.Trigger(tagB);
                if (_win.ChemStudyFeedback != null) { _win.ChemStudyFeedback.Text = "再想一想：" + qb[5]; }
            }
            StoreB.MarkDirty();
            RefreshSpringLessonView();
            _win.SyncUnifiedChrome();
            BindingEngine.Flush();
            return;
        }

        int sec = Store.Section;
        ChemFallLesson l = Store.CurrentLesson;
        bool inTransfer = Store.Phase[sec] >= 2;
        string[] q = inTransfer ? l.Transfer : l.Check;
        int correct = q[4] == "0" ? 0 : (q[4] == "1" ? 1 : 2);
        if (choice == correct)
        {
            Store.Phase[sec] = inTransfer ? 3 : 1;
            if (_win.ChemStudyFeedback != null) { _win.ChemStudyFeedback.Text = "回答正确！" + q[5]; }
            if (inTransfer)
            {
                Book.MarkVisualObserved(PrimaryTagFor(l.Chapter, sec - Store.ChapterStart));
                Book.TryResolve(PrimaryTagFor(l.Chapter, sec - Store.ChapterStart), true);
            }
        }
        else
        {
            Store.Misses[sec] = Store.Misses[sec] + 1;
            Book.Trigger(PrimaryTagFor(l.Chapter, sec - Store.ChapterStart));
            if (_win.ChemStudyFeedback != null) { _win.ChemStudyFeedback.Text = "再想一想：" + q[5]; }
        }
        Store.MarkDirty();
        RefreshLessonView();
        _win.SyncUnifiedChrome();
        BindingEngine.Flush();
    }

    private void AdvanceLesson()
    {
        if (ChemTermMode == 1)
        {
            int secB = StoreB.Section;
            if (StoreB.Phase[secB] == 1)
            {
                StoreB.Phase[secB] = 2;
                StoreB.MarkDirty();
                RefreshSpringLessonView();
            }
            else if (StoreB.Phase[secB] == 3 && secB < 12)
            {
                _win.CloseAllLessonOverlays();
                OpenSpringLesson(secB + 1);
            }
            BindingEngine.Flush();
            return;
        }

        int sec = Store.Section;
        if (Store.Phase[sec] == 1)
        {
            Store.Phase[sec] = 2;
            Store.MarkDirty();
            RefreshLessonView();
        }
        else if (Store.Phase[sec] == 3 && sec < 15)
        {
            _win.CloseAllLessonOverlays();
            OpenLesson(sec + 1);
        }
        BindingEngine.Flush();
    }

    private void SaveReason()
    {
        if (_win.ChemReasonInput == null) { return; }
        string r = _win.ChemReasonInput.Text;
        if (r == null || r == "") { return; }
        if (ChemTermMode == 1)
        {
            StoreB.Reason[StoreB.Section] = r;
            StoreB.MarkDirty();
            RefreshSpringLessonView();
            BindingEngine.Flush();
            return;
        }
        Store.Reason[Store.Section] = r;
        Store.MarkDirty();
        RefreshLessonView();
        BindingEngine.Flush();
    }

    // The experiment badge is independent of the lesson quiz and evidence pairs.
    private void SaveLabChallenge()
    {
        if (!_win.ChemCanvas.ChallengeCompleted) { return; }
        if (ChemTermMode == 1)
        {
            if (StoreB.LabDone[StoreB.Section] == 0) { StoreB.LabDone[StoreB.Section] = 1; StoreB.MarkDirty(); }
        }
        else if (Store.LabDone[Store.Section] == 0) { Store.LabDone[Store.Section] = 1; Store.MarkDirty(); }
    }

    private void CycleSubMode(int delta)
    {
        if (ChemTermMode == 1)
        {
            int maxSubB = Chapter == 9 ? 3 : 2;
            int nextB = SubMode + delta;
            if (nextB < 0) { nextB = maxSubB; }
            if (nextB > maxSubB) { nextB = 0; }
            OpenSpringLab(Chapter, nextB);
            return;
        }
        int maxSub = Chapter == 2 ? 3 : 2;
        int next = SubMode + delta;
        if (next < 0) { next = maxSub; }
        if (next > maxSub) { next = 0; }
        OpenLab(Chapter, next);
    }

    private void StepParamA(float delta)
    {
        if (Chapter == 1)
        {
            ParamA = Math.Clampf(ParamA + delta * 5.0f, -30.0f, 30.0f);
            DispatchCore("view_angle_deg", ParamA, "");
        }
        else if (Chapter == 2)
        {
            ParamA = Math.Clampf(ParamA + delta * 0.3f, 0.3f, 1.5f);
            if (SubMode == 0) { DispatchCore("dose_level", ParamA, ""); }
            else { DispatchCore("elec_sec", Math.Clampf(ParamA * 20.0f, 10.0f, 60.0f), ""); }
        }
        else if (Chapter == 3)
        {
            ParamA = Math.Clampf(ParamA + delta, 1.0f, SubMode == 2 ? 4.0f : 18.0f);
            if (SubMode == 1 && !ToggleA) { ParamB = ParamA; }
            DispatchCore(SubMode == 1 ? "protons" : "cation_sub", ParamA, "");
        }
        else if (Chapter == 4)
        {
            ParamA = Math.Clampf(ParamA + delta, 1.0f, 8.0f);
            DispatchCore(SubMode == 2 ? "coeff_0" : "water_temp_c", ParamA, "");
        }
        else if (Chapter == 5)
        {
            ParamA = Math.Clampf(ParamA + delta, 1.0f, 10.0f);
            DispatchCore("fossil_index", ParamA * 10.0f, "");
        }
        else if (Chapter == 6)
        {
            ParamA = Math.Clampf(ParamA + delta, 0.0f, 8.0f);
            DispatchCore("fe_added_mol", ParamA * 0.05f, "");
        }
        else if (Chapter == 7)
        {
            ParamA = Math.Clampf(ParamA + delta, 0.0f, 8.0f);
            DispatchCore("temp_c", ParamA * 10.0f, "");
        }
        else if (Chapter == 8)
        {
            if (SubMode == 1)
            {
                // Fine 0.2 (=1.0 mL) resolution near equivalence (18..22 mL), 0.5 (=2.5 mL) elsewhere, preserving ParamA=4.0f == 20.0 mL!
                float step = (ParamA >= 3.4f && ParamA <= 4.6f) ? 0.2f : 0.5f;
                ParamA = Math.Clampf(ParamA + delta * step, 0.0f, 8.0f);
                DispatchCore("hcl_added_ml", ParamA * 5.0f, "");
            }
            else
            {
                ParamA = Math.Clampf(ParamA + delta, 1.0f, 13.0f);
                DispatchCore("base_ph", ParamA, "");
            }
        }
        else
        {
            ParamA = Math.Clampf(ParamA + delta, 1.0f, 4.0f);
            DispatchCore("param_a", ParamA, "");
        }
        SyncCanvas();
    }

    private void StepParamB(float delta)
    {
        if (Chapter == 1)
        {
            ParamB = Math.Clampf(ParamB + delta * 5.0f, 10.0f, 90.0f);
            DispatchCore("target_ml", ParamB, "");
        }
        else if (Chapter == 3)
        {
            ParamB = Math.Clampf(ParamB + delta, SubMode == 2 ? 1.0f : 0.0f, SubMode == 2 ? 6.0f : 18.0f);
            DispatchCore(SubMode == 1 ? "electrons" : "anion_sub", ParamB, "");
        }
        else if (Chapter == 4)
        {
            ParamB = Math.Clampf(ParamB + delta, 1.0f, 8.0f);
            DispatchCore("coeff_1", ParamB, "");
        }
        else
        {
            ParamB = Math.Clampf(ParamB + delta, 1.0f, 10.0f);
            DispatchCore("forest_index", ParamB * 10.0f, "");
        }
        SyncCanvas();
    }

    private void DispatchSemanticToggleA()
    {
        if (Chapter == 1 && SubMode == 2) { DispatchCore("cyl_mode", ToggleA ? 1.0f : 0.0f, ToggleA ? "measure" : "read"); return; }
        if (Chapter == 1) { DispatchCore("sample_id", ToggleA ? 1.0f : 0.0f, ToggleA ? "cu2oh2co3_heat" : "water_boil"); return; }
        if (Chapter == 2 && SubMode == 0) { DispatchCore("reagent_type", ToggleA ? 1.0f : 0.0f, ToggleA ? "charcoal" : "red_phosphorus"); return; }
        if (Chapter == 2 && SubMode == 1) { DispatchCore("o2_conc", ToggleA ? 21.0f : 100.0f, ToggleA ? "air" : "pure"); return; }
        if (Chapter == 2 && SubMode == 2) { DispatchCore("has_mno2", ToggleA ? 0.0f : 1.0f, ""); return; }
        if (Chapter == 3 && SubMode == 1) { DispatchCore("electrons", ParamB, ""); return; }
        if (Chapter == 4 && SubMode == 0) { DispatchCore("apply_water_extinguish", ToggleA ? 1.0f : 0.0f, ""); return; }
        if (Chapter == 4 && SubMode == 1) { DispatchCore("mass_scenario", ToggleA ? 1.0f : 0.0f, ToggleA ? "fe_cuso4" : "na2co3_hcl"); return; }
        if (Chapter == 5 && SubMode == 0) { DispatchCore("flower_case", ToggleA ? 5.0f : 4.0f, ""); return; }
        if (Chapter == 5 && SubMode == 1) { DispatchCore("acid_type", ToggleA ? 1.0f : 0.0f, ToggleA ? "dilute_h2so4" : "dilute_hcl"); return; }
        if (Chapter == 6 && SubMode == 0) { DispatchCore("alloy_mode", ToggleA ? 0.0f : 1.0f, ""); return; }
        if (Chapter == 6 && SubMode == 1) { DispatchCore("test_fe_hcl", ToggleA ? 1.0f : 0.0f, ""); return; }
        if (Chapter == 7 && SubMode == 1) { DispatchCore("swapped_pan", ToggleA ? 1.0f : 0.0f, ""); return; }
        if (Chapter == 8 && SubMode == 0) { DispatchCore("wet_paper", ToggleA ? 1.0f : 0.0f, ""); return; }
        if (Chapter == 8 && SubMode == 2) { DispatchCore("pair_id", ToggleA ? 1.0f : 0.0f, ToggleA ? "nacl_kno3" : "naoh_cuso4"); return; }
        DispatchCore("toggle_a", ToggleA ? 1.0f : 0.0f, "");
    }

    private void DispatchSemanticToggleB()
    {
        if (Chapter == 1 && SubMode == 2) { DispatchCore("lamp_blow_out", ToggleB ? 1.0f : 0.0f, ""); return; }
        if (Chapter == 2 && SubMode == 0) { DispatchCore("leak_rate", ToggleB ? 0.45f : 0.0f, ""); return; }
        if (Chapter == 2 && SubMode == 1) { DispatchCore("water_cushion", ToggleB ? 0.0f : 1.0f, ""); return; }
        if (Chapter == 2 && SubMode == 2) { DispatchCore("sub_mode", ToggleB ? 1.0f : 0.0f, ToggleB ? "kmno4_heat" : "h2o2_catalyst"); return; }
        if (Chapter == 4 && SubMode == 0) { DispatchCore("o2_flow", ToggleB ? 1.0f : 0.0f, ""); return; }
        if (Chapter == 4 && SubMode == 2) { DispatchCore("edit_subscript", ToggleB ? 1.0f : 0.0f, ""); return; }
        if (Chapter == 5 && SubMode == 1) { DispatchCore("generator_type", ToggleB ? 1.0f : 0.0f, ToggleB ? "unsealed_funnel" : "sealed_funnel"); return; }
        if (Chapter == 6 && SubMode == 0) { DispatchCore("co_purged_first", ToggleB ? 0.0f : 1.0f, ""); return; }
        if (Chapter == 7 && SubMode == 1) { DispatchCore("spilled_after_mix", ToggleB ? 1.0f : 0.0f, ""); return; }
        if (Chapter == 7 && SubMode == 2) { DispatchCore("evap_dry_stop", ToggleB ? 1.0f : 0.0f, ""); return; }
        if (Chapter == 8 && SubMode == 0) { DispatchCore("water_into_acid", ToggleB ? 1.0f : 0.0f, ""); return; }
        if (Chapter == 8 && SubMode == 2) { DispatchCore("inspect_na2co3_ions", ToggleB ? 1.0f : 0.0f, ""); return; }
        DispatchCore("toggle_b", ToggleB ? 1.0f : 0.0f, "");
    }

    private void DispatchSemanticModeCycle()
    {
        if (Chapter == 2 && SubMode == 1)
        {
            int m = ModeTag % 4;
            string sample = m == 0 ? "iron" : (m == 1 ? "sulfur" : (m == 2 ? "carbon" : "red_phosphorus"));
            DispatchCore("burn_sample", (float)m, sample);
            return;
        }
        if (Chapter == 2 && SubMode == 2)
        {
            DispatchCore("shutdown_order", (float)(ModeTag % 2), (ModeTag % 2 == 1) ? "extinguish_first" : "tube_first");
            return;
        }
        if (Chapter == 3 && SubMode == 0)
        {
            int m = ModeTag % 4;
            string mm = m == 0 ? "evaporation" : (m == 1 ? "electrolysis" : (m == 2 ? "diffusion" : "mixing"));
            DispatchCore("micro_mode", (float)m, mm);
            return;
        }
        if (Chapter == 3 && SubMode == 2)
        {
            int m = ModeTag % 4;
            string pair = m == 0 ? "Al_O" : (m == 1 ? "Mg_Cl" : (m == 2 ? "Ca_OH" : "Fe3_O"));
            DispatchCore("set_pair", (float)m, pair);
            return;
        }
        if (Chapter == 4 && SubMode == 1)
        {
            int m = ModeTag % 3;
            string vm = m == 0 ? "open" : (m == 1 ? "closed_rigid" : "closed_balloon");
            DispatchCore("vessel_mode", (float)m, vm);
            return;
        }
        if (Chapter == 4 && SubMode == 2)
        {
            int m = ModeTag % 4;
            string eq = m == 0 ? "rxn_p_o2" : (m == 1 ? "rxn_h2o_elec" : (m == 2 ? "rxn_fe_o2" : "rxn_caco3_hcl"));
            DispatchCore("select_eq", (float)m, eq);
            return;
        }
        if (Chapter == 5 && SubMode == 1)
        {
            int m = ModeTag % 4;
            if (m == 1) { DispatchCore("stopcock_open", 0.0f, ""); }
            else if (m == 2) { DispatchCore("splint_pos", 1.0f, "inside"); }
            else if (m == 3) { DispatchCore("solid_type", 1.0f, "na2co3_powder"); }
            else { DispatchCore("solid_type", 0.0f, "marble_lumps"); }
            return;
        }
        if (Chapter == 6 && SubMode == 2) { DispatchCore("rust_tube_case", (float)(ModeTag % 3), ""); return; }
        if (Chapter == 7 && SubMode == 0)
        {
            int m = ModeTag % 5;
            string sol = m == 0 ? "CuSO4" : (m == 1 ? "NH4NO3" : (m == 2 ? "NaOH" : (m == 3 ? "mud" : "oil_soap")));
            DispatchCore("mix_solute", (float)m, sol);
            return;
        }
        if (Chapter == 7 && SubMode == 1)
        {
            int m = ModeTag % 3;
            float ang = m == 1 ? 20.0f : (m == 2 ? -20.0f : 0.0f);
            DispatchCore("water_view_angle_deg", ang, "");
            return;
        }
        if (Chapter == 7 && SubMode == 2)
        {
            int m = ModeTag % 3;
            string cs = m == 0 ? "KNO3" : (m == 1 ? "NaCl" : "Ca(OH)2");
            DispatchCore("curve_solute", (float)m, cs);
            return;
        }
        if (Chapter == 8 && SubMode == 2)
        {
            int m = ModeTag % 3;
            string ch = m == 0 ? "hcl" : (m == 1 ? "h2so4" : "agno3");
            DispatchCore("purify_choice", (float)m, ch);
            return;
        }
        DispatchCore("mode_cycle", (float)ModeTag, "");
    }

    private void DispatchCore(string ctrl, float num, string strVal)
    {
        string labId = ChemTermMode == 1 ? StoreB.CurrentLesson.LabId : Store.CurrentLesson.LabId;
        CoreClient.DispatchAction(labId, Chapter, ctrl, "set", num, strVal);
        if (ChemTermMode == 1) { BookB.MarkVisualObserved(ActiveTag); }
        else { Book.MarkVisualObserved(ActiveTag); }
    }

    private void LockPrediction(int opt)
    {
        _predLocked = true;
        if (ChemTermMode == 1)
        {
            StoreB.Predictions[StoreB.Section] = opt;
            StoreB.MarkDirty();
            if (opt == 1) { BookB.Trigger(ActiveTag); }
        }
        else
        {
            Store.Predictions[Store.Section] = opt;
            Store.MarkDirty();
            if (opt == 1) { Book.Trigger(ActiveTag); }
        }
        if (_win.ChemTutorMsg != null)
        {
            _win.ChemTutorMsg.Text = opt == 1
                ? "已锁存预测（疑似命中高频迷思）！\n" + CoreClient.GetSocraticReply(ActiveTag, 1)
                : "已锁存假设！现在操作左侧实验参数并记录两组对照传感证据验证你的判断。";
        }
        _win.SyncUnifiedChrome();
        BindingEngine.Flush();
    }

    private void RecordEvidence()
    {
        string tag = "ch" + Chapter + "_sub" + SubMode + "_A=" + ChemCoreClient.Fmt1(ParamA) + "_T=" + (ToggleA ? "1" : "0") + "_M=" + ModeTag;
        if (ChemTermMode == 1)
        {
            int secB = StoreB.Section;
            if (StoreB.Predictions[secB] == 0) { StoreB.Predictions[secB] = 2; }
            if (StoreB.RecordA[secB] == "") { StoreB.RecordA[secB] = tag; }
            else { StoreB.RecordB[secB] = tag; }
            StoreB.MarkDirty();
            BookB.MarkVisualObserved(ActiveTag);
            if (_win.ChemTutorMsg != null)
            {
                _win.ChemTutorMsg.Text = StoreB.RecordB[secB] == ""
                    ? "已记录第 1 组九下证据（" + StoreB.RecordA[secB] + "），请切换对照条件记录第 2 组！"
                    : "已记录 2 组对照证据 ✓！现在可返回课程提交解释并解锁迁移题。";
            }
            BindingEngine.Flush();
            return;
        }
        int sec = Store.Section;
        if (Store.Predictions[sec] == 0) { Store.Predictions[sec] = 2; }
        if (Store.RecordA[sec] == "") { Store.RecordA[sec] = tag; }
        else { Store.RecordB[sec] = tag; }
        Store.MarkDirty();
        Book.MarkVisualObserved(ActiveTag);
        if (_win.ChemTutorMsg != null)
        {
            _win.ChemTutorMsg.Text = Store.RecordB[sec] == ""
                ? "已记录第 1 组证据（" + Store.RecordA[sec] + "），请切换对照条件或故障态记录第 2 组！"
                : "已记录 2 组对照证据 ✓！现在可返回课程提交解释并解锁迁移题。";
        }
        BindingEngine.Flush();
    }

    private void HandleStudentInput()
    {
        if (_win.TxtChemStudentInput == null || _win.ChemTutorMsg == null) { return; }
        string utt = _win.TxtChemStudentInput.Text;
        string blocked = CoreClient.CheckStudentInputSafety(utt);
        if (blocked != "")
        {
            _win.ChemTutorMsg.Text = blocked;
        }
        else
        {
            string socratic = CoreClient.GetSocraticReply(ActiveTag, _socraticTier);
            if (_socraticTier < 3) { _socraticTier = _socraticTier + 1; }
            ChemMisconceptionEntry e = ChemTermMode == 1 ? BookB.Find(ActiveTag) : Book.Find(ActiveTag);
            string cue = (e != null && e.CrossLinkCue != "") ? ("\n" + e.CrossLinkCue) : "";
            _win.ChemTutorMsg.Text = socratic + cue;
        }
        _win.TxtChemStudentInput.Text = "";
        BindingEngine.Flush();
    }

    private void JumpToLinkedPhysics()
    {
        ChemMisconceptionEntry e = ChemTermMode == 1 ? BookB.Find(ActiveTag) : Book.Find(ActiveTag);
        if (e == null || e.PhysicsLinkId == "") { return; }
        _win.SubjectMode = 0;
        if (e.PhysicsLinkId == "phy_pres_gas" && _win.G8B != null) { _win.SetSemesterSilent(1); _win.G8B.OpenLab(9, 2); }
        else if (e.PhysicsLinkId == "phy_buoy_archimedes" && _win.G8B != null) { _win.SetSemesterSilent(1); _win.G8B.OpenLab(9, 3); }
        else if (e.PhysicsLinkId == "phy_prop_mass" && _win.G8B != null) { _win.SetSemesterSilent(1); _win.G8B.OpenLab(6, 0); }
        else if (e.PhysicsLinkId == "phy_prop_density" && _win.G8B != null) { _win.SetSemesterSilent(1); _win.G8B.OpenLab(6, 1); }
        else if (e.PhysicsLinkId == "phy_prop_attributes" && _win.G8B != null) { _win.SetSemesterSilent(1); _win.G8B.OpenLab(6, 3); }
        else if (e.PhysicsLinkId == "phy_atom_molecule" && _win.G8B != null) { _win.SetSemesterSilent(1); _win.G8B.OpenLab(10, 0); }
        else if (e.PhysicsLinkId == "phy_atom_structure" && _win.G8B != null) { _win.SetSemesterSilent(1); _win.G8B.OpenLab(10, 2); }
        else { _win.SetSemesterSilent(0); _win.SwitchRoute(4); }
    }

    private string PrimaryTagFor(int ch, int sub)
    {
        if (ch == 1) { return sub == 2 ? "M_CHEM_CYLINDER_READ" : "M_CHEM_CHANGE_PHENOM"; }
        if (ch == 2) { return sub == 0 ? "M_CHEM_AIR_O2_ERR" : (sub == 1 ? "M_CHEM_SMOKE_MIST_CONCL" : (sub == 2 ? "M_CHEM_CATALYST_YIELD" : "M_CHEM_WATER_CONTAINS_GAS")); }
        if (ch == 3) { return sub == 0 ? "M_CHEM_ATOM_DIVIDE_STATE" : (sub == 1 ? "M_CHEM_ELEM_COUNT_ATOM" : "M_CHEM_VALENCE_SUBSCRIPT"); }
        if (ch == 4) { return sub == 0 ? "M_CHEM_IGNITION_POINT_LOWER" : (sub == 1 ? "M_CHEM_MASS_OPEN_LOST" : "M_CHEM_EQ_UNBALANCED_ARROWS"); }
        return sub == 0 ? "M_CHEM_CO2_ACID_DIRECT" : "M_CHEM_CO2_H2SO4_PASSIV";
    }

    private int SubModeForChemLab(string labId)
    {
        if (labId == "chem_ch01_change_prop") { return 1; }
        if (labId == "chem_ch01_lab_ops") { return 2; }
        if (labId == "chem_ch02_air_o2") { return 0; }
        if (labId == "chem_ch02_o2_burn") { return 1; }
        if (labId == "chem_ch02_o2_prep") { return 2; }
        if (labId == "chem_ch02_water_elec") { return 3; }
        if (labId == "chem_ch03_particle_zoom") { return 0; }
        if (labId == "chem_ch03_element_table" || labId == "chem_ch03_element_bohr") { return 1; }
        if (labId == "chem_ch03_valence_builder" || labId == "chem_ch03_formula_valence") { return 2; }
        if (labId == "chem_ch04_burn_cond" || labId == "chem_ch04_combustion") { return 0; }
        if (labId == "chem_ch04_mass_balance" || labId == "chem_ch04_mass_conservation") { return 1; }
        if (labId == "chem_ch04_eq_balancer" || labId == "chem_ch04_equation_stoich") { return 2; }
        if (labId == "chem_ch05_co2_prop" || labId == "chem_ch05_co2_props") { return 0; }
        if (labId == "chem_ch05_co2_prep") { return 1; }
        if (labId == "chem_bench_503") { return 2; }
        if (labId == "chem_ch06_iron_smelt") { return 0; }
        if (labId == "chem_ch06_metal_priority") { return 1; }
        if (labId == "chem_ch06_rust_protect") { return 2; }
        if (labId == "chem_ch07_solution_mix") { return 0; }
        if (labId == "chem_ch07_mass_fraction") { return 1; }
        if (labId == "chem_ch07_solubility_curve") { return 2; }
        if (labId == "chem_ch08_ph_indicator") { return 0; }
        if (labId == "chem_ch08_neutralization") { return 1; }
        if (labId == "chem_ch08_metathesis_purify") { return 2; }
        if (labId == "chem_bench_902") { return 1; }
        if (labId == "chem_bench_903") { return 2; }
        if (labId == "chem_bench_904") { return 3; }
        return 0;
    }

    public void RefreshMisconceptionBookView(int filterMode)
    {
        ChemMisconceptionBook activeBook = ChemTermMode == 1 ? BookB : Book;
        int total = activeBook.Entries.Length;
        _win.BookHeadingText = ChemTermMode == 1 ? ("化学迷思本 · 九下 " + total + " 项") : ("化学迷思本 · 九上 " + total + " 项");
        _win.BookFilterAllLabel = "全部 " + total + " 项";
        if (_win.BookCourseEvidence != null)
        {
            _win.BookCourseEvidence.Text = ChemTermMode == 1
                ? ("九下同步进度：" + StoreB.PassedCount() + " / 13 节 · 已攻克迷思 " + BookB.ResolvedCount() + " / " + total)
                : ("九上同步进度：" + Store.PassedCount() + " / 16 节 · 已攻克迷思 " + Book.ResolvedCount() + " / " + total);
        }

        int relapsed = 0;
        int active = 0;
        int verifying = 0;
        int resolved = 0;
        MisconceptionBookEntry[] list = new MisconceptionBookEntry[0];
        int i = 0;
        while (i < total)
        {
            ChemMisconceptionEntry ce = activeBook.Entries[i];
            if (ce.Status == "RELAPSED") { relapsed = relapsed + 1; }
            else if (ce.Status == "ACTIVE") { active = active + 1; }
            else if (ce.Status == "VERIFYING") { verifying = verifying + 1; }
            else if (ce.Status == "RESOLVED") { resolved = resolved + 1; }

            bool match = filterMode == 0
                || (filterMode == 1 && (ce.Status == "RELAPSED" || ce.Status == "ACTIVE" || ce.Status == "VERIFYING"))
                || (filterMode == 2 && ce.Status == "RESOLVED");
            if (match)
            {
                MisconceptionBookEntry me = new MisconceptionBookEntry();
                me.TagId = ce.TagId;
                me.TitleCn = ce.ShortTitle;
                me.ChapterId = ce.Chapter;
                me.LabId = ce.LabId;
                me.SubMode = SubModeForChemLab(ce.LabId);
                me.FreeBenchLessonIndex = -1;
                me.State = ce.Status;
                me.TriggerCount = ce.Status == "UNSEEN" ? 0 : 1;
                me.RelapseCount = ce.RelapseCount;
                me.MathLinkId = ce.MathGapId != "" ? ce.MathGapId : ce.PhysicsLinkId;
                me.MathProbeCue = ce.CrossLinkCue;
                list.Push(me);
            }
            i = i + 1;
        }

        // Priority sort: RELAPSED > ACTIVE > VERIFYING > RESOLVED > UNSEEN
        int a = 0;
        while (a < list.Length)
        {
            int b = a + 1;
            while (b < list.Length)
            {
                int ra = list[a].PriorityRank();
                int rb = list[b].PriorityRank();
                bool swap = rb < ra
                    || (rb == ra && list[b].RelapseCount > list[a].RelapseCount)
                    || (rb == ra && list[b].RelapseCount == list[a].RelapseCount && list[b].ChapterId < list[a].ChapterId);
                if (swap)
                {
                    MisconceptionBookEntry tmp = list[a];
                    list[a] = list[b];
                    list[b] = tmp;
                }
                b = b + 1;
            }
            a = a + 1;
        }

        _win.BookCountsSummary = "复发 " + relapsed + " | 待攻克 " + active + " | 待验收 " + verifying + " | 已消解 " + resolved + " | 共 " + total + " 项";
        _win.BookMathGapSummary = ChemTermMode == 1
            ? "涵盖沪教版九下 4 章 16 项高频迷思，点击卡片直达对应实验台取证反驳。"
            : "涵盖沪教版九上 5 章 21 项高频迷思，点击卡片直达对应实验台取证反驳。";
        if (_win.BookListCanvas != null)
        {
            _win.BookListCanvas.SetEntries(list);
        }
        BindingEngine.Flush();
    }

    public void NavigateToBookEntry(MisconceptionBookEntry entry)
    {
        if (entry == null) { return; }
        if (entry.ChapterId >= 6)
        {
            OpenSpringLab(entry.ChapterId, entry.SubMode);
        }
        else
        {
            OpenLab(entry.ChapterId, entry.SubMode);
        }
        ActiveTag = entry.TagId;
        _socraticTier = 1;
        if (_win.ChemTutorMsg != null) { _win.ChemTutorMsg.Text = CoreClient.GetSocraticReply(ActiveTag, 1); }
        SyncCanvas();
    }

    public void SyncCanvas()
    {
        if (_win.ChemCanvas != null)
        {
            _win.ChemCanvas.Chapter = Chapter;
            _win.ChemCanvas.SubMode = SubMode;
            _win.ChemCanvas.ParamA = ParamA;
            _win.ChemCanvas.ParamB = ParamB;
            _win.ChemCanvas.ToggleA = ToggleA;
            _win.ChemCanvas.ToggleB = ToggleB;
            _win.ChemCanvas.ModeTag = ModeTag;
            _win.ChemCanvas.MicroLensOn = MicroLensOn;
            _win.ChemCanvas.FaultState = ComputeFaultLabel();
            _win.ChemCanvas.LessonTitle = ChemTermMode == 1 ? StoreB.CurrentLesson.Title : Store.CurrentLesson.Title;
            _win.ChemCanvas.LessonSubtitle = ChemTermMode == 1 ? "沪教版九下 · 宏—微—符 三重表征" : "沪教版九上 · 宏—微—符 三重表征";
            _win.ChemCanvas.SyncChallengeState();
            _win.ChemCanvas.InvalidateDraw();
        }
        if (_win.ChemLabHeader != null)
        {
            _win.ChemLabHeader.Text = ChemTermMode == 1 ? StoreB.CurrentLesson.Title : Store.CurrentLesson.Title;
        }
        ChemMisconceptionEntry e = ChemTermMode == 1 ? BookB.Find(ActiveTag) : Book.Find(ActiveTag);
        if (_win.ChemTagBadge != null && e != null)
        {
            string stCn = e.Status == "RESOLVED" ? "已掌握" : (e.Status == "ACTIVE" ? "待攻克" : (e.Status == "VERIFYING" ? "待验收" : (e.Status == "RELAPSED" ? "复发" : "探索中")));
            _win.ChemTagBadge.Text = e.ShortTitle + " · " + stCn;
        }
        if (_win.BtnChemCrossPhysics != null)
        {
            bool hasPhy = e != null && e.PhysicsLinkId != "";
            _win.BtnChemCrossPhysics.Visibility = hasPhy ? Visibility.Visible : Visibility.Collapsed;
        }
        _win.ChemMicroLensLabel = MicroLensOn ? "收起微观透视镜" : "开启微观透视镜";
        SyncLabControlMetadata();
        BindingEngine.Flush();
    }

    private void SyncLabControlMetadata()
    {
        bool showA = false;
        bool showB = false;
        bool showTogA = true;
        bool showTogB = true;
        bool showMode = false;
        string lblA = "";
        string lblB = "";
        string togA = "切换主对照";
        string togB = "切换故障演练";
        string modeLbl = "切换场景";
        string prompt = "先锁存课前直觉预测，再动手操作实验取证：";
        string predA = "直觉预测 A";
        string predB = "科学假设 B";

        if (Chapter == 1)
        {
            if (SubMode == 2)
            {
                showA = true; showB = true; showTogA = true; showTogB = true;
                lblA = "视线倾角 (" + ChemCoreClient.Fmt1(ParamA) + "°)";
                lblB = "目标液面 (" + ChemCoreClient.Fmt1(ParamB) + " mL)";
                togA = ToggleA ? "当前：定体积量取模式" : "当前：读固定液柱模式";
                togB = ToggleB ? "修正：改用灯帽盖灭" : "演练：嘴吹酒精灯警报";
                prompt = "预测：量取 50 mL 水时俯视读到 50 mL 停倒，实际倒得体积？";
                predA = "大于 50 mL";
                predB = "小于 50 mL";
            }
            else if (SubMode == 0)
            {
                showTogA = false; showTogB = false; showMode = true;
                modeLbl = "轮换化学应用象限 (" + ((ModeTag % 4) + 1) + "/4)";
                prompt = "预测：化学科学最核心的价值在于创造自然界原本没有的新物质吗？";
                predA = "只是物理裁剪";
                predB = "合成新物质✓";
            }
            else
            {
                showTogA = true; showTogB = false; showMode = true;
                togA = ToggleA ? "切回：物理变化(水沸腾)" : "切换：化学变化(加热碱式碳酸铜)";
                modeLbl = (ModeTag % 2 == 1) ? "当前：性质 vs 变化词卡" : "切换：性质 vs 变化词卡";
                prompt = "预测：只要伴随发光、放热或冒气泡，就一定是化学变化吗？";
                predA = "是化学变化";
                predB = "看有无新物质";
            }
        }
        else if (Chapter == 2)
        {
            // Stage 1: strictly Chinese substance names — NO chemical formulas!
            if (SubMode == 0)
            {
                showA = true; showTogA = true; showTogB = true; showMode = true;
                lblA = "红磷用量倍率 (" + ChemCoreClient.Fmt1(ParamA) + "×)";
                togA = ToggleA ? "切回：足量红磷" : "反证：木炭替代红磷";
                togB = ToggleB ? "修正：恢复装置气密" : "演练：装置漏气故障";
                modeLbl = (ModeTag % 2 == 1) ? "切回：密闭压强曲线" : "对照：体积分数 vs 质量分数";
                prompt = "预测：直接用木炭代替红磷测氧（瓶内仅装水），水位能上升五分之一吗？";
                predA = "能升至 1/5";
                predB = "几乎不上升";
            }
            else if (SubMode == 1)
            {
                showTogA = true; showTogB = true; showMode = true;
                int bm = ModeTag % 4;
                string bName = bm == 0 ? "铁丝" : (bm == 1 ? "硫磺" : (bm == 2 ? "木炭" : "红磷"));
                togA = ToggleA ? "切回：纯氧环境(100%)" : "切换：空气环境(21%)";
                togB = ToggleB ? "修正：瓶底加少量水垫" : "演练：瓶底无水垫风险";
                modeLbl = "燃烧样本：" + bName + " (" + (bm + 1) + "/4)";
                prompt = "预测：氧气能让铁丝剧烈燃烧，说明氧气本身能作燃料吗？";
                predA = "可作燃料";
                predB = "仅具助燃性";
            }
            else if (SubMode == 2)
            {
                showTogA = true; showTogB = true; showMode = ToggleB;
                togA = ToggleA ? "过氧化氢：加入二氧化锰(快)" : "过氧化氢：不加二氧化锰(慢)";
                togB = ToggleB ? "切回：过氧化氢双曲线" : "切换：高锰酸钾加热排水法";
                modeLbl = (ModeTag % 2 == 1) ? "修正：先撤导管后熄灯" : "演练：先熄灯引发倒吸";
                prompt = "预测：向等量过氧化氢溶液加二氧化锰催化剂，最终氧气总产量会增加吗？";
                predA = "产量大幅增加";
                predB = "变快但总量相等";
            }
            else
            {
                showA = true; showTogA = false; showTogB = false;
                lblA = "通电时长 (" + ChemCoreClient.Fmt1(Math.Clampf(ParamA * 20.0f, 10.0f, 60.0f)) + " s)";
                prompt = "预测：电解水负极(氢气)与正极(氧气)体积比是多少？水含氢气氧气吗？";
                predA = "水含氢气氧气";
                predB = "2:1 · 氢氧元素";
            }
        }
        else if (Chapter == 3)
        {
            if (SubMode == 0)
            {
                showTogA = false; showTogB = false; showMode = true;
                int pm = ModeTag % 4;
                string pmName = pm == 0 ? "水蒸发(分子间隔)" : (pm == 1 ? "水电解(分子裂解)" : (pm == 2 ? "氨水酚酞扩散" : "50+50 酒精水混合"));
                modeLbl = "微观场景：" + pmName;
                prompt = "预测：水烧开变成水蒸气时，单个水分子本身变大或破裂了吗？";
                predA = "分子变大/裂开";
                predB = "单分子不变间隔增";
            }
            else if (SubMode == 1)
            {
                showA = true; showB = true; showTogA = true; showTogB = false;
                lblA = "核电荷数/质子数 Z (" + (int)ParamA + ")";
                lblB = "核外电子数 e (" + (int)ParamB + ")";
                togA = ToggleA ? "切回：电中性原子" : "切换：常见稳定离子";
                prompt = "预测：钠原子失 1 电子变成 Na+ 后，它还属于钠元素吗？";
                predA = "不再是钠元素";
                predB = "质子11仍属钠";
            }
            else
            {
                showA = true; showB = true; showTogA = false; showTogB = false; showMode = true;
                int vm = ModeTag % 4;
                string vName = vm == 0 ? "Al(+3) 与 O(-2)" : (vm == 1 ? "Mg(+2) 与 Cl(-1)" : (vm == 2 ? "Ca(+2) 与 OH(-1)" : "Fe(+3) 与 O(-2)"));
                lblA = "阳离子下标 (" + (int)ParamA + ")";
                lblB = "阴离子下标 (" + (int)ParamB + ")";
                modeLbl = "切换化合物：" + vName;
                prompt = "预测：Al(+3) 与 O(-2) 组成的氧化铝化学式应为？";
                predA = "AlO 或 Al3O2";
                predB = "Al2O3 (和为0)";
            }
        }
        else if (Chapter == 4)
        {
            if (SubMode == 0)
            {
                showTogA = true; showTogB = true;
                togA = ToggleA ? "停止浇水(恢复燃烧)" : "浇水灭火(看红线!)";
                togB = ToggleB ? "关闭水下通氧" : "向水下白磷通入 O2";
                prompt = "预测：消防员浇水灭火时，木材的固有着火点(250℃)会降低吗？";
                predA = "降低了着火点";
                predB = "仅降温红线不动";
            }
            else if (SubMode == 1)
            {
                showTogA = true; showTogB = false; showMode = true;
                togA = ToggleA ? "切回：Na2CO3 + HCl" : "切换对照：铁钉 + CuSO4 / 镁条";
                modeLbl = (ModeTag % 3 == 0) ? "切换：刚性密闭容器" : ((ModeTag % 3 == 1) ? "切换：套气球(浮力误差)" : "切换：敞口烧杯(逸气)");
                prompt = "预测：敞口碳酸钠+盐酸示数变轻，质量守恒定律失效了吗？";
                predA = "质量不再守恒";
                predB = "气体逸出总重守恒";
            }
            else
            {
                showA = true; showB = true; showTogA = false; showTogB = true; showMode = true;
                int em = ModeTag % 4;
                string eLblA = em == 0 ? "P 前系数" : (em == 1 ? "H2O 前系数" : (em == 2 ? "Fe 前系数" : "CaCO3 前系数"));
                string eLblB = em == 0 ? "O2 前系数" : (em == 1 ? "H2 前系数" : (em == 2 ? "O2 前系数" : "HCl 前系数"));
                string eName = em == 0 ? "红磷燃烧" : (em == 1 ? "水通电分解" : (em == 2 ? "铁丝燃烧" : "大理石加盐酸"));
                lblA = eLblA + " (" + (int)ParamA + ")";
                lblB = eLblB + " (" + (int)ParamB + ")";
                togB = ToggleB ? "恢复合法配平" : "演练：改下标违规红警";
                modeLbl = "切换方程式：" + eName + " (" + (em + 1) + "/4)";
                prompt = "预测：配平化学方程式时，可以直接改化学式右下角下标吗？";
                predA = "可以改下标";
                predB = "只能调前系数";
            }
        }
        else if (Chapter == 5)
        {
            if (SubMode == 0)
            {
                showTogA = true; showTogB = true;
                togA = ToggleA ? "停止吹风加热" : "吹风加热第 4 朵花";
                togB = ToggleB ? "切回：阶梯蜡烛熄灭" : "切换：软塑料瓶压瘪 (88 kPa)";
                prompt = "预测：干燥的紫色石蕊纸花放进干燥 CO2 瓶中会变红吗？";
                predA = "立刻变红";
                predB = "保持紫色(需水)";
            }
            else if (SubMode == 1)
            {
                showTogA = true; showTogB = true; showMode = true;
                togA = ToggleA ? "修正：换用稀盐酸" : "演练：改用稀硫酸(钝化)";
                togB = ToggleB ? "修正：长颈漏斗液封" : "演练：漏斗未液封漏气";
                int cm = ModeTag % 4;
                modeLbl = cm == 0 ? "多孔隔板：关闭止水夹" : (cm == 1 ? "演练：木条伸入瓶内" : (cm == 2 ? "反证：碳酸钠粉末喷涌" : "切回：大理石+稀盐酸规范"));
                prompt = "预测：能用块状大理石和稀硫酸在实验室制取大量 CO2 吗？";
                predA = "可以平稳制取";
                predB = "CaSO4 钝化骤停";
            }
            else
            {
                showA = true; showB = true; showTogA = false; showTogB = false;
                lblA = "化石碳排放 (" + ChemCoreClient.Fmt1(ParamA * 10.0f) + ")";
                lblB = "植树+捕集碳汇 (" + ChemCoreClient.Fmt1(ParamB * 10.0f) + ")";
                prompt = "预测：达成碳中和需减排与增汇协同使净通量 <= 0 吗？";
                predA = "单靠停止呼吸";
                predB = "绿电减排+增汇";
            }
        }
        else if (Chapter == 6)
        {
            if (SubMode == 0)
            {
                showTogA = true; showTogB = true;
                togA = ToggleA ? "切换：生铁/钢合金" : "切换：纯铁对照";
                togB = ToggleB ? "修正：先通 CO 排尽空气" : "演练：未通 CO 直接加热";
                prompt = "预测：黄铜/钢等合金与组分纯金属相比，硬度和熔点怎么变？";
                predA = "更软且熔点高";
                predB = "更硬且熔点低";
            }
            else if (SubMode == 1)
            {
                showA = true; showTogA = true; showTogB = false;
                lblA = "投入铁粉 (" + ChemCoreClient.Fmt2(ParamA * 0.05f) + " mol)";
                togA = ToggleA ? "切回：混合盐优先置换" : "对照：Fe + HCl (浅绿 Fe2+)";
                prompt = "预测：向 AgNO3+Cu(NO3)2 混合液加少量铁粉，先置换出哪种金属？";
                predA = "先置换出 Cu";
                predB = "先置换出 Ag";
            }
            else
            {
                showTogA = false; showTogB = false; showMode = true;
                modeLbl = "高亮对照试管 (" + ((ModeTag % 3) + 1) + "/3)";
                prompt = "预测：铁钉只泡在无氧煮沸水（油封）里会生锈吗？";
                predA = "有水就会生锈";
                predB = "须水氧同时存在";
            }
        }
        else if (Chapter == 7)
        {
            if (SubMode == 0)
            {
                showTogA = false; showTogB = false; showMode = true;
                int sm = ModeTag % 5;
                string sName = sm == 0 ? "蓝色 CuSO4 溶液" : (sm == 1 ? "NH4NO3 吸热降温" : (sm == 2 ? "NaOH 放热升温" : (sm == 3 ? "泥水(悬浊液)" : "油水+洗洁精(乳化)")));
                modeLbl = "切换样本：" + sName + " (" + (sm + 1) + "/5)";
                prompt = "预测：蓝色透明均一的 CuSO4 液体属于溶液吗？";
                predA = "有色不是溶液";
                predB = "均一稳定属溶液";
            }
            else if (SubMode == 1)
            {
                showTogA = true; showTogB = true; showMode = true;
                togA = ToggleA ? "修正：左物右码称盐" : "演练：左码右物称盐";
                togB = ToggleB ? "恢复未洒出对照" : "演练：装瓶洒出 5 mL";
                modeLbl = (ModeTag % 3 == 0) ? "量水：俯视(偏少)" : ((ModeTag % 3 == 1) ? "量水：仰视(偏多)" : "量水：平视规范");
                prompt = "预测：配好的 6% 盐水装瓶时洒出 5 mL，剩余溶液浓度会变小吗？";
                predA = "浓度变小";
                predB = "均一性浓度不变";
            }
            else
            {
                showA = true; showTogA = false; showTogB = true; showMode = true;
                lblA = "溶液温度 T (" + ChemCoreClient.Fmt1(ParamA * 10.0f) + " ℃)";
                togB = ToggleB ? "修正：见较多固体停热" : "演练：蒸干过热爆溅";
                modeLbl = (ModeTag % 3 == 0) ? "切换溶质：NaCl(平缓)" : ((ModeTag % 3 == 1) ? "切换溶质：Ca(OH)2(反降)" : "切换溶质：KNO3(陡升)");
                prompt = "预测：20℃ NaCl 溶解度 36 g，饱和溶液质量分数是 36% 吗？";
                predA = "恰好 36%";
                predB = "36/(100+36)=26.5%";
            }
        }
        else if (Chapter == 8)
        {
            if (SubMode == 0)
            {
                showA = true; showTogA = true; showTogB = true;
                lblA = "待测液真实 pH (" + ChemCoreClient.Fmt1(ParamA) + ")";
                togA = ToggleA ? "修正：改用干燥 pH 试纸" : "演练：试纸先用水润湿";
                togB = ToggleB ? "修正：酸入水慢慢搅拌" : "演练：水倒入浓硫酸红警";
                prompt = "预测：用湿润 pH 试纸测稀盐酸(pH=2)，读数会怎么偏？";
                predA = "偏小或不变";
                predB = "稀释向 7 靠偏大";
            }
            else if (SubMode == 1)
            {
                showA = true; showTogA = false; showTogB = false;
                lblA = "滴加 1.0 mol/L HCl (" + ChemCoreClient.Fmt1(ParamA * 5.0f) + " mL)";
                prompt = "预测：NaOH+HCl 看不见沉淀气泡，说明两者没有发生反应吗？";
                predA = "无现象未反应";
                predB = "pH 骤降且放热";
            }
            else
            {
                showTogA = true; showTogB = true; showMode = true;
                togA = ToggleA ? "切回：NaOH+CuSO4(↓)" : "反例：NaCl+KNO3(不反应)";
                togB = ToggleB ? "焦点：复分解与除杂" : "焦点：纯碱 Na2CO3 离子透视";
                modeLbl = (ModeTag % 3 == 0) ? "除杂试稀硫酸(违不增)" : ((ModeTag % 3 == 1) ? "除杂试 AgNO3(违不减)" : "除杂选稀盐酸(通过✓)");
                prompt = "预测：纯碱 Na2CO3 使酚酞变红，按组成属于“碱”吗？";
                predA = "显碱性就是碱";
                predB = "无 OH- 属于盐";
            }
        }
        else
        {
            showTogA = true; showTogB = false; showMode = SubMode == 2;
            if (SubMode == 0) { togA = ToggleA ? "切回：氢能 vs 煤碳排" : "切换：石油分馏 vs 煤干馏"; prompt = "预测：石油分馏和煤干馏都是化学变化吗？"; predA = "都是化学变化"; predB = "分馏物理干馏化学"; }
            else if (SubMode == 1) { togA = ToggleA ? "切回：有机/无机分拣" : "切换：羊毛 vs 涤纶灼烧"; prompt = "预测：CO2 和 CaCO3 含有碳元素，属于有机物吗？"; predA = "含碳都是有机物"; predB = "属无机含碳例外"; }
            else if (SubMode == 2) { togA = ToggleA ? "切换：必需元素缺乏" : "切换：六大营养素供能"; modeLbl = "轮换元素 (Ca/Fe/I/Zn)"; prompt = "预测：补钙牛奶中的“钙”指钙单质还是钙元素？"; predA = "钙单质"; predB = "钙元素"; }
            else { togA = ToggleA ? "演练：燃煤 SO2 酸雨" : "治理：脱硫后正常雨水"; prompt = "预测：pH 小于 7.0 的雨水就都叫酸雨吗？"; predA = "pH < 7 即酸雨"; predB = "pH < 5.6 才酸雨"; }
        }

        _win.ChemParamALabel = lblA;
        _win.ChemParamBLabel = lblB;
        _win.ChemToggleALabel = togA;
        _win.ChemToggleBLabel = togB;
        _win.ChemModeCycleLabel = modeLbl;
        _win.ChemPredPromptText = prompt;
        _win.ChemPredALabel = predA;
        _win.ChemPredBLabel = predB;
        if (_win.ChemParamAPanel != null) { _win.ChemParamAPanel.Visibility = showA ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.ChemParamBPanel != null) { _win.ChemParamBPanel.Visibility = showB ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.BtnChemToggleA != null) { _win.BtnChemToggleA.Visibility = showTogA ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.BtnChemToggleB != null) { _win.BtnChemToggleB.Visibility = showTogB ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.BtnChemModeCycle != null) { _win.BtnChemModeCycle.Visibility = showMode ? Visibility.Visible : Visibility.Collapsed; }
    }

    private string ComputeFaultLabel()
    {
        if (Chapter == 1 && SubMode == 2 && ToggleB) { return "unsafe_op"; }
        if (Chapter == 2 && SubMode == 0 && ToggleA) { return "gas_product"; }
        if (Chapter == 2 && SubMode == 0 && ToggleB) { return "leak"; }
        if (Chapter == 2 && SubMode == 1 && ToggleB) { return "overheated"; }
        if (Chapter == 2 && SubMode == 2 && ToggleB && (ModeTag % 2 == 1)) { return "suckback"; }
        if (Chapter == 4 && SubMode == 1 && !ToggleA && (ModeTag % 3 == 0)) { return "open_gas_escape"; }
        if (Chapter == 4 && SubMode == 1 && !ToggleA && (ModeTag % 3 == 2)) { return "balloon_buoyancy"; }
        if (Chapter == 4 && SubMode == 2 && ToggleB) { return "unsafe_op"; }
        if (Chapter == 5 && SubMode == 1 && ToggleA) { return "passivated"; }
        if (Chapter == 5 && SubMode == 1 && ToggleB) { return "unsealedFunnel"; }
        if (Chapter == 5 && SubMode == 1 && (ModeTag % 4 == 2)) { return "splint_inside"; }
        if (Chapter == 5 && SubMode == 1 && (ModeTag % 4 == 3)) { return "overheated"; }
        if (Chapter == 6 && SubMode == 0 && ToggleB) { return "co_explosion_risk"; }
        if (Chapter == 7 && SubMode == 2 && ToggleB) { return "evap_splatter"; }
        if (Chapter == 8 && SubMode == 0 && ToggleB) { return "water_into_acid"; }
        if (Chapter == 8 && SubMode == 2 && (ModeTag % 3 != 0)) { return "purify_redline"; }
        return "none";
    }
}
