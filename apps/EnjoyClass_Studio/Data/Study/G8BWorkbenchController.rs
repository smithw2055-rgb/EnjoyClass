// @aero-asset guid=a9f23c84-51a0-4821-b71d-7e9f1b4c8011
module EnjoyClass.Studio;

import Aero.UI;
import Aero.Physics.Kit;
import RealScript.Math;

// Unified controller for Grade-8 Spring (2025 SuKe Ch6-Ch10, v2.4):
// - 21-section synchronized lesson reader with dual focus cards (Core Law + Pitfalls),
//   left sidebar selection highlights, pill condition tabs & right [随堂检测 | 迷思答疑] tabs
// - 9-item Capstone & interdisciplinary practice view with direct LaunchCapstoneLab routing
// - 3-column interactive workbench with semantic control labels, animated SpringLabCanvas,
//   5-row Ch6.4 / 3-mode Ch9.5 / dedicated Ch10.3-10.5 routing, and full AI Socratic Tutor.
public class G8BWorkbenchController
{
    private MainWindow _win;
    public SpringStudyStateStore Store { get; private set; }
    public DynamicMisconceptionBook Book { get; private set; }

    public int Chapter { get; set; } = 6;     // 6..10
    public int SubMode { get; set; } = 0;     // sub-mode within chapter
    public float Gravity { get; set; } = 10.0f;
    public float ParamA { get; set; } = 0.0f;
    public float ParamB { get; set; } = 0.0f;
    public bool ToggleA { get; set; } = false;
    public bool ToggleB { get; set; } = false;
    public int ModeTag { get; set; } = 0;
    public bool ShowSolution { get; set; } = false;

    public string ActiveTag { get; private set; } = "M_PROP_MASS_INVARIANT";
    public bool TransferActive { get; private set; } = false;
    private TransferQuizItem _activeQuiz;
    private string _lastQuizId = "";
    private bool _predLocked = false;
    private bool _reverseErrorMode = false;
    private int _socraticTier = 0; // 0=pre-predict, 1=observe, 2=scaffold, 3=transfer-ready
    private int _rightTab = 0;     // 0=Quiz, 1=Q&A
    private int _capIdx = 0;

    public G8BWorkbenchController(MainWindow win)
    {
        _win = win;
        Store = new SpringStudyStateStore();
        Book = DynamicMisconceptionBook.CreateGrade8SpringCatalog();
    }

    public void Wire()
    {
        if (_win.BtnTermSwitch != null) { _win.BtnTermSwitch.Click += (object s, RoutedEventArgs e) => { _win.ToggleSemester(); }; }
        if (_win.BtnG8BNavMap != null) { _win.BtnG8BNavMap.Click += (object s, RoutedEventArgs e) => { OpenMap(); }; }
        if (_win.BtnG8BNavLessons != null) { _win.BtnG8BNavLessons.Click += (object s, RoutedEventArgs e) => { OpenLesson(Store.Section); }; }
        if (_win.BtnG8BNavBook != null) { _win.BtnG8BNavBook.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(9); }; }
        if (_win.BtnG8BNavCh6 != null) { _win.BtnG8BNavCh6.Click += (object s, RoutedEventArgs e) => { OpenLab(6, 0); }; }
        if (_win.BtnG8BNavCh7 != null) { _win.BtnG8BNavCh7.Click += (object s, RoutedEventArgs e) => { OpenLab(7, 1); }; }
        if (_win.BtnG8BNavCh8 != null) { _win.BtnG8BNavCh8.Click += (object s, RoutedEventArgs e) => { OpenLab(8, 0); }; }
        if (_win.BtnG8BNavCh9 != null) { _win.BtnG8BNavCh9.Click += (object s, RoutedEventArgs e) => { OpenLab(9, 1); }; }
        if (_win.BtnG8BNavCh10 != null) { _win.BtnG8BNavCh10.Click += (object s, RoutedEventArgs e) => { OpenLab(10, 0); }; }

