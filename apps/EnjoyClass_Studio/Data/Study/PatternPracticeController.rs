// @aero-asset guid=b4f72c18-9e3a-4b65-a210-6c84e19d5502
module EnjoyClass.Studio;

import Aero.UI;
import Aero.Physics.Kit;

// Independent controller for 「题型专题刷题 & 四态错题变式本」 (PanelPatternPractice).
// Reads Schema v2.0 patterns directly from GeneratedPhysicsPatternBank (SSOT),
// renders parametric diagrams via ProblemDiagramCanvas, and persists the 4-state loop
// (0=待补学 -> 1=已回实验/反例 -> 2=待同源变式复测 -> 3=已攻克) in StudyStateStore.
public class PatternPracticeController
{
    private MainWindow _win;
    private PatternBankEntry[] _allPatterns;
    private PatternBankEntry[] _filteredPatterns;

    // Filters: _chFilter (-1=all, -2=G8A, -3=G8B, 1..10=chapter)
    private int _chFilter = -1;
    private int _tierFilter = -1;   // -1=all, 0=basic, 1=medium, 2=challenge
    private int _stateFilter = -1;  // -1=all, 0..3=wrong state
    private int _page = 0;
    private int _selectedIdx = 0;
    private int _variantIdx = 0;
    private bool _isRetestMode = false;
    private string _activeWrongItemId = "";
    private int _wrongSelIdx = -1;
    private int _correctOptIdx = 0;

    public PatternPracticeController(MainWindow win)
    {
        _win = win;
        _allPatterns = new PatternBankEntry[0];
        _filteredPatterns = new PatternBankEntry[0];
    }

