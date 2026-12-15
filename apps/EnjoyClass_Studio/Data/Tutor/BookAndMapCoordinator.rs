module EnjoyClass.Studio;

import Aero.UI;
import Aero.Physics.Kit;
import RealScript.Math;

// Coordinates top navigation, Course Map mastery summary, DynamicMisconceptionBook view,
// and active sidebar/canvas highlight synchronization.
public class BookAndMapCoordinator
{
    private MainWindow _win;
    private StudyStateStore _store;
    private int[] _slotRoutes;

    public BookAndMapCoordinator(MainWindow win, StudyStateStore store)
    {
        _win = win;
        _store = store;
        _slotRoutes = new int[0];
        _slotRoutes.Push(5);
        _slotRoutes.Push(4);
        _slotRoutes.Push(3);
        _slotRoutes.Push(2);
        _slotRoutes.Push(1);
    }

    public void WireNavigationEvents()
    {
        if (_win.BtnNavMap != null) { _win.BtnNavMap.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(0); }; }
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
        if (_win.BtnBookJump0 != null) { _win.BtnBookJump0.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(_slotRoutes[0]); }; }
        if (_win.BtnBookJump1 != null) { _win.BtnBookJump1.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(_slotRoutes[1]); }; }
        if (_win.BtnBookJump2 != null) { _win.BtnBookJump2.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(_slotRoutes[2]); }; }
        if (_win.BtnBookJump3 != null) { _win.BtnBookJump3.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(_slotRoutes[3]); }; }
        if (_win.BtnBookJump4 != null) { _win.BtnBookJump4.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(_slotRoutes[4]); }; }
    }

    public void RefreshCourseMapSummary()
    {
        int resolved = 0;
        if (_win.StateCh1.MisconceptionStatus == "RESOLVED") { resolved = resolved + 1; }
        if (_win.StateCh2.MisconceptionStatus == "RESOLVED") { resolved = resolved + 1; }
        if (_win.StateCh3.MisconceptionStatus == "RESOLVED") { resolved = resolved + 1; }
        if (_win.StateCh4.MisconceptionStatus == "RESOLVED") { resolved = resolved + 1; }
        if (_win.StateCh5.MisconceptionStatus == "RESOLVED") { resolved = resolved + 1; }
        _win.OverallMasteryText = "已消解迷思：" + ("" + resolved) + " / 5 章节实验";
        _win.MapStatusCh1 = "当前状态：" + _win.StateCh1.MisconceptionStatus + " | 探究阶数：第 " + ("" + (_win.StateCh1.StageIndex + 1)) + " 阶";
        _win.MapStatusCh2 = "当前状态：" + _win.StateCh2.MisconceptionStatus + " | 探究阶数：第 " + ("" + (_win.StateCh2.StageIndex + 1)) + " 阶";
        _win.MapStatusCh3 = "当前状态：" + _win.StateCh3.MisconceptionStatus + " | 探究阶数：第 " + ("" + (_win.StateCh3.StageIndex + 1)) + " 阶";
        _win.MapStatusCh4 = "当前状态：" + _win.StateCh4.MisconceptionStatus + " | 探究阶数：第 " + ("" + (_win.StateCh4.StageIndex + 1)) + " 阶";
        _win.MapStatusCh5 = "当前状态：" + _win.StateCh5.MisconceptionStatus + " | 探究阶数：第 " + ("" + (_win.StateCh5.StageIndex + 1)) + " 阶";
    }

    private MisconceptionBookEntry ToBookEntry(InquiryLabState st)
    {
        MisconceptionBookEntry e = new MisconceptionBookEntry();
        e.TagId = st.ActiveMisconceptionTag;
        e.ChapterId = st.ChapterId;
        e.LabId = st.LabCode;
        e.State = st.MisconceptionStatus;
        e.TriggerCount = st.TriggerCount;
        e.RelapseCount = st.RelapseCount;
        e.MathLinkId = st.MathLinkId;
        e.MathProbeCue = st.MathProbeCue;
        return e;
    }

    public void RefreshMisconceptionBookView()
    {
        _win.BookCourseEvidence.Text = _store.CourseEvidenceSummary();

        DynamicMisconceptionBook book = new DynamicMisconceptionBook();
        book.Upsert(ToBookEntry(_win.StateCh5));
        book.Upsert(ToBookEntry(_win.StateCh4));
        book.Upsert(ToBookEntry(_win.StateCh3));
        book.Upsert(ToBookEntry(_win.StateCh2));
        book.Upsert(ToBookEntry(_win.StateCh1));

        // Surface action-window detected misconceptions (e.g. M_LENS_VIRTUAL_UNSEEN) into priority ranking.
        if (_win.Tutor != null && _win.Tutor.CoreClient != null && _win.Tutor.CoreClient.VirtualUnseenTriggered)
        {
            MisconceptionBookEntry virt = new MisconceptionBookEntry();
            virt.TagId = "M_LENS_VIRTUAL_UNSEEN";
            virt.ChapterId = 3;
            virt.LabId = "ch03_convex_lens";
            virt.State = "ACTIVE";
            virt.TriggerCount = 1;
            virt.MathLinkId = "math_interval_reverse_ray";
            virt.MathProbeCue = "关注 u < f 区间条件及两条发散射线的反向延长线交点。";
            book.Upsert(virt);
        }

        MisconceptionBookEntry[] sorted = book.SortedEntries();
        _win.BookCountsSummary = book.CountsSummaryText();
        if (_win.Tutor.MathGapMisses > 0)
        {
            _win.BookMathGapSummary = "跨学科数学薄弱项雷达：最近错题命中 " + _win.Tutor.LastMathGapId + "（累计 " + ("" + _win.Tutor.MathGapMisses) + " 次），建议点击优先卡片重做反证实验。";
        }
        else
        {
            _win.BookMathGapSummary = "跨学科数学关联雷达：覆盖八上全 5 章数学前置技能（波形坐标、轴对称视角、光束比例、分段平台与函数斜率）。";
        }

        _slotRoutes[0] = sorted[0].ChapterId;
        _win.BookSlot0Header = "优先级 #1 | 第" + ("" + sorted[0].ChapterId) + "章 - " + sorted[0].TagId;
        _win.BookSlot0Status = "状态：" + sorted[0].State + " | 触发 " + ("" + sorted[0].TriggerCount) + " 次 | 复发 " + ("" + sorted[0].RelapseCount) + " 次";
        _win.BookSlot0MathCue = "数学前置 (" + sorted[0].MathLinkId + ")：" + sorted[0].MathProbeCue;
        _win.BookSlot0Action = "直达第" + ("" + sorted[0].ChapterId) + "章反证实验台";

        _slotRoutes[1] = sorted[1].ChapterId;
        _win.BookSlot1Header = "优先级 #2 | 第" + ("" + sorted[1].ChapterId) + "章 - " + sorted[1].TagId;
        _win.BookSlot1Status = "状态：" + sorted[1].State + " | 触发 " + ("" + sorted[1].TriggerCount) + " 次 | 复发 " + ("" + sorted[1].RelapseCount) + " 次";
        _win.BookSlot1MathCue = "数学前置 (" + sorted[1].MathLinkId + ")：" + sorted[1].MathProbeCue;
        _win.BookSlot1Action = "直达第" + ("" + sorted[1].ChapterId) + "章反证实验台";

        _slotRoutes[2] = sorted[2].ChapterId;
        _win.BookSlot2Header = "优先级 #3 | 第" + ("" + sorted[2].ChapterId) + "章 - " + sorted[2].TagId;
        _win.BookSlot2Status = "状态：" + sorted[2].State + " | 触发 " + ("" + sorted[2].TriggerCount) + " 次 | 复发 " + ("" + sorted[2].RelapseCount) + " 次";
        _win.BookSlot2MathCue = "数学前置 (" + sorted[2].MathLinkId + ")：" + sorted[2].MathProbeCue;
        _win.BookSlot2Action = "直达第" + ("" + sorted[2].ChapterId) + "章反证实验台";

        _slotRoutes[3] = sorted[3].ChapterId;
        _win.BookSlot3Header = "优先级 #4 | 第" + ("" + sorted[3].ChapterId) + "章 - " + sorted[3].TagId;
        _win.BookSlot3Status = "状态：" + sorted[3].State + " | 触发 " + ("" + sorted[3].TriggerCount) + " 次 | 复发 " + ("" + sorted[3].RelapseCount) + " 次";
        _win.BookSlot3MathCue = "数学前置 (" + sorted[3].MathLinkId + ")：" + sorted[3].MathProbeCue;
        _win.BookSlot3Action = "直达第" + ("" + sorted[3].ChapterId) + "章反证实验台";

        _slotRoutes[4] = sorted[4].ChapterId;
        _win.BookSlot4Header = "优先级 #5 | 第" + ("" + sorted[4].ChapterId) + "章 - " + sorted[4].TagId;
        _win.BookSlot4Status = "状态：" + sorted[4].State + " | 触发 " + ("" + sorted[4].TriggerCount) + " 次 | 复发 " + ("" + sorted[4].RelapseCount) + " 次";
        _win.BookSlot4MathCue = "数学前置 (" + sorted[4].MathLinkId + ")：" + sorted[4].MathProbeCue;
        _win.BookSlot4Action = "直达第" + ("" + sorted[4].ChapterId) + "章反证实验台";
    }

    public void SyncSidebarFromActiveState()
    {
        InquiryLabState st = _win.ActiveState();
        _win.MisconceptionBadge = "标签：" + st.ActiveMisconceptionTag + " | 状态：" + st.MisconceptionStatus + " (第 " + ("" + st.SocraticTier) + " 阶)";
        _win.RouteBadgeText = st.RouteBadge;
        _win.TutorMessage = st.TutorMessage;
        _win.QuickChip0Label = st.QuickChip0;
        _win.QuickChip1Label = st.QuickChip1;
        _win.QuickChip2Label = st.QuickChip2;
        _win.PresetActionLabel = (st.PresetAction != null && st.PresetAction.Enabled) ? st.PresetAction.ButtonLabel : "一键反例实验";
        _win.SnapshotPreview = st.SnapshotJson;

        if (_win.StageStepper != null)
        {
            _win.StageStepper.SetProgress(st.StageIndex, st.MisconceptionStatus, st.LabCode);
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
