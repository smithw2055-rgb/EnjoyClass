// @aero-asset guid=43ae26fe-2a5d-5e41-b1bf-205ce0db0a05
module EnjoyClass.Studio;

import Aero.UI;
import Aero.Physics.Kit;
import RealScript.Math;

// Coordinates top navigation, Course Map mastery summary, Dynamic Scrollable MisconceptionBook view
// (all 15 Grade-8 Fall + 18 Grade-8 Spring tags), and active sidebar/canvas highlight synchronization.
public class BookAndMapCoordinator
{
    private MainWindow _win;
    private StudyStateStore _store;
    private int _filterMode = 0; // 0=All, 1=Open, 2=Resolved

    public BookAndMapCoordinator(MainWindow win, StudyStateStore store)
    {
        _win = win;
        _store = store;
    }

    public void WireNavigationEvents()
    {
        if (_win.BtnNavMap != null) { _win.BtnNavMap.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(12); }; }
        if (_win.BtnNavBook != null) { _win.BtnNavBook.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(9); }; }
        if (_win.BtnOpenBookFromMap != null) { _win.BtnOpenBookFromMap.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(9); }; }
        if (_win.BtnNavCh1 != null) { _win.BtnNavCh1.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(1); }; }
        if (_win.BtnNavCh2 != null) { _win.BtnNavCh2.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(2); }; }
        if (_win.BtnNavCh3 != null) { _win.BtnNavCh3.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(3); }; }
        if (_win.BtnNavCh4 != null) { _win.BtnNavCh4.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(4); }; }
        if (_win.BtnNavCh5 != null) { _win.BtnNavCh5.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(5); }; }

        if (_win.BtnLaunchCh1 != null) { _win.BtnLaunchCh1.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(1); }; }
        if (_win.BtnLaunchCh2 != null) { _win.BtnLaunchCh2.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(2); }; }
        if (_win.BtnLaunchCh3 != null) { _win.BtnLaunchCh3.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(3); }; }
        if (_win.BtnLaunchCh4 != null) { _win.BtnLaunchCh4.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(4); }; }
        if (_win.BtnLaunchCh5 != null) { _win.BtnLaunchCh5.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(5); }; }
    }

    public void WireBookEvents()
    {
        if (_win.BtnBookFilterAll != null)
        {
            _win.BtnBookFilterAll.Click += (object s, RoutedEventArgs e) => {
                _filterMode = 0;
                if (_win.BookListCanvas != null) { _win.BookListCanvas.ScrollToTop(); }
                RefreshMisconceptionBookView();
            };
        }
        if (_win.BtnBookFilterOpen != null)
        {
            _win.BtnBookFilterOpen.Click += (object s, RoutedEventArgs e) => {
                _filterMode = 1;
                if (_win.BookListCanvas != null) { _win.BookListCanvas.ScrollToTop(); }
                RefreshMisconceptionBookView();
            };
        }
        if (_win.BtnBookFilterResolved != null)
        {
            _win.BtnBookFilterResolved.Click += (object s, RoutedEventArgs e) => {
                _filterMode = 2;
                if (_win.BookListCanvas != null) { _win.BookListCanvas.ScrollToTop(); }
                RefreshMisconceptionBookView();
            };
        }
        if (_win.BtnBookScrollUp != null)
        {
            _win.BtnBookScrollUp.Click += (object s, RoutedEventArgs e) => {
                if (_win.BookListCanvas != null) { _win.BookListCanvas.ScrollBy(-304.0f); }
            };
        }
        if (_win.BtnBookScrollDown != null)
        {
            _win.BtnBookScrollDown.Click += (object s, RoutedEventArgs e) => {
                if (_win.BookListCanvas != null) { _win.BookListCanvas.ScrollBy(304.0f); }
            };
        }
        if (_win.BookListCanvas != null)
        {
            _win.BookListCanvas.OnEntryClicked = (MisconceptionBookEntry entry) => {
                NavigateToBookEntry(entry);
            };
        }
    }

    public void NavigateToBookEntry(MisconceptionBookEntry entry)
    {
        if (entry == null) { return; }
        if (_win.SubjectMode == 2 && _win.MathG8A != null) { _win.MathG8A.NavigateToBookEntry(entry); return; }
        if (_win.SubjectMode == 1 && _win.ChemG9A != null) { _win.ChemG9A.NavigateToBookEntry(entry); return; }
        if (_win.TermMode == 1 && _win.G8B != null) { _win.G8B.NavigateToBookEntry(entry); return; }
        _win.SetSemesterSilent(0);
        if (entry.FreeBenchLessonIndex >= 0)
        {
            _win.Lessons.OpenLesson(entry.FreeBenchLessonIndex);
            _win.Lessons.GoToLessonLab();
            return;
        }
        _win.SwitchRoute(entry.ChapterId);
        if (entry.ChapterId == 1)
        {
            _win.Ch1.SetSubMode(entry.SubMode);
        }
        else if (entry.ChapterId == 2)
        {
            _win.Ch2.SetSubMode(entry.SubMode);
        }
        else if (entry.ChapterId == 4)
        {
            if (entry.TagId == "M_PHASE_BOIL_AT_100") { _win.Ch4.PressureKpa = 101.3f; }
            _win.Ch4.SetSubMode(entry.SubMode);
        }
        else if (entry.ChapterId == 3 && entry.TagId == "M_LENS_VIRTUAL_UNSEEN")
        {
            _win.Ch3.UCm = _win.Ch3.FCm * 0.65f;
            _win.Ch3.RayOverlay = true;
            _win.Ch3.Sync(false);
        }
        else if (entry.ChapterId == 3 && entry.TagId == "M_LENS_HALF_BLOCK")
        {
            _win.Ch3.FCm = 10.0f;
            _win.Ch3.UCm = 25.0f;
            _win.Ch3.RayOverlay = true;
            _win.Ch3.Sync(true);
        }
        _win.SyncUnifiedChrome();
    }

    private string StatusCn(string status)
    {
        if (status == "RESOLVED") { return "已掌握"; }
        if (status == "VERIFYING") { return "待验收"; }
        if (status == "ACTIVE") { return "待攻克"; }
        if (status == "RELAPSED") { return "待复盘"; }
        return "待预测";
    }

    private string ShortTagCn(string tag)
    {
        if (tag == "M_SOUND_PITCH_LOUDNESS") { return "音调与响度"; }
        if (tag == "M_SOUND_SPEED_LOUDNESS") { return "声速与介质"; }
        if (tag == "M_SOUND_STOP_VIBRATION") { return "停振与传声"; }
        if (tag == "M_OPT_MIRROR_SIZE") { return "像高与视角"; }
        if (tag == "M_OPT_REFLECT_ANGLE") { return "入射与反射角"; }
        if (tag == "M_OPT_SHADOW_IMAGE") { return "小孔与影子"; }
        if (tag == "M_OPT_COLOR_DISPERSION") { return "色散与滤光"; }
        if (tag == "M_LENS_HALF_BLOCK") { return "遮挡与亮度"; }
        if (tag == "M_LENS_VIRTUAL_UNSEEN") { return "虚像成因"; }
        if (tag == "M_OPT_REFRACT_ALWAYS_NORMAL") { return "折射空气角大"; }
        if (tag == "M_PHASE_TEMP_RISE") { return "熔化恒温"; }
        if (tag == "M_PHASE_BOIL_AT_100") { return "沸腾温差"; }
        if (tag == "M_PHASE_WHITE_GAS") { return "白气液化"; }
        if (tag == "M_MOTION_GRAPH_CONFUSE") { return "s-t 与 v-t"; }
        if (tag == "M_MOTION_AVG_SPEED") { return "全程平均速度"; }
        return "探究主题";
    }

    public void RefreshCourseMapSummary()
    {
        int resolved = 0;
        if (_win.StateCh1.MisconceptionStatus == "RESOLVED") { resolved = resolved + 1; }
        if (_win.StateCh2.MisconceptionStatus == "RESOLVED") { resolved = resolved + 1; }
        if (_win.StateCh3.MisconceptionStatus == "RESOLVED") { resolved = resolved + 1; }
        if (_win.StateCh4.MisconceptionStatus == "RESOLVED") { resolved = resolved + 1; }
        if (_win.StateCh5.MisconceptionStatus == "RESOLVED") { resolved = resolved + 1; }
        _win.OverallMasteryText = "已掌握：" + ("" + resolved) + " / 5 章";
        _win.MapStatusCh1 = StatusCn(_win.StateCh1.MisconceptionStatus) + " · 第 " + ("" + (_win.StateCh1.StageIndex + 1)) + "/4 步";
        _win.MapStatusCh2 = StatusCn(_win.StateCh2.MisconceptionStatus) + " · 第 " + ("" + (_win.StateCh2.StageIndex + 1)) + "/4 步";
        _win.MapStatusCh3 = StatusCn(_win.StateCh3.MisconceptionStatus) + " · 第 " + ("" + (_win.StateCh3.StageIndex + 1)) + "/4 步";
        _win.MapStatusCh4 = StatusCn(_win.StateCh4.MisconceptionStatus) + " · 第 " + ("" + (_win.StateCh4.StageIndex + 1)) + "/4 步";
        _win.MapStatusCh5 = StatusCn(_win.StateCh5.MisconceptionStatus) + " · 第 " + ("" + (_win.StateCh5.StageIndex + 1)) + "/4 步";
    }

    private void SyncLabStateIntoBook(DynamicMisconceptionBook book, InquiryLabState st)
    {
        if (st == null || st.ActiveMisconceptionTag == "") { return; }
        book.UpdateStatus(st.ActiveMisconceptionTag, st.MisconceptionStatus, st.TriggerCount, st.RelapseCount);
    }

    public void RefreshMisconceptionBookView()
    {
        if (_win.SubjectMode == 2 && _win.MathG8A != null) { _win.MathG8A.RefreshMisconceptionBookView(_filterMode); return; }
        if (_win.SubjectMode == 1 && _win.ChemG9A != null) { _win.ChemG9A.RefreshMisconceptionBookView(_filterMode); return; }
        if (_win.TermMode == 1 && _win.G8B != null)
        {
            _win.BookHeadingText = "物理 · 八年级下册迷思本";
            _win.BookFilterAllLabel = "全部 18 项";
            _win.G8B.RefreshMisconceptionBookView(_filterMode);
            return;
        }
        _win.BookHeadingText = "物理 · 八年级上册迷思本";
        _win.BookFilterAllLabel = "全部 15 项";
        if (_win.BtnBookFilterAll != null) { _win.BtnBookFilterAll.Opacity = _filterMode == 0 ? 1.0f : 0.68f; }
        if (_win.BtnBookFilterOpen != null) { _win.BtnBookFilterOpen.Opacity = _filterMode == 1 ? 1.0f : 0.68f; }
        if (_win.BtnBookFilterResolved != null) { _win.BtnBookFilterResolved.Opacity = _filterMode == 2 ? 1.0f : 0.68f; }
        if (_win.BookCourseEvidence != null)
        {
            _win.BookCourseEvidence.Text = _store.CourseEvidenceSummary();
        }

        DynamicMisconceptionBook book = DynamicMisconceptionBook.CreateGrade8FallCatalog();
        SyncLabStateIntoBook(book, _win.StateCh1);
        SyncLabStateIntoBook(book, _win.StateCh2);
        SyncLabStateIntoBook(book, _win.StateCh3);
        SyncLabStateIntoBook(book, _win.StateCh4);
        SyncLabStateIntoBook(book, _win.StateCh5);

        if (_win.Tutor != null && _win.Tutor.PerTagBook != null)
        {
            MisconceptionBookEntry[] perTag = _win.Tutor.PerTagBook.SortedEntries();
            int ti = 0;
            while (ti < perTag.Length)
            {
                MisconceptionBookEntry srcE = perTag[ti];
                if (srcE != null && srcE.State != "UNSEEN")
                {
                    book.UpdateStatus(srcE.TagId, srcE.State, srcE.TriggerCount, srcE.RelapseCount);
                }
                ti = ti + 1;
            }
        }

        if (_win.Tutor != null && _win.Tutor.CoreClient != null)
        {
            PhysicsCoreClient core = _win.Tutor.CoreClient;
            if (core.VirtualUnseenTriggered)
            {
                MisconceptionBookEntry vu = book.Find("M_LENS_VIRTUAL_UNSEEN");
                if (vu != null && vu.State == "UNSEEN") { book.UpdateStatus("M_LENS_VIRTUAL_UNSEEN", "ACTIVE", 1, 0); }
            }
            if (core.Ch2ReflectChecked)
            {
                MisconceptionBookEntry r = book.Find("M_OPT_REFLECT_ANGLE");
                if (r != null && r.State == "UNSEEN") { r.State = "VERIFYING"; }
            }
            if (core.Ch2PinholeChecked)
            {
                MisconceptionBookEntry p = book.Find("M_OPT_SHADOW_IMAGE");
                if (p != null && p.State == "UNSEEN") { p.State = "VERIFYING"; }
            }
            if (core.Ch4DoubleCupObserved)
            {
                MisconceptionBookEntry d = book.Find("M_PHASE_BOIL_AT_100");
                if (d != null && d.State == "UNSEEN") { d.State = "VERIFYING"; }
            }
            if (core.Ch4WhiteGasZoneA && core.Ch4WhiteGasZoneB)
            {
                MisconceptionBookEntry w = book.Find("M_PHASE_WHITE_GAS");
                if (w != null && w.State == "UNSEEN") { w.State = "VERIFYING"; }
            }
        }

        _win.BookCountsSummary = book.CountsSummaryText();
        if (_win.Tutor.MathGapMisses > 0)
        {
            _win.BookMathGapSummary = "薄弱前置：" + _win.Tutor.LastMathGapId + "（" + ("" + _win.Tutor.MathGapMisses) + " 次）· 点击卡片重做实验";
        }
        else
        {
            _win.BookMathGapSummary = "涵盖八上 5 章 15 项高频迷思，点击卡片即可定向反证。";
        }

        if (_win.BookListCanvas != null)
        {
            _win.BookListCanvas.SetEntries(book.FilteredSortedEntries(_filterMode));
        }
        BindingEngine.Flush();
    }

    public void SyncSidebarFromActiveState()
    {
        InquiryLabState st = _win.ActiveState();
        _win.MisconceptionBadge = ShortTagCn(st.ActiveMisconceptionTag) + " · " + StatusCn(st.MisconceptionStatus);
        _win.RouteBadgeText = st.RouteBadge;
        _win.TutorMessage = st.TutorMessage;
        _win.QuickChip0Label = st.QuickChip0;
        _win.QuickChip1Label = st.QuickChip1;
        _win.QuickChip2Label = st.QuickChip2;
        _win.PresetActionLabel = (st.PresetAction != null && st.PresetAction.Enabled) ? st.PresetAction.ButtonLabel : "反例实验";
        _win.SnapshotPreview = st.SnapshotJson;
        if (_win.PredictionPanel != null)
        {
            _win.PredictionPanel.Visibility = st.PredictionLocked ? Visibility.Collapsed : Visibility.Visible;
        }

        if (_win.StageStepper != null)
        {
            _win.StageStepper.SetProgress(st.StageIndex, st.MisconceptionStatus, st.LabCode);
        }
        if (_win.LeftInquiryFlow != null)
        {
            _win.LeftInquiryFlow.SetStage(st.StageIndex, st.MisconceptionStatus);
        }
        ApplyHighlightToCanvases();
        BindingEngine.Flush();
    }

    public void ApplyHighlightToCanvases()
    {
        InquiryLabState st = _win.ActiveState();
        string hiId = st.ActiveHighlight != null ? st.ActiveHighlight.TargetElementId : "";
        float alpha = st.GetHighlightPulseAlpha(hiId);
        int route = _win.ActiveRoute;

        if (_win.StageOverlay != null)
        {
            _win.StageOverlay.ActiveHighlightId = hiId;
            _win.StageOverlay.HighlightAlpha = alpha;
            _win.StageOverlay.InvalidateDraw();
        }
        if (_win.RightChartCard != null)
        {
            _win.RightChartCard.ActiveHighlightId = hiId;
            _win.RightChartCard.HighlightAlpha = alpha;
            _win.RightChartCard.InvalidateDraw();
        }

        if (route == 5)
        {
            if (_win.ChartST != null) { _win.ChartST.SetHighlightFlags(hiId == "st_y_axis", hiId == "time_cursor", hiId == "stop_segment_highlight", 2.0f, 5.0f, "2s-5s 静止水平段", alpha); }
            if (_win.ChartVT != null) { _win.ChartVT.SetHighlightFlags(hiId == "vt_y_axis", hiId == "time_cursor", hiId == "stop_segment_highlight", 2.0f, 5.0f, "2s-5s v=0", alpha); }
            if (_win.TrackCanvas != null) { _win.TrackCanvas.SetHighlight(hiId == "motion_track_cart", alpha); }
        }
        else if (route == 4)
        {
            _win.Ch4.Sync();
        }
        else if (route == 3)
        {
            if (_win.BenchCanvas != null) { _win.BenchCanvas.SetHighlight(hiId, alpha); }
            if (_win.ScreenPreview != null)
            {
                float u = _win.Ch3.UCm;
                float f = _win.Ch3.FCm;
                float denom = u - f;
                bool isAtFocus = Math.Absf(denom) < 0.05f;
                bool isReal = denom >= 0.05f;
                float vCm = isAtFocus ? 999.0f : (u * f) / denom;
                float mag = isAtFocus ? 0.0f : (-vCm / u);
                float blur = isReal ? Math.Absf(_win.Ch3.ScreenCm - vCm) * 2.2f : 0.0f;
                _win.ScreenPreview.SetPreview(isReal, mag, blur, _win.Ch3.BlockUpper, hiId == "screen_preview_brightness", isAtFocus);
            }
        }
        else if (route == 2)
        {
            _win.Ch2.Sync();
        }
        else if (route == 1)
        {
            if (_win.ScopeCanvas != null)
            {
                _win.ScopeCanvas.SetWaveState(_win.Ch1.FreqHz, _win.Ch1.AmpNorm, _win.Ch1.PhaseRad, _win.Ch1.Timbre, hiId);
            }
        }
    }
}