    public void Wire()
    {
        LoadCatalog();

        if (_win.BtnTopPatterns != null) { _win.BtnTopPatterns.Click += (object s, RoutedEventArgs e) => { Open(); }; }
        if (_win.BtnPatBack != null) { _win.BtnPatBack.Click += (object s, RoutedEventArgs e) => { BackToCourse(); }; }

        // Chapter filters
        if (_win.BtnPatChAll != null) { _win.BtnPatChAll.Click += (object s, RoutedEventArgs e) => { _chFilter = -1; _page = 0; RebuildAndRefresh(); }; }
        if (_win.BtnPatChG8A != null) { _win.BtnPatChG8A.Click += (object s, RoutedEventArgs e) => { _chFilter = -2; _page = 0; RebuildAndRefresh(); }; }
        if (_win.BtnPatChG8B != null) { _win.BtnPatChG8B.Click += (object s, RoutedEventArgs e) => { _chFilter = -3; _page = 0; RebuildAndRefresh(); }; }
        if (_win.BtnPatChPrev != null) { _win.BtnPatChPrev.Click += (object s, RoutedEventArgs e) => { StepChapter(-1); }; }
        if (_win.BtnPatChNext != null) { _win.BtnPatChNext.Click += (object s, RoutedEventArgs e) => { StepChapter(1); }; }

        // Tier filters
        if (_win.BtnPatTierAll != null) { _win.BtnPatTierAll.Click += (object s, RoutedEventArgs e) => { _tierFilter = -1; _page = 0; RebuildAndRefresh(); }; }
        if (_win.BtnPatTier0 != null) { _win.BtnPatTier0.Click += (object s, RoutedEventArgs e) => { _tierFilter = 0; _page = 0; RebuildAndRefresh(); }; }
        if (_win.BtnPatTier1 != null) { _win.BtnPatTier1.Click += (object s, RoutedEventArgs e) => { _tierFilter = 1; _page = 0; RebuildAndRefresh(); }; }
        if (_win.BtnPatTier2 != null) { _win.BtnPatTier2.Click += (object s, RoutedEventArgs e) => { _tierFilter = 2; _page = 0; RebuildAndRefresh(); }; }

        // 4-state filters
        if (_win.BtnPatStateAll != null) { _win.BtnPatStateAll.Click += (object s, RoutedEventArgs e) => { _stateFilter = -1; _page = 0; RebuildAndRefresh(); }; }
        if (_win.BtnPatState0 != null) { _win.BtnPatState0.Click += (object s, RoutedEventArgs e) => { _stateFilter = 0; _page = 0; RebuildAndRefresh(); }; }
        if (_win.BtnPatState1 != null) { _win.BtnPatState1.Click += (object s, RoutedEventArgs e) => { _stateFilter = 1; _page = 0; RebuildAndRefresh(); }; }
        if (_win.BtnPatState2 != null) { _win.BtnPatState2.Click += (object s, RoutedEventArgs e) => { _stateFilter = 2; _page = 0; RebuildAndRefresh(); }; }
        if (_win.BtnPatState3 != null) { _win.BtnPatState3.Click += (object s, RoutedEventArgs e) => { _stateFilter = 3; _page = 0; RebuildAndRefresh(); }; }

        // List slots & paging
        if (_win.BtnPatItem0 != null) { _win.BtnPatItem0.Click += (object s, RoutedEventArgs e) => { SelectSlot(0); }; }
        if (_win.BtnPatItem1 != null) { _win.BtnPatItem1.Click += (object s, RoutedEventArgs e) => { SelectSlot(1); }; }
        if (_win.BtnPatItem2 != null) { _win.BtnPatItem2.Click += (object s, RoutedEventArgs e) => { SelectSlot(2); }; }
        if (_win.BtnPatItem3 != null) { _win.BtnPatItem3.Click += (object s, RoutedEventArgs e) => { SelectSlot(3); }; }
        if (_win.BtnPatItem4 != null) { _win.BtnPatItem4.Click += (object s, RoutedEventArgs e) => { SelectSlot(4); }; }
        if (_win.BtnPatItem5 != null) { _win.BtnPatItem5.Click += (object s, RoutedEventArgs e) => { SelectSlot(5); }; }
        if (_win.BtnPatPagePrev != null) { _win.BtnPatPagePrev.Click += (object s, RoutedEventArgs e) => { if (_page > 0) { _page = _page - 1; RefreshList(); } }; }
        if (_win.BtnPatPageNext != null)
        {
            _win.BtnPatPageNext.Click += (object s, RoutedEventArgs e) => {
                int maxP = (_filteredPatterns.Length - 1) / 6;
                if (_page < maxP) { _page = _page + 1; RefreshList(); }
            };
        }

        // Variant difficulty tabs
        if (_win.BtnPatVar0 != null) { _win.BtnPatVar0.Click += (object s, RoutedEventArgs e) => { SelectVariant(0); }; }
        if (_win.BtnPatVar1 != null) { _win.BtnPatVar1.Click += (object s, RoutedEventArgs e) => { SelectVariant(1); }; }
        if (_win.BtnPatVar2 != null) { _win.BtnPatVar2.Click += (object s, RoutedEventArgs e) => { SelectVariant(2); }; }

        // 4 options A/B/C/D
        if (_win.BtnPatOptA != null) { _win.BtnPatOptA.Click += (object s, RoutedEventArgs e) => { SubmitChoice(0); }; }
        if (_win.BtnPatOptB != null) { _win.BtnPatOptB.Click += (object s, RoutedEventArgs e) => { SubmitChoice(1); }; }
        if (_win.BtnPatOptC != null) { _win.BtnPatOptC.Click += (object s, RoutedEventArgs e) => { SubmitChoice(2); }; }
        if (_win.BtnPatOptD != null) { _win.BtnPatOptD.Click += (object s, RoutedEventArgs e) => { SubmitChoice(3); }; }

        // Lab jump & 4-state loop panel
        if (_win.BtnPatJumpLab != null) { _win.BtnPatJumpLab.Click += (object s, RoutedEventArgs e) => { JumpToCurrentPatternLab(); }; }
        if (_win.BtnPatWrong0 != null) { _win.BtnPatWrong0.Click += (object s, RoutedEventArgs e) => { SelectWrongSlot(0); }; }
        if (_win.BtnPatWrong1 != null) { _win.BtnPatWrong1.Click += (object s, RoutedEventArgs e) => { SelectWrongSlot(1); }; }
        if (_win.BtnPatWrong2 != null) { _win.BtnPatWrong2.Click += (object s, RoutedEventArgs e) => { SelectWrongSlot(2); }; }
        if (_win.BtnPatWrong3 != null) { _win.BtnPatWrong3.Click += (object s, RoutedEventArgs e) => { SelectWrongSlot(3); }; }
        if (_win.BtnPatWrong4 != null) { _win.BtnPatWrong4.Click += (object s, RoutedEventArgs e) => { SelectWrongSlot(4); }; }
        if (_win.BtnPatDoLabLoop != null) { _win.BtnPatDoLabLoop.Click += (object s, RoutedEventArgs e) => { LoopJumpToLab(); }; }
        if (_win.BtnPatDoRetestLoop != null) { _win.BtnPatDoRetestLoop.Click += (object s, RoutedEventArgs e) => { LoopPushRetest(); }; }
    }

