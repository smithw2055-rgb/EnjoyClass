// @aero-asset guid=a9f23c84-51a0-4821-b71d-7e9f1b4c8011
module EnjoyClass.Studio;

import Aero.UI;
import Aero.Physics.Kit;
import RealScript.Math;

// Unified controller for Grade-8 Spring (2025 SuKe Ch6-Ch10):
// - Course map (Ch6-10 mastery)
// - 21-section synchronized lesson reader with 4 mandatory evidence gates (6.3, 7.3, 8.2, 9.4)
// - 9-item Capstone & interdisciplinary practice view (INTRO-B, CAP-06..10, PRJ-06/08/09)
// - 3-column workbench driving SpringLabCanvas + lab11..15.amob MotionView + g=10/9.8 switch
// - 18-tag Misconception Book integration & dual-gate transfer modal routing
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
    public bool ShowPitfalls { get; set; } = false;
    public bool ReverseErrorMode { get; set; } = false;

    public string ActiveTag { get; private set; } = "M_PROP_MASS_INVARIANT";
    public bool TransferActive { get; private set; } = false;
    private TransferQuizItem _activeQuiz;
    private string _lastQuizId = "";
    private bool _predLocked = false;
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
        if (_win.BtnG8BNavHome != null) { _win.BtnG8BNavHome.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(11); }; }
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
        if (_win.G8BChTab0 != null) { _win.G8BChTab0.Click += (object s, RoutedEventArgs e) => { OpenLesson(0); }; }
        if (_win.G8BChTab1 != null) { _win.G8BChTab1.Click += (object s, RoutedEventArgs e) => { OpenLesson(4); }; }
        if (_win.G8BChTab2 != null) { _win.G8BChTab2.Click += (object s, RoutedEventArgs e) => { OpenLesson(8); }; }
        if (_win.G8BChTab3 != null) { _win.G8BChTab3.Click += (object s, RoutedEventArgs e) => { OpenLesson(11); }; }
        if (_win.G8BChTab4 != null) { _win.G8BChTab4.Click += (object s, RoutedEventArgs e) => { OpenLesson(16); }; }
        if (_win.G8BSecTab0 != null) { _win.G8BSecTab0.Click += (object s, RoutedEventArgs e) => { OpenLesson(Store.ChapterStart + 0); }; }
        if (_win.G8BSecTab1 != null) { _win.G8BSecTab1.Click += (object s, RoutedEventArgs e) => { OpenLesson(Store.ChapterStart + 1); }; }
        if (_win.G8BSecTab2 != null) { _win.G8BSecTab2.Click += (object s, RoutedEventArgs e) => { OpenLesson(Store.ChapterStart + 2); }; }
        if (_win.G8BSecTab3 != null) { _win.G8BSecTab3.Click += (object s, RoutedEventArgs e) => { OpenLesson(Store.ChapterStart + 3); }; }
        if (_win.G8BSecTab4 != null) { _win.G8BSecTab4.Click += (object s, RoutedEventArgs e) => { OpenLesson(Store.ChapterStart + 4); }; }
        if (_win.G8BCase0 != null) { _win.G8BCase0.Click += (object s, RoutedEventArgs e) => { Observe(0); }; }
        if (_win.G8BCase1 != null) { _win.G8BCase1.Click += (object s, RoutedEventArgs e) => { Observe(1); }; }
        if (_win.G8BCase2 != null) { _win.G8BCase2.Click += (object s, RoutedEventArgs e) => { Observe(2); }; }
        if (_win.G8BChoice0 != null) { _win.G8BChoice0.Click += (object s, RoutedEventArgs e) => { AnswerLesson(0); }; }
        if (_win.G8BChoice1 != null) { _win.G8BChoice1.Click += (object s, RoutedEventArgs e) => { AnswerLesson(1); }; }
        if (_win.G8BChoice2 != null) { _win.G8BChoice2.Click += (object s, RoutedEventArgs e) => { AnswerLesson(2); }; }
        if (_win.BtnG8BLessonLab != null) { _win.BtnG8BLessonLab.Click += (object s, RoutedEventArgs e) => { OpenLabForLesson(Store.Section); }; }
        if (_win.BtnG8BLessonCap != null) { _win.BtnG8BLessonCap.Click += (object s, RoutedEventArgs e) => { OpenCapstone(LessonQaCatalog.SpringCapstoneForSection(Store.Section)); }; }
        if (_win.BtnG8BLessonBook != null) { _win.BtnG8BLessonBook.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(9); }; }
        if (_win.BtnG8BQa0 != null) { _win.BtnG8BQa0.Click += (object s, RoutedEventArgs e) => { AnswerLessonQaChip(0); }; }
        if (_win.BtnG8BQa1 != null) { _win.BtnG8BQa1.Click += (object s, RoutedEventArgs e) => { AnswerLessonQaChip(1); }; }
        if (_win.BtnG8BQa2 != null) { _win.BtnG8BQa2.Click += (object s, RoutedEventArgs e) => { AnswerLessonQaChip(2); }; }
        if (_win.BtnG8BPitfalls != null) { _win.BtnG8BPitfalls.Click += (object s, RoutedEventArgs e) => { ShowPitfalls = !ShowPitfalls; RefreshPitfalls(); }; }
        if (_win.BtnG8BSolution != null) { _win.BtnG8BSolution.Click += (object s, RoutedEventArgs e) => { ShowSolution = !ShowSolution; RefreshSolution(); }; }
        if (_win.BtnG8BAdvance != null) { _win.BtnG8BAdvance.Click += (object s, RoutedEventArgs e) => { AdvanceLesson(); }; }
        if (_win.BtnG8BReason != null) { _win.BtnG8BReason.Click += (object s, RoutedEventArgs e) => { SaveReason(); }; }
        if (_win.BtnG8BRetry != null) { _win.BtnG8BRetry.Click += (object s, RoutedEventArgs e) => { Store.ResetSection(Store.Section); OpenLesson(Store.Section); }; }
        if (_win.BtnG8BBackTree != null) { _win.BtnG8BBackTree.Click += (object s, RoutedEventArgs e) => { OpenMap(); }; }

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
        if (_win.BtnG8BCapBack != null) { _win.BtnG8BCapBack.Click += (object s, RoutedEventArgs e) => { OpenLesson(Store.Section); }; }

        // Workbench controls
        if (_win.BtnG8BSubPrev != null) { _win.BtnG8BSubPrev.Click += (object s, RoutedEventArgs e) => { CycleSubMode(-1); }; }
        if (_win.BtnG8BSubNext != null) { _win.BtnG8BSubNext.Click += (object s, RoutedEventArgs e) => { CycleSubMode(1); }; }
        if (_win.BtnG8BBackLesson != null) { _win.BtnG8BBackLesson.Click += (object s, RoutedEventArgs e) => { OpenLesson(LessonSectionForLab(Chapter, SubMode)); }; }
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
            DispatchToggleAToCore();
            RecordGateEvidenceIfApplicable();
            SyncCanvas();
        }; }
        if (_win.BtnG8BToggleB != null) { _win.BtnG8BToggleB.Click += (object s, RoutedEventArgs e) => {
            ToggleB = !ToggleB;
            DispatchToggleBToCore();
            SyncCanvas();
        }; }
        if (_win.BtnG8BModeCycle != null) { _win.BtnG8BModeCycle.Click += (object s, RoutedEventArgs e) => {
            ModeTag = (ModeTag + 1) % 4;
            DispatchModeCycleToCore();
            RecordGateEvidenceIfApplicable();
            SyncCanvas();
        }; }
        if (_win.BtnG8BRecordEvidence != null) { _win.BtnG8BRecordEvidence.Click += (object s, RoutedEventArgs e) => {
            RecordManualEvidence();
        }; }
        if (_win.BtnG8BPredA != null) { _win.BtnG8BPredA.Click += (object s, RoutedEventArgs e) => { LockPrediction(1); }; }
        if (_win.BtnG8BPredB != null) { _win.BtnG8BPredB.Click += (object s, RoutedEventArgs e) => { LockPrediction(2); }; }
        if (_win.BtnG8BChip0 != null) { _win.BtnG8BChip0.Click += (object s, RoutedEventArgs e) => { HandleWorkbenchChip(0); }; }
        if (_win.BtnG8BChip1 != null) { _win.BtnG8BChip1.Click += (object s, RoutedEventArgs e) => { HandleWorkbenchChip(1); }; }
        if (_win.BtnG8BChip2 != null) { _win.BtnG8BChip2.Click += (object s, RoutedEventArgs e) => { HandleWorkbenchChip(2); }; }
        if (_win.BtnG8BReverseError != null) { _win.BtnG8BReverseError.Click += (object s, RoutedEventArgs e) => { ToggleReverseError(); }; }
        if (_win.BtnG8BSendInput != null) { _win.BtnG8BSendInput.Click += (object s, RoutedEventArgs e) => { HandleWorkbenchFreeInput(); }; }
        if (_win.BtnG8BTransfer != null) { _win.BtnG8BTransfer.Click += (object s, RoutedEventArgs e) => { OpenTransferModal(); }; }

        if (_win.G8BCanvas != null)
        {
            _win.G8BCanvas.OnParamADragged = (float newA) => {
                ParamA = newA;
                DispatchParamAToCore();
                RecordGateEvidenceIfApplicable();
                SyncCanvas();
            };
        }
    }

    public int LessonSectionForLab(int chapter, int subMode)
    {
        if (chapter == 6) { return subMode < 4 ? subMode : 0; }
        if (chapter == 7) { return 4 + (subMode < 4 ? subMode : 0); }
        if (chapter == 8) { return 8 + (subMode < 3 ? subMode : 0); }
        if (chapter == 9) { return 11 + (subMode < 5 ? subMode : 0); }
        return 16 + (subMode < 5 ? subMode : 0);
    }

    public void LaunchCapstoneLab(int capIdx)
    {
        if (capIdx == 0) { OpenLab(6, 0); return; }
        if (capIdx == 1) { OpenLab(6, 2); return; }
        if (capIdx == 2) { OpenLab(7, 2); return; }
        if (capIdx == 3) { OpenLab(8, 1); return; }
        if (capIdx == 4) { OpenLab(9, 4); return; }
        if (capIdx == 5) { OpenLab(10, 1); return; }
        if (capIdx == 6) { OpenLab(9, 4); ToggleB = false; ModeTag = 2; SyncCanvas(); return; }
        if (capIdx == 7) { OpenLab(8, 2); ToggleA = true; SyncCanvas(); return; }
        OpenLab(9, 4);
    }

    public void OpenMap()
    {
        _win.HideAllPanels();
        if (_win.PanelG8BMap != null) { _win.PanelG8BMap.Visibility = Visibility.Visible; }
        _win.TelemetryReadout = "苏科版八下 · 物理知识树";
        int total = Store.PassedCount();
        if (_win.G8BOverallMastery != null) { _win.G8BOverallMastery.Text = "累计通过：" + total + " / 21 节"; }
        if (_win.G8BCourseCount != null) { _win.G8BCourseCount.Text = "累计通过：" + total + " / 21 节"; }
        if (_win.G8BMapStat6 != null) { _win.G8BMapStat6.Text = "已通过 " + Store.ChapterPassedCount(6) + " / 4 节"; }
        if (_win.G8BMapStat7 != null) { _win.G8BMapStat7.Text = "已通过 " + Store.ChapterPassedCount(7) + " / 4 节"; }
        if (_win.G8BMapStat8 != null) { _win.G8BMapStat8.Text = "已通过 " + Store.ChapterPassedCount(8) + " / 3 节"; }
        if (_win.G8BMapStat9 != null) { _win.G8BMapStat9.Text = "已通过 " + Store.ChapterPassedCount(9) + " / 5 节"; }
        if (_win.G8BMapStat10 != null) { _win.G8BMapStat10.Text = "已通过 " + Store.ChapterPassedCount(10) + " / 5 节"; }
        if (_win.TreeCanvasG8B != null)
        {
            _win.TreeCanvasG8B.SyncG8B(Store);
        }
        BindingEngine.Flush();
    }

    public void OpenLesson(int index)
    {
        if (index < 0 || index >= 21) { return; }
        Store.Section = index;
        Store.ChapterStart = Store.ChapterStartFor(index);
        Store.CurrentLesson = SpringLesson.At(index);
        _win.HideAllPanels();
        if (_win.PanelG8BLessons != null) { _win.PanelG8BLessons.Visibility = Visibility.Visible; }
        _win.TelemetryReadout = "八下 · 同步课程 | " + Store.CurrentLesson.Title;

        if (_win.G8BStudyProgress != null) { _win.G8BStudyProgress.Text = "累计通过 " + Store.PassedCount() + " / 21 节"; }
        _win.G8BSecLabel0 = Store.SectionDisplayTitle(0);
        _win.G8BSecLabel1 = Store.SectionDisplayTitle(1);
        _win.G8BSecLabel2 = Store.SectionDisplayTitle(2);
        string s3 = Store.SectionDisplayTitle(3);
        _win.G8BSecLabel3 = s3;
        if (_win.G8BSecTab3 != null) { _win.G8BSecTab3.Visibility = s3 == "" ? Visibility.Collapsed : Visibility.Visible; }
        string s4 = Store.SectionDisplayTitle(4);
        _win.G8BSecLabel4 = s4;
        if (_win.G8BSecTab4 != null) { _win.G8BSecTab4.Visibility = s4 == "" ? Visibility.Collapsed : Visibility.Visible; }
        if (_win.G8BStudyTitle != null) { _win.G8BStudyTitle.Text = Store.CurrentLesson.Title; }
        if (_win.G8BStudyGoal != null) { _win.G8BStudyGoal.Text = Store.CurrentLesson.Goal; }
        if (_win.G8BStudyLink != null) { _win.G8BStudyLink.Text = SpringLesson.KnowledgeLinkText(index); }
        if (_win.G8BStudyPractice != null) { _win.G8BStudyPractice.Text = Store.CurrentLesson.Practice[0]; }
        ShowSolution = false;
        ShowPitfalls = false;
        RefreshSolution();
        RefreshPitfalls();
        string[] qaChips = LessonQaCatalog.SpringQaChips(index);
        _win.G8BQaChip0Label = qaChips.Length > 0 ? qaChips[0] : "核心原理";
        _win.G8BQaChip1Label = qaChips.Length > 1 ? qaChips[1] : "易错辨析";
        _win.G8BQaChip2Label = qaChips.Length > 2 ? qaChips[2] : "实验操作";
        if (_win.G8BQaAnswerText != null)
        {
            _win.G8BQaAnswerText.Text = "点击上方高频疑问快速答疑：\n" + LessonQaCatalog.SpringLessonQa(index);
        }
        Observe(Store.LastCase[index]);
        RefreshCheck();
    }

    private void RefreshSolution()
    {
        if (_win.G8BStudySolution != null)
        {
            if (ShowSolution)
            {
                string qa = LessonQaCatalog.SpringLessonQa(Store.Section);
                _win.G8BStudySolution.Text = "【参考思路】" + Store.CurrentLesson.Practice[1]
                    + "\n【易错提醒】" + Store.CurrentLesson.Practice[2]
                    + (qa != "" ? ("\n【疑难答疑】\n" + qa) : "");
            }
            else
            {
                _win.G8BStudySolution.Text = "";
            }
        }
        _win.G8BSolutionLabel = ShowSolution ? "收起思路与答疑" : "参考思路与答疑";
        BindingEngine.Flush();
    }

    private void RefreshPitfalls()
    {
        if (_win.G8BPitfallsText != null)
        {
            _win.G8BPitfallsText.Text = ShowPitfalls ? LessonQaCatalog.SpringPitfalls(Store.Section) : "";
            _win.G8BPitfallsText.Visibility = ShowPitfalls ? Visibility.Visible : Visibility.Collapsed;
        }
        _win.G8BPitfallsLabel = ShowPitfalls ? "收起易错避坑" : "易错避坑清单";
        BindingEngine.Flush();
    }

    private void AnswerLessonQaChip(int idx)
    {
        int sec = Store.Section;
        string[] chips = LessonQaCatalog.SpringQaChips(sec);
        string qTitle = (idx >= 0 && idx < chips.Length) ? chips[idx] : "本节答疑";
        string ans = LessonQaCatalog.SpringQaChipAnswer(sec, idx);
        string cue = Store.CurrentLesson != null ? Store.CurrentLesson.Practice[2] : "";
        if (_win.G8BQaAnswerText != null)
        {
            _win.G8BQaAnswerText.Text = "【问】" + qTitle + "\n\n" + ans
                + (cue != "" ? ("\n\n【探究线索】" + cue) : "");
        }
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
        _win.G8BCaseLabel0 = (which == 0 ? "> " : "") + l.Cases[0];
        _win.G8BCaseLabel1 = (which == 1 ? "> " : "") + l.Cases[2];
        _win.G8BCaseLabel2 = (which == 2 ? "> " : "") + l.Cases[4];
        if (_win.G8BStudyEvidence != null) { _win.G8BStudyEvidence.Text = l.Cases[which * 2] + "   ·   " + l.Cases[which * 2 + 1]; }
        if (_win.G8BStudyRule != null) { _win.G8BStudyRule.Text = Store.Observed[sec] == 7 ? l.Rule : "请继续观察其余条件，归纳共性与差异。"; }
        if (_win.G8BDiagram != null) { _win.G8BDiagram.ShowCase(sec, which); }
        RefreshCheck();
    }

    private void RefreshCheck()
    {
        int sec = Store.Section;
        int phase = Store.Phase[sec];
        SpringLesson l = Store.CurrentLesson;
        string[] q = phase < 2 ? l.Check : l.Transfer;
        if (_win.G8BStudyPhase != null) { _win.G8BStudyPhase.Text = phase < 2 ? "01    证据判断" : "02    迁移应用"; }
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
        if (showReason && _win.G8BReasonInput != null) { _win.G8BReasonInput.Text = Store.Reason[sec]; }
        _win.G8BAdvanceLabel = phase == 3 ? (sec == 20 ? "本节已通过（返回知识树）" : "本节已通过（进入下一节）") : (phase == 1 ? "进入迁移应用" : "完成观察并作答");
        if (_win.BtnG8BAdvance != null)
        {
            _win.BtnG8BAdvance.IsEnabled = (phase == 1 || phase == 3);
        }
        BindingEngine.Flush();
    }

    private void AnswerLesson(int choice)
    {
        int sec = Store.Section;
        int phase = Store.Phase[sec];
        SpringLesson l = Store.CurrentLesson;
        string[] q = phase < 2 ? l.Check : l.Transfer;
        int ans = StudyStateStore.ParseBoundedInt(q[4], 2, 0);
        if (choice == ans)
        {
            if (phase == 0) { Store.Phase[sec] = 1; }
            else if (phase == 2) { Store.Phase[sec] = 3; }
            Store.MarkDirty();
            if (_win.G8BStudyFeedback != null) { _win.G8BStudyFeedback.Text = "回答正确！" + q[5]; }
        }
        else
        {
            Store.Misses[sec] = Store.Misses[sec] + 1;
            Store.MarkDirty();
            if (_win.G8BStudyFeedback != null) { _win.G8BStudyFeedback.Text = "再想一想：" + LessonQaCatalog.SpringWrongHint(sec, phase, choice, q[5]); }
        }
        RefreshCheck();
    }

    private void SaveReason()
    {
        if (!Store.RequiresEvidence() || !Store.HasLessonEvidence()) { return; }
        string txt = _win.G8BReasonInput != null ? _win.G8BReasonInput.Text : "";
        if (txt == null || txt.Trim().Length == 0) { return; }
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
            if (Store.Observed[sec] != 7) { return; }
            if (Store.RequiresEvidence() && (!Store.HasLessonEvidence() || !Store.HasLessonExplanation()))
            {
                if (_win.G8BStudyFeedback != null) { _win.G8BStudyFeedback.Text = "硬门禁未解锁：请先完成实验取证并写一句解释。"; }
                return;
            }
            Store.Phase[sec] = 2;
            Store.MarkDirty();
            RefreshCheck();
        }
        else if (phase == 3)
        {
            if (sec < 20) { OpenLesson(sec + 1); }
            else { OpenMap(); }
        }
    }

    public void OpenCapstone(int index)
    {
        if (index < 0 || index >= 9) { return; }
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
        if (_win.G8BCapStatus != null) { _win.G8BCapStatus.Text = Store.CapstoneEvidence[index] == "" ? "未记录" : "已记录；可查看参考自评。"; }
        BindingEngine.Flush();
    }

    private void SaveCapstone()
    {
        string txt = _win.G8BCapInput != null ? _win.G8BCapInput.Text : "";
        if (txt == null || txt.Trim().Length == 0) { return; }
        Store.CapstoneEvidence[_capIdx] = txt.Length > 800 ? txt.Substring(0, 800) : txt;
        Store.MarkDirty();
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
        Chapter = chapter;
        SubMode = subMode;
        ToggleA = false;
        ToggleB = false;
        ModeTag = 0;
        _predLocked = false;
        ReverseErrorMode = false;
        if (chapter == 6) { ParamA = 1.8f; ParamB = 0.0f; }
        else if (chapter == 7) { ParamA = subMode == 1 ? 30.0f : 4.0f; ParamB = 0.25f; }
        else if (chapter == 8) { ParamA = subMode == 1 ? 4.0f : 2.0f; ParamB = 4.0f; }
        else if (chapter == 9) { ParamA = subMode == 1 ? 20.0f : (subMode == 2 ? 60.0f : 5.0f); ParamB = 1000.0f; }
        else { ParamA = subMode == 1 ? 10.0f : -5.0f; ParamB = 3.0f; }

        if (_win.Tutor != null && _win.Tutor.CoreClient != null)
        {
            _win.Tutor.CoreClient.SwitchLab(CurrentLabId());
        }
        _win.HideAllPanels();
        if (_win.PanelG8BWorkbench != null) { _win.PanelG8BWorkbench.Visibility = Visibility.Visible; }
        if (_win.G8BInstrumentView != null) { _win.G8BInstrumentView.Source = "lab" + (chapter + 5) + ".amob"; }
        if (_win.G8BTutorMsg != null) { _win.G8BTutorMsg.Text = "先在上方锁存你的猜想，再操作左侧器材或直接拖动画布验证证据！"; }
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
        if (Chapter == 6 && SubMode == 0) { ParamA = Math.Clampf(ParamA + dir * 0.5f, 0.0f, 5.0f); }
        else if (Chapter == 6 && SubMode == 2) { ParamA = Math.Clampf(ParamA + dir * 0.5f, 0.0f, 5.0f); }
        else if (Chapter == 7 && SubMode == 1) { ParamA = Math.Clampf(ParamA + dir * 5.0f, 0.0f, 45.0f); }
        else if (Chapter == 7) { ParamA = Math.Clampf(ParamA + dir * 1.0f, 0.0f, 15.0f); }
        else if (Chapter == 8 && SubMode == 2) { ParamA = Math.Clampf(ParamA + dir * 0.5f, 0.5f, 5.0f); }
        else if (Chapter == 8) { ParamA = Math.Clampf(ParamA + dir * 1.0f, 1.0f, 10.0f); }
        else if (Chapter == 9 && SubMode == 1) { ParamA = Math.Clampf(ParamA + dir * 5.0f, 0.0f, 50.0f); }
        else if (Chapter == 9 && SubMode == 2) { ParamA = Math.Clampf(ParamA + dir * 10.0f, 20.0f, 101.3f); }
        else if (Chapter == 9 && SubMode == 3) { ParamA = Math.Clampf(ParamA + dir * 5.0f, 0.0f, 30.0f); }
        else if (Chapter == 10 && SubMode == 1) { ParamA = Math.Clampf(ParamA + dir * 2.0f, 0.0f, 20.0f); }
        else if (Chapter == 10) { ParamA = Math.Clampf(ParamA + dir * 2.0f, -15.0f, 26.0f); }
        DispatchParamAToCore();
        RecordGateEvidenceIfApplicable();
        SyncCanvas();
    }

    private void StepParamB(float dir)
    {
        if (Chapter == 6 && SubMode == 2) { ParamB = Math.Clampf(ParamB + dir * 0.5f, 0.0f, 5.0f); }
        else if (Chapter == 7 && SubMode == 2) { ParamB = Math.Clampf(ParamB + dir * 0.05f, 0.0f, 0.8f); }
        else if (Chapter == 8 && SubMode == 2) { ParamB = Math.Clampf(ParamB + dir * 1.0f, 2.0f, 10.0f); }
        else if (Chapter == 9 && (SubMode == 1 || SubMode == 3)) { ParamB = Math.Clampf(ParamB + dir * 100.0f, 800.0f, 1400.0f); }
        else if (Chapter == 9 && SubMode == 0) { ParamB = Math.Clampf(ParamB + dir * 5.0f, 0.0f, 45.0f); }
        else if (Chapter == 10 && SubMode == 1) { ParamB = Math.Clampf(ParamB + dir * 1.0f, 1.0f, 20.0f); }
        DispatchParamBToCore();
        SyncCanvas();
    }

    private void DispatchParamAToCore()
    {
        if (Chapter == 6 && SubMode == 0) { DispatchCore("set_rider_g", ParamA, ""); }
        else if (Chapter == 6 && SubMode == 2) { DispatchCore("set_water_film_g", ParamA, ""); }
        else if (Chapter == 7 && SubMode == 0) { DispatchCore("set_spring_pull_n", ParamA, ""); }
        else if (Chapter == 7 && SubMode == 1) { DispatchCore("set_slope_deg", ParamA, ""); }
        else if (Chapter == 7 && SubMode == 2) { DispatchCore("set_pull_n", ParamA, ""); }
        else if (Chapter == 8 && SubMode == 1) { DispatchCore("set_v0_ms", ParamA, ""); }
        else if (Chapter == 8 && SubMode == 2) { DispatchCore("set_mass_kg", ParamA, ""); }
        else if (Chapter == 9 && SubMode == 0) { DispatchCore("set_hand_force_n", ParamA, ""); }
        else if (Chapter == 9 && SubMode == 1) { DispatchCore("set_depth_cm", ParamA, ""); }
        else if (Chapter == 9 && SubMode == 2) { DispatchCore("set_p_in_kpa", ParamA, ""); }
        else if (Chapter == 9 && SubMode == 3) { DispatchCore("set_winch_depth_cm", ParamA, ""); }
        else if (Chapter == 10 && SubMode == 1) { DispatchCore("set_rub_count", ParamA, ""); }
        else if (Chapter == 10) { DispatchCore("set_log_scale", ParamA, ""); }
    }

    private void DispatchParamBToCore()
    {
        if (Chapter == 6 && SubMode == 2) { DispatchCore("set_bubble_vol_cm3", ParamB, ""); }
        else if (Chapter == 7 && SubMode == 2) { DispatchCore("set_mu", ParamB, ""); }
        else if (Chapter == 8 && SubMode == 2) { DispatchCore("set_v0_ms", ParamB, ""); }
        else if (Chapter == 9 && SubMode == 0) { DispatchCore("set_slope_deg", ParamB, ""); }
        else if (Chapter == 9 && (SubMode == 1 || SubMode == 3)) { DispatchCore("set_liquid_density", ParamB, ""); }
        else if (Chapter == 10 && SubMode == 1) { DispatchCore("set_rod_dist_cm", ParamB, ""); }
    }

    private void DispatchToggleAToCore()
    {
        if (Chapter == 6 && SubMode == 0) { DispatchCore("set_planet", ToggleA ? 1.0f : 0.0f, ToggleA ? "moon" : "earth"); }
        else if (Chapter == 6 && SubMode == 2) { DispatchCore("set_measure_order", ToggleA ? 1.0f : 0.0f, ToggleA ? "dip_first" : "standard"); }
        else if (Chapter == 7 && SubMode == 2) { DispatchCore("set_walk_push", ToggleA ? 1.0f : 0.0f, ToggleA ? "true" : "false"); }
        else if (Chapter == 8 && SubMode == 0) { DispatchCore("set_table_present", ToggleA ? 0.0f : 1.0f, ToggleA ? "false" : "true"); }
        else if (Chapter == 9 && SubMode == 2) { DispatchCore("set_cup_sealed", ToggleA ? 1.0f : 0.0f, ToggleA ? "true" : "false"); }
        else if (Chapter == 9 && SubMode == 4) { DispatchCore("set_stone_dropped", ToggleA ? 1.0f : 0.0f, ToggleA ? "true" : "false"); }
        else if (Chapter == 10 && SubMode == 0) { DispatchCore("set_airflow", ToggleA ? 0.0f : 1.0f, ToggleA ? "false" : "true"); }
        else if (Chapter == 10 && SubMode == 1) { DispatchCore("set_rub_pair", ToggleA ? 1.0f : 0.0f, ToggleA ? "rubber_fur" : "glass_silk"); }
    }

    private void DispatchToggleBToCore()
    {
        if (Chapter == 6 && SubMode == 0) { DispatchCore("set_state_form", ToggleB ? 1.0f : 0.0f, ToggleB ? "clay_boat" : "solid"); }
        else if (Chapter == 8 && SubMode == 0) { DispatchCore("set_same_body", ToggleB ? 0.0f : 1.0f, ToggleB ? "false" : "true"); }
    }

    private void DispatchModeCycleToCore()
    {
        if (Chapter == 6 && SubMode == 1)
        {
            float denom = ModeTag == 0 ? 1.0f : (ModeTag == 1 ? 2.0f : (ModeTag == 2 ? 4.0f : 8.0f));
            DispatchCore("set_cut_denom", denom, "");
        }
        else if (Chapter == 6 && SubMode == 3)
        {
            string attr = ModeTag == 0 ? "conductivity" : (ModeTag == 1 ? "elasticity" : (ModeTag == 2 ? "hardness" : "magnetism"));
            DispatchCore("set_attribute", (float)ModeTag, attr);
        }
        else if (Chapter == 7 && SubMode == 1)
        {
            ParamA = ModeTag == 0 ? 0.0f : (ModeTag == 1 ? 30.0f : (ModeTag == 2 ? 45.0f : 15.0f));
            DispatchCore("set_slope_deg", ParamA, "");
        }
        else if (Chapter == 7 && SubMode == 2)
        {
            ParamA = ModeTag == 0 ? 3.0f : (ModeTag == 1 ? 5.0f : (ModeTag == 2 ? 8.0f : 12.0f));
            DispatchCore("set_pull_n", ParamA, "");
        }
        else if (Chapter == 8 && SubMode == 1)
        {
            float mu = ModeTag == 0 ? 0.4f : (ModeTag == 1 ? 0.1f : (ModeTag == 2 ? 0.02f : 0.0f));
            DispatchCore("set_mu", mu, "");
        }
        else if (Chapter == 9 && SubMode == 0)
        {
            string pm = ModeTag == 0 ? "horizontal" : (ModeTag == 1 ? "inclined" : (ModeTag == 2 ? "pressed_down" : "wall_press"));
            DispatchCore("set_placement_mode", (float)ModeTag, pm);
        }
        else if (Chapter == 9 && SubMode == 1)
        {
            string vs = ModeTag % 3 == 0 ? "wide_top" : (ModeTag % 3 == 1 ? "cylinder" : "narrow_tube");
            DispatchCore("set_vessel_shape", (float)ModeTag, vs);
        }
        else if (Chapter == 9 && SubMode == 2)
        {
            ParamA = ModeTag == 0 ? 101.3f : (ModeTag == 1 ? 60.0f : (ModeTag == 2 ? 30.0f : 80.0f));
            DispatchCore("set_p_in_kpa", ParamA, "");
        }
        else if (Chapter == 9 && SubMode == 3)
        {
            ParamA = ModeTag == 0 ? 0.0f : (ModeTag == 1 ? 5.0f : (ModeTag == 2 ? 10.0f : 25.0f));
            DispatchCore("set_winch_depth_cm", ParamA, "");
        }
        else if (Chapter == 10 && SubMode == 0)
        {
            ParamA = ModeTag == 0 ? -5.0f : (ModeTag == 1 ? -7.0f : (ModeTag == 2 ? -10.0f : -15.0f));
            DispatchCore("set_log_scale", ParamA, "");
        }
        else if (Chapter == 10 && SubMode == 1)
        {
            ParamA = Math.Clampf(ParamA + 5.0f, 0.0f, 20.0f);
            DispatchCore("set_rub_count", ParamA, "");
        }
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
        int sec = (Chapter == 6 && SubMode == 2) ? 2 : ((Chapter == 7 && SubMode == 2) ? 6 : ((Chapter == 8 && SubMode == 1) ? 9 : ((Chapter == 9 && SubMode == 3) ? 14 : -1)));
        if (sec >= 0) { Store.Predictions[sec] = opt; Store.MarkDirty(); }
        Book.UpdateStatus(ActiveTag, opt == 1 ? "ACTIVE" : "VERIFYING", opt == 1 ? 1 : 0, 0);
        string[] spec = LessonQaCatalog.G8BPredictionSpec(ActiveTag);
        if (_win.G8BTutorMsg != null)
        {
            _win.G8BTutorMsg.Text = opt == 1
                ? (spec.Length > 3 ? spec[3] : "预测已锁定！请操作实验台反证猜想。")
                : (spec.Length > 4 ? spec[4] : "直觉很准！动手验证后即可进行迁移验收。");
        }
        SyncCanvas();
    }

    private void HandleWorkbenchChip(int idx)
    {
        string[] chips = LessonQaCatalog.G8BQuickChips(ActiveTag);
        string text = (idx >= 0 && idx < chips.Length) ? chips[idx] : "";
        RecordGateEvidenceIfApplicable();
        if (_win.G8BTutorMsg != null)
        {
            string reply = LessonQaCatalog.G8BFreeTextReply(ActiveTag, text);
            _win.G8BTutorMsg.Text = "【你选了：" + text + "】\n" + reply;
        }
        BindingEngine.Flush();
    }

    private void ToggleReverseError()
    {
        ReverseErrorMode = !ReverseErrorMode;
        if (_win.G8BTutorMsg != null)
        {
            _win.G8BTutorMsg.Text = ReverseErrorMode
                ? LessonQaCatalog.G8BReverseErrorPrompt(ActiveTag)
                : "已退出 AI 扮错挑战，可继续自由操作实验台或打开迁移验收。";
        }
        BindingEngine.Flush();
    }

    private void HandleWorkbenchFreeInput()
    {
        string txt = _win.G8BStudentInput != null ? _win.G8BStudentInput.Text : "";
        string reply = LessonQaCatalog.G8BFreeTextReply(ActiveTag, txt);
        if (_win.G8BTutorMsg != null) { _win.G8BTutorMsg.Text = reply; }
        if (_win.G8BStudentInput != null) { _win.G8BStudentInput.Text = ""; }
        RecordGateEvidenceIfApplicable();
        BindingEngine.Flush();
    }

    private void RecordGateEvidenceIfApplicable()
    {
        MisconceptionBookEntry e = Book.Find(ActiveTag);
        if (e != null && e.State == "ACTIVE") { e.State = "VERIFYING"; }
    }

    private void RecordManualEvidence()
    {
        int sec = (Chapter == 6 && SubMode == 2) ? 2 : ((Chapter == 7 && SubMode == 2) ? 6 : ((Chapter == 8 && SubMode == 1) ? 9 : ((Chapter == 9 && SubMode == 3) ? 14 : -1)));
        if (sec < 0)
        {
            if (_win.G8BTutorMsg != null) { _win.G8BTutorMsg.Text = "已记录当前读数 (g=" + LabPresetsCatalog.Fmt1(Gravity) + " N/kg)。本节无额外硬门禁，可直接点「迁移验收」。"; }
            BindingEngine.Flush();
            return;
        }
        if (Store.Predictions[sec] == 0) { Store.Predictions[sec] = 1; }
        string tag = "A=" + LabPresetsCatalog.Fmt1(ParamA) + ",B=" + LabPresetsCatalog.Fmt1(ParamB) + ",T=" + (ToggleA ? "1" : "0") + ",M=" + ModeTag;
        if (Store.RecordA[sec] == "") { Store.RecordA[sec] = tag; }
        else { Store.RecordB[sec] = tag; }
        Store.MarkDirty();
        RecordGateEvidenceIfApplicable();
        if (_win.G8BTutorMsg != null)
        {
            _win.G8BTutorMsg.Text = Store.RecordB[sec] != ""
                ? "两组硬门禁证据已记录！点上方「返回本节」填写一句解释即可解锁迁移题。"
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
        ActiveTag = CurrentTagForLab();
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
            _win.G8BCanvas.InvalidateDraw();
        }
        _win.G8BToggleGLabel = "g = " + LabPresetsCatalog.Fmt1(Gravity) + " N/kg";
        if (_win.G8BLabHeader != null) { _win.G8BLabHeader.Text = CurrentLabTitle(); }

        string[] ctrlLbls = LessonQaCatalog.G8BControlLabels(Chapter, SubMode, ToggleA, ToggleB, ModeTag);
        _win.G8BToggleALabel = ctrlLbls.Length > 0 ? ctrlLbls[0] : "切换对照条件";
        _win.G8BToggleBLabel = ctrlLbls.Length > 1 ? ctrlLbls[1] : "辅助切换";
        _win.G8BModeCycleLabel = ctrlLbls.Length > 2 ? ctrlLbls[2] : "切换档位/模式";

        string[] predSpec = LessonQaCatalog.G8BPredictionSpec(ActiveTag);
        _win.G8BPredPromptText = predSpec.Length > 0 ? predSpec[0] : "先锁预测，再调节左侧参数验证证据：";
        _win.G8BPredALabel = predSpec.Length > 1 ? predSpec[1] : "预测 A";
        _win.G8BPredBLabel = predSpec.Length > 2 ? predSpec[2] : "预测 B";
        if (_win.G8BPredPanel != null) { _win.G8BPredPanel.Visibility = _predLocked ? Visibility.Collapsed : Visibility.Visible; }

        string[] chips = LessonQaCatalog.G8BQuickChips(ActiveTag);
        _win.G8BChip0Label = chips.Length > 0 ? chips[0] : "看数据";
        _win.G8BChip1Label = chips.Length > 1 ? chips[1] : "切对照";
        _win.G8BChip2Label = chips.Length > 2 ? chips[2] : "找规律";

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
            if (Chapter == 6 && SubMode == 2) { lblB = "粘附气泡 (cm^3)："; }
            else if (Chapter == 7 && SubMode == 2) { lblB = "摩擦因数 μ："; }
            else if (Chapter == 8 && SubMode == 2) { lblB = "初速度 (m/s)："; }
            else if (Chapter == 9 && SubMode == 0) { lblB = "斜面倾角 (°)："; }
            else if (Chapter == 8 && SubMode == 1) { lblB = "参考初速 (m/s)："; }
            else if (Chapter == 9 && (SubMode == 1 || SubMode == 3 || SubMode == 4)) { lblB = "液密度 (kg/m^3)："; }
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
        BindingEngine.Flush();
    }

    public void RefreshMisconceptionBookView(int filterMode)
    {
        _win.BookCountsSummary = Book.CountsSummaryText();
        _win.BookMathGapSummary = "涵盖八下第 6–10 章 18 项高频力学与微观迷思，点击卡片直达对应实验台。";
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
        OpenLab(entry.ChapterId, entry.SubMode);
    }

    public void OpenTransferModal()
    {
        TransferActive = true;
        _activeQuiz = SpringTransferCatalog.NextSpringTransferItem(ActiveTag, _lastQuizId);
        _lastQuizId = _activeQuiz.ItemId;
        _win.TransferModalTitle = "八下变式迁移验收 · " + LessonQaCatalog.G8BTagShortCn(ActiveTag);
        _win.TransferPromptText = _activeQuiz.Prompt;
        _win.TransferOptALabel = _activeQuiz.OptionA;
        _win.TransferOptBLabel = _activeQuiz.OptionB;
        _win.TransferOptCLabel = _activeQuiz.OptionC;
        _win.TransferFeedbackText = "选择一个选项提交验收：答对消解迷思，答错将提示关联数学前置。";
        if (_win.PanelTransferModal != null) { _win.PanelTransferModal.Visibility = Visibility.Visible; }
        BindingEngine.Flush();
    }

    public void SubmitTransferChoice(int idx)
    {
        if (!TransferActive || _activeQuiz == null) { return; }
        MisconceptionBookEntry e = Book.Find(_activeQuiz.TargetTag);
        if (idx == _activeQuiz.CorrectIndex)
        {
            if (e != null) { e.State = "RESOLVED"; }
            _win.TransferFeedbackText = "✓ 通过验收！" + _activeQuiz.Explanation;
        }
        else
        {
            if (e != null)
            {
                if (e.State == "RESOLVED") { e.State = "RELAPSED"; e.RelapseCount = e.RelapseCount + 1; }
                else { e.State = "ACTIVE"; }
                e.TriggerCount = e.TriggerCount + 1;
            }
            _win.TransferFeedbackText = "× 未通过，数学前置提示：" + _activeQuiz.MathProbeCue + " ｜ " + _activeQuiz.Explanation;
        }
        BindingEngine.Flush();
    }

    public void CloseTransferModal()
    {
        TransferActive = false;
        if (_win.PanelTransferModal != null) { _win.PanelTransferModal.Visibility = Visibility.Collapsed; }
        BindingEngine.Flush();
    }
}
