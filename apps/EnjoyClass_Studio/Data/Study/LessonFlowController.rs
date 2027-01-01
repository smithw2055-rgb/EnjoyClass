// @aero-asset guid=0bf41fe2-3b2c-5adf-952a-19992c6241ea
module EnjoyClass.Studio;

import Aero.UI;
import Aero.Physics.Kit;

// Controller for the 22-section Grade-8 Fall synchronized lesson reader:
// - Dual structured focus cards (Core Law + High-Frequency Pitfalls)
// - Right-panel segmented [随堂检测 | 迷思答疑] tabs with 3 clickable FAQ chips
// - Reference lab deep-linking (OpenReferenceLabSafe), Capstone shortcut & mastery gate.
public class LessonFlowController
{
    private MainWindow _win;
    private StudyStateStore _store;
    public bool ShowSolution { get; set; } = false;
    private int _rightTab = 0; // 0=Quiz, 1=Q&A

    public LessonFlowController(MainWindow win, StudyStateStore store)
    {
        _win = win;
        _store = store;
    }

    public void Wire()
    {
        _win.ChapterTab0.Click += (object sender, RoutedEventArgs args) => { _win.PreserveCatalogOnNextNav(); OpenLesson(0); };
        _win.StartCourse0.Click += (object sender, RoutedEventArgs args) => { OpenLesson(0); };
        _win.SectionTab0.Click += (object sender, RoutedEventArgs args) => { _win.CloseAllLessonOverlays(); OpenLesson(_store.ChapterStart + 0); };
        _win.ChapterTab1.Click += (object sender, RoutedEventArgs args) => { _win.PreserveCatalogOnNextNav(); OpenLesson(4); };
        _win.StartCourse1.Click += (object sender, RoutedEventArgs args) => { OpenLesson(4); };
        _win.SectionTab1.Click += (object sender, RoutedEventArgs args) => { _win.CloseAllLessonOverlays(); OpenLesson(_store.ChapterStart + 1); };
        _win.ChapterTab2.Click += (object sender, RoutedEventArgs args) => { _win.PreserveCatalogOnNextNav(); OpenLesson(8); };
        _win.StartCourse2.Click += (object sender, RoutedEventArgs args) => { OpenLesson(8); };
        _win.SectionTab2.Click += (object sender, RoutedEventArgs args) => { _win.CloseAllLessonOverlays(); OpenLesson(_store.ChapterStart + 2); };
        _win.ChapterTab3.Click += (object sender, RoutedEventArgs args) => { _win.PreserveCatalogOnNextNav(); OpenLesson(13); };
        _win.StartCourse3.Click += (object sender, RoutedEventArgs args) => { OpenLesson(13); };
        _win.SectionTab3.Click += (object sender, RoutedEventArgs args) => { _win.CloseAllLessonOverlays(); OpenLesson(_store.ChapterStart + 3); };
        _win.ChapterTab4.Click += (object sender, RoutedEventArgs args) => { _win.PreserveCatalogOnNextNav(); OpenLesson(18); };
        _win.StartCourse4.Click += (object sender, RoutedEventArgs args) => { OpenLesson(18); };
        _win.SectionTab4.Click += (object sender, RoutedEventArgs args) => { _win.CloseAllLessonOverlays(); OpenLesson(_store.ChapterStart + 4); };
        _win.CaseTab0.Click += (object sender, RoutedEventArgs args) => { Observe(0); };
        _win.StudyChoice0.Click += (object sender, RoutedEventArgs args) => { AnswerLesson(0); };
        _win.CaseTab1.Click += (object sender, RoutedEventArgs args) => { Observe(1); };
        _win.StudyChoice1.Click += (object sender, RoutedEventArgs args) => { AnswerLesson(1); };
        _win.CaseTab2.Click += (object sender, RoutedEventArgs args) => { Observe(2); };
        _win.StudyChoice2.Click += (object sender, RoutedEventArgs args) => { AnswerLesson(2); };
        _win.BtnStudy.Click += (object sender, RoutedEventArgs args) => { OpenLesson(_store.Section); };
        _win.BtnStudyResume.Click += (object sender, RoutedEventArgs args) => { OpenLesson(_store.Section); };
        if (_win.BtnLessonCapstone != null)
        {
            _win.BtnLessonCapstone.Click += (object sender, RoutedEventArgs args) => {
                _win.Capstone.OpenCapstone(LessonQaCatalog.FallCapstoneForSection(_store.Section));
            };
        }
        _win.BtnSolution.Click += (object sender, RoutedEventArgs args) => {
            ShowSolution = !ShowSolution;
            DisplaySolution();
        };
        _win.BtnStudyAdvance.Click += (object sender, RoutedEventArgs args) => { AdvanceLesson(); };
        _win.BtnStudyReason.Click += (object sender, RoutedEventArgs args) => { SaveLessonReason(); };
        _win.BtnStudyRetry.Click += (object sender, RoutedEventArgs args) => {
            _store.ResetSection(_store.Section);
            OpenLesson(_store.Section);
        };

        // Right panel segmented tab switch: [随堂检测 | 迷思答疑]
        if (_win.BtnLessonTabQuiz != null) { _win.BtnLessonTabQuiz.Click += (object s, RoutedEventArgs e) => { SetRightTab(0); }; }
        if (_win.BtnLessonTabQa != null) { _win.BtnLessonTabQa.Click += (object s, RoutedEventArgs e) => { SetRightTab(1); }; }
        if (_win.BtnLessonQaChip0 != null) { _win.BtnLessonQaChip0.Click += (object s, RoutedEventArgs e) => { AnswerQaChip(0); }; }
        if (_win.BtnLessonQaChip1 != null) { _win.BtnLessonQaChip1.Click += (object s, RoutedEventArgs e) => { AnswerQaChip(1); }; }
        if (_win.BtnLessonQaChip2 != null) { _win.BtnLessonQaChip2.Click += (object s, RoutedEventArgs e) => { AnswerQaChip(2); }; }
    }