    public void LoadCatalog()
    {
        _allPatterns = new PatternBankEntry[0];
        if (!GeneratedPhysicsPatternBank.HasContent()) { return; }
        int[] chs = GeneratedPhysicsPatternBank.GetChapterIds();
        int ci = 0;
        while (ci < chs.Length)
        {
            PatternBankEntry[] pats = GeneratedPhysicsPatternBank.GetPatternsForChapter(chs[ci]);
            int pi = 0;
            while (pi < pats.Length)
            {
                _allPatterns.Push(pats[pi]);
                pi = pi + 1;
            }
            ci = ci + 1;
        }
    }

    public void Open()
    {
        _win.SubjectMode = 0;
        _win.HideAllPanels();
        if (_win.PanelPatternPractice != null) { _win.PanelPatternPractice.Visibility = Visibility.Visible; }
        LoadCatalog();
        RebuildAndRefresh();
        _win.SyncUnifiedChrome();
        BindingEngine.Flush();
    }

    public void OpenWithFilter(int chapterId, int stateFilter)
    {
        _chFilter = chapterId;
        _stateFilter = stateFilter;
        _page = 0;
        Open();
    }

    public void OpenForPatternId(string patternId)
    {
        Open();
        int i = 0;
        while (i < _filteredPatterns.Length)
        {
            if (_filteredPatterns[i].Id == patternId)
            {
                _selectedIdx = i;
                _page = i / 6;
                RefreshList();
                RefreshDetail();
                BindingEngine.Flush();
                return;
            }
            i = i + 1;
        }
    }

    private void StepChapter(int delta)
    {
        int next = _chFilter;
        if (next < 1) { next = delta > 0 ? 1 : 10; }
        else { next = next + delta; }
        if (next < 1) { next = 10; }
        if (next > 10) { next = 1; }
        _chFilter = next;
        _page = 0;
        RebuildAndRefresh();
    }

    private bool PatternHasWrongState(string patId, int state)
    {
        if (_win.Study == null || _win.Study.WrongItems == null) { return false; }
        int i = 0;
        while (i < _win.Study.WrongItems.Length)
        {
            WrongVariantEntry w = _win.Study.WrongItems[i];
            if (w.PatternId == patId && w.State == state) { return true; }
            i = i + 1;
        }
        return false;
    }

    private string PatternWrongBadge(string patId)
    {
        if (PatternHasWrongState(patId, 0)) { return "[待补]"; }
        if (PatternHasWrongState(patId, 2)) { return "[复测]"; }
        if (PatternHasWrongState(patId, 1)) { return "[已回]"; }
        if (PatternHasWrongState(patId, 3)) { return "[已过]"; }
        return "";
    }

    private void RebuildAndRefresh()
    {
        _filteredPatterns = new PatternBankEntry[0];
        int i = 0;
        while (i < _allPatterns.Length)
        {
            PatternBankEntry p = _allPatterns[i];
            bool okCh = true;
            if (_chFilter == -2) { okCh = p.ChapterId <= 5; }
            else if (_chFilter == -3) { okCh = p.ChapterId >= 6; }
            else if (_chFilter >= 1) { okCh = p.ChapterId == _chFilter; }

            bool okState = true;
            if (_stateFilter >= 0) { okState = PatternHasWrongState(p.Id, _stateFilter); }

            if (okCh && okState) { _filteredPatterns.Push(p); }
            i = i + 1;
        }
        if (_selectedIdx >= _filteredPatterns.Length) { _selectedIdx = 0; }
        _variantIdx = _tierFilter >= 0 ? _tierFilter : 0;
        _isRetestMode = false;

        if (_win.PatBankSummaryText != null)
        {
            _win.PatBankSummaryText.Text = "共 " + _allPatterns.Length + " 个母题模型 · 当前筛选 " + _filteredPatterns.Length + " 项";
        }
        if (_win.PatChFilterLabel != null)
        {
            if (_chFilter == -1) { _win.PatChFilterLabel.Text = "全部章节"; }
            else if (_chFilter == -2) { _win.PatChFilterLabel.Text = "八上 Ch1-5"; }
            else if (_chFilter == -3) { _win.PatChFilterLabel.Text = "八下 Ch6-10"; }
            else { _win.PatChFilterLabel.Text = "第 " + _chFilter + " 章"; }
        }
        SyncFilterButtonStyles();
        RefreshList();
        RefreshDetail();
        RefreshWrongPanel();
        BindingEngine.Flush();
    }

