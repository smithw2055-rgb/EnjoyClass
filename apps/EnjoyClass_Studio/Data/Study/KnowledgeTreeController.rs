// @aero-asset guid=f3a81e72-9c04-4d3b-a21e-6c8b7f405291
module EnjoyClass.Studio;

import Aero.UI;
import Aero.Physics.Kit;
import RealScript.Math;

// Coordinates the 2-level Jiangsu Junior High navigation architecture:
//   L1 (Route 0):  App Multi-Subject Home Page (SubjectPortalCanvas + live hover progress popover)
//   L2 (Route 11): Single-Subject SuKe Physics Knowledge Tree (18 chapters across 4 semesters,
//                  4 distinct node learning states, synced left outliner selection & clickable 2x2 section pills).
public class KnowledgeTreeController
{
    private MainWindow _win;
    public int SelectedChapter { get; private set; } = 8; // Default: Ch9 压强和浮力
    public int SemesterFilter { get; private set; } = 0;  // 0=All, 1=G8A, 2=G8B, 3=G9A, 4=G9B

    private bool _expG8A = true;
    private bool _expG8B = true;
    private bool _expG9A = false;
    private bool _expG9B = false;

    public KnowledgeTreeController(MainWindow win)
    {
        _win = win;
    }

    public void Wire()
    {
        if (_win.BtnNavHome != null) { _win.BtnNavHome.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(0); }; }
        if (_win.BtnNavTree != null) { _win.BtnNavTree.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(11); }; }
        if (_win.BtnHomeTabBook != null) { _win.BtnHomeTabBook.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(9); }; }
        if (_win.BtnHomeTabTree != null) { _win.BtnHomeTabTree.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(11); }; }
        if (_win.BtnHomeGradePill != null) { _win.BtnHomeGradePill.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(11); }; }
        if (_win.BtnTreeBackHome != null) { _win.BtnTreeBackHome.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(0); }; }
        if (_win.BtnTreeOpenBook != null) { _win.BtnTreeOpenBook.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(9); }; }

        // Collapsible left outliner handle
        if (_win.BtnTreeCollapseNav != null)
        {
            _win.BtnTreeCollapseNav.Click += (object s, RoutedEventArgs e) => {
                if (_win.TreeSidebarPanel != null)
                {
                    _win.TreeSidebarPanel.Visibility = _win.TreeSidebarPanel.Visibility == Visibility.Visible ? Visibility.Collapsed : Visibility.Visible;
                }
            };
        }

        // L1 Home Portal callbacks
        if (_win.HomePortal != null)
        {
            _win.HomePortal.OnSubjectSelected = (int subjectIdx) => {
                if (subjectIdx == 0 && _win.MathG8A != null)
                {
                    _win.SubjectMode = 2;
                    _win.MathG8A.OpenCurrentLesson();
                }
                else if (subjectIdx == 1)
                {
                    _win.SubjectMode = 0;
                    _win.SwitchRoute(11);
                }
                else if (subjectIdx == 2 && _win.ChemG9A != null)
                {
                    _win.SubjectMode = 1;
                    _win.ChemG9A.OpenCurrentLesson();
                }
                else
                {
                    _win.HomePortal.SetHoveredSubject(subjectIdx);
                    _win.TelemetryReadout = "江苏初中研学 | 已开放苏科/人教版数学(初二+九年级中考压轴)、物理(八上下)与沪教版化学(九上下)";
                    BindingEngine.Flush();
                }
            };
            _win.HomePortal.OnResumeClicked = () => {
                if (_win.SubjectMode == 2 && _win.MathG8A != null)
                {
                    _win.MathG8A.OpenCurrentLesson();
                }
                else if (_win.SubjectMode == 1 && _win.ChemG9A != null)
                {
                    _win.ChemG9A.OpenCurrentLesson();
                }
                else if (_win.TermMode == 1 && _win.G8B != null)
                {
                    _win.G8B.OpenLesson(_win.G8B.Store.Section);
                }
                else
                {
                    _win.Lessons.OpenLesson(_win.Study.Section);
                }
            };
        }

        // L2 Knowledge Tree Canvas callback
        if (_win.KnowledgeTreeCanvas != null)
        {
            _win.KnowledgeTreeCanvas.OnChapterSelected = (int chIdx) => {
                SelectChapter(chIdx);
            };
        }

        // Top semester filter tabs
        if (_win.BtnTreeFilterAll != null) { _win.BtnTreeFilterAll.Click += (object s, RoutedEventArgs e) => { SetSemesterFilter(0); }; }
        if (_win.BtnTreeFilterG8A != null) { _win.BtnTreeFilterG8A.Click += (object s, RoutedEventArgs e) => { SetSemesterFilter(1); }; }
        if (_win.BtnTreeFilterG8B != null) { _win.BtnTreeFilterG8B.Click += (object s, RoutedEventArgs e) => { SetSemesterFilter(2); }; }
        if (_win.BtnTreeFilterG9A != null) { _win.BtnTreeFilterG9A.Click += (object s, RoutedEventArgs e) => { SetSemesterFilter(3); }; }
        if (_win.BtnTreeFilterG9B != null) { _win.BtnTreeFilterG9B.Click += (object s, RoutedEventArgs e) => { SetSemesterFilter(4); }; }

        // Left collapsible semester outliner headers
        if (_win.BtnTreeToggleG8A != null) { _win.BtnTreeToggleG8A.Click += (object s, RoutedEventArgs e) => { _expG8A = !_expG8A; SyncOutlinerVisibility(); }; }
        if (_win.BtnTreeToggleG8B != null) { _win.BtnTreeToggleG8B.Click += (object s, RoutedEventArgs e) => { _expG8B = !_expG8B; SyncOutlinerVisibility(); }; }
        if (_win.BtnTreeToggleG9A != null) { _win.BtnTreeToggleG9A.Click += (object s, RoutedEventArgs e) => { _expG9A = !_expG9A; SyncOutlinerVisibility(); }; }
        if (_win.BtnTreeToggleG9B != null) { _win.BtnTreeToggleG9B.Click += (object s, RoutedEventArgs e) => { _expG9B = !_expG9B; SyncOutlinerVisibility(); }; }

        // Left 18 chapter rows
        if (_win.BtnTreeCh0 != null) { _win.BtnTreeCh0.Click += (object s, RoutedEventArgs e) => { SelectChapter(0); }; }
        if (_win.BtnTreeCh1 != null) { _win.BtnTreeCh1.Click += (object s, RoutedEventArgs e) => { SelectChapter(1); }; }
        if (_win.BtnTreeCh2 != null) { _win.BtnTreeCh2.Click += (object s, RoutedEventArgs e) => { SelectChapter(2); }; }
        if (_win.BtnTreeCh3 != null) { _win.BtnTreeCh3.Click += (object s, RoutedEventArgs e) => { SelectChapter(3); }; }
        if (_win.BtnTreeCh4 != null) { _win.BtnTreeCh4.Click += (object s, RoutedEventArgs e) => { SelectChapter(4); }; }
        if (_win.BtnTreeCh5 != null) { _win.BtnTreeCh5.Click += (object s, RoutedEventArgs e) => { SelectChapter(5); }; }
        if (_win.BtnTreeCh6 != null) { _win.BtnTreeCh6.Click += (object s, RoutedEventArgs e) => { SelectChapter(6); }; }
        if (_win.BtnTreeCh7 != null) { _win.BtnTreeCh7.Click += (object s, RoutedEventArgs e) => { SelectChapter(7); }; }
        if (_win.BtnTreeCh8 != null) { _win.BtnTreeCh8.Click += (object s, RoutedEventArgs e) => { SelectChapter(8); }; }
        if (_win.BtnTreeCh9 != null) { _win.BtnTreeCh9.Click += (object s, RoutedEventArgs e) => { SelectChapter(9); }; }
        if (_win.BtnTreeCh10 != null) { _win.BtnTreeCh10.Click += (object s, RoutedEventArgs e) => { SelectChapter(10); }; }
        if (_win.BtnTreeCh11 != null) { _win.BtnTreeCh11.Click += (object s, RoutedEventArgs e) => { SelectChapter(11); }; }
        if (_win.BtnTreeCh12 != null) { _win.BtnTreeCh12.Click += (object s, RoutedEventArgs e) => { SelectChapter(12); }; }
        if (_win.BtnTreeCh13 != null) { _win.BtnTreeCh13.Click += (object s, RoutedEventArgs e) => { SelectChapter(13); }; }
        if (_win.BtnTreeCh14 != null) { _win.BtnTreeCh14.Click += (object s, RoutedEventArgs e) => { SelectChapter(14); }; }
        if (_win.BtnTreeCh15 != null) { _win.BtnTreeCh15.Click += (object s, RoutedEventArgs e) => { SelectChapter(15); }; }
        if (_win.BtnTreeCh16 != null) { _win.BtnTreeCh16.Click += (object s, RoutedEventArgs e) => { SelectChapter(16); }; }
        if (_win.BtnTreeCh17 != null) { _win.BtnTreeCh17.Click += (object s, RoutedEventArgs e) => { SelectChapter(17); }; }

        // Right inspector clickable 2x2 section pills
        if (_win.BtnTreeSec0 != null) { _win.BtnTreeSec0.Click += (object s, RoutedEventArgs e) => { LaunchSelectedSection(0); }; }
        if (_win.BtnTreeSec1 != null) { _win.BtnTreeSec1.Click += (object s, RoutedEventArgs e) => { LaunchSelectedSection(1); }; }
        if (_win.BtnTreeSec2 != null) { _win.BtnTreeSec2.Click += (object s, RoutedEventArgs e) => { LaunchSelectedSection(2); }; }
        if (_win.BtnTreeSec3 != null) { _win.BtnTreeSec3.Click += (object s, RoutedEventArgs e) => { LaunchSelectedSection(3); }; }
        if (_win.BtnTreeSec4 != null) { _win.BtnTreeSec4.Click += (object s, RoutedEventArgs e) => { LaunchSelectedSection(4); }; }

        // Bottom playback & zoom controls
        if (_win.BtnTreePlay != null)
        {
            _win.BtnTreePlay.Click += (object s, RoutedEventArgs e) => {
                if (_win.KnowledgeTreeCanvas != null)
                {
                    _win.KnowledgeTreeCanvas.TogglePlay();
                    SyncPlaybackLabels();
                }
            };
        }
        if (_win.BtnTreeReplay != null)
        {
            _win.BtnTreeReplay.Click += (object s, RoutedEventArgs e) => {
                if (_win.KnowledgeTreeCanvas != null)
                {
                    _win.KnowledgeTreeCanvas.ReplayGrowth();
                    SyncPlaybackLabels();
                }
            };
        }
        if (_win.BtnTreeSpeed != null)
        {
            _win.BtnTreeSpeed.Click += (object s, RoutedEventArgs e) => {
                if (_win.KnowledgeTreeCanvas != null)
                {
                    _win.KnowledgeTreeCanvas.CycleSpeed();
                    SyncPlaybackLabels();
                }
            };
        }
        if (_win.BtnTreeZoomOut != null) { _win.BtnTreeZoomOut.Click += (object s, RoutedEventArgs e) => { if (_win.KnowledgeTreeCanvas != null) { _win.KnowledgeTreeCanvas.AdjustZoom(-0.10f); SyncPlaybackLabels(); } }; }
        if (_win.BtnTreeZoomIn != null) { _win.BtnTreeZoomIn.Click += (object s, RoutedEventArgs e) => { if (_win.KnowledgeTreeCanvas != null) { _win.KnowledgeTreeCanvas.AdjustZoom(0.10f); SyncPlaybackLabels(); } }; }
        if (_win.BtnTreeZoomFit != null) { _win.BtnTreeZoomFit.Click += (object s, RoutedEventArgs e) => { if (_win.KnowledgeTreeCanvas != null) { _win.KnowledgeTreeCanvas.ResetZoom(); SyncPlaybackLabels(); } }; }

        // Right Inspector Launch CTAs
        if (_win.BtnTreeLaunchLab != null) { _win.BtnTreeLaunchLab.Click += (object s, RoutedEventArgs e) => { LaunchSelectedLab(); }; }
        if (_win.BtnTreeLaunchLesson != null) { _win.BtnTreeLaunchLesson.Click += (object s, RoutedEventArgs e) => { LaunchSelectedLesson(); }; }
    }

    public void StepAnim(float dt)
    {
        if (_win.PanelSubjectHome != null && _win.PanelSubjectHome.Visibility == Visibility.Visible && _win.HomePortal != null)
        {
            _win.HomePortal.StepAnim(dt);
        }
        if (_win.PanelKnowledgeTree != null && _win.PanelKnowledgeTree.Visibility == Visibility.Visible && _win.KnowledgeTreeCanvas != null)
        {
            _win.KnowledgeTreeCanvas.StepAnim(dt);
        }
    }

    public void RefreshHome()
    {
        int g8a = _win.Study != null ? _win.Study.PassedCount() : 0;
        int g8b = (_win.G8B != null && _win.G8B.Store != null) ? _win.G8B.Store.PassedCount() : 0;
        int openTags = CountOpenMisconceptions();
        string recent = BuildRecentTitle();
        int chemPassed = (_win.ChemG9A != null && _win.ChemG9A.Store != null) ? _win.ChemG9A.Store.PassedCount() : 0;
        int chemBPassed = (_win.ChemG9A != null && _win.ChemG9A.StoreB != null) ? _win.ChemG9A.StoreB.PassedCount() : 0;
        int chemOpen = (_win.ChemG9A != null && _win.ChemG9A.Book != null) ? (_win.ChemG9A.Book.OpenCount() + (_win.ChemG9A.BookB != null ? _win.ChemG9A.BookB.OpenCount() : 0)) : 0;
        int mathPassed = (_win.MathG8A != null && _win.MathG8A.Store != null) ? _win.MathG8A.Store.PassedCount() : 0;
        int mathBPassed = (_win.MathG8A != null && _win.MathG8A.StoreB != null) ? _win.MathG8A.StoreB.PassedCount() : 0;
        int mathOpen = (_win.MathG8A != null && _win.MathG8A.Book != null) ? (_win.MathG8A.Book.OpenCount() + (_win.MathG8A.BookB != null ? _win.MathG8A.BookB.OpenCount() : 0)) : 0;
        if (_win.HomePortal != null)
        {
            _win.HomePortal.SetPhysicsProgress(g8a, g8b, openTags, recent);
            _win.HomePortal.SetChemProgress(chemPassed, chemBPassed, chemOpen);
            _win.HomePortal.SetMathProgress(mathPassed, mathBPassed, mathOpen);
        }
        _win.TelemetryReadout = "江苏初中研学首页 · 数学 " + (mathPassed + mathBPassed) + "/42 节 · 物理 " + (g8a + g8b) + "/43 节 · 化学 " + (chemPassed + chemBPassed) + "/29 节";
        BindingEngine.Flush();
    }

    public void RefreshTree()
    {
        SyncAll18ChapterStates();
        SyncOutlinerVisibility();
        SyncOutlinerLabels();
        SelectChapter(SelectedChapter);
        SyncPlaybackLabels();

        int g8a = _win.Study != null ? _win.Study.PassedCount() : 0;
        int g8b = (_win.G8B != null && _win.G8B.Store != null) ? _win.G8B.Store.PassedCount() : 0;
        int pct = (int)((float)(g8a + g8b) * 100.0f / 43.0f + 0.5f);
        if (_win.TreeMasteryText != null)
        {
            _win.TreeMasteryText.Text = "物理掌握度 " + pct + "%";
        }
        _win.TelemetryReadout = "苏科版初中物理 · 全四册知识树 (" + (g8a + g8b) + "/43 节)";
        BindingEngine.Flush();
    }

    private int CountOpenMisconceptions()
    {
        // Aggregate all 15 G8A tags (deduplicated via DynamicMisconceptionBook) + all 18 G8B tags.
        DynamicMisconceptionBook g8aBook = DynamicMisconceptionBook.CreateGrade8FallCatalog();
        if (_win.StateCh1 != null && _win.StateCh1.ActiveMisconceptionTag != "") { g8aBook.UpdateStatus(_win.StateCh1.ActiveMisconceptionTag, _win.StateCh1.MisconceptionStatus, _win.StateCh1.TriggerCount, _win.StateCh1.RelapseCount); }
        if (_win.StateCh2 != null && _win.StateCh2.ActiveMisconceptionTag != "") { g8aBook.UpdateStatus(_win.StateCh2.ActiveMisconceptionTag, _win.StateCh2.MisconceptionStatus, _win.StateCh2.TriggerCount, _win.StateCh2.RelapseCount); }
        if (_win.StateCh3 != null && _win.StateCh3.ActiveMisconceptionTag != "") { g8aBook.UpdateStatus(_win.StateCh3.ActiveMisconceptionTag, _win.StateCh3.MisconceptionStatus, _win.StateCh3.TriggerCount, _win.StateCh3.RelapseCount); }
        if (_win.StateCh4 != null && _win.StateCh4.ActiveMisconceptionTag != "") { g8aBook.UpdateStatus(_win.StateCh4.ActiveMisconceptionTag, _win.StateCh4.MisconceptionStatus, _win.StateCh4.TriggerCount, _win.StateCh4.RelapseCount); }
        if (_win.StateCh5 != null && _win.StateCh5.ActiveMisconceptionTag != "") { g8aBook.UpdateStatus(_win.StateCh5.ActiveMisconceptionTag, _win.StateCh5.MisconceptionStatus, _win.StateCh5.TriggerCount, _win.StateCh5.RelapseCount); }
        if (_win.Tutor != null && _win.Tutor.PerTagBook != null)
        {
            MisconceptionBookEntry[] perTag = _win.Tutor.PerTagBook.SortedEntries();
            int i = 0;
            while (i < perTag.Length)
            {
                if (perTag[i] != null && perTag[i].State != "UNSEEN")
                {
                    g8aBook.UpdateStatus(perTag[i].TagId, perTag[i].State, perTag[i].TriggerCount, perTag[i].RelapseCount);
                }
                i = i + 1;
            }
        }
        int open = g8aBook.FilteredSortedEntries(1).Length;
        if (_win.G8B != null && _win.G8B.Book != null)
        {
            open = open + _win.G8B.Book.FilteredSortedEntries(1).Length;
        }
        return open;
    }

    private string BuildRecentTitle()
    {
        if (_win.TermMode == 1 && _win.G8B != null && _win.G8B.Store != null)
        {
            SpringLesson sl = SpringLesson.At(_win.G8B.Store.Section);
            if (sl != null) { return "八下 " + sl.Title; }
        }
        if (_win.Study != null)
        {
            FallLesson fl = FallLesson.At(_win.Study.Section);
            if (fl != null) { return "八上 " + fl.Title; }
        }
        return "八上 1.1 声音是什么";
    }

    private int G8AChapterStart(int chIdx)
    {
        if (chIdx == 0) { return 0; }
        if (chIdx == 1) { return 4; }
        if (chIdx == 2) { return 8; }
        if (chIdx == 3) { return 13; }
        return 18;
    }

    private int G8AChapterLen(int chIdx)
    {
        if (chIdx == 2 || chIdx == 3) { return 5; }
        return 4;
    }

    private int G8BChapterStart(int chIdx)
    {
        if (chIdx == 5) { return 0; }
        if (chIdx == 6) { return 4; }
        if (chIdx == 7) { return 8; }
        if (chIdx == 8) { return 11; }
        return 16;
    }

    private int G8BChapterLen(int chIdx)
    {
        if (chIdx == 7) { return 3; }
        if (chIdx == 8 || chIdx == 9) { return 5; }
        return 4;
    }

    private InquiryLabState G8ALabState(int chIdx)
    {
        if (chIdx == 0) { return _win.StateCh1; }
        if (chIdx == 1) { return _win.StateCh2; }
        if (chIdx == 2) { return _win.StateCh3; }
        if (chIdx == 3) { return _win.StateCh4; }
        if (chIdx == 4) { return _win.StateCh5; }
        return null;
    }

    private void ComputeChapterMetrics(int chIdx, int[] outMetrics)
    {
        if (chIdx >= 10)
        {
            outMetrics[0] = 3;
            outMetrics[1] = 0;
            outMetrics[2] = (chIdx == 10) ? 5 : ((chIdx == 16) ? 3 : 4);
            return;
        }
        if (chIdx < 5)
        {
            int start = G8AChapterStart(chIdx);
            int len = G8AChapterLen(chIdx);
            int passed = 0;
            bool started = false;
            if (_win.Study != null)
            {
                int i = 0;
                while (i < len)
                {
                    int sec = start + i;
                    if (_win.Study.Phase[sec] == 3) { passed = passed + 1; }
                    if (_win.Study.Phase[sec] > 0 || _win.Study.Observed[sec] > 0) { started = true; }
                    i = i + 1;
                }
            }
            InquiryLabState st = G8ALabState(chIdx);
            if (st != null && st.MisconceptionStatus != "UNSEEN") { started = true; }
            outMetrics[1] = passed;
            outMetrics[2] = len;
            outMetrics[0] = (passed >= len) ? 2 : ((passed > 0 || started) ? 1 : 0);
            return;
        }
        int bStart = G8BChapterStart(chIdx);
        int bLen = G8BChapterLen(chIdx);
        int bPassed = 0;
        bool bStarted = false;
        if (_win.G8B != null && _win.G8B.Store != null)
        {
            int j = 0;
            while (j < bLen)
            {
                int sec = bStart + j;
                if (_win.G8B.Store.Phase[sec] == 3) { bPassed = bPassed + 1; }
                if (_win.G8B.Store.Phase[sec] > 0 || _win.G8B.Store.Observed[sec] > 0) { bStarted = true; }
                j = j + 1;
            }
        }
        outMetrics[1] = bPassed;
        outMetrics[2] = bLen;
        outMetrics[0] = (bPassed >= bLen) ? 2 : ((bPassed > 0 || bStarted) ? 1 : 0);
    }

    private void SyncAll18ChapterStates()
    {
        if (_win.KnowledgeTreeCanvas == null) { return; }
        int[] m = new int[3];
        int i = 0;
        while (i < 18)
        {
            ComputeChapterMetrics(i, m);
            _win.KnowledgeTreeCanvas.SetChapterProgress(i, m[0], m[1], m[2]);
            i = i + 1;
        }
    }

    private string StatePrefix(int state)
    {
        if (state == 2) { return "✓ "; }
        if (state == 1) { return "◐ "; }
        if (state == 0) { return "○ "; }
        return "";
    }

    private string FormatChapterRow(int chIdx)
    {
        int[] m = new int[3];
        ComputeChapterMetrics(chIdx, m);
        string nm = chIdx == 5 ? "物质的物理属性" : (chIdx == 9 ? "从粒子到宇宙" : PhysicsKnowledgeTreeCanvas.ChapterShortName(chIdx));
        string tail = m[0] == 3 ? "" : (" (" + m[1] + "/" + m[2] + ")");
        return StatePrefix(m[0]) + (chIdx + 1) + ". " + nm + tail;
    }

    private void SetRowSel(Border bg, Border bar, bool active)
    {
        Visibility v = active ? Visibility.Visible : Visibility.Collapsed;
        if (bg != null) { bg.Visibility = v; }
        if (bar != null) { bar.Visibility = v; }
    }

    private void SyncOutlinerSelection()
    {
        SetRowSel(_win.TreeRowSel0, _win.TreeRowBar0, SelectedChapter == 0);
        SetRowSel(_win.TreeRowSel1, _win.TreeRowBar1, SelectedChapter == 1);
        SetRowSel(_win.TreeRowSel2, _win.TreeRowBar2, SelectedChapter == 2);
        SetRowSel(_win.TreeRowSel3, _win.TreeRowBar3, SelectedChapter == 3);
        SetRowSel(_win.TreeRowSel4, _win.TreeRowBar4, SelectedChapter == 4);
        SetRowSel(_win.TreeRowSel5, _win.TreeRowBar5, SelectedChapter == 5);
        SetRowSel(_win.TreeRowSel6, _win.TreeRowBar6, SelectedChapter == 6);
        SetRowSel(_win.TreeRowSel7, _win.TreeRowBar7, SelectedChapter == 7);
        SetRowSel(_win.TreeRowSel8, _win.TreeRowBar8, SelectedChapter == 8);
        SetRowSel(_win.TreeRowSel9, _win.TreeRowBar9, SelectedChapter == 9);
        SetRowSel(_win.TreeRowSel10, _win.TreeRowBar10, SelectedChapter == 10);
        SetRowSel(_win.TreeRowSel11, _win.TreeRowBar11, SelectedChapter == 11);
        SetRowSel(_win.TreeRowSel12, _win.TreeRowBar12, SelectedChapter == 12);
        SetRowSel(_win.TreeRowSel13, _win.TreeRowBar13, SelectedChapter == 13);
        SetRowSel(_win.TreeRowSel14, _win.TreeRowBar14, SelectedChapter == 14);
        SetRowSel(_win.TreeRowSel15, _win.TreeRowBar15, SelectedChapter == 15);
        SetRowSel(_win.TreeRowSel16, _win.TreeRowBar16, SelectedChapter == 16);
        SetRowSel(_win.TreeRowSel17, _win.TreeRowBar17, SelectedChapter == 17);
    }

    private void SyncOutlinerLabels()
    {
        _win.TreeChLabel0 = FormatChapterRow(0);
        _win.TreeChLabel1 = FormatChapterRow(1);
        _win.TreeChLabel2 = FormatChapterRow(2);
        _win.TreeChLabel3 = FormatChapterRow(3);
        _win.TreeChLabel4 = FormatChapterRow(4);
        _win.TreeChLabel5 = FormatChapterRow(5);
        _win.TreeChLabel6 = FormatChapterRow(6);
        _win.TreeChLabel7 = FormatChapterRow(7);
        _win.TreeChLabel8 = FormatChapterRow(8);
        _win.TreeChLabel9 = FormatChapterRow(9);
        _win.TreeChLabel10 = FormatChapterRow(10);
        _win.TreeChLabel11 = FormatChapterRow(11);
        _win.TreeChLabel12 = FormatChapterRow(12);
        _win.TreeChLabel13 = FormatChapterRow(13);
        _win.TreeChLabel14 = FormatChapterRow(14);
        _win.TreeChLabel15 = FormatChapterRow(15);
        _win.TreeChLabel16 = FormatChapterRow(16);
        _win.TreeChLabel17 = FormatChapterRow(17);
        SyncOutlinerSelection();
    }

    private void SyncOutlinerVisibility()
    {
        if (_win.TreeListG8A != null) { _win.TreeListG8A.Visibility = _expG8A ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.TreeListG8B != null) { _win.TreeListG8B.Visibility = _expG8B ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.TreeListG9A != null) { _win.TreeListG9A.Visibility = _expG9A ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.TreeListG9B != null) { _win.TreeListG9B.Visibility = _expG9B ? Visibility.Visible : Visibility.Collapsed; }
        _win.TreeGroupG8ALabel = "八年级上册 (1-5章)";
        _win.TreeGroupG8BLabel = "八年级下册 (6-10章)";
        _win.TreeGroupG9ALabel = "九年级上册 (11-14章)";
        _win.TreeGroupG9BLabel = "九年级下册 (15-18章)";
        BindingEngine.Flush();
    }

    public void SetSemesterFilter(int filter)
    {
        SemesterFilter = filter;
        if (_win.KnowledgeTreeCanvas != null)
        {
            _win.KnowledgeTreeCanvas.SetSemesterFilter(filter);
        }
        if (_win.TreeFilterBg0 != null) { _win.TreeFilterBg0.Visibility = filter == 0 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.TreeFilterBg1 != null) { _win.TreeFilterBg1.Visibility = filter == 1 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.TreeFilterBg2 != null) { _win.TreeFilterBg2.Visibility = filter == 2 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.TreeFilterBg3 != null) { _win.TreeFilterBg3.Visibility = filter == 3 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.TreeFilterBg4 != null) { _win.TreeFilterBg4.Visibility = filter == 4 ? Visibility.Visible : Visibility.Collapsed; }
        if (filter == 1) { _expG8A = true; }
        else if (filter == 2) { _expG8B = true; }
        else if (filter == 3) { _expG9A = true; }
        else if (filter == 4) { _expG9B = true; }
        SyncOutlinerVisibility();
    }

    private string ChapterMathCue(int chIdx)
    {
        if (chIdx == 0) { return "前置数学：波形周期与时间窗口振幅对比"; }
        if (chIdx == 1) { return "前置数学：轴对称图形、互余角与相似三角形"; }
        if (chIdx == 2) { return "前置数学：倒数关系 (1/u+1/v=1/f) 与光束几何"; }
        if (chIdx == 3) { return "前置数学：T-t 分段函数与水平平台斜率"; }
        if (chIdx == 4) { return "前置数学：一次函数斜率与加权平均比值"; }
        if (chIdx == 5) { return "前置数学：正比例斜率 ρ=m/V 与分式误差方向"; }
        if (chIdx == 6) { return "前置数学：铅垂角分解 (cosθ) 与分段摩擦函数"; }
        if (chIdx == 7) { return "前置数学：极限外推与反比例减速度 |a|=F/m"; }
        if (chIdx == 8) { return "前置数学：面积换算、p=ρgh 线性关系与 F浮-h 分段图"; }
        if (chIdx == 9) { return "前置数学：科学记数法 (10^-15..10^26) 与正负守恒"; }
        if (chIdx == 10) { return "前置数学：点到直线垂距（力臂）与效率百分比"; }
        if (chIdx == 11) { return "前置数学：能量转化守恒比例与二次速度关系"; }
        if (chIdx == 12) { return "前置数学：图论串并联节点与电势降落"; }
        if (chIdx == 13) { return "前置数学：I-U 正反比例函数与动态电阻求解"; }
        if (chIdx == 14) { return "前置数学：电功率二次关系 P=I^2R 与 kW·h 换算"; }
        if (chIdx == 15) { return "前置数学：三维空间右手定则与磁感线对称性"; }
        if (chIdx == 16) { return "前置数学：波速公式 c=λf 反比例频谱刻度"; }
        return "前置数学：能源转换效率链与可持续发展统计";
    }

    private string ChapterSectionsList(int chIdx)
    {
        if (chIdx == 0) { return "1.1 声音是什么 · 1.2 声音的特性 · 1.3 噪声及其控制 · 1.4 人耳听不到的声音"; }
        if (chIdx == 1) { return "2.1 光的色彩 · 2.2 光的直线传播 · 2.3 平面镜 · 2.4 光的反射"; }
        if (chIdx == 2) { return "3.1 光的折射 · 3.2 透镜 · 3.3 凸透镜成像规律 · 3.4 透镜应用 · 3.5 看不见的光"; }
        if (chIdx == 3) { return "4.1 三态与测温 · 4.2 汽化液化 · 4.3 熔化凝固 · 4.4 升华凝华 · 4.5 水循环"; }
        if (chIdx == 4) { return "5.1 长度与时间测量 · 5.2 速度 · 5.3 直线运动 · 5.4 运动的相对性"; }
        if (chIdx == 5) { return "6.1 质量及其测量 · 6.2 密度 · 6.3 密度知识的应用 · 6.4 物质的物理属性"; }
        if (chIdx == 6) { return "7.1 力 弹力 · 7.2 重力 力的示意图 · 7.3 摩擦力 · 7.4 力的作用是相互的"; }
        if (chIdx == 7) { return "8.1 二力平衡 · 8.2 牛顿第一定律 · 8.3 力与运动的关系"; }
        if (chIdx == 8) { return "9.1 压强 · 9.2 液体的压强 · 9.3 气体的压强 · 9.4 浮力 · 9.5 物体的浮与沉"; }
        if (chIdx == 9) { return "10.1 走进分子世界 · 10.2 静电现象 · 10.3 更小微粒 · 10.4 太阳系 · 10.5 宇宙探秘"; }
        if (chIdx == 10) { return "11.1 杠杆 · 11.2 滑轮 · 11.3 功 · 11.4 功率 · 11.5 机械效率"; }
        if (chIdx == 11) { return "12.1 动能 势能 机械能 · 12.2 内能 热传递 · 12.3 比热容 · 12.4 机械能与内能转化"; }
        if (chIdx == 12) { return "13.1 初识家用电器和电路 · 13.2 电路连接方式 · 13.3 电流表 · 13.4 电压表"; }
        if (chIdx == 13) { return "14.1 电阻 · 14.2 变阻器 · 14.3 欧姆定律 · 14.4 欧姆定律的应用"; }
        if (chIdx == 14) { return "15.1 电能表与电功 · 15.2 电功率 · 15.3 电热器 电流的热效应 · 15.4 家庭安全用电"; }
        if (chIdx == 15) { return "16.1 磁体与磁场 · 16.2 电流的磁场 · 16.3 磁场对电流的作用 · 16.4 电磁感应"; }
        if (chIdx == 16) { return "17.1 信息与信息传播 · 17.2 电磁波及其传播 · 17.3 现代通信走进信息时代"; }
        return "18.1 能源利用与社会发展 · 18.2 核能 · 18.3 太阳能 · 18.4 能量转化的基本规律";
    }

    private void SyncSectionPills(int chIdx)
    {
        string raw = ChapterSectionsList(chIdx);
        string[] parts = raw.Split(" · ");
        bool unlocked = (chIdx < 10);
        if (_win.TreeSecPill0 != null) { _win.TreeSecPill0.Text = parts.Length > 0 ? parts[0] : ""; }
        if (_win.TreeSecPill1 != null) { _win.TreeSecPill1.Text = parts.Length > 1 ? parts[1] : ""; }
        if (_win.TreeSecPill2 != null) { _win.TreeSecPill2.Text = parts.Length > 2 ? parts[2] : ""; }
        if (_win.TreeSecPill3 != null) { _win.TreeSecPill3.Text = parts.Length > 3 ? parts[3] : ""; }
        if (_win.TreeSecPill4 != null) { _win.TreeSecPill4.Text = parts.Length > 4 ? parts[4] : ""; }
        if (_win.TreeSecChip3 != null) { _win.TreeSecChip3.Visibility = parts.Length > 3 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.TreeSecChip4 != null) { _win.TreeSecChip4.Visibility = parts.Length > 4 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.BtnTreeSec0 != null) { _win.BtnTreeSec0.IsEnabled = unlocked; }
        if (_win.BtnTreeSec1 != null) { _win.BtnTreeSec1.IsEnabled = unlocked; }
        if (_win.BtnTreeSec2 != null) { _win.BtnTreeSec2.IsEnabled = unlocked; }
        if (_win.BtnTreeSec3 != null) { _win.BtnTreeSec3.IsEnabled = unlocked; }
        if (_win.BtnTreeSec4 != null) { _win.BtnTreeSec4.IsEnabled = unlocked; }
    }

    public void SelectChapter(int chIdx)
    {
        if (chIdx < 0 || chIdx >= 18) { return; }
        SelectedChapter = chIdx;
        if (chIdx < 5) { _expG8A = true; }
        else if (chIdx < 10) { _expG8B = true; }
        else if (chIdx < 14) { _expG9A = true; }
        else { _expG9B = true; }
        SyncOutlinerVisibility();

        if (_win.KnowledgeTreeCanvas != null)
        {
            _win.KnowledgeTreeCanvas.SelectChapter(chIdx);
        }
        int[] m = new int[3];
        ComputeChapterMetrics(chIdx, m);
        int st = m[0];
        int passed = m[1];
        int total = m[2];
        int pct = total > 0 ? (int)((float)passed * 100.0f / (float)total + 0.5f) : 0;

        if (_win.TreeNodeTitle != null)
        {
            string cnNum = chIdx == 0 ? "一" : (chIdx == 1 ? "二" : (chIdx == 2 ? "三" : (chIdx == 3 ? "四" : (chIdx == 4 ? "五" : (chIdx == 5 ? "六" : (chIdx == 6 ? "七" : (chIdx == 7 ? "八" : (chIdx == 8 ? "九" : (chIdx == 9 ? "十" : (chIdx == 10 ? "十一" : (chIdx == 11 ? "十二" : (chIdx == 12 ? "十三" : (chIdx == 13 ? "十四" : (chIdx == 14 ? "十五" : (chIdx == 15 ? "十六" : (chIdx == 16 ? "十七" : "十八"))))))))))))))));
            _win.TreeNodeTitle.Text = "第" + cnNum + "章 · " + PhysicsKnowledgeTreeCanvas.ChapterShortName(chIdx);
        }
        if (_win.TreeNodeSemester != null)
        {
            _win.TreeNodeSemester.Text = chIdx < 5 ? "苏科版八年级上册"
                : (chIdx < 10 ? "苏科版八年级下册"
                : (chIdx < 14 ? "苏科版九年级上册" : "苏科版九年级下册"));
        }
        if (_win.TreeMasteryGauge != null)
        {
            int accentKind = chIdx < 5 ? 1 : (chIdx < 10 ? 2 : (chIdx < 14 ? 3 : 4));
            _win.TreeMasteryGauge.SetValue(pct, accentKind);
        }
        if (_win.TreeInspectorBarFill != null)
        {
            float barW = 264.0f * (total > 0 ? ((float)passed / (float)total) : 0.0f);
            _win.TreeInspectorBarFill.Width = barW < 6.0f ? 6.0f : barW;
        }
        if (_win.TreeNodeStatusBadge != null)
        {
            _win.TreeNodeStatusBadge.Text = st == 2 ? "已掌握"
                : (st == 1 ? "学习中 · 迷思消解"
                : (st == 0 ? "未学习 · 待开启" : "待开放 (九年级)"));
        }
        if (_win.TreeNodeProgress != null)
        {
            _win.TreeNodeProgress.Text = st == 3 ? "预计 " + total + " 节" : (passed + " / " + total + " 节");
        }
        if (_win.TreeNodeMathCue != null)
        {
            _win.TreeNodeMathCue.Text = ChapterMathCue(chIdx);
        }
        if (_win.TreeNodeSections != null)
        {
            _win.TreeNodeSections.Text = ChapterSectionsList(chIdx);
        }
        SyncSectionPills(chIdx);
        if (_win.TreeNodeDesc != null)
        {
            _win.TreeNodeDesc.Text = st == 3
                ? "九年级课程与动态电路/简单机械求解器将在下一阶段开放。"
                : (st == 2 ? "本章全部同步课已通过！"
                : (st == 1 ? "已开启本章探索，继续完成剩余小节与实验取证。"
                : "点击进入同步课程或互动实验点亮本章节点。"));
        }
        bool unlocked = (chIdx < 10);
        if (_win.BtnTreeLaunchLab != null) { _win.BtnTreeLaunchLab.IsEnabled = unlocked; }
        if (_win.BtnTreeLaunchLesson != null) { _win.BtnTreeLaunchLesson.IsEnabled = unlocked; }
        _win.TreeLaunchLabLabel = unlocked ? "进入互动实验" : "九年级实验即将开放";
        _win.TreeLaunchLessonLabel = unlocked ? "进入同步课程" : "九年级同步课即将开放";
        SyncOutlinerLabels();
        BindingEngine.Flush();
    }

    private void SyncPlaybackLabels()
    {
        if (_win.KnowledgeTreeCanvas == null) { return; }
        _win.TreePlayLabel = _win.KnowledgeTreeCanvas.AnimPlaying ? "暂停演化" : "播放演化";
        _win.TreeSpeedLabel = LabPresetsCatalog.Fmt1(_win.KnowledgeTreeCanvas.AnimSpeed) + "x";
        if (_win.TreeZoomText != null)
        {
            int zPct = (int)(_win.KnowledgeTreeCanvas.Zoom * 100.0f + 0.5f);
            _win.TreeZoomText.Text = zPct + "%";
        }
        BindingEngine.Flush();
    }

    public void LaunchSelectedSection(int offset)
    {
        if (SelectedChapter >= 10) { return; }
        if (SelectedChapter < 5)
        {
            int len = G8AChapterLen(SelectedChapter);
            if (offset < 0 || offset >= len) { return; }
            _win.SetSemesterSilent(0);
            _win.Lessons.OpenLesson(G8AChapterStart(SelectedChapter) + offset);
            return;
        }
        int bLen = G8BChapterLen(SelectedChapter);
        if (offset < 0 || offset >= bLen) { return; }
        _win.SetSemesterSilent(1);
        if (_win.G8B != null) { _win.G8B.OpenLesson(G8BChapterStart(SelectedChapter) + offset); }
    }

    public void LaunchSelectedLab()
    {
        if (SelectedChapter >= 10) { return; }
        if (SelectedChapter < 5)
        {
            _win.SetSemesterSilent(0);
            _win.SwitchRoute(SelectedChapter + 1);
            return;
        }
        _win.SetSemesterSilent(1);
        int chNum = SelectedChapter + 1; // 6..10
        int defSub = (chNum == 7 || chNum == 9) ? 1 : 0;
        if (_win.G8B != null) { _win.G8B.OpenLab(chNum, defSub); }
    }

    public void LaunchSelectedLesson()
    {
        LaunchSelectedSection(0);
    }
}