    public void SetRightTab(int tab)
    {
        _rightTab = tab == 1 ? 1 : 0;
        if (_win.LessonTabQuizBg != null) { _win.LessonTabQuizBg.Visibility = _rightTab == 0 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.LessonTabQaBg != null) { _win.LessonTabQaBg.Visibility = _rightTab == 1 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.PanelLessonQuizTab != null) { _win.PanelLessonQuizTab.Visibility = _rightTab == 0 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.PanelLessonQaTab != null) { _win.PanelLessonQaTab.Visibility = _rightTab == 1 ? Visibility.Visible : Visibility.Collapsed; }
        BindingEngine.Flush();
    }

    private void AnswerQaChip(int idx)
    {
        int sec = _store.Section;
        string[] chips = LessonQaCatalog.FallQaChips(sec);
        string qTitle = (chips != null && idx < chips.Length) ? chips[idx] : "本节高频问题";
        string ans = LessonQaCatalog.FallQaChipAnswer(sec, idx);
        string cue = (_store.CurrentLesson != null && _store.CurrentLesson.Practice.Length > 2) ? _store.CurrentLesson.Practice[2] : "";
        _win.StudyQaAnswerText = "【问】" + qTitle + "\n\n" + ans + (cue != "" ? ("\n\n【探究线索】" + cue) : "");
        BindingEngine.Flush();
    }

    public void StudySummary()
    {
        int count = _store.PassedCount();
        int sec = _store.Section;
        int cs = sec < 4 ? 0 : (sec < 8 ? 4 : (sec < 13 ? 8 : (sec < 18 ? 13 : 18)));
        int chTotal = sec < 4 ? 4 : (sec < 8 ? 4 : (sec < 13 ? 5 : (sec < 18 ? 5 : 4)));
        int chDone = 0;
        int i = 0;
        while (i < chTotal)
        {
            if (_store.Phase[cs + i] == 3) { chDone = chDone + 1; }
            i = i + 1;
        }
        _win.StudyProgress.Text = "本章已通关：" + chDone + "/" + chTotal + " 节";
        _win.CourseCount.Text = "累计通过  " + count + " / 22 节";
        _win.TopProgressPillText = "八上 " + count + "/22 节";
    }