    private void SyncFilterButtonStyles()
    {
        if (_win.BtnPatChAll != null) { _win.BtnPatChAll.Opacity = _chFilter == -1 ? 1.0f : 0.65f; }
        if (_win.BtnPatChG8A != null) { _win.BtnPatChG8A.Opacity = _chFilter == -2 ? 1.0f : 0.65f; }
        if (_win.BtnPatChG8B != null) { _win.BtnPatChG8B.Opacity = _chFilter == -3 ? 1.0f : 0.65f; }
        if (_win.BtnPatTierAll != null) { _win.BtnPatTierAll.Opacity = _tierFilter == -1 ? 1.0f : 0.65f; }
        if (_win.BtnPatTier0 != null) { _win.BtnPatTier0.Opacity = _tierFilter == 0 ? 1.0f : 0.65f; }
        if (_win.BtnPatTier1 != null) { _win.BtnPatTier1.Opacity = _tierFilter == 1 ? 1.0f : 0.65f; }
        if (_win.BtnPatTier2 != null) { _win.BtnPatTier2.Opacity = _tierFilter == 2 ? 1.0f : 0.65f; }
        if (_win.BtnPatStateAll != null) { _win.BtnPatStateAll.Opacity = _stateFilter == -1 ? 1.0f : 0.65f; }
        if (_win.BtnPatState0 != null) { _win.BtnPatState0.Opacity = _stateFilter == 0 ? 1.0f : 0.65f; }
        if (_win.BtnPatState1 != null) { _win.BtnPatState1.Opacity = _stateFilter == 1 ? 1.0f : 0.65f; }
        if (_win.BtnPatState2 != null) { _win.BtnPatState2.Opacity = _stateFilter == 2 ? 1.0f : 0.65f; }
        if (_win.BtnPatState3 != null) { _win.BtnPatState3.Opacity = _stateFilter == 3 ? 1.0f : 0.65f; }
    }

    private string FormatListLabel(int idx)
    {
        if (idx < 0 || idx >= _filteredPatterns.Length) { return ""; }
        PatternBankEntry p = _filteredPatterns[idx];
        string badge = PatternWrongBadge(p.Id);
        return (badge != "" ? (badge + " ") : "") + "Ch" + p.ChapterId + " · " + p.Title;
    }

    private void RefreshList()
    {
        int start = _page * 6;
        _win.PatItemLabel0 = FormatListLabel(start + 0);
        _win.PatItemLabel1 = FormatListLabel(start + 1);
        _win.PatItemLabel2 = FormatListLabel(start + 2);
        _win.PatItemLabel3 = FormatListLabel(start + 3);
        _win.PatItemLabel4 = FormatListLabel(start + 4);
        _win.PatItemLabel5 = FormatListLabel(start + 5);
        SetSlotVis(_win.BtnPatItem0, start + 0);
        SetSlotVis(_win.BtnPatItem1, start + 1);
        SetSlotVis(_win.BtnPatItem2, start + 2);
        SetSlotVis(_win.BtnPatItem3, start + 3);
        SetSlotVis(_win.BtnPatItem4, start + 4);
        SetSlotVis(_win.BtnPatItem5, start + 5);
        int pages = _filteredPatterns.Length == 0 ? 1 : ((_filteredPatterns.Length - 1) / 6 + 1);
        if (_win.PatPageLabel != null) { _win.PatPageLabel.Text = (_page + 1) + "/" + pages; }
    }

    private void SetSlotVis(Button btn, int idx)
    {
        if (btn == null) { return; }
        btn.Visibility = idx < _filteredPatterns.Length ? Visibility.Visible : Visibility.Collapsed;
        btn.Opacity = idx == _selectedIdx ? 1.0f : 0.72f;
    }

