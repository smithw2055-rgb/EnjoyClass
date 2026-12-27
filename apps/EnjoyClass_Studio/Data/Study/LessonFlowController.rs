// @aero-asset guid=0bf41fe2-3b2c-5adf-952a-19992c6241ea
module EnjoyClass.Studio;

import Aero.UI;
import Aero.Physics.Kit;

// Controller for the 22-section Grade-8 Fall synchronized lesson reader & mastery gate.
public class LessonFlowController
{
    private MainWindow _win;
    private StudyStateStore _store;
    public bool ShowSolution { get; set; } = false;
    public bool ShowPitfalls { get; set; } = false;

    public LessonFlowController(MainWindow win, StudyStateStore store)
    {
        _win = win;
        _store = store;
    }

    public void Wire()
    {
        _win.ChapterTab0.Click += (object sender, RoutedEventArgs args) => { OpenLesson(0); };
        _win.StartCourse0.Click += (object sender, RoutedEventArgs args) => { OpenLesson(0); };
        _win.SectionTab0.Click += (object sender, RoutedEventArgs args) => { OpenLesson(_store.ChapterStart + 0); };
        _win.ChapterTab1.Click += (object sender, RoutedEventArgs args) => { OpenLesson(4); };
        _win.StartCourse1.Click += (object sender, RoutedEventArgs args) => { OpenLesson(4); };
        _win.SectionTab1.Click += (object sender, RoutedEventArgs args) => { OpenLesson(_store.ChapterStart + 1); };
        _win.ChapterTab2.Click += (object sender, RoutedEventArgs args) => { OpenLesson(8); };
        _win.StartCourse2.Click += (object sender, RoutedEventArgs args) => { OpenLesson(8); };
        _win.SectionTab2.Click += (object sender, RoutedEventArgs args) => { OpenLesson(_store.ChapterStart + 2); };
        _win.ChapterTab3.Click += (object sender, RoutedEventArgs args) => { OpenLesson(13); };
        _win.StartCourse3.Click += (object sender, RoutedEventArgs args) => { OpenLesson(13); };
        _win.SectionTab3.Click += (object sender, RoutedEventArgs args) => { OpenLesson(_store.ChapterStart + 3); };
        _win.ChapterTab4.Click += (object sender, RoutedEventArgs args) => { OpenLesson(18); };
        _win.StartCourse4.Click += (object sender, RoutedEventArgs args) => { OpenLesson(18); };
        _win.SectionTab4.Click += (object sender, RoutedEventArgs args) => { OpenLesson(_store.ChapterStart + 4); };
        _win.CaseTab0.Click += (object sender, RoutedEventArgs args) => { Observe(0); };
        _win.StudyChoice0.Click += (object sender, RoutedEventArgs args) => { AnswerLesson(0); };
        _win.CaseTab1.Click += (object sender, RoutedEventArgs args) => { Observe(1); };
        _win.StudyChoice1.Click += (object sender, RoutedEventArgs args) => { AnswerLesson(1); };
        _win.CaseTab2.Click += (object sender, RoutedEventArgs args) => { Observe(2); };
        _win.StudyChoice2.Click += (object sender, RoutedEventArgs args) => { AnswerLesson(2); };
        _win.BtnStudy.Click += (object sender, RoutedEventArgs args) => { OpenLesson(_store.Section); };
        _win.BtnStudyResume.Click += (object sender, RoutedEventArgs args) => { OpenLesson(_store.Section); };
        _win.BtnStudyLab.Click += (object sender, RoutedEventArgs args) => { GoToLessonLab(); };
        if (_win.BtnStudyRefLab != null) { _win.BtnStudyRefLab.Click += (object sender, RoutedEventArgs args) => { OpenReferenceLabSafe(); }; }
        if (_win.BtnStudyCapstone != null) { _win.BtnStudyCapstone.Click += (object sender, RoutedEventArgs args) => { _win.Capstones.OpenCapstone(LessonQaCatalog.FallCapstoneForSection(_store.Section)); }; }
        if (_win.BtnStudyMisconception != null) { _win.BtnStudyMisconception.Click += (object sender, RoutedEventArgs args) => { _win.SwitchRoute(9); }; }
        if (_win.BtnStudyQa0 != null) { _win.BtnStudyQa0.Click += (object sender, RoutedEventArgs args) => { AnswerQaChip(0); }; }
        if (_win.BtnStudyQa1 != null) { _win.BtnStudyQa1.Click += (object sender, RoutedEventArgs args) => { AnswerQaChip(1); }; }
        if (_win.BtnStudyQa2 != null) { _win.BtnStudyQa2.Click += (object sender, RoutedEventArgs args) => { AnswerQaChip(2); }; }
        if (_win.BtnStudyPitfalls != null)
        {
            _win.BtnStudyPitfalls.Click += (object sender, RoutedEventArgs args) => {
                ShowPitfalls = !ShowPitfalls;
                DisplayPitfalls();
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
        if (_win.BtnStudyBackTree != null)
        {
            _win.BtnStudyBackTree.Click += (object sender, RoutedEventArgs args) => { _win.SwitchRoute(0); };
        }
    }

    public void StudySummary()
    {
        int count = _store.PassedCount();
        _win.StudyProgress.Text = "累计通过  " + count + " / 22 节";
        _win.CourseCount.Text = "累计通过  " + count + " / 22 节";
    }

    public void DisplaySolution()
    {
        if (ShowSolution)
        {
            string qa = LessonQaCatalog.FallLessonQa(_store.Section);
            _win.StudySolution.Text = "【参考思路】" + _store.CurrentLesson.Practice[1]
                + "\n【易错提醒】" + _store.CurrentLesson.Practice[2]
                + (qa != "" ? ("\n【疑难答疑】\n" + qa) : "");
        }
        else
        {
            _win.StudySolution.Text = "";
        }
        _win.SolutionLabel = ShowSolution ? "收起思路与答疑" : "参考思路与答疑";
        BindingEngine.Flush();
    }

    public void DisplayPitfalls()
    {
        if (_win.StudyPitfallsText != null)
        {
            _win.StudyPitfallsText.Text = ShowPitfalls ? LessonQaCatalog.FallPitfalls(_store.Section) : "";
            _win.StudyPitfallsText.Visibility = ShowPitfalls ? Visibility.Visible : Visibility.Collapsed;
        }
        _win.StudyPitfallsLabel = ShowPitfalls ? "收起易错避坑" : "易错避坑清单";
        BindingEngine.Flush();
    }

    public void AnswerQaChip(int idx)
    {
        int sec = _store.Section;
        string[] chips = LessonQaCatalog.FallQaChips(sec);
        string qTitle = (idx >= 0 && idx < chips.Length) ? chips[idx] : "本节答疑";
        string ans = LessonQaCatalog.FallQaChipAnswer(sec, idx);
        string cue = _store.CurrentLesson != null ? _store.CurrentLesson.Practice[2] : "";
        if (_win.StudyQaAnswerText != null)
        {
            _win.StudyQaAnswerText.Text = "【问】" + qTitle + "\n\n" + ans
                + (cue != "" ? ("\n\n【探究线索】" + cue) : "");
        }
        BindingEngine.Flush();
    }

    public void OpenReferenceLabSafe()
    {
        int sec = _store.Section;
        int lab = _store.CurrentLesson != null ? _store.CurrentLesson.Lab : 0;
        if (lab >= 40 && lab < 100)
        {
            _win.SwitchRoute(4);
            _win.Ch4.SetSubMode(lab == 40 ? 0 : (lab == 41 ? 1 : 2));
            return;
        }
        if (lab >= 20 && lab < 40)
        {
            _win.SwitchRoute(2);
            _win.Ch2.SetSubMode(lab == 20 ? 0 : (lab == 21 ? 1 : 2));
            return;
        }
        if (lab >= 1 && lab <= 5)
        {
            _win.OpenReferenceLab();
            return;
        }
        if (sec < 4) { _win.SwitchRoute(1); _win.Ch1.SetSubMode(sec == 0 ? 0 : 2); return; }
        if (sec < 8) { _win.SwitchRoute(2); _win.Ch2.SetSubMode(sec == 6 ? 0 : (sec == 7 ? 1 : 2)); return; }
        if (sec < 13) { _win.SwitchRoute(3); return; }
        if (sec < 18) { _win.SwitchRoute(4); _win.Ch4.SetSubMode(sec == 14 ? 1 : 0); return; }
        _win.SwitchRoute(5);
    }

    public void OpenLesson(int index)
    {
        if (index < 0 || index >= 22) { return; }
        _store.Section = index;
        _store.CurrentLesson = FallLesson.At(index);
        _win.SwitchRoute(8);
        if (index < 4) { _store.ChapterStart = 0; _win.StudyChapter.Text = "声现象"; }
        else if (index < 8) { _store.ChapterStart = 4; _win.StudyChapter.Text = "光现象"; }
        else if (index < 13) { _store.ChapterStart = 8; _win.StudyChapter.Text = "光的折射与透镜"; }
        else if (index < 18) { _store.ChapterStart = 13; _win.StudyChapter.Text = "物态变化"; }
        else if (index < 22) { _store.ChapterStart = 18; _win.StudyChapter.Text = "物体的运动"; }
        _win.SectionLabel0 = _store.SectionDisplayTitle(0);
        _win.SectionLabel1 = _store.SectionDisplayTitle(1);
        _win.SectionLabel2 = _store.SectionDisplayTitle(2);
        _win.SectionLabel3 = _store.SectionDisplayTitle(3);
        _win.SectionLabel4 = _store.SectionDisplayTitle(4);
        _win.SectionTab4.Visibility = _win.SectionLabel4 == "" ? Visibility.Collapsed : Visibility.Visible;
        _win.StudyTitle.Text = _store.CurrentLesson.Title;
        _win.StudyGoal.Text = _store.CurrentLesson.Goal;
        if (_win.StudyLinkBanner != null) { _win.StudyLinkBanner.Text = FallLesson.KnowledgeLinkText(index); }
        _win.StudyPractice.Text = _store.CurrentLesson.Practice[0];
        ShowSolution = false;
        ShowPitfalls = false;
        DisplaySolution();
        DisplayPitfalls();
        string[] qaChips = LessonQaCatalog.FallQaChips(index);
        _win.StudyQaChip0Label = qaChips.Length > 0 ? qaChips[0] : "核心原理";
        _win.StudyQaChip1Label = qaChips.Length > 1 ? qaChips[1] : "易错辨析";
        _win.StudyQaChip2Label = qaChips.Length > 2 ? qaChips[2] : "实验操作";
        if (_win.StudyQaAnswerText != null)
        {
            _win.StudyQaAnswerText.Text = "点击上方高频疑问快速答疑：\n" + LessonQaCatalog.FallLessonQa(index);
        }
        _win.BtnStudyLab.Visibility = Visibility.Visible;
        _win.StudyLabLabel = _store.LessonLabId() >= 100 ? "专项探究实验台" : "进入 2.5D 交互实验台";
        if (_win.BtnStudyRefLab != null)
        {
            _win.BtnStudyRefLab.Visibility = _store.LessonLabId() >= 100 ? Visibility.Visible : Visibility.Collapsed;
        }
        StudySummary();
        Observe(_store.LastCase[index]);
        ShowCheck();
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
        _win.CaseLabel0 = (which == 0 ? "> " : "") + lesson.Cases[0];
        _win.CaseLabel1 = (which == 1 ? "> " : "") + lesson.Cases[2];
        _win.CaseLabel2 = (which == 2 ? "> " : "") + lesson.Cases[4];
        _win.StudyEvidence.Text = lesson.Cases[which * 2] + "   ·   " + lesson.Cases[which * 2 + 1];
        _win.StudyRule.Text = seen == 7 ? lesson.Rule : "再观察 " + ((seen == 1 || seen == 2 || seen == 4) ? "两组" : "一组") + " 条件，归纳它们的共同点和差异。";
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
        _win.StudyPhase.Text = phase < 2 ? "01    证据判断" : "02    迁移应用";
        _win.StudyQuestion.Text = q[0];
        _win.ChoiceLabel0 = "A    " + q[1];
        _win.StudyChoice0.IsEnabled = phase == 0 || phase == 2;
        _win.ChoiceLabel1 = "B    " + q[2];
        _win.StudyChoice1.IsEnabled = phase == 0 || phase == 2;
        _win.ChoiceLabel2 = "C    " + q[3];
        _win.StudyChoice2.IsEnabled = phase == 0 || phase == 2;
        _win.StudyFeedback.Text = "选择一个答案，再用左侧的观察结果解释。";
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
        _win.StudySaveStatus.Text = "正常退出后，可在这台设备续学。";
        _win.BtnStudyAdvance.Visibility = Visibility.Collapsed;
        if (phase == 1)
        {
            _win.StudyFeedback.Text = "判断正确。 " + q[1 + (q[4] == "0" ? 0 : (q[4] == "1" ? 1 : 2))] + "。 " + lesson.Check[5] + (_store.Observed[sec] == 7 ? "" : " 请看完三组观察再进入迁移题。");
            _win.StudyAdvanceLabel = "做迁移题";
            if (_store.Observed[sec] == 7 && _store.HasLessonEvidence() && _store.HasLessonExplanation()) { _win.BtnStudyAdvance.Visibility = Visibility.Visible; }
            if (!_store.HasLessonEvidence()) { _win.StudyFeedback.Text = _win.StudyFeedback.Text + " 请在配套实验台提交证据。"; }
            else if (!_store.HasLessonExplanation()) { _win.StudyFeedback.Text = _win.StudyFeedback.Text + " 请先用已记录的证据解释。"; }
        }
        if (phase == 3)
        {
            _win.StudyFeedback.Text = "本节已通过。 " + lesson.Transfer[5] + (_store.Misses[sec] > 0 ? " 本轮曾答错，可稍后再练。" : "");
            _win.StudyAdvanceLabel = sec == 21 ? "返回知识树" : "学习下一节";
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
            return;
        }
        _store.Phase[sec] = phase + 1;
        _store.MarkDirty();
        StudySummary();
        ShowCheck();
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
            if (sec < 21) { OpenLesson(sec + 1); }
            else { _win.SwitchRoute(0); }
        }
    }

    public void GoToLessonLab()
    {
        int lab = _store.LessonLabId();
        if (lab >= 100)
        {
            _win.SwitchRoute(7);
            _win.ExtraTitle.Text = _store.CurrentLesson.Title;
            _win.Bench.Start(lab);
            return;
        }
        _win.OpenReferenceLab();
    }
}