        // Map buttons
        if (_win.BtnG8BStart0 != null) { _win.BtnG8BStart0.Click += (object s, RoutedEventArgs e) => { OpenLesson(0); }; }
        if (_win.BtnG8BStart1 != null) { _win.BtnG8BStart1.Click += (object s, RoutedEventArgs e) => { OpenLesson(4); }; }
        if (_win.BtnG8BStart2 != null) { _win.BtnG8BStart2.Click += (object s, RoutedEventArgs e) => { OpenLesson(8); }; }
        if (_win.BtnG8BStart3 != null) { _win.BtnG8BStart3.Click += (object s, RoutedEventArgs e) => { OpenLesson(11); }; }
        if (_win.BtnG8BStart4 != null) { _win.BtnG8BStart4.Click += (object s, RoutedEventArgs e) => { OpenLesson(16); }; }
        if (_win.BtnG8BLaunch6 != null) { _win.BtnG8BLaunch6.Click += (object s, RoutedEventArgs e) => { OpenLab(6, 0); }; }
        if (_win.BtnG8BLaunch7 != null) { _win.BtnG8BLaunch7.Click += (object s, RoutedEventArgs e) => { OpenLab(7, 1); }; }
        if (_win.BtnG8BLaunch8 != null) { _win.BtnG8BLaunch8.Click += (object s, RoutedEventArgs e) => { OpenLab(8, 0); }; }
        if (_win.BtnG8BLaunch9 != null) { _win.BtnG8BLaunch9.Click += (object s, RoutedEventArgs e) => { OpenLab(9, 1); }; }
        if (_win.BtnG8BLaunch10 != null) { _win.BtnG8BLaunch10.Click += (object s, RoutedEventArgs e) => { OpenLab(10, 0); }; }
        if (_win.BtnG8BCapstone != null) { _win.BtnG8BCapstone.Click += (object s, RoutedEventArgs e) => { OpenCapstone(0); }; }
        if (_win.BtnG8BResume != null) { _win.BtnG8BResume.Click += (object s, RoutedEventArgs e) => { OpenLesson(Store.Section); }; }
        if (_win.BtnG8BMapBook != null) { _win.BtnG8BMapBook.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(9); }; }

        // Lesson reader buttons
        if (_win.G8BChTab0 != null) { _win.G8BChTab0.Click += (object s, RoutedEventArgs e) => { _win.PreserveCatalogOnNextNav(); OpenLesson(0); }; }
        if (_win.G8BChTab1 != null) { _win.G8BChTab1.Click += (object s, RoutedEventArgs e) => { _win.PreserveCatalogOnNextNav(); OpenLesson(4); }; }
        if (_win.G8BChTab2 != null) { _win.G8BChTab2.Click += (object s, RoutedEventArgs e) => { _win.PreserveCatalogOnNextNav(); OpenLesson(8); }; }
        if (_win.G8BChTab3 != null) { _win.G8BChTab3.Click += (object s, RoutedEventArgs e) => { _win.PreserveCatalogOnNextNav(); OpenLesson(11); }; }
        if (_win.G8BChTab4 != null) { _win.G8BChTab4.Click += (object s, RoutedEventArgs e) => { _win.PreserveCatalogOnNextNav(); OpenLesson(16); }; }
        if (_win.G8BSecTab0 != null) { _win.G8BSecTab0.Click += (object s, RoutedEventArgs e) => { _win.CloseAllLessonOverlays(); OpenLesson(Store.ChapterStart + 0); }; }
        if (_win.G8BSecTab1 != null) { _win.G8BSecTab1.Click += (object s, RoutedEventArgs e) => { _win.CloseAllLessonOverlays(); OpenLesson(Store.ChapterStart + 1); }; }
        if (_win.G8BSecTab2 != null) { _win.G8BSecTab2.Click += (object s, RoutedEventArgs e) => { _win.CloseAllLessonOverlays(); OpenLesson(Store.ChapterStart + 2); }; }
        if (_win.G8BSecTab3 != null) { _win.G8BSecTab3.Click += (object s, RoutedEventArgs e) => { _win.CloseAllLessonOverlays(); OpenLesson(Store.ChapterStart + 3); }; }
        if (_win.G8BSecTab4 != null) { _win.G8BSecTab4.Click += (object s, RoutedEventArgs e) => { _win.CloseAllLessonOverlays(); OpenLesson(Store.ChapterStart + 4); }; }
        if (_win.G8BCase0 != null) { _win.G8BCase0.Click += (object s, RoutedEventArgs e) => { Observe(0); }; }
        if (_win.G8BCase1 != null) { _win.G8BCase1.Click += (object s, RoutedEventArgs e) => { Observe(1); }; }
        if (_win.G8BCase2 != null) { _win.G8BCase2.Click += (object s, RoutedEventArgs e) => { Observe(2); }; }
        if (_win.G8BChoice0 != null) { _win.G8BChoice0.Click += (object s, RoutedEventArgs e) => { AnswerLesson(0); }; }
        if (_win.G8BChoice1 != null) { _win.G8BChoice1.Click += (object s, RoutedEventArgs e) => { AnswerLesson(1); }; }
        if (_win.G8BChoice2 != null) { _win.G8BChoice2.Click += (object s, RoutedEventArgs e) => { AnswerLesson(2); }; }
        if (_win.BtnG8BLessonCapstone != null) { _win.BtnG8BLessonCapstone.Click += (object s, RoutedEventArgs e) => { OpenCapstone(LessonQaCatalog.SpringCapstoneForSection(Store.Section)); }; }
        if (_win.BtnG8BSolution != null) { _win.BtnG8BSolution.Click += (object s, RoutedEventArgs e) => { ShowSolution = !ShowSolution; RefreshSolution(); }; }
        if (_win.BtnG8BAdvance != null) { _win.BtnG8BAdvance.Click += (object s, RoutedEventArgs e) => { AdvanceLesson(); }; }
        if (_win.BtnG8BReason != null) { _win.BtnG8BReason.Click += (object s, RoutedEventArgs e) => { SaveReason(); }; }
        if (_win.BtnG8BRetry != null) { _win.BtnG8BRetry.Click += (object s, RoutedEventArgs e) => { Store.ResetSection(Store.Section); OpenLesson(Store.Section); }; }

        // Lesson right-panel [随堂检测 | 迷思答疑] tabs
        if (_win.BtnG8BTabQuiz != null) { _win.BtnG8BTabQuiz.Click += (object s, RoutedEventArgs e) => { SetLessonRightTab(0); }; }
        if (_win.BtnG8BTabQa != null) { _win.BtnG8BTabQa.Click += (object s, RoutedEventArgs e) => { SetLessonRightTab(1); }; }
        if (_win.BtnG8BQaChip0 != null) { _win.BtnG8BQaChip0.Click += (object s, RoutedEventArgs e) => { AnswerLessonQaChip(0); }; }
        if (_win.BtnG8BQaChip1 != null) { _win.BtnG8BQaChip1.Click += (object s, RoutedEventArgs e) => { AnswerLessonQaChip(1); }; }
        if (_win.BtnG8BQaChip2 != null) { _win.BtnG8BQaChip2.Click += (object s, RoutedEventArgs e) => { AnswerLessonQaChip(2); }; }

        // Capstone buttons
        if (_win.BtnG8BCap0 != null) { _win.BtnG8BCap0.Click += (object s, RoutedEventArgs e) => { OpenCapstone(0); }; }
        if (_win.BtnG8BCap1 != null) { _win.BtnG8BCap1.Click += (object s, RoutedEventArgs e) => { OpenCapstone(1); }; }
        if (_win.BtnG8BCap2 != null) { _win.BtnG8BCap2.Click += (object s, RoutedEventArgs e) => { OpenCapstone(2); }; }
        if (_win.BtnG8BCap3 != null) { _win.BtnG8BCap3.Click += (object s, RoutedEventArgs e) => { OpenCapstone(3); }; }
        if (_win.BtnG8BCap4 != null) { _win.BtnG8BCap4.Click += (object s, RoutedEventArgs e) => { OpenCapstone(4); }; }
        if (_win.BtnG8BCap5 != null) { _win.BtnG8BCap5.Click += (object s, RoutedEventArgs e) => { OpenCapstone(5); }; }
        if (_win.BtnG8BCap6 != null) { _win.BtnG8BCap6.Click += (object s, RoutedEventArgs e) => { OpenCapstone(6); }; }
        if (_win.BtnG8BCap7 != null) { _win.BtnG8BCap7.Click += (object s, RoutedEventArgs e) => { OpenCapstone(7); }; }
        if (_win.BtnG8BCap8 != null) { _win.BtnG8BCap8.Click += (object s, RoutedEventArgs e) => { OpenCapstone(8); }; }
        if (_win.BtnG8BCapSave != null) { _win.BtnG8BCapSave.Click += (object s, RoutedEventArgs e) => { SaveCapstone(); }; }
        if (_win.BtnG8BCapRef != null) { _win.BtnG8BCapRef.Click += (object s, RoutedEventArgs e) => {
            if (Store.CapstoneEvidence[_capIdx] != "") { _win.G8BCapRef.Text = G8BCapstone.At(_capIdx)[4]; }
        }; }
        if (_win.BtnG8BCapLab != null) { _win.BtnG8BCapLab.Click += (object s, RoutedEventArgs e) => { LaunchCapstoneLab(_capIdx); }; }

        // Workbench controls + Ch9 F_buoy-h bidirectional curve scrubbing
        if (_win.G8BCanvas != null)
        {
            _win.G8BCanvas.OnDepthScrubbed = (float depthCm) => {
                ParamA = Math.Clampf(depthCm, 0.0f, 30.0f);
                DispatchCore("set_winch_depth_cm", ParamA, "");
                RecordGateEvidenceIfApplicable();
                SyncCanvas();
            };
        }
        if (_win.BtnG8BSubPrev != null) { _win.BtnG8BSubPrev.Click += (object s, RoutedEventArgs e) => { CycleSubMode(-1); }; }
        if (_win.BtnG8BSubNext != null) { _win.BtnG8BSubNext.Click += (object s, RoutedEventArgs e) => { CycleSubMode(1); }; }
        if (_win.BtnG8BToggleG != null) { _win.BtnG8BToggleG.Click += (object s, RoutedEventArgs e) => {
            Gravity = Math.Absf(Gravity - 10.0f) < 0.05f ? 9.8f : 10.0f;
            DispatchCore("set_gravity", Gravity, "");
            SyncCanvas();
        }; }
        if (_win.BtnG8BParamAMinus != null) { _win.BtnG8BParamAMinus.Click += (object s, RoutedEventArgs e) => { StepParamA(-1.0f); }; }
        if (_win.BtnG8BParamAPlus != null) { _win.BtnG8BParamAPlus.Click += (object s, RoutedEventArgs e) => { StepParamA(1.0f); }; }
        if (_win.BtnG8BParamBMinus != null) { _win.BtnG8BParamBMinus.Click += (object s, RoutedEventArgs e) => { StepParamB(-1.0f); }; }
        if (_win.BtnG8BParamBPlus != null) { _win.BtnG8BParamBPlus.Click += (object s, RoutedEventArgs e) => { StepParamB(1.0f); }; }
        if (_win.BtnG8BToggleA != null) { _win.BtnG8BToggleA.Click += (object s, RoutedEventArgs e) => {
            ToggleA = !ToggleA;
            DispatchToggleACore();
            RecordGateEvidenceIfApplicable();
            SyncCanvas();
        }; }
        if (_win.BtnG8BToggleB != null) { _win.BtnG8BToggleB.Click += (object s, RoutedEventArgs e) => {
            ToggleB = !ToggleB;
            DispatchToggleBCore();
            RecordGateEvidenceIfApplicable();
            SyncCanvas();
        }; }
        if (_win.BtnG8BModeCycle != null) { _win.BtnG8BModeCycle.Click += (object s, RoutedEventArgs e) => {
            int mod = (Chapter == 6 && SubMode == 3) ? 5 : ((Chapter == 9 && SubMode == 4) ? 3 : 4);
            ModeTag = (ModeTag + 1) % mod;
            DispatchModeCycleCore();
            RecordGateEvidenceIfApplicable();
            SyncCanvas();
        }; }
        if (_win.BtnG8BRecordEvidence != null) { _win.BtnG8BRecordEvidence.Click += (object s, RoutedEventArgs e) => { RecordManualEvidence(); }; }

        // Workbench AI Socratic Tutor full controls (parity with G8A)
        if (_win.BtnG8BPredA != null) { _win.BtnG8BPredA.Click += (object s, RoutedEventArgs e) => { LockPrediction(1); }; }
        if (_win.BtnG8BPredB != null) { _win.BtnG8BPredB.Click += (object s, RoutedEventArgs e) => { LockPrediction(2); }; }
        if (_win.BtnG8BChip0 != null) { _win.BtnG8BChip0.Click += (object s, RoutedEventArgs e) => { HandleQuickChip(0); }; }
        if (_win.BtnG8BChip1 != null) { _win.BtnG8BChip1.Click += (object s, RoutedEventArgs e) => { HandleQuickChip(1); }; }
        if (_win.BtnG8BChip2 != null) { _win.BtnG8BChip2.Click += (object s, RoutedEventArgs e) => { HandleQuickChip(2); }; }
        if (_win.BtnG8BSendInput != null) { _win.BtnG8BSendInput.Click += (object s, RoutedEventArgs e) => { HandleFreeInput(); }; }
        if (_win.BtnG8BReverseError != null) { _win.BtnG8BReverseError.Click += (object s, RoutedEventArgs e) => { ToggleReverseError(); }; }
        if (_win.BtnG8BPresetAction != null) { _win.BtnG8BPresetAction.Click += (object s, RoutedEventArgs e) => { ExecuteCounterexamplePreset(); }; }
        if (_win.BtnG8BTransfer != null) { _win.BtnG8BTransfer.Click += (object s, RoutedEventArgs e) => { OpenTransferModal(); }; }
    }

    public int LessonSectionForLab(int chapter, int subMode)
    {
        if (chapter == 6) { return subMode < 0 ? 0 : (subMode > 3 ? 3 : subMode); }
        if (chapter == 7) { return 4 + (subMode < 0 ? 0 : (subMode > 3 ? 3 : subMode)); }
        if (chapter == 8) { return 8 + (subMode < 0 ? 0 : (subMode > 2 ? 2 : subMode)); }
        if (chapter == 9) { return 11 + (subMode < 0 ? 0 : (subMode > 4 ? 4 : subMode)); }
        return 16 + (subMode < 0 ? 0 : (subMode > 4 ? 4 : subMode));
    }

    public void SetLessonRightTab(int tab)
    {
        _rightTab = tab == 1 ? 1 : 0;
        if (_win.G8BTabQuizBg != null) { _win.G8BTabQuizBg.Visibility = _rightTab == 0 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.G8BTabQaBg != null) { _win.G8BTabQaBg.Visibility = _rightTab == 1 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.PanelG8BQuizTab != null) { _win.PanelG8BQuizTab.Visibility = _rightTab == 0 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.PanelG8BQaTab != null) { _win.PanelG8BQaTab.Visibility = _rightTab == 1 ? Visibility.Visible : Visibility.Collapsed; }
        BindingEngine.Flush();
    }

    private void AnswerLessonQaChip(int idx)
    {
        int sec = Store.Section;
        string[] chips = LessonQaCatalog.SpringQaChips(sec);
        string qTitle = (chips != null && idx < chips.Length) ? chips[idx] : "本节高频问题";
        string ans = LessonQaCatalog.SpringQaChipAnswer(sec, idx);
        string cue = (Store.CurrentLesson != null && Store.CurrentLesson.Practice.Length > 2) ? Store.CurrentLesson.Practice[2] : "";
        _win.G8BQaAnswerText = "【问】" + qTitle + "\n\n" + ans + (cue != "" ? ("\n\n【探究线索】" + cue) : "");
        BindingEngine.Flush();
    }

    private void SetPairVis(Border a, Border b, bool active)
    {
        Visibility v = active ? Visibility.Visible : Visibility.Collapsed;
        if (a != null) { a.Visibility = v; }
        if (b != null) { b.Visibility = v; }
    }

    private void SyncLessonOutlinerHighlights(int index)
    {
        int chIdx = index < 4 ? 0 : (index < 8 ? 1 : (index < 11 ? 2 : (index < 16 ? 3 : 4)));
        int secOff = index - Store.ChapterStart;
        if (_win.G8BLessonChSel0 != null) { _win.G8BLessonChSel0.Visibility = chIdx == 0 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.G8BLessonChSel1 != null) { _win.G8BLessonChSel1.Visibility = chIdx == 1 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.G8BLessonChSel2 != null) { _win.G8BLessonChSel2.Visibility = chIdx == 2 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.G8BLessonChSel3 != null) { _win.G8BLessonChSel3.Visibility = chIdx == 3 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.G8BLessonChSel4 != null) { _win.G8BLessonChSel4.Visibility = chIdx == 4 ? Visibility.Visible : Visibility.Collapsed; }

        SetPairVis(_win.G8BLessonSecSel0, _win.G8BLessonSecBar0, secOff == 0);
        SetPairVis(_win.G8BLessonSecSel1, _win.G8BLessonSecBar1, secOff == 1);
        SetPairVis(_win.G8BLessonSecSel2, _win.G8BLessonSecBar2, secOff == 2);
        SetPairVis(_win.G8BLessonSecSel3, _win.G8BLessonSecBar3, secOff == 3);
        SetPairVis(_win.G8BLessonSecSel4, _win.G8BLessonSecBar4, secOff == 4);
    }

    public void OpenMap()
    {
        _win.SetSemesterSilent(1);
        _win.HideAllPanels();
        if (_win.PanelG8BMap != null) { _win.PanelG8BMap.Visibility = Visibility.Visible; }
        _win.TelemetryReadout = "八年级下册 | 2025 春苏科版 · 5 章 21 节";
        int total = Store.PassedCount();
        _win.TopProgressPillText = "八下 " + total + "/21 节";
        if (_win.G8BOverallMastery != null) { _win.G8BOverallMastery.Text = "累计通过：" + total + " / 21 节"; }
        if (_win.G8BCourseCount != null) { _win.G8BCourseCount.Text = "累计通过：" + total + " / 21 节"; }
        if (_win.G8BMapStat6 != null) { _win.G8BMapStat6.Text = "已通过 " + Store.ChapterPassedCount(6) + " / 4 节"; }
        if (_win.G8BMapStat7 != null) { _win.G8BMapStat7.Text = "已通过 " + Store.ChapterPassedCount(7) + " / 4 节"; }
        if (_win.G8BMapStat8 != null) { _win.G8BMapStat8.Text = "已通过 " + Store.ChapterPassedCount(8) + " / 3 节"; }
        if (_win.G8BMapStat9 != null) { _win.G8BMapStat9.Text = "已通过 " + Store.ChapterPassedCount(9) + " / 5 节"; }
        if (_win.G8BMapStat10 != null) { _win.G8BMapStat10.Text = "已通过 " + Store.ChapterPassedCount(10) + " / 5 节"; }
        _win.SyncUnifiedChrome();
        BindingEngine.Flush();
    }

    private string CurrentChapterTitle(int sec)
    {
        if (sec < 4) { return "第 6 章 · 物质的物理属性"; }
        if (sec < 8) { return "第 7 章 · 力"; }
        if (sec < 11) { return "第 8 章 · 力与运动"; }
        if (sec < 16) { return "第 9 章 · 压强和浮力"; }
        return "第 10 章 · 从粒子到宇宙";
    }

    private void UpdateChapterCatalogHeader(int sec)
    {
        int ch = sec < 4 ? 6 : (sec < 8 ? 7 : (sec < 11 ? 8 : (sec < 16 ? 9 : 10)));
        int chCount = sec < 4 ? 4 : (sec < 8 ? 4 : (sec < 11 ? 3 : (sec < 16 ? 5 : 5)));
        if (_win.G8BCurrentChapterHeading != null) { _win.G8BCurrentChapterHeading.Text = CurrentChapterTitle(sec); }
        if (_win.G8BStudyProgress != null) { _win.G8BStudyProgress.Text = "本章已通关：" + Store.ChapterPassedCount(ch) + "/" + chCount + " 节"; }
    }

    public void OpenLesson(int index)
    {
        if (index < 0 || index >= 21) { return; }
        if (_win.PanelG8BWorkbench != null && _win.PanelG8BWorkbench.Visibility == Visibility.Visible)
        {
            int labSec = LessonSectionForLab(Chapter, SubMode);
            if (index == Store.ChapterStartFor(labSec) && labSec != index)
            {
                index = labSec;
            }
        }
        _win.SetSemesterSilent(1);
        Store.Section = index;
        Store.ChapterStart = Store.ChapterStartFor(index);
        Store.CurrentLesson = SpringLesson.At(index);
        _win.HideAllPanels();
        if (_win.PanelG8BLessons != null) { _win.PanelG8BLessons.Visibility = Visibility.Visible; }
        _win.TelemetryReadout = "八下 · 同步课程 | " + Store.CurrentLesson.Title;

        int done = Store.PassedCount();
        _win.TopProgressPillText = "八下 " + done + "/21 节";
        UpdateChapterCatalogHeader(index);
        _win.G8BSecLabel0 = Store.SectionDisplayTitle(0);
        _win.G8BSecLabel1 = Store.SectionDisplayTitle(1);
        _win.G8BSecLabel2 = Store.SectionDisplayTitle(2);
        string s3 = Store.SectionDisplayTitle(3);
        _win.G8BSecLabel3 = s3;
        if (_win.G8BSecTab3 != null) { _win.G8BSecTab3.Visibility = s3 == "" ? Visibility.Collapsed : Visibility.Visible; }
        string s4 = Store.SectionDisplayTitle(4);
        _win.G8BSecLabel4 = s4;
        if (_win.G8BSecTab4 != null) { _win.G8BSecTab4.Visibility = s4 == "" ? Visibility.Collapsed : Visibility.Visible; }
        SyncLessonOutlinerHighlights(index);

        if (_win.G8BStudyTitle != null) { _win.G8BStudyTitle.Text = Store.CurrentLesson.Title; }
        if (_win.G8BStudyGoal != null) { _win.G8BStudyGoal.Text = Store.CurrentLesson.Goal; }
        _win.G8BStudyPitfallText = LessonQaCatalog.SpringPitfalls(index);
        string[] qaChips = LessonQaCatalog.SpringQaChips(index);
        if (qaChips != null && qaChips.Length >= 3)
        {
            _win.G8BQaChip0 = "Q1 · " + qaChips[0];
            _win.G8BQaChip1 = "Q2 · " + qaChips[1];
            _win.G8BQaChip2 = "Q3 · " + qaChips[2];
        }
        _win.G8BQaAnswerText = LessonQaCatalog.SpringLessonQa(index);
        if (_win.G8BStudyLink != null) { _win.G8BStudyLink.Text = SpringLesson.KnowledgeLinkText(index); }
        if (_win.G8BStudyPractice != null) { _win.G8BStudyPractice.Text = Store.CurrentLesson.Practice[0]; }
        ShowSolution = false;
        RefreshSolution();
        SetLessonRightTab(0);
        if (_win.G8BStudyFeedback != null) { _win.G8BStudyFeedback.Text = "选择一个答案并结合左侧观察解释；遇卡壳可切上方「迷思答疑」。"; }
        if (_win.BtnG8BPrevLesson != null) { _win.BtnG8BPrevLesson.IsEnabled = index > 0; _win.BtnG8BPrevLesson.Opacity = index > 0 ? 1.0f : 0.4f; }
        if (_win.BtnG8BNextLesson != null) { _win.BtnG8BNextLesson.IsEnabled = index < 20; _win.BtnG8BNextLesson.Opacity = index < 20 ? 1.0f : 0.4f; }
        Observe(Store.LastCase[index]);
        RefreshCheck();
        _win.SyncUnifiedChrome();
    }

    public void StepLesson(int delta)
    {
        int next = Store.Section + delta;
        if (next >= 0 && next < 21) { OpenLesson(next); }
    }

    private void RefreshSolution()
    {
        if (_win.G8BStudySolution != null)
        {
            string qa = LessonQaCatalog.SpringLessonQa(Store.Section);
            string body = Store.CurrentLesson.Practice[1];
            if (qa != "") { body = body + "\n" + qa; }
            _win.G8BStudySolution.Text = ShowSolution ? body : "";
        }
        _win.G8BSolutionLabel = ShowSolution ? "收起思路与答疑" : "思路与随堂答疑";
        BindingEngine.Flush();
    }

    private void Observe(int which)
    {
        int sec = Store.Section;
        Store.LastCase[sec] = which;
        int bit = which == 0 ? 1 : (which == 1 ? 2 : 4);
        int mask = Store.Observed[sec];
        if ((mask / bit) % 2 == 0) { Store.Observed[sec] = mask + bit; }
        Store.MarkDirty();
        SpringLesson l = Store.CurrentLesson;
        _win.G8BCaseLabel0 = l.Cases[0];
        _win.G8BCaseLabel1 = l.Cases[2];
        _win.G8BCaseLabel2 = l.Cases[4];
        if (_win.G8BCaseSel0 != null) { _win.G8BCaseSel0.Visibility = which == 0 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.G8BCaseSel1 != null) { _win.G8BCaseSel1.Visibility = which == 1 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.G8BCaseSel2 != null) { _win.G8BCaseSel2.Visibility = which == 2 ? Visibility.Visible : Visibility.Collapsed; }

        if (_win.G8BStudyEvidence != null) { _win.G8BStudyEvidence.Text = l.Cases[which * 2] + "   ·   " + l.Cases[which * 2 + 1]; }
        if (_win.G8BStudyRule != null) { _win.G8BStudyRule.Text = Store.Observed[sec] == 7 ? l.Rule : "请继续观察其余条件，解锁完整规律要点。"; }
        if (_win.G8BDiagram != null) { _win.G8BDiagram.ShowCase(sec, which); }
        RefreshCheck();
    }

    private void RefreshCheck()
    {
        int sec = Store.Section;
        int phase = Store.Phase[sec];
        SpringLesson l = Store.CurrentLesson;
        string[] q = phase < 2 ? l.Check : l.Transfer;
        if (_win.G8BStudyPhase != null)
        {
            _win.G8BStudyPhase.Text = phase < 2 ? "当前步骤 · 01 证据判断" : (phase == 3 ? "本节已通过 ✓" : "当前步骤 · 02 迁移应用");
        }
        if (_win.G8BPhase0Pill != null) { _win.G8BPhase0Pill.Opacity = phase < 2 ? 1.0f : 0.48f; }
        if (_win.G8BPhase1Pill != null) { _win.G8BPhase1Pill.Opacity = phase >= 2 ? 1.0f : 0.48f; }
        if (_win.G8BStudyQuestion != null) { _win.G8BStudyQuestion.Text = q[0]; }
        _win.G8BChoiceLabel0 = "A    " + q[1];
        if (_win.G8BChoice0 != null) { _win.G8BChoice0.IsEnabled = phase == 0 || phase == 2; }
        _win.G8BChoiceLabel1 = "B    " + q[2];
        if (_win.G8BChoice1 != null) { _win.G8BChoice1.IsEnabled = phase == 0 || phase == 2; }
        _win.G8BChoiceLabel2 = "C    " + q[3];
        if (_win.G8BChoice2 != null) { _win.G8BChoice2.IsEnabled = phase == 0 || phase == 2; }
        if (_win.G8BEvidenceStatus != null)
        {
            _win.G8BEvidenceStatus.Text = Store.RequiresEvidence()
                ? (Store.HasLessonEvidence() ? "★ 实验取证已完成" : "★ 硬门禁：" + Store.EvidenceInstructions())
                : "";
        }
        bool showReason = Store.RequiresEvidence() && Store.HasLessonEvidence() && phase > 0;
        if (_win.G8BReasonPanel != null) { _win.G8BReasonPanel.Visibility = showReason ? Visibility.Visible : Visibility.Collapsed; }
        if (showReason && _win.G8BReasonPrompt != null) { _win.G8BReasonPrompt.Text = Store.ReasonPrompt(); }
        if (showReason && _win.G8BReasonInput != null)
        {
            _win.G8BReasonInput.Text = Store.Reason[sec];
            _win.G8BReasonInput.IsReadOnly = phase > 1;
        }
        if (showReason && _win.BtnG8BReason != null) { _win.BtnG8BReason.Visibility = phase == 1 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.G8BStudyFeedback != null && (_win.G8BStudyFeedback.Text == null || _win.G8BStudyFeedback.Text == ""))
        {
            _win.G8BStudyFeedback.Text = "选择一个答案并结合左侧观察解释；遇卡壳可切上方「迷思答疑」。";
        }
        _win.G8BQuizPillLabel = phase == 3 ? "随堂快检 · ✓ 已通关"
            : (phase == 2 ? "随堂快检 · 2/2 迁移"
            : (phase == 1 ? "随堂快检 · 1/2 进行中" : "随堂快检 · 未完成"));
        _win.G8BAdvanceLabel = phase == 3 ? (sec == 20 ? "返回物理课本" : "学习下一节 →") : (phase == 1 ? "做迁移题 →" : "完成观察并作答");
        if (_win.BtnG8BAdvance != null)
        {
            _win.BtnG8BAdvance.Visibility = (phase == 1 || phase == 3) ? Visibility.Visible : Visibility.Collapsed;
            _win.BtnG8BAdvance.IsEnabled = true;
        }
        BindingEngine.Flush();
    }

    private void AnswerLesson(int choice)
    {
        int sec = Store.Section;
        int phase = Store.Phase[sec];
        if (phase != 0 && phase != 2) { return; }
        SpringLesson l = Store.CurrentLesson;
        string[] q = phase < 2 ? l.Check : l.Transfer;
        int ans = StudyStateStore.ParseBoundedInt(q[4], 2, 0);
        if (choice == ans)
        {
            if (phase == 0) { Store.Phase[sec] = 1; }
            else if (phase == 2) { Store.Phase[sec] = 3; }
            Store.MarkDirty();
            int done = Store.PassedCount();
            _win.TopProgressPillText = "八下 " + done + "/21 节";
            UpdateChapterCatalogHeader(sec);
            if (_win.G8BStudyFeedback != null)
            {
                string extra = (phase == 0 && Store.Observed[sec] != 7) ? " 请看完左侧三组观察再进入迁移题。" : "";
                _win.G8BStudyFeedback.Text = "判断正确！" + q[5] + extra;
            }
        }
        else
        {
            Store.Misses[sec] = Store.Misses[sec] + 1;
            Store.MarkDirty();
            if (_win.G8BStudyFeedback != null)
            {
                _win.G8BStudyFeedback.Text = "再想一想：" + LessonQaCatalog.SpringWrongHint(sec, phase, choice, q[5]);
            }
        }
        RefreshCheck();
        _win.SyncUnifiedChrome();
    }

    private void SaveReason()
    {
        if (!Store.RequiresEvidence() || !Store.HasLessonEvidence()) { return; }
        string txt = _win.G8BReasonInput != null ? _win.G8BReasonInput.Text : "";
        if (txt == null || txt.Trim().Length == 0)
        {
            if (_win.G8BEvidenceStatus != null) { _win.G8BEvidenceStatus.Text = "请结合实验台记录的读数写一句物理因果解释。"; }
            return;
        }
        Store.Reason[Store.Section] = txt.Length > 280 ? txt.Substring(0, 280) : txt;
        Store.MarkDirty();
        RefreshCheck();
    }

    private void AdvanceLesson()
    {
        int sec = Store.Section;
        int phase = Store.Phase[sec];
        if (phase == 1)
        {
            if (Store.Observed[sec] != 7)
            {
                if (_win.G8BStudyFeedback != null) { _win.G8BStudyFeedback.Text = "请先切完左侧三组对照观察并归纳规律，再进入迁移应用。"; }
                BindingEngine.Flush();
                return;
            }
            if (Store.RequiresEvidence() && (!Store.HasLessonEvidence() || !Store.HasLessonExplanation()))
            {
                if (_win.G8BStudyFeedback != null) { _win.G8BStudyFeedback.Text = "硬门禁未解锁：请先点「进入互动实验」完成两组对照取证，再回到本节写一句解释。"; }
                BindingEngine.Flush();
                return;
            }
            Store.Phase[sec] = 2;
            Store.MarkDirty();
            RefreshCheck();
        }
        else if (phase == 3)
        {
            _win.CloseAllLessonOverlays();
            if (sec < 20) { OpenLesson(sec + 1); }
            else if (_win.Catalog != null) { _win.Catalog.ReturnFromL4ToBook(); }
            else { _win.SwitchRoute(11); }
        }
    }

    public void OpenCapstone(int index)
    {
        if (index < 0 || index >= 9) { return; }
        _win.SetSemesterSilent(1);
        _capIdx = index;
        Store.CapstoneIndex = index;
        string[] card = G8BCapstone.At(index);
        _win.HideAllPanels();
        if (_win.PanelG8BCapstone != null) { _win.PanelG8BCapstone.Visibility = Visibility.Visible; }
        _win.TelemetryReadout = "八下 · 素养进阶与跨学科实践";
        if (_win.G8BCapTitle != null) { _win.G8BCapTitle.Text = card[0] + " · " + card[1]; }
        if (_win.G8BCapTask != null) { _win.G8BCapTask.Text = card[2]; }
        if (_win.G8BCapSubmit != null) { _win.G8BCapSubmit.Text = card[3]; }
        if (_win.G8BCapInput != null) { _win.G8BCapInput.Text = Store.CapstoneEvidence[index]; }
        if (_win.G8BCapRef != null) { _win.G8BCapRef.Text = ""; }
        if (_win.BtnG8BCapRef != null) { _win.BtnG8BCapRef.IsEnabled = Store.CapstoneEvidence[index] != ""; }
        if (_win.G8BCapStatus != null) { _win.G8BCapStatus.Text = Store.CapstoneEvidence[index] == "" ? "未记录（先填写观察与结论再保存）" : "已记录；可查看参考自评。"; }
        _win.SyncUnifiedChrome();
        BindingEngine.Flush();
    }

    public void LaunchCapstoneLab(int idx)
    {
        if (idx == 0) { OpenLab(6, 0); return; }
        if (idx == 1) { OpenLab(6, 2); return; }
        if (idx == 2) { OpenLab(7, 2); return; }
        if (idx == 3) { OpenLab(8, 1); return; }
        if (idx == 4) { OpenLab(9, 4); return; }
        if (idx == 5) { OpenLab(10, 1); return; }
        if (idx == 6) { OpenLab(9, 4); ModeTag = 2; DispatchModeCycleCore(); SyncCanvas(); return; }
        if (idx == 7) { OpenLab(8, 2); return; }
        OpenLab(9, 4); ToggleA = true; DispatchToggleACore(); SyncCanvas();
    }

    private void SaveCapstone()
    {
        string txt = _win.G8BCapInput != null ? _win.G8BCapInput.Text : "";
        if (txt == null || txt.Trim().Length == 0)
        {
            if (_win.G8BCapStatus != null) { _win.G8BCapStatus.Text = "请先填写你的观察证据与结论，再点击保存。"; }
            BindingEngine.Flush();
            return;
        }
        Store.CapstoneEvidence[_capIdx] = txt.Length > 800 ? txt.Substring(0, 800) : txt;
        Store.MarkDirty();
        if (_win.BtnG8BCapRef != null) { _win.BtnG8BCapRef.IsEnabled = true; }
        if (_win.G8BCapStatus != null) { _win.G8BCapStatus.Text = "已记录；可查看参考进行自评。"; }
        BindingEngine.Flush();
    }

    public void OpenLabForLesson(int sec)
    {
        if (sec < 4) { OpenLab(6, sec); return; }
        if (sec < 8) { OpenLab(7, sec - 4); return; }
        if (sec < 11) { OpenLab(8, sec - 8); return; }
        if (sec < 16) { OpenLab(9, sec - 11); return; }
        OpenLab(10, sec - 16);
    }

    public void OpenLab(int chapter, int subMode)
    {
        _win.SetSemesterSilent(1);
        Chapter = chapter;
        SubMode = subMode;
        ToggleA = false;
        ToggleB = false;
        ModeTag = 0;
        _predLocked = false;
        _reverseErrorMode = false;
        _socraticTier = 0;
        if (chapter == 6) { ParamA = 1.8f; ParamB = 0.0f; }
        else if (chapter == 7) { ParamA = subMode == 1 ? 30.0f : 4.0f; ParamB = 0.25f; }
        else if (chapter == 8) { ParamA = subMode == 1 ? 4.0f : 2.0f; ParamB = 4.0f; }
        else if (chapter == 9) { ParamA = subMode == 1 ? 20.0f : (subMode == 2 ? 60.0f : 5.0f); ParamB = 1000.0f; }
        else { ParamA = subMode == 1 ? 10.0f : (subMode == 2 ? -10.0f : (subMode == 3 ? 11.0f : (subMode == 4 ? 22.0f : -5.0f))); ParamB = 3.0f; }

        int sec = LessonSectionForLab(chapter, subMode);
        Store.Section = sec;
        Store.ChapterStart = Store.ChapterStartFor(sec);
        Store.CurrentLesson = SpringLesson.At(sec);

        if (_win.Tutor != null && _win.Tutor.CoreClient != null)
        {
            _win.Tutor.CoreClient.SwitchLab(CurrentLabId());
        }
        _win.HideAllPanels();
        if (_win.PanelG8BWorkbench != null) { _win.PanelG8BWorkbench.Visibility = Visibility.Visible; }
        if (_win.G8BInstrumentView != null) { _win.G8BInstrumentView.Source = "lab" + (chapter + 5) + ".amob"; }

        ActiveTag = CurrentTagForLab();
        RefreshTutorUi();
        SyncCanvas();
    }

    private void RefreshTutorUi()
    {
        string[] spec = LessonQaCatalog.G8BPredictionSpec(ActiveTag);
        if (spec != null && spec.Length >= 5)
        {
            _win.G8BPredPromptText = spec[0];
            _win.G8BPredALabel = spec[1];
            _win.G8BPredBLabel = spec[2];
        }
        string[] chips = LessonQaCatalog.G8BQuickChips(ActiveTag);
        if (chips != null && chips.Length >= 3)
        {
            _win.G8BChip0Label = chips[0];
            _win.G8BChip1Label = chips[1];
            _win.G8BChip2Label = chips[2];
        }
        if (_win.G8BPredictionPanel != null)
        {
            _win.G8BPredictionPanel.Visibility = _predLocked ? Visibility.Collapsed : Visibility.Visible;
        }
        if (_win.G8BTutorMsg != null && !_reverseErrorMode)
        {
            if (spec == null || spec.Length < 5)
            {
                _win.G8BTutorMsg.Text = "已进入 " + CurrentLabTitle() + "。" + BuildControlHint();
            }
            else if (_socraticTier == 0)
            {
                _win.G8BTutorMsg.Text = "先在上方完成课前盲猜，再调节左侧器材观察物理量变化。";
            }
            else if (_socraticTier == 1) { _win.G8BTutorMsg.Text = spec[3]; }
            else if (_socraticTier == 2) { _win.G8BTutorMsg.Text = spec[4]; }
            else { _win.G8BTutorMsg.Text = spec.Length >= 6 ? spec[5] : (spec[4] + " 证据已充分，点击「迁移验收」巩固吧！"); }
        }
    }

    private void HandleQuickChip(int idx)
    {
        _reverseErrorMode = false;
        MisconceptionBookEntry e = Book.Find(ActiveTag);
        if (e != null && e.State == "UNSEEN") { Book.UpdateStatus(ActiveTag, "ACTIVE", 1, 0); }
        if (_socraticTier < 2) { _socraticTier = 2; }
        else { _socraticTier = 3; if (e != null && e.State != "RESOLVED") { e.State = "VERIFYING"; } }
        string[] chips = LessonQaCatalog.G8BQuickChips(ActiveTag);
        string chipText = (chips != null && idx < chips.Length) ? chips[idx] : "";
        if (_win.Tutor != null && _win.Tutor.CoreClient != null)
        {
            _win.Tutor.CoreClient.RecordNativeTutorOutput(_win.Tutor.CoreClient.BuildTutorInputJson(chipText, "quick_chip", false));
        }
        RefreshTutorUi();
        SyncCanvas();
    }

    private void HandleFreeInput()
    {
        string text = (_win.TxtG8BStudentInput != null && _win.TxtG8BStudentInput.Text != "") ? _win.TxtG8BStudentInput.Text : _win.G8BStudentInputText;
        if (_win.Tutor != null && _win.Tutor.CoreClient != null && text != null && text != "")
        {
            _win.Tutor.CoreClient.RecordNativeTutorOutput(_win.Tutor.CoreClient.BuildTutorInputJson(text, "free_text", _reverseErrorMode));
        }
        string raw = LessonQaCatalog.G8BFreeTextReply(ActiveTag, text);
        string[] parts = raw.Split("|");
        string kind = parts.Length > 0 ? parts[0] : "HINT";
        string msg = parts.Length > 1 ? parts[1] : raw;
        _reverseErrorMode = false;
        if (kind == "VERIFY")
        {
            _socraticTier = 3;
            MisconceptionBookEntry e = Book.Find(ActiveTag);
            if (e != null && e.State != "RESOLVED") { e.State = "VERIFYING"; }
        }
        if (_win.G8BTutorMsg != null) { _win.G8BTutorMsg.Text = msg; }
        _win.G8BStudentInputText = "";
        if (_win.TxtG8BStudentInput != null) { _win.TxtG8BStudentInput.Text = ""; }
        SyncCanvas();
    }

    private void ToggleReverseError()
    {
        _reverseErrorMode = !_reverseErrorMode;
        if (_win.G8BTutorMsg != null)
        {
            _win.G8BTutorMsg.Text = _reverseErrorMode
                ? LessonQaCatalog.G8BReverseErrorPrompt(ActiveTag)
                : "已退出扮错挑战，可继续动手探究或点击「迁移验收」。";
        }
        BindingEngine.Flush();
    }

    private void ExecuteCounterexamplePreset()
    {
        _reverseErrorMode = false;
        if (Chapter == 6)
        {
            if (SubMode == 0) { ToggleA = true; DispatchToggleACore(); }
            else if (SubMode == 1) { ModeTag = 2; DispatchModeCycleCore(); }
            else { ToggleA = true; ParamA = 1.8f; DispatchToggleACore(); }
        }
        else if (Chapter == 7)
        {
            if (SubMode == 1) { ParamA = 35.0f; DispatchCore("set_slope_deg", ParamA, ""); }
            else if (SubMode == 2) { ParamA = 8.0f; DispatchCore("set_pull_n", ParamA, ""); }
            else { ParamA = 6.0f; ToggleA = true; DispatchToggleACore(); }
        }
        else if (Chapter == 8)
        {
            if (SubMode == 0) { ToggleA = true; DispatchToggleACore(); }
            else if (SubMode == 1) { ModeTag = 3; DispatchModeCycleCore(); }
            else { ParamA = 2.0f; ParamB = 8.0f; DispatchCore("set_mass_kg", ParamA, ""); }
        }
        else if (Chapter == 9)
        {
            if (SubMode == 0) { ModeTag = 3; ParamA = 15.0f; DispatchModeCycleCore(); }
            else if (SubMode == 1) { ParamA = 25.0f; DispatchCore("set_depth_cm", ParamA, ""); }
            else if (SubMode == 2) { ToggleA = true; DispatchToggleACore(); }
            else if (SubMode == 3) { ParamA = 25.0f; DispatchCore("set_winch_depth_cm", ParamA, ""); }
            else { ModeTag = 0; ToggleA = true; DispatchToggleACore(); }
        }
        else
        {
            if (SubMode == 1) { ParamA = 10.0f; ParamB = 3.0f; DispatchCore("set_rub_count", ParamA, ""); }
            else { ParamA = -5.0f; ToggleA = true; DispatchToggleACore(); }
        }
        RecordGateEvidenceIfApplicable();
        SyncCanvas();
    }

    private void CycleSubMode(int delta)
    {
        int count = Chapter == 8 ? 3 : (Chapter >= 9 ? 5 : 4);
        SubMode = (SubMode + delta + count) % count;
        OpenLab(Chapter, SubMode);
    }

    private void StepParamA(float dir)
    {
        if (Chapter == 6 && SubMode == 0) { ParamA = Math.Clampf(ParamA + dir * 0.5f, 0.0f, 5.0f); DispatchCore("set_rider_g", ParamA, ""); }
        else if (Chapter == 6 && SubMode == 2) { ParamA = Math.Clampf(ParamA + dir * 0.5f, 0.0f, 5.0f); DispatchCore("set_water_film_g", ParamA, ""); }
        else if (Chapter == 7 && SubMode == 0) { ParamA = Math.Clampf(ParamA + dir * 1.0f, 0.0f, 15.0f); DispatchCore("set_spring_pull_n", ParamA, ""); }
        else if (Chapter == 7 && SubMode == 1) { ParamA = Math.Clampf(ParamA + dir * 5.0f, 0.0f, 45.0f); DispatchCore("set_slope_deg", ParamA, ""); }
        else if (Chapter == 7) { ParamA = Math.Clampf(ParamA + dir * 1.0f, 0.0f, 15.0f); DispatchCore("set_pull_n", ParamA, ""); }
        else if (Chapter == 8 && SubMode == 2) { ParamA = Math.Clampf(ParamA + dir * 0.5f, 0.5f, 5.0f); DispatchCore("set_mass_kg", ParamA, ""); }
        else if (Chapter == 8) { ParamA = Math.Clampf(ParamA + dir * 1.0f, 1.0f, 10.0f); DispatchCore("set_v0_ms", ParamA, ""); }
        else if (Chapter == 9 && SubMode == 0) { ParamA = Math.Clampf(ParamA + dir * 5.0f, 0.0f, 30.0f); DispatchCore("set_hand_force_n", ParamA, ""); }
        else if (Chapter == 9 && SubMode == 1) { ParamA = Math.Clampf(ParamA + dir * 5.0f, 0.0f, 50.0f); DispatchCore("set_depth_cm", ParamA, ""); }
        else if (Chapter == 9 && SubMode == 2) { ParamA = Math.Clampf(ParamA + dir * 10.0f, 20.0f, 101.3f); DispatchCore("set_p_in_kpa", ParamA, ""); }
        else if (Chapter == 9 && SubMode == 3) { ParamA = Math.Clampf(ParamA + dir * 5.0f, 0.0f, 30.0f); DispatchCore("set_winch_depth_cm", ParamA, ""); }
        else if (Chapter == 10 && SubMode == 1) { ParamA = Math.Clampf(ParamA + dir * 2.0f, 0.0f, 20.0f); DispatchCore("set_rub_count", ParamA, ""); }
        else if (Chapter == 10) { ParamA = Math.Clampf(ParamA + dir * 2.0f, -15.0f, 26.0f); DispatchCore("set_log_scale", ParamA, ""); }
        RecordGateEvidenceIfApplicable();
        SyncCanvas();
    }

    private void StepParamB(float dir)
    {
        if (Chapter == 6 && SubMode == 2)
        {
            ParamB = Math.Clampf(ParamB + dir * 0.5f, 0.0f, 5.0f);
            DispatchCore(ToggleB ? "set_liquid_residue_ml" : "set_bubble_vol_cm3", ParamB, "");
        }
        else if (Chapter == 7 && SubMode == 2) { ParamB = Math.Clampf(ParamB + dir * 0.05f, 0.0f, 0.8f); DispatchCore("set_mu", ParamB, ""); }
        else if (Chapter == 8 && SubMode == 2) { ParamB = Math.Clampf(ParamB + dir * 1.0f, 2.0f, 10.0f); DispatchCore("set_v0_ms", ParamB, ""); }
        else if (Chapter == 9 && (SubMode == 1 || SubMode == 3 || SubMode == 4)) { ParamB = Math.Clampf(ParamB + dir * 100.0f, 800.0f, 1400.0f); DispatchCore("set_liquid_density", ParamB, ""); }
        else if (Chapter == 9 && SubMode == 0) { ParamB = Math.Clampf(ParamB + dir * 5.0f, 0.0f, 45.0f); DispatchCore("set_slope_deg", ParamB, ""); }
        else if (Chapter == 10 && SubMode == 1) { ParamB = Math.Clampf(ParamB + dir * 1.0f, 1.0f, 20.0f); DispatchCore("set_rod_dist_cm", ParamB, ""); }
        RecordGateEvidenceIfApplicable();
        SyncCanvas();
    }

    private void DispatchToggleACore()
    {
        string bStr = ToggleA ? "true" : "false";
        float bNum = ToggleA ? 1.0f : 0.0f;
        if (Chapter == 6 && SubMode == 0) { DispatchCore("set_planet", bNum, ToggleA ? "moon" : "earth"); return; }
        if (Chapter == 6 && SubMode == 2) { DispatchCore("set_measure_order", bNum, ToggleA ? "dip_first" : "standard"); return; }
        if (Chapter == 7 && SubMode == 0) { DispatchCore("set_both_ends_pull", bNum, bStr); return; }
        if (Chapter == 7 && SubMode == 2) { DispatchCore("set_walk_push", bNum, bStr); return; }
        if (Chapter == 8 && SubMode == 0) { DispatchCore(ToggleB ? "set_cardboard_cut" : "set_table_present", ToggleB ? bNum : (1.0f - bNum), ToggleB ? bStr : (ToggleA ? "false" : "true")); return; }
        if (Chapter == 9 && SubMode == 0) { DispatchCore("set_contact_area", ToggleA ? 0.005f : 0.01f, ToggleA ? "upright" : "flat"); return; }
        if (Chapter == 9 && SubMode == 1) { DispatchCore("set_utube_leak", bNum, bStr); return; }
        if (Chapter == 9 && SubMode == 2) { DispatchCore("set_cup_sealed", bNum, bStr); return; }
        if (Chapter == 9 && SubMode == 3) { DispatchCore("set_overflow_full", 1.0f - bNum, ToggleA ? "false" : "true"); return; }
        if (Chapter == 9 && SubMode == 4) { DispatchCore("set_stone_dropped", bNum, bStr); return; }
        if (Chapter == 10 && SubMode == 0) { DispatchCore("set_airflow", 1.0f - bNum, ToggleA ? "false" : "true"); return; }
        if (Chapter == 10 && SubMode == 1) { DispatchCore("set_rub_pair", bNum, ToggleA ? "rubber_fur" : "glass_silk"); return; }
        DispatchCore("toggle_a", bNum, bStr);
    }

    private void DispatchToggleBCore()
    {
        string bStr = ToggleB ? "true" : "false";
        float bNum = ToggleB ? 1.0f : 0.0f;
        if (Chapter == 6 && SubMode == 0) { DispatchCore("set_state_form", bNum, ToggleB ? "clay_boat" : "clay_ball"); return; }
        if (Chapter == 6 && SubMode == 1) { DispatchCore("set_gas_cylinder", bNum, bStr); return; }
        if (Chapter == 6 && SubMode == 2) { DispatchCore("set_liquid_residue_ml", ToggleB ? (ParamB > 0.1f ? ParamB : 2.5f) : 0.0f, ""); return; }
        if (Chapter == 7 && SubMode == 2) { DispatchCore("set_pull_board_mode", bNum, bStr); return; }
        if (Chapter == 9 && SubMode == 2) { DispatchCore("set_bernoulli_mode", bNum, bStr); return; }
        if (Chapter == 9 && SubMode == 3) { DispatchCore("set_reverse_bucket_order", bNum, bStr); return; }
        DispatchCore("toggle_b", bNum, bStr);
    }

    private void DispatchModeCycleCore()
    {
        if (Chapter == 6 && SubMode == 0) { DispatchCore("set_pan_swapped", (ModeTag % 2) == 1 ? 1.0f : 0.0f, (ModeTag % 2) == 1 ? "true" : "false"); return; }
        if (Chapter == 6 && SubMode == 1)
        {
            int denom = ModeTag == 0 ? 1 : (ModeTag == 1 ? 2 : (ModeTag == 2 ? 4 : 8));
            DispatchCore("set_cut_denom", (float)denom, "");
            return;
        }
        if (Chapter == 6 && SubMode == 3)
        {
            int idx = ModeTag % 5;
            string k = idx == 0 ? "conductivity" : (idx == 1 ? "elasticity" : (idx == 2 ? "hardness" : (idx == 3 ? "magnetism" : "transparency")));
            DispatchCore("set_attribute", (float)idx, k);
            return;
        }
        if (Chapter == 8 && SubMode == 1)
        {
            float mu = ModeTag == 0 ? 0.4f : (ModeTag == 1 ? 0.1f : (ModeTag == 2 ? 0.02f : 0.0f));
            DispatchCore("set_mu", mu, "");
            return;
        }
        if (Chapter == 9 && SubMode == 0)
        {
            string pm = ModeTag == 0 ? "horizontal" : (ModeTag == 1 ? "inclined" : (ModeTag == 2 ? "pressed_down" : "wall_press"));
            DispatchCore("set_placement_mode", (float)ModeTag, pm);
            return;
        }
        if (Chapter == 9 && SubMode == 1)
        {
            string vs = (ModeTag % 3) == 0 ? "wide_top" : ((ModeTag % 3) == 1 ? "cylinder" : "narrow_tube");
            DispatchCore("set_vessel_shape", (float)ModeTag, vs);
            return;
        }
        if (Chapter == 10 && SubMode == 0)
        {
            float wt = ModeTag == 0 ? 20.0f : (ModeTag == 1 ? 50.0f : 80.0f);
            DispatchCore("set_water_temp_c", wt, "");
            return;
        }
        DispatchCore("mode_cycle", (float)ModeTag, "");
    }

    private string BuildControlHint()
    {
        if (Chapter == 6)
        {
            if (SubMode == 0) { return "对照: 地/月切换 | 辅助: 捏扁化水 | 模式: 左物右码/左码右物"; }
            if (SubMode == 1) { return "对照: 叠加空心铜球 | 辅助: 钢瓶氧气(V不变ρ减半) | 模式: 切半 1/1→1/8"; }
            if (SubMode == 2) { return "对照: 标准/颠倒顺序 | 辅助: 石块水膜 / 盐水挂壁残液"; }
            return "模式: 循环高亮五类工程物理属性 (含透光性)";
        }
        if (Chapter == 7)
        {
            if (SubMode == 0) { return "对照: 单端挂墙 / 双向等力拉等效张力 | 参数A: 拉力 N"; }
            if (SubMode == 1) { return "参数A: 调斜面倾角 0-45° 观察重锤铅垂线 | 顶部可切 g=9.8/10"; }
            if (SubMode == 2) { return "对照: 木块/蹬地起步 | 辅助: 固定测力计拉下方木板改进台"; }
            return "参数A: 同步增减双测力计对拉外力 (N)";
        }
        if (Chapter == 8)
        {
            if (SubMode == 0) { return "对照: 撤除桌面/剪断纸片 | 辅助: 书本分离器 / 轻质硬纸片台"; }
            if (SubMode == 1) { return "模式: 毛巾(0.4) → 棉布(0.1) → 光滑(0.02) → 无摩擦(0.0)"; }
            return "参数A: 调测试车质量 | 参数B: 调初速度 (观察双车道刹车与|a|)";
        }
        if (Chapter == 9)
        {
            if (SubMode == 0) { return "对照: 平放/竖放(改面积 S) | 模式: 水平 / 斜面 / 手按 / 压竖直墙"; }
            if (SubMode == 1) { return "对照: U形管软管漏气自检 | 参数A: 深度 | 参数B: 液体密度"; }
            if (SubMode == 2) { return "对照: 密封杯口阻断大气压 | 辅助: 机翼伯努利流速-压强升力"; }
            if (SubMode == 3) { return "对照: 溢水杯未满误差 | 辅助: 湿桶倒序误差 | 可直接拖右侧曲线"; }
            return "对照: 扔石/融冰动作 | 模式: 船石抛水 / 冰块融化 / PRJ-06 密度计刻度";
        }
        if (SubMode == 1) { return "对照: 玻璃丝绸/橡胶毛皮 | 参数A: 摩擦次数 | 参数B: 棒屑距离 (≤5cm感应)"; }
        if (SubMode == 2) { return "模式: 逐级放大微观结构 (原子 → 原子核 → 质子/中子 → 夸克)"; }
        if (SubMode == 3) { return "对照: 日心说八大行星公转 / 地心说本轮逆行对比"; }
        if (SubMode == 4) { return "观察 1 光年距离单位、银河系与河外星系谱线红移膨胀"; }
        return "对照: 开关空气流动 | 辅助: 分子引力/斥力双曲线 | 模式: 冷热水扩散";
    }

    private string CurrentTagForLab()
    {
        if (Chapter == 6) { return SubMode == 0 ? "M_PROP_MASS_INVARIANT" : (SubMode == 1 ? "M_PROP_DENSITY_FORMULA" : "M_PROP_DENSITY_ERROR"); }
        if (Chapter == 7) { return SubMode == 1 ? "M_FORCE_GRAVITY_PERP" : (ToggleA ? "M_FORCE_FRIC_RESIST" : "M_FORCE_FRIC_SPEED"); }
        if (Chapter == 8) { return SubMode == 0 ? "M_FORCE_BALANCE_PAIR" : (SubMode == 1 ? "M_MOTION_FORCE_KEEP" : "M_MOTION_INERTIA_FORCE"); }
        if (Chapter == 9)
        {
            if (SubMode == 0) { return "M_PRES_FORCE_EQUALS_G"; }
            if (SubMode == 1) { return "M_PRES_SHAPE_WEIGHT"; }
            if (SubMode == 2) { return "M_PRES_ATMOS_SUCK"; }
            if (SubMode == 3) { return "M_BUOY_DEPTH_INCREASE"; }
            return ToggleA ? "M_BUOY_STONE_BOAT" : "M_BUOY_FLOAT_BIGGER";
        }
        return SubMode == 1 ? (ParamB <= 5.0f ? "M_ATOM_ATTRACT_OPPOSITE" : "M_ATOM_FRIC_CREATE") : "M_ATOM_DUST_MOLECULE";
    }

    private void LockPrediction(int opt)
    {
        _predLocked = true;
        _reverseErrorMode = false;
        int sec = (Chapter == 6 && SubMode == 2) ? 2 : ((Chapter == 7 && SubMode == 2) ? 6 : ((Chapter == 8 && SubMode == 1) ? 9 : ((Chapter == 9 && SubMode == 3) ? 14 : -1)));
        if (sec >= 0) { Store.Predictions[sec] = opt; Store.MarkDirty(); }
        if (_win.Tutor != null && _win.Tutor.CoreClient != null)
        {
            _win.Tutor.CoreClient.DispatchAction(CurrentLabId(), "prediction", "lock_prediction", opt == 1 ? 0.0f : 1.0f,
                opt == 1 ? "pred_option_a_misconception" : "pred_option_b_intuitive_correct");
        }
        Book.UpdateStatus(ActiveTag, opt == 1 ? "ACTIVE" : "VERIFYING", 1, 0);
        _socraticTier = (opt == 1) ? 1 : 2;
        RefreshTutorUi();
        SyncCanvas();
    }

    private void RecordGateEvidenceIfApplicable()
    {
        MisconceptionBookEntry e = Book.Find(ActiveTag);
        if (e != null && e.State == "ACTIVE") { e.State = "VERIFYING"; }
        if (_socraticTier == 1) { _socraticTier = 2; }
        else if (_socraticTier == 2) { _socraticTier = 3; }
        else if (_socraticTier == 0) { _socraticTier = 2; }
        RefreshTutorUi();
    }

    private void RecordManualEvidence()
    {
        int sec = (Chapter == 6 && SubMode == 2) ? 2 : ((Chapter == 7 && SubMode == 2) ? 6 : ((Chapter == 8 && SubMode == 1) ? 9 : ((Chapter == 9 && SubMode == 3) ? 14 : -1)));
        if (sec < 0)
        {
            if (_win.G8BTutorMsg != null) { _win.G8BTutorMsg.Text = "已记录当前读数 (g=" + LabPresetsCatalog.Fmt1(Gravity) + " N/kg)。可继续对比参数或点击「迁移验收」。"; }
            BindingEngine.Flush();
            return;
        }
        if (Store.Predictions[sec] == 0)
        {
            if (_win.G8BTutorMsg != null) { _win.G8BTutorMsg.Text = "请先在上方完成「课前盲猜」，再点击记录对照证据！"; }
            BindingEngine.Flush();
            return;
        }
        string tag = "A=" + LabPresetsCatalog.Fmt1(ParamA) + ",B=" + LabPresetsCatalog.Fmt1(ParamB) + ",T=" + (ToggleA ? "1" : "0");
        if (Store.RecordA[sec] == "") { Store.RecordA[sec] = tag; }
        else if (Store.RecordA[sec] == tag)
        {
            if (_win.G8BTutorMsg != null) { _win.G8BTutorMsg.Text = "这组参数与第 1 组证据完全相同！请先切换对照条件或调整参数再记录第 2 组。"; }
            BindingEngine.Flush();
            return;
        }
        else { Store.RecordB[sec] = tag; }
        Store.MarkDirty();
        _socraticTier = 3;
        RecordGateEvidenceIfApplicable();
        if (_win.G8BTutorMsg != null)
        {
            _win.G8BTutorMsg.Text = Store.RecordB[sec] != ""
                ? "两组硬门禁证据已记录！返回同步课程填写一句解释即可解锁迁移题，或直接点「迁移验收」。"
                : "已记录第 1 组证据，请切换对照条件后再记录第 2 组对比证据！";
        }
        BindingEngine.Flush();
    }

    private string CurrentLabId()
    {
        if (Chapter == 6) { return SubMode == 0 ? "ch06_balance_measure" : (SubMode == 1 ? "ch06_density_cut" : (SubMode == 2 ? "ch06_density_error" : "bench_204")); }
        if (Chapter == 7) { return SubMode == 0 ? "bench_205" : (SubMode == 1 ? "ch07_gravity_slope" : (SubMode == 2 ? "ch07_friction_bench" : "bench_208")); }
        if (Chapter == 8) { return SubMode == 0 ? "ch08_balance_pair" : (SubMode == 1 ? "ch08_galileo_track" : "ch08_inertia_brake"); }
        if (Chapter == 9) { return SubMode == 0 ? "ch09_solid_pressure" : (SubMode == 1 ? "ch09_liquid_vessels" : (SubMode == 2 ? "ch09_atmos_pressure" : (SubMode == 3 ? "ch09_buoyancy_depth" : "ch09_float_boat"))); }
        return SubMode == 0 ? "ch10_molecule_zoom" : (SubMode == 1 ? "ch10_electrostatic" : (SubMode == 2 ? "bench_219" : (SubMode == 3 ? "bench_220" : "bench_221")));
    }

    private string CurrentLabTitle()
    {
        if (Chapter == 6) { return SubMode == 0 ? "6.1 托盘天平" : (SubMode == 1 ? "6.2 密度切割" : (SubMode == 2 ? "6.3 密度误差" : "6.4 物理属性")); }
        if (Chapter == 7) { return SubMode == 0 ? "7.1 弹簧测力计" : (SubMode == 1 ? "7.2 斜面与重力" : (SubMode == 2 ? "7.3 摩擦力" : "7.4 相互作用力")); }
        if (Chapter == 8) { return SubMode == 0 ? "8.1 二力平衡" : (SubMode == 1 ? "8.2 牛一轨道" : "8.3 惯性制动"); }
        if (Chapter == 9) { return SubMode == 0 ? "9.1 固体压强" : (SubMode == 1 ? "9.2 液体压强" : (SubMode == 2 ? "9.3 大气压" : (SubMode == 3 ? "9.4 浮力绞车" : "9.5 浮沉与船石"))); }
        return SubMode == 0 ? "10.1 分子缩放" : (SubMode == 1 ? "10.2 静电账本" : (SubMode == 2 ? "10.3 微粒层级" : (SubMode == 3 ? "10.4 太阳系" : "10.5 宇宙探秘")));
    }

    private void DispatchCore(string controlId, float numVal, string strVal)
    {
        if (_win.Tutor != null && _win.Tutor.CoreClient != null)
        {
            _win.Tutor.CoreClient.DispatchAction(CurrentLabId(), controlId, "drag_end", numVal, strVal);
        }
    }

    public void SyncCanvas()
    {
        // Contextual control visibility (hide dead unused controls per chapter/submode)
        bool balance = Chapter == 8 && SubMode == 0;
        bool hasParamA = !balance && !((Chapter == 6 && (SubMode == 1 || SubMode == 3)) || (Chapter == 8 && SubMode == 1) || (Chapter == 9 && SubMode == 4) || (Chapter == 10 && SubMode >= 2));
        bool hasParamB = !balance && ((Chapter == 6 && SubMode == 2) || (Chapter == 7 && SubMode == 2) || (Chapter == 8 && SubMode == 2) || (Chapter == 9 && SubMode <= 4) || (Chapter == 10 && SubMode == 1));
        if (_win.G8BAdjustA != null) { _win.G8BAdjustA.Visibility = hasParamA ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.G8BParamALabel != null) { _win.G8BParamALabel.Visibility = hasParamA ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.G8BAdjustB != null) { _win.G8BAdjustB.Visibility = hasParamB ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.G8BParamBLabel != null) { _win.G8BParamBLabel.Visibility = hasParamB ? Visibility.Visible : Visibility.Collapsed; }
        bool hasToggleB = !((Chapter == 6 && SubMode == 3) || (Chapter == 7 && SubMode == 1) || (Chapter == 8 && SubMode == 1) || (Chapter == 9 && SubMode == 4) || (Chapter == 10 && SubMode >= 2));
        if (_win.BtnG8BToggleB != null) { _win.BtnG8BToggleB.Visibility = hasToggleB ? Visibility.Visible : Visibility.Collapsed; }
        string prevTag = ActiveTag;
        ActiveTag = CurrentTagForLab();
        if (prevTag != ActiveTag)
        {
            RefreshTutorUi();
        }
        string[] ctrlLabels = LessonQaCatalog.G8BControlLabels(Chapter, SubMode, ToggleA, ToggleB, ModeTag);
        if (ctrlLabels != null && ctrlLabels.Length >= 3)
        {
            _win.G8BToggleALabel = ctrlLabels[0];
            _win.G8BToggleBLabel = ctrlLabels[1];
            _win.G8BModeCycleLabel = ctrlLabels[2];
        }
        if (_win.G8BCanvas != null)
        {
            _win.G8BCanvas.Chapter = Chapter;
            _win.G8BCanvas.SubMode = SubMode;
            _win.G8BCanvas.Gravity = Gravity;
            _win.G8BCanvas.ParamA = ParamA;
            _win.G8BCanvas.ParamB = ParamB;
            _win.G8BCanvas.ToggleA = ToggleA;
            _win.G8BCanvas.ToggleB = ToggleB;
            _win.G8BCanvas.ModeTag = ModeTag;
            _win.G8BCanvas.ControlHint = BuildControlHint();
            _win.G8BCanvas.InvalidateDraw();
        }
        _win.G8BToggleGLabel = "g = " + LabPresetsCatalog.Fmt1(Gravity) + " N/kg";
        if (_win.G8BLabHeader != null) { _win.G8BLabHeader.Text = CurrentLabTitle(); }
        if (_win.G8BParamALabel != null)
        {
            string lblA = "参数 A：";
            if (Chapter == 6 && SubMode == 0) { lblA = "游码位置 (g)："; }
            else if (Chapter == 6 && SubMode == 2) { lblA = "水膜质量 (g)："; }
            else if (Chapter == 7 && SubMode == 1) { lblA = "斜面倾角 (°)："; }
            else if (Chapter == 7 && SubMode == 2) { lblA = "拉动拉力 (N)："; }
            else if (Chapter == 7) { lblA = "外力大小 (N)："; }
            else if (Chapter == 8 && SubMode == 2) { lblA = "小车质量 (kg)："; }
            else if (Chapter == 8) { lblA = "初速度 (m/s)："; }
            else if (Chapter == 9 && SubMode == 1) { lblA = "探头深度 (cm)："; }
            else if (Chapter == 9 && SubMode == 2) { lblA = "内腔气压 (kPa)："; }
            else if (Chapter == 9 && SubMode == 3) { lblA = "入水深度 (cm)："; }
            else if (Chapter == 9 && SubMode == 4) { lblA = "对照档位："; }
            else if (Chapter == 9 && SubMode == 0) { lblA = "附加按力 (N)："; }
            else if (Chapter == 10 && SubMode == 1) { lblA = "摩擦次数："; }
            else if (Chapter == 10) { lblA = "尺规指数 log10："; }
            _win.G8BParamALabel.Text = lblA + LabPresetsCatalog.Fmt1(ParamA);
        }
        if (_win.G8BParamBLabel != null)
        {
            string lblB = "参数 B：";
            if (Chapter == 6 && SubMode == 2) { lblB = ToggleB ? "杯壁残液 (mL)：" : "粘附气泡 (cm³)："; }
            else if (Chapter == 7 && SubMode == 2) { lblB = "摩擦因数 μ："; }
            else if (Chapter == 8 && SubMode == 2) { lblB = "初速度 (m/s)："; }
            else if (Chapter == 9 && SubMode == 0) { lblB = "斜面倾角 (°)："; }
            else if (Chapter == 8 && SubMode == 1) { lblB = "参考初速 (m/s)："; }
            else if (Chapter == 9 && (SubMode == 1 || SubMode == 3 || SubMode == 4)) { lblB = "液密度 (kg/m³)："; }
            else if (Chapter == 10 && SubMode == 1) { lblB = "棒屑距离 (cm)："; }
            _win.G8BParamBLabel.Text = lblB + (Chapter == 7 && SubMode == 2 ? LabPresetsCatalog.Fmt2(ParamB) : LabPresetsCatalog.Fmt1(ParamB));
        }
        if (_win.G8BTagBadge != null)
        {
            MisconceptionBookEntry be = Book.Find(ActiveTag);
            string stCn = be != null ? be.StateLabelCn() : "待诊断";
            _win.G8BTagBadge.Text = LessonQaCatalog.G8BTagShortCn(ActiveTag) + " · " + stCn;
        }
        _win.TelemetryReadout = "八下 " + CurrentLabTitle() + " | g = " + LabPresetsCatalog.Fmt1(Gravity) + " N/kg";
        _win.SyncUnifiedChrome();
        BindingEngine.Flush();
    }

    public void RefreshMisconceptionBookView(int filterMode)
    {
        _win.BookCountsSummary = Book.CountsSummaryText();
        _win.BookMathGapSummary = "涵盖八下第 6–10 章 18 项高频力学与微观迷思，点击卡片直达对应实验台反证。";
        if (_win.BookCourseEvidence != null)
        {
            _win.BookCourseEvidence.Text = "八下硬门禁进度：6.3(" + (Store.Reason[2] != "" ? "已解释" : "待完成")
                + ") · 7.3(" + (Store.Reason[6] != "" ? "已解释" : "待完成")
                + ") · 8.2(" + (Store.Reason[9] != "" ? "已解释" : "待完成")
                + ") · 9.4(" + (Store.Reason[14] != "" ? "已解释" : "待完成") + ")";
        }
        if (_win.BookListCanvas != null)
        {
            _win.BookListCanvas.SetEntries(Book.FilteredSortedEntries(filterMode));
        }
        BindingEngine.Flush();
    }

    public void NavigateToBookEntry(MisconceptionBookEntry entry)
    {
        if (entry == null) { return; }
        _win.SetSemesterSilent(1);
        OpenLab(entry.ChapterId, entry.SubMode);
        if (entry.TagId == "M_FORCE_FRIC_RESIST")
        {
            ToggleA = true;
            DispatchToggleACore();
        }
        else if (entry.TagId == "M_FORCE_FRIC_SPEED")
        {
            ToggleA = false;
            ParamA = 8.0f;
            DispatchCore("set_pull_n", ParamA, "");
        }
        else if (entry.TagId == "M_BUOY_STONE_BOAT")
        {
            ModeTag = 0;
            ToggleA = true;
            DispatchToggleACore();
        }
        else if (entry.TagId == "M_ATOM_ATTRACT_OPPOSITE")
        {
            ParamA = 10.0f;
            ParamB = 3.0f;
            DispatchCore("set_rod_dist_cm", ParamB, "");
        }
        else if (entry.TagId == "M_ATOM_FRIC_CREATE")
        {
            ParamA = 10.0f;
            ParamB = 12.0f;
            DispatchCore("set_rub_count", ParamA, "");
        }
        ActiveTag = entry.TagId;
        RefreshTutorUi();
        SyncCanvas();
    }

    public void OpenTransferModal()
    {
        TransferActive = true;
        _activeQuiz = SpringTransferCatalog.NextSpringTransferItem(ActiveTag, _lastQuizId);
        _lastQuizId = _activeQuiz.ItemId;
        if (_win.Tutor != null)
        {
            _win.Tutor.BindTransferItemToModal(_activeQuiz,
                "八下变式迁移验收 · " + LessonQaCatalog.G8BTagShortCn(ActiveTag),
                "请选择 A/B/C/D 提交验收：答对消解迷思，答错显示本项错因并记入四态错题本（可原地重试或换题）。");
        }
        else
        {
            _win.TransferModalTitle = "八下变式迁移验收 · " + LessonQaCatalog.G8BTagShortCn(ActiveTag);
            _win.TransferPromptText = _activeQuiz.Prompt;
            _win.TransferOptALabel = _activeQuiz.OptionA;
            _win.TransferOptBLabel = _activeQuiz.OptionB;
            _win.TransferOptCLabel = _activeQuiz.OptionC;
            _win.TransferOptDLabel = _activeQuiz.OptionD;
            _win.TransferFeedbackText = "选择一个选项提交验收：答对消解迷思，答错将提示关联数学前置并轮换变式题。";
        }
        if (_win.PanelTransferModal != null) { _win.PanelTransferModal.Visibility = Visibility.Visible; }
        BindingEngine.Flush();
    }

    public void RetryTransferChoice()
    {
        if (_win.Tutor != null) { _win.Tutor.SetTransferOptionsEnabled(true); }
        if (_win.BtnTransferRetry != null) { _win.BtnTransferRetry.Visibility = Visibility.Collapsed; }
        _win.TransferFeedbackText = "请重新选择正确选项（也可点击「换一道同源题」继续练习）。";
        BindingEngine.Flush();
    }

    public void SubmitTransferChoice(int idx)
    {
        if (!TransferActive || _activeQuiz == null) { return; }
        MisconceptionBookEntry e = Book.Find(_activeQuiz.TargetTag);
        if (idx == _activeQuiz.CorrectIndex)
        {
            if (e != null) { e.State = "RESOLVED"; }
            Store.SyncFromBook(Book);
            WrongVariantEntry selfW = _win.Study.FindWrongItem(_activeQuiz.ItemId);
            if (selfW != null) { selfW.State = 3; _win.Study.MarkDirty(); }
            string diagOk = _activeQuiz.DiagnosticFor(idx);
            _win.TransferFeedbackText = "✓ 通过验收！" + (diagOk != "" ? (diagOk + " ｜ ") : "") + _activeQuiz.Explanation;
            if (_win.G8BTutorMsg != null) { _win.G8BTutorMsg.Text = "恭喜攻克「" + LessonQaCatalog.G8BTagShortCn(_activeQuiz.TargetTag) + "」！已归档至八下迷思本。"; }
            if (_win.Tutor != null) { _win.Tutor.SetTransferOptionsEnabled(false); }
            if (_win.BtnTransferRetry != null) { _win.BtnTransferRetry.Visibility = Visibility.Collapsed; }
        }
        else
        {
            if (e != null)
            {
                if (e.State == "RESOLVED") { e.State = "RELAPSED"; e.RelapseCount = e.RelapseCount + 1; }
                else { e.State = "ACTIVE"; }
                e.TriggerCount = e.TriggerCount + 1;
            }
            Store.SyncFromBook(Book);
            string chKey = idx == 0 ? "A" : (idx == 1 ? "B" : (idx == 2 ? "C" : "D"));
            _win.Study.UpsertWrongItem(_activeQuiz.ItemId, _activeQuiz.PatternId, _activeQuiz.ConceptId,
                _activeQuiz.TargetTag, "1:" + Chapter + ":" + SubMode, chKey, 0, true);
            string diagErr = _activeQuiz.DiagnosticFor(idx);
            // UX-03: do NOT spoil full explanation on wrong choice; allow in-place retry & rotation
            _win.TransferFeedbackText = "× 未通过（已记入错题本「待补学」）！"
                + (diagErr != "" ? ("\n【本题错因】" + diagErr) : "")
                + "\n【提示】" + _activeQuiz.MathProbeCue + "（可点击「原地再试」或「换一道同源题」）";
            if (_win.G8BTutorMsg != null) { _win.G8BTutorMsg.Text = "这题踩坑了，记住提示：" + _activeQuiz.MathProbeCue + "，回实验台再验证一次！"; }
            if (_win.BtnTransferRetry != null) { _win.BtnTransferRetry.Visibility = Visibility.Visible; }
        }
        SyncCanvas();
        BindingEngine.Flush();
    }

    public void CloseTransferModal()
    {
        TransferActive = false;
        if (_win.PanelTransferModal != null) { _win.PanelTransferModal.Visibility = Visibility.Collapsed; }
        BindingEngine.Flush();
    }
}