    private void SelectSlot(int offset)
    {
        int idx = _page * 6 + offset;
        if (idx < 0 || idx >= _filteredPatterns.Length) { return; }
        _selectedIdx = idx;
        _variantIdx = _tierFilter >= 0 ? _tierFilter : 0;
        _isRetestMode = false;
        RefreshList();
        RefreshDetail();
        BindingEngine.Flush();
    }

    private void SelectVariant(int vIdx)
    {
        _variantIdx = vIdx;
        _isRetestMode = false;
        RefreshDetail();
        BindingEngine.Flush();
    }

    private PatternBankEntry CurrentPattern()
    {
        if (_selectedIdx < 0 || _selectedIdx >= _filteredPatterns.Length) { return null; }
        return _filteredPatterns[_selectedIdx];
    }

    private PatternBankVariant CurrentVariant(PatternBankEntry p)
    {
        if (p == null || p.Variants == null || p.Variants.Length == 0) { return null; }
        if (_variantIdx < 0 || _variantIdx >= p.Variants.Length) { return p.Variants[0]; }
        return p.Variants[_variantIdx];
    }

    private void RefreshDetail()
    {
        PatternBankEntry p = CurrentPattern();
        if (p == null)
        {
            if (_win.PatTitle != null) { _win.PatTitle.Text = "当前筛选下暂无匹配题型"; }
            if (_win.PatMetaLine != null) { _win.PatMetaLine.Text = "请切换章节或清空四态筛选。"; }
            if (_win.PatStemText != null) { _win.PatStemText.Text = ""; }
            if (_win.PatDiagramCanvas != null) { _win.PatDiagramCanvas.Visibility = Visibility.Collapsed; }
            _win.PatOptALabel = ""; _win.PatOptBLabel = ""; _win.PatOptCLabel = ""; _win.PatOptDLabel = "";
            return;
        }
        if (_win.PatTitle != null) { _win.PatTitle.Text = p.Title; }
        if (_win.PatMetaLine != null)
        {
            string bLabel = p.LabGradeBoundary == "G9_SPECIAL" ? "九年级专题衔接" : "八年级同步直连";
            _win.PatMetaLine.Text = p.ExamTag + " · " + p.Frequency + " · " + p.ScoreRange + " · " + bLabel;
        }
        if (_win.PatTriggersText != null) { _win.PatTriggersText.Text = "审题触发词：" + p.TriggerKeywordsPacked.Replace("\n", " / "); }
        if (_win.PatStrategyText != null) { _win.PatStrategyText.Text = "模型通法：" + p.ModelStrategy; }
        if (_win.PatTrapsText != null) { _win.PatTrapsText.Text = "易错陷阱：" + p.CommonTrapsPacked.Replace("\n", "；"); }
        if (_win.PatScoringText != null) { _win.PatScoringText.Text = "采分要点：" + p.ScoringPointsPacked.Replace("\n", " · "); }

        PatternBankVariant v = CurrentVariant(p);
        if (v == null) { return; }
        if (_win.BtnPatVar0 != null) { _win.BtnPatVar0.Opacity = _variantIdx == 0 ? 1.0f : 0.62f; }
        if (_win.BtnPatVar1 != null) { _win.BtnPatVar1.Opacity = _variantIdx == 1 ? 1.0f : 0.62f; }
        if (_win.BtnPatVar2 != null) { _win.BtnPatVar2.Opacity = _variantIdx == 2 ? 1.0f : 0.62f; }

        string tierCn = v.Tier == "basic" ? "基础" : (v.Tier == "medium" ? "中档" : "压轴");
        string prefix = _isRetestMode ? ("【同源变式复测 · " + tierCn + "】") : ("【" + tierCn + "】");
        string stem = v.Stem;
        if (v.ExplicitG != "" && !stem.Contains(v.ExplicitG)) { stem = stem + "（" + v.ExplicitG + "）"; }
        if (_win.PatStemText != null) { _win.PatStemText.Text = prefix + stem; }

        if (_win.PatDiagramCanvas != null)
        {
            if (v.DiagramKind != "")
            {
                _win.PatDiagramCanvas.DarkMode = false;
                _win.PatDiagramCanvas.SetSpec(v.DiagramKind, v.DiagramParamsJson, v.DiagramCaption);
                _win.PatDiagramCanvas.Visibility = Visibility.Visible;
            }
            else
            {
                _win.PatDiagramCanvas.Clear();
                _win.PatDiagramCanvas.Visibility = Visibility.Collapsed;
            }
        }

        if (v.Options != null)
        {
            int oi = 0;
            while (oi < v.Options.Length && oi < 4)
            {
                PatternBankOption o = v.Options[oi];
                string lbl = o.Key + ". " + o.Text;
                if (oi == 0) { _win.PatOptALabel = lbl; }
                else if (oi == 1) { _win.PatOptBLabel = lbl; }
                else if (oi == 2) { _win.PatOptCLabel = lbl; }
                else if (oi == 3) { _win.PatOptDLabel = lbl; }
                if (o.IsPass) { _correctOptIdx = oi; }
                oi = oi + 1;
            }
        }
        if (_win.PatFeedbackText != null)
        {
            _win.PatFeedbackText.Text = _isRetestMode
                ? "请独立完成同源变式复测：答对后错题状态将推进为「3=已攻克」！"
                : "请选择 A/B/C/D 作答；答错自动记入右侧四态错题本并给出逐选项错因解析。";
        }
    }