    public void DisplaySolution()
    {
        string qa = LessonQaCatalog.FallLessonQa(_store.Section);
        string body = _store.CurrentLesson.Practice[1];
        if (qa != "") { body = body + "\n" + qa; }
        _win.StudySolution.Text = ShowSolution ? body : "";
        _win.SolutionLabel = ShowSolution ? "收起思路与答疑" : "思路与随堂答疑";
        BindingEngine.Flush();
    }

    private void SetPairVis(Border a, Border b, bool active)
    {
        Visibility v = active ? Visibility.Visible : Visibility.Collapsed;
        if (a != null) { a.Visibility = v; }
        if (b != null) { b.Visibility = v; }
    }

    private void SyncOutlinerHighlights(int index)
    {
        int chIdx = index < 4 ? 0 : (index < 8 ? 1 : (index < 13 ? 2 : (index < 18 ? 3 : 4)));
        int secOff = index - _store.ChapterStart;
        if (_win.LessonChSel0 != null) { _win.LessonChSel0.Visibility = chIdx == 0 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.LessonChSel1 != null) { _win.LessonChSel1.Visibility = chIdx == 1 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.LessonChSel2 != null) { _win.LessonChSel2.Visibility = chIdx == 2 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.LessonChSel3 != null) { _win.LessonChSel3.Visibility = chIdx == 3 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.LessonChSel4 != null) { _win.LessonChSel4.Visibility = chIdx == 4 ? Visibility.Visible : Visibility.Collapsed; }

        SetPairVis(_win.LessonSecSel0, _win.LessonSecBar0, secOff == 0);
        SetPairVis(_win.LessonSecSel1, _win.LessonSecBar1, secOff == 1);
        SetPairVis(_win.LessonSecSel2, _win.LessonSecBar2, secOff == 2);
        SetPairVis(_win.LessonSecSel3, _win.LessonSecBar3, secOff == 3);
        SetPairVis(_win.LessonSecSel4, _win.LessonSecBar4, secOff == 4);
    }

    public void OpenLesson(int index)
    {
        if (index < 0 || index >= 22) { return; }
        _store.Section = index;
        _store.CurrentLesson = FallLesson.At(index);
        _win.SetSemesterSilent(0);
        _win.SwitchRoute(8);
        if (index < 4) { _store.ChapterStart = 0; _win.StudyChapter.Text = "第 1 章 · 声现象"; }
        else if (index < 8) { _store.ChapterStart = 4; _win.StudyChapter.Text = "第 2 章 · 光现象"; }
        else if (index < 13) { _store.ChapterStart = 8; _win.StudyChapter.Text = "第 3 章 · 光的折射与透镜"; }
        else if (index < 18) { _store.ChapterStart = 13; _win.StudyChapter.Text = "第 4 章 · 物态变化"; }
        else if (index < 22) { _store.ChapterStart = 18; _win.StudyChapter.Text = "第 5 章 · 物体的运动"; }
        _win.SectionLabel0 = _store.SectionDisplayTitle(0);
        _win.SectionLabel1 = _store.SectionDisplayTitle(1);
        _win.SectionLabel2 = _store.SectionDisplayTitle(2);
        _win.SectionLabel3 = _store.SectionDisplayTitle(3);
        _win.SectionLabel4 = _store.SectionDisplayTitle(4);
        _win.SectionTab4.Visibility = _win.SectionLabel4 == "" ? Visibility.Collapsed : Visibility.Visible;
        SyncOutlinerHighlights(index);

        _win.StudyTitle.Text = _store.CurrentLesson.Title;
        _win.StudyGoal.Text = _store.CurrentLesson.Goal;
        _win.StudyPitfallText = LessonQaCatalog.FallPitfalls(index);
        string[] chips = LessonQaCatalog.FallQaChips(index);
        if (chips != null && chips.Length >= 3)
        {
            _win.StudyQaChip0 = "Q1 · " + chips[0];
            _win.StudyQaChip1 = "Q2 · " + chips[1];
            _win.StudyQaChip2 = "Q3 · " + chips[2];
        }
        _win.StudyQaAnswerText = LessonQaCatalog.FallLessonQa(index);
        if (_win.StudyLinkBanner != null) { _win.StudyLinkBanner.Text = FallLesson.KnowledgeLinkText(index); }
        _win.StudyPractice.Text = _store.CurrentLesson.Practice[0];
        ShowSolution = false;
        DisplaySolution();
        SetRightTab(0);
        _win.StudyLabLabel = "进入互动实验 →";
        if (_win.BtnPhyPrevLesson != null) { _win.BtnPhyPrevLesson.IsEnabled = index > 0; _win.BtnPhyPrevLesson.Opacity = index > 0 ? 1.0f : 0.4f; }
        if (_win.BtnPhyNextLesson != null) { _win.BtnPhyNextLesson.IsEnabled = index < 21; _win.BtnPhyNextLesson.Opacity = index < 21 ? 1.0f : 0.4f; }
        StudySummary();
        Observe(_store.LastCase[index]);
        ShowCheck();
        _win.SyncUnifiedChrome();
    }