    public void SubmitChoice(int choice)
    {
        PatternBankEntry p = CurrentPattern();
        PatternBankVariant v = CurrentVariant(p);
        if (p == null || v == null || v.Options == null || choice < 0 || choice >= v.Options.Length) { return; }

        PatternBankOption picked = v.Options[choice];
        string conceptId = "";
        if (p.ConceptIdsCsv != "")
        {
            string[] cs = GeneratedPhysicsPatternBank.SplitPacked(p.ConceptIdsCsv, ",");
            if (cs.Length > 0) { conceptId = cs[0]; }
        }
        string labLink = p.LabTerm + ":" + p.LabChapterId + ":" + p.LabSubMode;
        string allDiag = "";
        int di = 0;
        while (di < v.Options.Length)
        {
            PatternBankOption od = v.Options[di];
            allDiag = allDiag + "\n• " + od.Key + (od.IsPass ? "（正确）" : "（错因）") + "：" + od.Diagnostic;
            di = di + 1;
        }

        if (picked.IsPass)
        {
            // Advance wrong-book state if this item or retest target exists
            if (_isRetestMode && _activeWrongItemId != "")
            {
                WrongVariantEntry target = _win.Study.FindWrongItem(_activeWrongItemId);
                if (target != null)
                {
                    target.State = 3;
                    _win.Study.MarkDirty();
                    SyncTagResolved(target.MisconceptionTag, p.LabTerm);
                }
            }
            WrongVariantEntry selfW = _win.Study.FindWrongItem(v.Id);
            if (selfW != null)
            {
                selfW.State = 3;
                _win.Study.MarkDirty();
                SyncTagResolved(selfW.MisconceptionTag, p.LabTerm);
            }
            if (_win.PatFeedbackText != null)
            {
                _win.PatFeedbackText.Text = "✓ 回答正确！" + (_isRetestMode ? "同源变式复测通过，已标记「已攻克」！" : "")
                    + "\n【解析】" + v.SolutionSummary + "\n【逐项解析】" + allDiag
                    + (v.ScoringPointsPacked != "" ? ("\n【采分点】" + v.ScoringPointsPacked.Replace("\n", " · ")) : "");
            }
            _isRetestMode = false;
        }
        else
        {
            string tag = picked.MisconceptionTag != "" ? picked.MisconceptionTag : "";
            string targetId = (_isRetestMode && _activeWrongItemId != "") ? _activeWrongItemId : v.Id;
            _win.Study.UpsertWrongItem(targetId, p.Id, conceptId, tag, labLink, picked.Key, 0, true);
            _activeWrongItemId = targetId;
            if (_win.PatFeedbackText != null)
            {
                _win.PatFeedbackText.Text = "× 选 " + picked.Key + " 有误（已记入错题本「待补学」）！"
                    + "\n【本题错因】" + picked.Diagnostic
                    + "\n【引导提示】先点击「① 回实验/反例补学」验证现象，再做同源变式复测！"
                    + "\n【逐项解析】" + allDiag;
            }
        }
        RefreshList();
        RefreshWrongPanel();
        BindingEngine.Flush();
    }