    public void StepLesson(int delta)
    {
        int next = _store.Section + delta;
        if (next >= 0 && next < 22) { OpenLesson(next); }
    }

    public void Observe(int which)
    {
        int sec = _store.Section;
        _store.LastCase[sec] = which;
        int bit = which == 0 ? 1 : (which == 1 ? 2 : 4);
        int mask = _store.Observed[sec];
        if ((mask / bit) % 2 == 0) { _store.Observed[sec] = mask + bit; }
        _store.MarkDirty();
        int seen = _store.Observed[sec];
        FallLesson lesson = _store.CurrentLesson;
        _win.CaseLabel0 = lesson.Cases[0];
        _win.CaseLabel1 = lesson.Cases[2];
        _win.CaseLabel2 = lesson.Cases[4];
        if (_win.CaseSel0 != null) { _win.CaseSel0.Visibility = which == 0 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.CaseSel1 != null) { _win.CaseSel1.Visibility = which == 1 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.CaseSel2 != null) { _win.CaseSel2.Visibility = which == 2 ? Visibility.Visible : Visibility.Collapsed; }

        _win.StudyEvidence.Text = lesson.Cases[which * 2] + "   ·   " + lesson.Cases[which * 2 + 1];
        _win.StudyRule.Text = seen == 7 ? lesson.Rule : "再观察 " + ((seen == 1 || seen == 2 || seen == 4) ? "两组" : "一组") + " 条件，解锁完整规律要点。";
        _win.StudyDiagram.ShowCase(sec, which);
        if (_store.Phase[sec] == 1 && seen == 7) { ShowCheck(); }
        BindingEngine.Flush();
    }

    public void SaveLessonReason()
    {
        if (!_store.RequiresEvidence() || !_store.HasLessonEvidence()) { return; }
        string reason = _win.StudyReasonInput.Text;
        if (reason == null || reason.Trim().Length == 0)
        {
            _win.StudyEvidenceStatus.Text = "请用记录里的现象或读数写一句解释。";
            return;
        }
        _store.Reason[_store.Section] = reason.Length > 280 ? reason.Substring(0, 280) : reason;
        _store.MarkDirty();
        ShowCheck();
    }