    private void SyncTagResolved(string tag, int term)
    {
        if (tag == null || !tag.StartsWith("M_")) { return; }
        if (term == 1 && _win.G8B != null && _win.G8B.Book != null)
        {
            _win.G8B.Book.UpdateStatus(tag, "RESOLVED", 0, 0);
            _win.G8B.Store.SyncFromBook(_win.G8B.Book);
        }
        else if (_win.Tutor != null && _win.Tutor.PerTagBook != null)
        {
            _win.Tutor.PerTagBook.UpdateStatus(tag, "RESOLVED", 0, 0);
            _win.Study.SaveBookState(tag, "RESOLVED", 0, 0);
        }
    }

    public void RefreshWrongPanel()
    {
        if (_win.Study == null) { return; }
        int c0 = _win.Study.WrongCountByState(0);
        int c1 = _win.Study.WrongCountByState(1);
        int c2 = _win.Study.WrongCountByState(2);
        int c3 = _win.Study.WrongCountByState(3);
        if (_win.PatWrongCountsText != null)
        {
            _win.PatWrongCountsText.Text = "待补学 " + c0 + " | 已回实验 " + c1 + " | 待复测 " + c2 + " | 已攻克 " + c3;
        }
        WrongVariantEntry[] list = _win.Study.WrongItems;
        _win.PatWrongLabel0 = FormatWrongLabel(list, 0);
        _win.PatWrongLabel1 = FormatWrongLabel(list, 1);
        _win.PatWrongLabel2 = FormatWrongLabel(list, 2);
        _win.PatWrongLabel3 = FormatWrongLabel(list, 3);
        _win.PatWrongLabel4 = FormatWrongLabel(list, 4);
        SetWrongBtnVis(_win.BtnPatWrong0, list, 0);
        SetWrongBtnVis(_win.BtnPatWrong1, list, 1);
        SetWrongBtnVis(_win.BtnPatWrong2, list, 2);
        SetWrongBtnVis(_win.BtnPatWrong3, list, 3);
        SetWrongBtnVis(_win.BtnPatWrong4, list, 4);

        if (_wrongSelIdx < 0 && list.Length > 0) { _wrongSelIdx = 0; }
        if (_wrongSelIdx >= list.Length) { _wrongSelIdx = list.Length - 1; }
        if (_win.PatActiveWrongDetail != null)
        {
            if (_wrongSelIdx >= 0 && _wrongSelIdx < list.Length)
            {
                WrongVariantEntry w = list[_wrongSelIdx];
                _activeWrongItemId = w.ItemId;
                _win.PatActiveWrongDetail.Text = "题号：" + w.ItemId + "\n状态：" + w.State + "=" + w.StateLabelCn()
                    + " · 误选：" + w.WrongChoice + " · 累计尝试 " + w.Attempts + " 次"
                    + (w.MisconceptionTag != "" ? ("\n错因标签：" + w.MisconceptionTag) : "");
            }
            else
            {
                _win.PatActiveWrongDetail.Text = "暂无错题记录。答错任意变式题后将自动归档至此，支持一键回实验反证与同源复测。";
            }
        }
    }

    private string FormatWrongLabel(WrongVariantEntry[] list, int i)
    {
        if (list == null || i < 0 || i >= list.Length) { return ""; }
        WrongVariantEntry w = list[i];
        return "[" + w.StateLabelCn() + "] " + w.ItemId + " (误选" + w.WrongChoice + ")";
    }

    private void SetWrongBtnVis(Button btn, WrongVariantEntry[] list, int i)
    {
        if (btn == null) { return; }
        btn.Visibility = (list != null && i < list.Length) ? Visibility.Visible : Visibility.Collapsed;
        btn.Opacity = i == _wrongSelIdx ? 1.0f : 0.72f;
    }

    private void SelectWrongSlot(int i)
    {
        if (_win.Study == null || i < 0 || i >= _win.Study.WrongItems.Length) { return; }
        _wrongSelIdx = i;
        _activeWrongItemId = _win.Study.WrongItems[i].ItemId;
        RefreshWrongPanel();
        BindingEngine.Flush();
    }