    public void ShowCheck()
    {
        int sec = _store.Section;
        int phase = _store.Phase[sec];
        FallLesson lesson = _store.CurrentLesson;
        string[] q = phase < 2 ? lesson.Check : lesson.Transfer;
        _win.StudyPhase.Text = phase < 2 ? "当前步骤 · 01 证据判断" : (phase == 3 ? "本节已通过 ✓" : "当前步骤 · 02 迁移应用");
        if (_win.Phase0Pill != null) { _win.Phase0Pill.Opacity = phase < 2 ? 1.0f : 0.48f; }
        if (_win.Phase1Pill != null) { _win.Phase1Pill.Opacity = phase >= 2 ? 1.0f : 0.48f; }

        _win.StudyQuestion.Text = q[0];
        _win.ChoiceLabel0 = "A    " + q[1];
        _win.StudyChoice0.IsEnabled = phase == 0 || phase == 2;
        _win.ChoiceLabel1 = "B    " + q[2];
        _win.StudyChoice1.IsEnabled = phase == 0 || phase == 2;
        _win.ChoiceLabel2 = "C    " + q[3];
        _win.StudyChoice2.IsEnabled = phase == 0 || phase == 2;
        _win.StudyFeedback.Text = "选择一个答案，再用左侧的观察结果解释；遇卡壳可切上方「迷思答疑」。";
        _win.StudyEvidenceStatus.Text = _store.RequiresEvidence() ? (_store.HasLessonEvidence() ? "实验对照已记录" : _store.EvidenceInstructions()) : "";
        bool showReason = _store.RequiresEvidence() && _store.HasLessonEvidence() && phase > 0;
        _win.StudyReasonPanel.Visibility = showReason ? Visibility.Visible : Visibility.Collapsed;
        if (showReason)
        {
            _win.StudyReasonPrompt.Text = _store.ReasonPrompt();
            _win.StudyReasonInput.Text = _store.Reason[sec];
            _win.StudyReasonInput.IsReadOnly = phase > 1;
            _win.BtnStudyReason.Visibility = phase == 1 ? Visibility.Visible : Visibility.Collapsed;
        }
        if (_win.StudySaveStatus != null) { _win.StudySaveStatus.Text = ""; }
        _win.PhyQuizPillLabel = phase == 3 ? "随堂快检 · ✓ 已通关"
            : (phase == 2 ? "随堂快检 · 2/2 迁移"
            : (phase == 1 ? "随堂快检 · 1/2 进行中" : "随堂快检 · 未完成"));
        _win.BtnStudyAdvance.Visibility = Visibility.Collapsed;
        if (phase == 1)
        {
            _win.StudyFeedback.Text = "判断正确。 " + q[1 + (q[4] == "0" ? 0 : (q[4] == "1" ? 1 : 2))] + "。 " + lesson.Check[5] + (_store.Observed[sec] == 7 ? "" : " 请看完三组观察再进入迁移题。");
            _win.StudyAdvanceLabel = "做迁移题 →";
            if (_store.Observed[sec] == 7 && _store.HasLessonEvidence() && _store.HasLessonExplanation()) { _win.BtnStudyAdvance.Visibility = Visibility.Visible; }
            if (!_store.HasLessonEvidence()) { _win.StudyFeedback.Text = _win.StudyFeedback.Text + " 请在配套实验台提交证据。"; }
            else if (!_store.HasLessonExplanation()) { _win.StudyFeedback.Text = _win.StudyFeedback.Text + " 请先用已记录的证据解释。"; }
        }
        if (phase == 3)
        {
            _win.StudyFeedback.Text = "本节已通过。 " + lesson.Transfer[5] + (_store.Misses[sec] > 0 ? " 本轮曾答错，可稍后再练。" : "");
            _win.StudyAdvanceLabel = sec == 21 ? "返回物理课本" : "学习下一节 →";
            _win.BtnStudyAdvance.Visibility = Visibility.Visible;
        }
        BindingEngine.Flush();
    }

    public void AnswerLesson(int choice)
    {
        int sec = _store.Section;
        int phase = _store.Phase[sec];
        if ((phase != 0 && phase != 2) || (phase == 2 && (!_store.HasLessonEvidence() || !_store.HasLessonExplanation()))) { return; }
        FallLesson lesson = _store.CurrentLesson;
        string[] q = phase == 0 ? lesson.Check : lesson.Transfer;
        if (q[4] != ("" + choice))
        {
            _store.Misses[sec] = _store.Misses[sec] + 1;
            _store.MarkDirty();
            _win.StudyFeedback.Text = "再想一想：" + LessonQaCatalog.FallWrongHint(sec, phase, choice, phase == 0 ? q[5] : lesson.Practice[2]);
            BindingEngine.Flush();
            return;
        }
        _store.Phase[sec] = phase + 1;
        _store.MarkDirty();
        StudySummary();
        ShowCheck();
        _win.SyncUnifiedChrome();
    }

    public void AdvanceLesson()
    {
        int sec = _store.Section;
        if (_store.Phase[sec] == 1 && _store.Observed[sec] == 7 && _store.HasLessonEvidence() && _store.HasLessonExplanation())
        {
            _store.Phase[sec] = 2;
            _store.MarkDirty();
            ShowCheck();
        }
        else if (_store.Phase[sec] == 3)
        {
            _win.CloseAllLessonOverlays();
            if (sec < 21) { OpenLesson(sec + 1); }
            else if (_win.Catalog != null) { _win.Catalog.ReturnFromL4ToBook(); }
            else { _win.SwitchRoute(11); }
        }
    }

    public void OpenReferenceLabSafe()
    {
        if (_store.CurrentLesson == null) { return; }
        int lab = _store.CurrentLesson.Lab;
        if (lab <= 0 || lab >= 100) { return; }
        _win.SetSemesterSilent(0);
        if (lab >= 40 && lab < 50)
        {
            if (lab == 40)
            {
                _win.Ch4.Substance = 0;
                _win.Ch4.TimeSec = 60.0f;
                _win.Ch4.HeaterOn = true;
            }
            _win.SwitchRoute(4);
            _win.Ch4.SetSubMode(lab - 40);
            _win.SyncUnifiedChrome();
            return;
        }
        if (lab >= 20 && lab < 30)
        {
            if (lab == 21)
            {
                _win.Ch2.MirrorRotDeg = 0.0f;
                _win.Ch2.ReflectSurfDeg = 70.0f;
                _win.Ch2.PaperFolded = false;
            }
            else if (lab == 22)
            {
                _win.Ch2.ShadowCompare = false;
                _win.Ch2.PinholeApMm = 2.0f;
                _win.Ch2.PinholeShape = 0;
            }
            _win.SwitchRoute(2);
            _win.Ch2.SetSubMode(lab - 20);
            _win.SyncUnifiedChrome();
            return;
        }
        if (lab == 1)
        {
            _win.Ch1.Timbre = 0;
            _win.Ch1.FreqHz = 220.0f;
            _win.SwitchRoute(1);
            _win.Ch1.SetSubMode(2);
            _win.SyncUnifiedChrome();
            return;
        }
        if (lab == 3)
        {
            _win.Ch3.FCm = 10.0f;
            _win.Ch3.UCm = 30.0f;
            _win.Ch3.ScreenCm = 15.0f;
            _win.Ch3.BlockUpper = false;
            _win.SwitchRoute(3);
            _win.SyncUnifiedChrome();
            return;
        }
        if (lab == 5)
        {
            _win.SwitchRoute(5);
            _win.Ch5.ApplyMode(4);
            _win.SyncUnifiedChrome();
            return;
        }
    }

    public void GoToLessonLab()
    {
        int lab = _store.LessonLabId();
        if (lab >= 100)
        {
            _win.SetSemesterSilent(0);
            _win.SwitchRoute(7);
            _win.ExtraTitle.Text = _store.CurrentLesson.Title;
            _win.Bench.Start(lab);
            _win.SyncUnifiedChrome();
            return;
        }
        OpenReferenceLabSafe();
    }
}