    private void JumpToCurrentPatternLab()
    {
        PatternBankEntry p = CurrentPattern();
        if (p == null) { return; }
        // Advance any pending wrong item of this pattern to State=1 (已回实验/反例)
        int i = 0;
        while (i < _win.Study.WrongItems.Length)
        {
            WrongVariantEntry w = _win.Study.WrongItems[i];
            if (w.PatternId == p.Id && w.State == 0)
            {
                w.State = 1;
                _win.Study.MarkDirty();
            }
            i = i + 1;
        }
        JumpToLabCoords(p.LabTerm, p.LabChapterId, p.LabSubMode, p.Title);
    }

    public void LoopJumpToLab()
    {
        if (_win.Study == null || _wrongSelIdx < 0 || _wrongSelIdx >= _win.Study.WrongItems.Length)
        {
            JumpToCurrentPatternLab();
            return;
        }
        WrongVariantEntry w = _win.Study.WrongItems[_wrongSelIdx];
        if (w.State == 0)
        {
            w.State = 1;
            _win.Study.MarkDirty();
        }
        JumpToLabCoords(w.LabTerm(), w.LabChapter(), w.LabSubMode(), w.MisconceptionTag != "" ? w.MisconceptionTag : w.ItemId);
    }

    public void LoopPushRetest()
    {
        if (_win.Study == null || _wrongSelIdx < 0 || _wrongSelIdx >= _win.Study.WrongItems.Length) { return; }
        WrongVariantEntry w = _win.Study.WrongItems[_wrongSelIdx];
        w.State = 2;
        _win.Study.MarkDirty();
        _activeWrongItemId = w.ItemId;
        _isRetestMode = true;

        // Locate matching pattern and pick a DIFFERENT variant index from the missed one
        int i = 0;
        while (i < _allPatterns.Length)
        {
            if (_allPatterns[i].Id == w.PatternId)
            {
                PatternBankEntry pat = _allPatterns[i];
                _chFilter = -1;
                _stateFilter = -1;
                RebuildAndRefresh();
                int j = 0;
                while (j < _filteredPatterns.Length)
                {
                    if (_filteredPatterns[j].Id == pat.Id) { _selectedIdx = j; _page = j / 6; break; }
                    j = j + 1;
                }
                int altV = 0;
                if (pat.Variants != null && pat.Variants.Length > 1)
                {
                    int vi = 0;
                    while (vi < pat.Variants.Length)
                    {
                        if (pat.Variants[vi].Id != w.ItemId) { altV = vi; break; }
                        vi = vi + 1;
                    }
                }
                _variantIdx = altV;
                _isRetestMode = true;
                RefreshList();
                RefreshDetail();
                RefreshWrongPanel();
                BindingEngine.Flush();
                return;
            }
            i = i + 1;
        }
        RefreshWrongPanel();
        BindingEngine.Flush();
    }

    private void JumpToLabCoords(int term, int chapterId, int subMode, string label)
    {
        if (term == 1 && _win.G8B != null)
        {
            _win.SetSemesterSilent(1);
            _win.G8B.OpenLab(chapterId >= 6 && chapterId <= 10 ? chapterId : 9, subMode);
            _win.TelemetryReadout = "反证任务：" + label + "（完成后点顶栏「题型/错题」进行同源复测）";
        }
        else
        {
            _win.SetSemesterSilent(0);
            int ch = chapterId >= 1 && chapterId <= 5 ? chapterId : 1;
            _win.SwitchRoute(ch);
            if (ch == 1 && _win.Ch1 != null) { _win.Ch1.SetSubMode(subMode); }
            else if (ch == 2 && _win.Ch2 != null) { _win.Ch2.SetSubMode(subMode); }
            else if (ch == 4 && _win.Ch4 != null) { _win.Ch4.SetSubMode(subMode); }
            _win.TelemetryReadout = "反证任务：" + label + "（完成后点顶栏「题型/错题」进行同源复测）";
        }
        _win.SyncUnifiedChrome();
        BindingEngine.Flush();
    }

    public void BackToCourse()
    {
        if (_win.TermMode == 1 && _win.G8B != null) { _win.G8B.OpenLesson(_win.G8B.Store.Section); }
        else if (_win.Lessons != null) { _win.Lessons.OpenLesson(_win.Study.Section); }
        else { _win.SwitchRoute(0); }
    }
}
