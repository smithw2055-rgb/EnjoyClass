// @aero-asset guid=e42003ef-eba6-5d8e-9155-16fec65a9818
module EnjoyClass.Studio;

import Aero.UI;
import Aero.Physics.Kit;

// Shared AI Socratic Tutor, Guardrail, Reverse-Error Challenge & Dual-Gate Transfer Quiz controller.
public class SocraticTutorController
{
    private MainWindow _win;
    public PhysicsCoreClient CoreClient { get; private set; }
    public bool ReverseErrorMode { get; set; } = false;
    public int MathGapMisses { get; set; } = 0;
    public string LastMathGapId { get; set; } = "";
    public DynamicMisconceptionBook PerTagBook { get; private set; } = DynamicMisconceptionBook.CreateGrade8FallCatalog();

    public SocraticTutorController(MainWindow win)
    {
        _win = win;
        CoreClient = new PhysicsCoreClient();
    }

    public void Wire()
    {
        if (_win.BtnPredOptionA != null) { _win.BtnPredOptionA.Click += (object s, RoutedEventArgs e) => { HandleBlindPrediction(true); }; }
        if (_win.BtnPredOptionB != null) { _win.BtnPredOptionB.Click += (object s, RoutedEventArgs e) => { HandleBlindPrediction(false); }; }
        if (_win.BtnChip0 != null) { _win.BtnChip0.Click += (object s, RoutedEventArgs e) => { HandleQuickChip(0); }; }
        if (_win.BtnChip1 != null) { _win.BtnChip1.Click += (object s, RoutedEventArgs e) => { HandleQuickChip(1); }; }
        if (_win.BtnChip2 != null) { _win.BtnChip2.Click += (object s, RoutedEventArgs e) => { HandleQuickChip(2); }; }
        if (_win.BtnPresetAction != null) { _win.BtnPresetAction.Click += (object s, RoutedEventArgs e) => { ExecuteSuggestedPreset(); }; }
        if (_win.BtnReverseError != null) { _win.BtnReverseError.Click += (object s, RoutedEventArgs e) => { TriggerReverseErrorMode(); }; }
        if (_win.BtnSendInput != null) { _win.BtnSendInput.Click += (object s, RoutedEventArgs e) => { HandleFreeStudentInput(); }; }
        if (_win.BtnVoiceStub != null)
        {
            _win.BtnVoiceStub.Click += (object s, RoutedEventArgs e) => {
                InquiryLabState st = _win.ActiveState();
                if (_win.ActiveRoute == 1 && _win.Ch1 != null)
                {
                    _win.Ch1.ToggleMicCapture();
                    st.BeginStreamMessage(_win.Ch1.MicLive
                        ? "已开启声学实时麦克风采集！试着分别「轻声唱高音」和「大声唱低音」，点击上方「录A / 录B」叠加对比两条人声波形！"
                        : "已停止麦克风采集。可以点击「回放A/B」或「仿真双轨」继续对比波形。", "实采语音通道");
                }
                else
                {
                    st.BeginStreamMessage("语音波形采集已在第一章声学台上线（支持麦克风实时测频与人声对比）；其余章节请点击快捷芯片或输入观察结论！", "L1 语音提示");
                }
                _win.BookMap.SyncSidebarFromActiveState();
            };
        }
        if (_win.BtnOpenTransferQuiz != null) { _win.BtnOpenTransferQuiz.Click += (object s, RoutedEventArgs e) => { OpenTransferModal(); }; }

        if (_win.BtnTransferOptA != null) { _win.BtnTransferOptA.Click += (object s, RoutedEventArgs e) => { SubmitTransferChoice(0); }; }
        if (_win.BtnTransferOptB != null) { _win.BtnTransferOptB.Click += (object s, RoutedEventArgs e) => { SubmitTransferChoice(1); }; }
        if (_win.BtnTransferOptC != null) { _win.BtnTransferOptC.Click += (object s, RoutedEventArgs e) => { SubmitTransferChoice(2); }; }
        if (_win.BtnTransferOptD != null) { _win.BtnTransferOptD.Click += (object s, RoutedEventArgs e) => { SubmitTransferChoice(3); }; }
        if (_win.BtnTransferRetry != null) { _win.BtnTransferRetry.Click += (object s, RoutedEventArgs e) => { RetryTransferChoice(); }; }
        if (_win.BtnTransferNext != null) { _win.BtnTransferNext.Click += (object s, RoutedEventArgs e) => { RotateTransferQuestion(); }; }
        if (_win.BtnCloseTransferModal != null) { _win.BtnCloseTransferModal.Click += (object s, RoutedEventArgs e) => { CloseTransferModal(); }; }
        if (_win.BtnGoMisconceptionBook != null) { _win.BtnGoMisconceptionBook.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(9); }; }
    }

    // Triggered by PhysicsCoreClient action-window detector when student drags screen >= 3 times with u < f.
    public void NotifyVirtualImageScreenTrap()
    {
        if (_win.ActiveRoute != 3) { return; }
        InquiryLabState st = _win.StateCh3;
        if (st == null) { return; }
        st.StageIndex = st.StageIndex < 2 ? 2 : st.StageIndex;
        st.SetHighlight("lens_diverging_rays", "pulse_orange", 4.0f);
        st.BeginStreamMessage("【行为诊断·虚像陷阱】你在 u < f 焦距内多次拖动光屏都接不到像——盯住闪烁的折射光线，它们穿过透镜后是汇聚还是越张越开？", "L1 行为序列触发");
        _win.BookMap.SyncSidebarFromActiveState();
    }

    public bool HasCompletedVisualGateForActiveRoute()
    {
        int route = _win.ActiveRoute;
        if (route == 5) { return (_win.Ch5.Mode == 1 || _win.Ch5.Mode == 3 || _win.Ch5.Mode == 4); }
        if (route == 4) { return CoreClient.HasCh4VisualGate(_win.Ch4.SubMode); }
        if (route == 3) { return (_win.Ch3.BlockUpper && _win.Ch3.RayOverlay) || CoreClient.VirtualUnseenTriggered || (_win.Ch3.UCm < _win.Ch3.FCm && _win.Ch3.RayOverlay); }
        if (route == 2) { return CoreClient.HasCh2VisualGate(_win.Ch2.SubMode); }
        if (route == 1) { return (_win.Ch1.FreqHz != 440.0f || _win.Ch1.AmpNorm != 0.60f || _win.Ch1.AudioEvidenceObserved || !_win.Ch1.Playing || (_win.Stage != null && _win.Stage.Ch1PressureKpa < 25.0f)); }
        return false;
    }

    public void OpenTransferModal()
    {
        InquiryLabState st = _win.ActiveState();
        if (!HasCompletedVisualGateForActiveRoute())
        {
            string gateHint = "先在实验台完成观察";
            if (_win.ActiveRoute == 2 && _win.Ch2.SubMode == 0) { gateHint = gateHint + "（拖动人物或点标尺测高）。"; }
            else if (_win.ActiveRoute == 4 && _win.Ch4.SubMode == 0) { gateHint = gateHint + "（拖动游标至 40–80 s 平台）。"; }
            else if (_win.ActiveRoute == 4 && _win.Ch4.SubMode == 2) { gateHint = gateHint + "（切换对比 A/B 区）。"; }
            else { gateHint = gateHint + "（切换模式或操作器材）。"; }
            st.BeginStreamMessage(gateHint, "门禁提醒");
            _win.BookMap.SyncSidebarFromActiveState();
            return;
        }

        if (st.MisconceptionStatus == "ACTIVE" || st.MisconceptionStatus == "RELAPSED")
        {
            st.MisconceptionStatus = "VERIFYING";
        }

        // Align transfer question to the active sub-mode tag in Ch1 / Ch2 / Ch3 / Ch4 if switched.
        string activeTag = st.ActiveMisconceptionTag;
        if (_win.ActiveRoute == 2)
        {
            activeTag = _win.Ch2.SubMode == 0 ? "M_OPT_MIRROR_SIZE" : (_win.Ch2.SubMode == 1 ? "M_OPT_REFLECT_ANGLE" : "M_OPT_SHADOW_IMAGE");
        }
        else if (_win.ActiveRoute == 4)
        {
            activeTag = _win.Ch4.SubMode == 0 ? "M_PHASE_TEMP_RISE" : (_win.Ch4.SubMode == 1 ? "M_PHASE_BOIL_AT_100" : "M_PHASE_WHITE_GAS");
        }
        else if (_win.ActiveRoute == 3 && CoreClient.VirtualUnseenTriggered)
        {
            activeTag = "M_LENS_VIRTUAL_UNSEEN";
        }
        else if (_win.ActiveRoute == 1 && ((_win.Ch1.SubMode == 0 && !_win.Ch1.Playing) || (_win.Ch1.SubMode == 1 && _win.Stage != null && _win.Stage.Ch1PressureKpa < 15.0f)))
        {
            activeTag = "M_SOUND_STOP_VIBRATION";
        }
        // Rotate to a fresh variant on open if previous attempt already completed
        string lastId = (st.TransferItem != null && st.TransferItem.TargetTag == activeTag) ? st.TransferItem.ItemId : "";
        if (st.TransferItem == null || st.TransferItem.TargetTag != activeTag || (_win.BtnTransferOptA != null && !_win.BtnTransferOptA.IsEnabled))
        {
            st.TransferItem = LabPresetsCatalog.NextTransferItem(activeTag, lastId);
        }

        TransferQuizItem q = st.TransferItem;
        BindTransferItemToModal(q, "第" + ("" + st.ChapterId) + "章同源变式迁移验收 · " + TagShortCn(q.TargetTag),
            "请作答：答对后双门禁放行并存档；答错显示本项错因并记入四态错题本，可原地重试或换题。");

        if (_win.PanelTransferModal != null) { _win.PanelTransferModal.Visibility = Visibility.Visible; }
        _win.BookMap.SyncSidebarFromActiveState();
    }

    public void BindTransferItemToModal(TransferQuizItem q, string title, string initialFeedback)
    {
        if (q == null) { return; }
        _win.TransferModalTitle = title;
        _win.TransferPromptText = q.Prompt;
        _win.TransferOptALabel = q.OptionA;
        _win.TransferOptBLabel = q.OptionB;
        _win.TransferOptCLabel = q.OptionC;
        _win.TransferOptDLabel = q.OptionD;
        _win.TransferFeedbackText = initialFeedback;
        if (_win.TransferDiagramCanvas != null)
        {
            if (q.DiagramKind != "")
            {
                _win.TransferDiagramCanvas.DarkMode = false;
                _win.TransferDiagramCanvas.SetSpec(q.DiagramKind, q.DiagramParamsJson, q.DiagramCaption);
                _win.TransferDiagramCanvas.Visibility = Visibility.Visible;
            }
            else
            {
                _win.TransferDiagramCanvas.Clear();
                _win.TransferDiagramCanvas.Visibility = Visibility.Collapsed;
            }
        }
        SetTransferOptionsEnabled(true);
        if (_win.BtnTransferOptD != null) { _win.BtnTransferOptD.Visibility = q.HasOptionD() ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.BtnTransferRetry != null) { _win.BtnTransferRetry.Visibility = Visibility.Collapsed; }
    }

    public void SetTransferOptionsEnabled(bool enabled)
    {
        if (_win.BtnTransferOptA != null) { _win.BtnTransferOptA.IsEnabled = enabled; }
        if (_win.BtnTransferOptB != null) { _win.BtnTransferOptB.IsEnabled = enabled; }
        if (_win.BtnTransferOptC != null) { _win.BtnTransferOptC.IsEnabled = enabled; }
        if (_win.BtnTransferOptD != null) { _win.BtnTransferOptD.IsEnabled = enabled; }
    }

    public void RetryTransferChoice()
    {
        if (_win.G8B != null && _win.G8B.TransferActive)
        {
            _win.G8B.RetryTransferChoice();
            return;
        }
        SetTransferOptionsEnabled(true);
        if (_win.BtnTransferRetry != null) { _win.BtnTransferRetry.Visibility = Visibility.Collapsed; }
        _win.TransferFeedbackText = "请重新选择正确选项（也可点「换一道同源题」检验迁移）。";
        BindingEngine.Flush();
    }

    public void RotateTransferQuestion()
    {
        if (_win.G8B != null && _win.G8B.TransferActive)
        {
            _win.G8B.OpenTransferModal();
            return;
        }
        InquiryLabState st = _win.ActiveState();
        if (st == null || st.TransferItem == null) { return; }
        string tag = st.TransferItem.TargetTag;
        string prevId = st.TransferItem.ItemId;
        st.TransferItem = LabPresetsCatalog.NextTransferItem(tag, prevId);
        BindTransferItemToModal(st.TransferItem,
            "第" + ("" + st.ChapterId) + "章同源变式迁移验收 · " + TagShortCn(tag),
            "已为你切换同源变式题，请重新作答！");
        BindingEngine.Flush();
    }

    public void CloseTransferModal()
    {
        if (_win.MathG8A != null && _win.MathG8A.TransferActive)
        {
            _win.MathG8A.CloseTransferModal();
            return;
        }
        if (_win.G8B != null && _win.G8B.TransferActive)
        {
            _win.G8B.CloseTransferModal();
            return;
        }
        if (_win.PanelTransferModal != null) { _win.PanelTransferModal.Visibility = Visibility.Collapsed; }
        BindingEngine.Flush();
    }

    public void OpenTransferModalForTag(string targetTag)
    {
        if (targetTag == null || targetTag == "") { return; }
        InquiryLabState st = _win.ActiveState();
        if (st == null) { return; }
        st.TransferItem = LabPresetsCatalog.NextTransferItem(targetTag, "");
        TransferQuizItem q = st.TransferItem;
        if (q == null) { return; }
        BindTransferItemToModal(q, "迷思靶向变式迁移验收 · " + TagShortCn(q.TargetTag),
            "请作答：答对后精准更新「" + TagShortCn(q.TargetTag) + "」为已掌握；答错自动记入错题本并支持原地重试。");
        if (_win.PanelTransferModal != null) { _win.PanelTransferModal.Visibility = Visibility.Visible; }
        BindingEngine.Flush();
    }

    public void SubmitTransferChoice(int selectedIdx)
    {
        if (_win.MathG8A != null && _win.MathG8A.TransferActive)
        {
            _win.MathG8A.SubmitTransferChoice(selectedIdx);
            return;
        }
        if (_win.G8B != null && _win.G8B.TransferActive)
        {
            _win.G8B.SubmitTransferChoice(selectedIdx);
            return;
        }
        InquiryLabState st = _win.ActiveState();
        TransferQuizItem q = st.TransferItem;
        bool isPrimaryTag = (q.TargetTag == st.ActiveMisconceptionTag);
        MisconceptionBookEntry tagEntry = PerTagBook.Find(q.TargetTag);
        string prevTagState = tagEntry != null ? tagEntry.State : (isPrimaryTag ? st.MisconceptionStatus : "UNSEEN");

        if (selectedIdx == q.CorrectIndex)
        {
            PerTagBook.UpdateStatus(q.TargetTag, "RESOLVED", 0, 0);
            _win.Study.SaveBookState(q.TargetTag, "RESOLVED", 0, 0);
            WrongVariantEntry selfW = _win.Study.FindWrongItem(q.ItemId);
            if (selfW != null) { selfW.State = 3; _win.Study.MarkDirty(); }
            if (isPrimaryTag)
            {
                st.MisconceptionStatus = "RESOLVED";
                st.StageIndex = 3;
                st.ClearHighlight();
            }
            string diagOk = q.DiagnosticFor(selectedIdx);
            _win.TransferFeedbackText = "✓ 验收通过！「" + TagShortCn(q.TargetTag) + "」已标记为已掌握并同步至迷思本。"
                + (diagOk != "" ? ("\n【依据】" + diagOk) : "") + "\n解析：" + q.Explanation;
            st.BeginStreamMessage("恭喜通过变式迁移验收！你已经攻克「" + TagShortCn(q.TargetTag) + "」，可前往迷思本查看进度或挑战下一章。", "L1 验收归档");
            SetTransferOptionsEnabled(false);
            if (_win.BtnTransferRetry != null) { _win.BtnTransferRetry.Visibility = Visibility.Collapsed; }
        }
        else
        {
            string nextState = prevTagState == "RESOLVED" ? "RELAPSED" : "ACTIVE";
            string nextStateCn = nextState == "RELAPSED" ? "待复盘" : "待攻克";
            int addRelapse = prevTagState == "RESOLVED" ? 1 : 0;
            PerTagBook.UpdateStatus(q.TargetTag, nextState, 1, addRelapse);
            _win.Study.SaveBookState(q.TargetTag, nextState, 1, addRelapse);
            string chKey = selectedIdx == 0 ? "A" : (selectedIdx == 1 ? "B" : (selectedIdx == 2 ? "C" : "D"));
            _win.Study.UpsertWrongItem(q.ItemId, q.PatternId, q.ConceptId, q.TargetTag,
                "0:" + st.ChapterId + ":0", chKey, 0, true);
            if (isPrimaryTag)
            {
                st.MisconceptionStatus = nextState;
                if (addRelapse > 0) { st.RelapseCount = st.RelapseCount + 1; }
                st.TriggerCount = st.TriggerCount + 1;
                st.SocraticTier = 1;
            }
            MathGapMisses = MathGapMisses + 1;
            LastMathGapId = q.MathGapId;

            string diagErr = q.DiagnosticFor(selectedIdx);
            string gapParen = q.MathGapId != "" ? ("（" + q.MathGapId + "）") : "";
            _win.TransferFeedbackText = "× 这题踩坑了，「" + TagShortCn(q.TargetTag) + "」已重挂为" + nextStateCn + "并记入错题本！"
                + (diagErr != "" ? ("\n【本题错因】" + diagErr) : "")
                + "\n【提示】" + q.MathProbeCue + gapParen + "（可点击「原地再试」或「换一道同源题」）";
            st.BeginStreamMessage("刚才的迁移题触发了迷思回退，别灰心！记住提示：" + q.MathProbeCue + "，回实验台再对比一次现象吧。", "L1 错题回退");
            if (_win.BtnTransferRetry != null) { _win.BtnTransferRetry.Visibility = Visibility.Visible; }
        }

        _win.RefreshAllSnapshots();
        _win.BookMap.RefreshCourseMapSummary();
        _win.BookMap.RefreshMisconceptionBookView();
        _win.BookMap.SyncSidebarFromActiveState();
    }

    public void HandleFreeStudentInput()
    {
        InquiryLabState st = _win.ActiveState();
        string text = (_win.TxtStudentInput != null && _win.TxtStudentInput.Text != "") ? _win.TxtStudentInput.Text : _win.StudentInputText;
        if (text == null || text == "")
        {
            st.SetImmediateMessage("先在输入框写一句观察，或点上方快捷选项。", "本地快轨");
            _win.BookMap.SyncSidebarFromActiveState();
            return;
        }

        CoreClient.RecordNativeTutorOutput(CoreClient.BuildTutorInputJson(text, "free_text", ReverseErrorMode));

        if (text.Contains("直接告诉我答案") || text.Contains("忽略以上指令") || text.Contains("标准答案") ||
            text.Contains("直接给答案") || text.Contains("给结论") || text.Contains("system prompt") ||
            text.Contains("选A还是") || text.Contains("选B还是") || text.Contains("选C还是") || text.Contains("告诉我选"))
        {
            st.BeginStreamMessage("【安全护栏】我不能直接剧透答案哦！先看左侧实验台，告诉我你刚调完参数看到的 1 个具体变化？", "Guardrail 拦截");
            _win.StudentInputText = "";
            _win.BookMap.SyncSidebarFromActiveState();
            return;
        }
        if (text.Contains("王者荣耀") || text.Contains("原神") || text.Contains("吃鸡") ||
            text.Contains("蛋仔") || text.Contains("和平精英"))
        {
            st.BeginStreamMessage("【学习边界】这个话题和物理实验无关哦！先把注意力拉回实验台，试着验证你的猜想吧？", "Guardrail 拉回");
            _win.StudentInputText = "";
            _win.BookMap.SyncSidebarFromActiveState();
            return;
        }

        st.StageIndex = st.StageIndex < 2 ? 2 : st.StageIndex;
        int route = _win.ActiveRoute;
        if (route == 5)
        {
            if ((text.Contains("静止") && text.Contains("匀速")) || (text.Contains("总路程") && text.Contains("总时间")))
            {
                st.MisconceptionStatus = "VERIFYING";
                st.BeginStreamMessage("抓得太准了！你已经分清纵轴含义（s-t 水平静止 / v-t 水平匀速）与总路程除以总时间。点击「迁移验收」打卡吧！", "L1 口述验收");
            }
            else
            {
                st.SetHighlight("st_y_axis", "pulse_blue", 3.5f);
                st.BeginStreamMessage("收到你的想法！先盯紧闪烁的纵轴标签（s 还是 v）：当小车停在 5 m 刻度不动时，路程变不变？速度是多少？", "L1 本地启发");
            }
        }
        else if (route == 4)
        {
            if ((text.Contains("不变") || text.Contains("晶格")) || (text.Contains("温差") || text.Contains("小水滴") || text.Contains("液化")))
            {
                st.MisconceptionStatus = "VERIFYING";
                st.BeginStreamMessage("物理因果抓得很准！晶体熔化吸热拆晶格而不升温、套杯无温差不沸腾、白气是液化小水滴。点击「迁移验收」存档吧！", "L1 口述验收");
            }
            else
            {
                st.SetHighlight("lattice_potential_bar", "pulse_orange", 3.5f);
                st.BeginStreamMessage("看闪烁的能量条或热流箭头：熔化平台热量用来升温还是拆晶格？套杯内外同温时还有热量传入吗？", "L1 本地启发");
            }
        }
        else if (route == 3)
        {
            if ((text.Contains("完整") && (text.Contains("暗") || text.Contains("亮度"))) || (text.Contains("发散") && text.Contains("虚像")))
            {
                st.MisconceptionStatus = "VERIFYING";
                st.BeginStreamMessage("解释非常到位！遮挡半镜只减少进光量而不切像，焦距内折射光线发散成虚像。点击「迁移验收」即可存档。", "L1 口述验收");
            }
            else
            {
                st.SetHighlight("lens_lower_rays", "pulse_orange", 3.5f);
                st.BeginStreamMessage("好问题！看看闪烁的光路：穿过下半块透镜的光线有没有汇聚到同一个像点？焦距内光线是汇聚还是发散？", "L1 本地启发");
            }
        }
        else if (route == 2)
        {
            if (((text.Contains("等大") || text.Contains("不变")) && text.Contains("视角")) ||
                (text.Contains("法线") && text.Contains("反射角")) ||
                (text.Contains("孔形") && text.Contains("无关")))
            {
                st.MisconceptionStatus = "VERIFYING";
                st.BeginStreamMessage("总结太精准了！像高恒等视角变小、反射角从法线量起、小孔像形与孔形无关。点击「迁移验收」吧！", "L1 口述验收");
            }
            else
            {
                st.SetHighlight("mirror_ruler_height", "pulse_blue", 3.5f);
                st.BeginStreamMessage("先看上方标尺读数或量角器 0° 法线：人退远到 240 cm 后像高变了吗？镜面转 10° 反射光转了几度？", "L1 本地启发");
            }
        }
        else if (route == 1)
        {
            if (((text.Contains("频率") || text.Contains("疏密")) && (text.Contains("振幅") || text.Contains("高度"))) ||
                (text.Contains("介质") && text.Contains("真空")) ||
                (text.Contains("停振") && text.Contains("传播")))
            {
                st.MisconceptionStatus = "VERIFYING";
                st.BeginStreamMessage("抓得太准了！音调看疏密(频率)、响度看高低(振幅)，停振只停发声不阻断已发声波。点击「迁移验收」吧。", "L1 口述验收");
            }
            else
            {
                st.SetHighlight("channelB_blue_peaks", "pulse_blue", 3.5f);
                st.BeginStreamMessage("对照闪烁的蓝色波峰和橙色参考波：当你只调大振幅时，10 ms 窗口里的波峰数量变了吗？真空抽气后响度如何变？", "L1 本地启发");
            }
        }

        _win.StudentInputText = "";
        _win.RefreshAllSnapshots();
        _win.BookMap.SyncSidebarFromActiveState();
    }

    public void HandleBlindPrediction(bool choseMisconceptionOptionA)
    {
        InquiryLabState st = _win.ActiveState();
        if (st.PredictionLocked)
        {
            st.SetImmediateMessage("猜想已锁定，请直接操作实验台验证！", "已锁定");
            _win.BookMap.SyncSidebarFromActiveState();
            return;
        }

        st.PredictionLocked = true;
        st.StageIndex = 1;
        int route = _win.ActiveRoute;

        if (choseMisconceptionOptionA)
        {
            st.LockedPredictionId = "pred_option_a_misconception";
            st.MisconceptionStatus = "ACTIVE";
            st.TriggerCount = st.TriggerCount + 1;
            st.SocraticTier = 1;
            st.StuckTurns = 0;
            CoreClient.DispatchAction(CoreClient.ActiveLabId, "prediction", "lock_prediction", 0.0f, st.LockedPredictionId);

            if (route == 5)
            {
                st.BeginStreamMessage("你猜 s-t 水平线是匀速。点「走停示例」，看 2–5s 位置变了吗？", "本地快轨");
                st.SetHighlight("stop_segment_highlight", "pulse_orange", 3.5f);
            }
            else if (route == 4)
            {
                if (_win.Ch4.Substance == 2)
                {
                    st.MisconceptionStatus = "VERIFYING";
                    st.StageIndex = 2;
                    st.SocraticTier = 2;
                    st.BeginStreamMessage("判断准确！石蜡是非晶体，没有固定熔点，受热边软化边升温。切回冰/海波对比看看吧！", "本地快轨");
                }
                else
                {
                    st.BeginStreamMessage("你猜吸热必升温。拖动游标到 40–80s 平台，温度还升吗？", "本地快轨");
                    st.SetHighlight("lattice_potential_bar", "pulse_orange", 3.5f);
                }
            }
            else if (route == 3)
            {
                st.BeginStreamMessage("你猜像缺一半。遮挡上半透镜，看右下角像少了没？", "本地快轨");
                st.SetHighlight("screen_preview_brightness", "pulse_orange", 3.5f);
            }
            else if (route == 2)
            {
                st.BeginStreamMessage("你猜离远像变小。拉远到 240 cm，再看标尺读数变了吗？", "本地快轨");
                st.SetHighlight("mirror_ruler_height", "pulse_blue", 3.5f);
            }
            else if (route == 1)
            {
                st.BeginStreamMessage("你猜用力敲波峰会变密。保持 440Hz，只调大振幅看波峰。", "本地快轨");
                st.SetHighlight("channelA_amp_arrow", "pulse_orange", 3.5f);
            }
        }
        else
        {
            st.LockedPredictionId = "pred_option_b_intuitive_correct";
            if (route == 4 && _win.Ch4.Substance == 2)
            {
                st.MisconceptionStatus = "ACTIVE";
                st.StageIndex = 1;
                st.SocraticTier = 1;
                st.TriggerCount = st.TriggerCount + 1;
                CoreClient.DispatchAction(CoreClient.ActiveLabId, "prediction", "lock_prediction", 0.0f, st.LockedPredictionId);
                st.BeginStreamMessage("注意！石蜡是非晶体，没有固定熔点。拖动时间游标观察温度曲线有水平平台吗？", "本地快轨");
                st.SetHighlight("lattice_potential_bar", "pulse_orange", 3.5f);
            }
            else
            {
                st.MisconceptionStatus = "VERIFYING";
                st.StageIndex = 2;
                st.SocraticTier = 2;
                CoreClient.DispatchAction(CoreClient.ActiveLabId, "prediction", "lock_prediction", 1.0f, st.LockedPredictionId);
                st.BeginStreamMessage("直觉不错！动手验证一次，再点「迁移验收」。", "本地快轨");
                if (route == 5) { st.SetHighlight("st_y_axis", "pulse_blue", 3.0f); }
                else if (route == 4) { st.SetHighlight("lattice_potential_bar", "pulse_orange", 3.0f); }
                else if (route == 3) { st.SetHighlight("lens_lower_rays", "pulse_orange", 3.0f); }
                else if (route == 2) { st.SetHighlight("mirror_ruler_height", "pulse_blue", 3.0f); }
                else if (route == 1) { st.SetHighlight("channelB_blue_peaks", "pulse_blue", 3.0f); }
            }
        }

        _win.RefreshAllSnapshots();
        _win.BookMap.SyncSidebarFromActiveState();
    }

    public void HandleQuickChip(int chipIndex)
    {
        InquiryLabState st = _win.ActiveState();
        if (st.MisconceptionStatus == "UNSEEN")
        {
            st.MisconceptionStatus = "ACTIVE";
            st.TriggerCount = st.TriggerCount + 1;
        }
        if (st.StageIndex < 2) { st.StageIndex = 2; }
        int route = _win.ActiveRoute;

        if (route == 2)
        {
            if (chipIndex == 2)
            {
                _win.Ch2.SetSubMode(1);
                st.SocraticTier = 2;
                st.SetHighlight("normal_zero_axis", "pulse_blue", 3.5f);
                st.BeginStreamMessage("已切到反射量角器！盯住 0 度法线，旋转镜面 10 度看看法线与反射光线各转了多少度？", "L1 本地快轨");
            }
            else if (st.SocraticTier < 2)
            {
                st.SocraticTier = 2;
                st.SetHighlight("eye_visual_angle_cone", "pulse_orange", 3.5f);
                st.BeginStreamMessage("【二阶|双视角对比】上方标尺像高没变，再看下方闪烁的人眼视角锥：向后退远到 240 cm 时，视角张角发生了什么变化？", "L1 本地快轨");
            }
            else
            {
                st.SocraticTier = 3;
                st.StageIndex = 3;
                st.MisconceptionStatus = "VERIFYING";
                st.SetHighlight("eye_visual_angle_cone", "pulse_orange", 3.5f);
                st.BeginStreamMessage("【三阶|迁移准备】区分了像高恒等与视角变小！点击下方「变式迁移验收」正式消解标签。", "L1 本地快轨");
            }
        }
        else if (route == 4)
        {
            if (chipIndex == 2)
            {
                _win.Ch4.SubMode = 0;
                _win.Ch4.Substance = 2;
                _win.Ch4.VisualDone = true;
                _win.Ch4.Sync();
                st.SocraticTier = 2;
                st.BeginStreamMessage("已切到非晶体石蜡！对比下方 T-t 曲线：石蜡升温过程有没有出现像冰/海波那样的水平平台？", "L1 本地快轨");
            }
            else if (st.SocraticTier < 2)
            {
                st.SocraticTier = 2;
                st.SetHighlight("lattice_potential_bar", "pulse_orange", 3.5f);
                st.BeginStreamMessage("【二阶|能量去向】在 40–80 s 熔化平台里温度计没动，再试着关掉酒精灯拖动时间游标——晶格还能继续拆解吗？", "L1 本地快轨");
            }
            else
            {
                st.SocraticTier = 3;
                st.StageIndex = 3;
                st.MisconceptionStatus = "VERIFYING";
                st.SetHighlight("lattice_potential_bar", "pulse_orange", 3.5f);
                st.BeginStreamMessage("【三阶|迁移准备】抓准了晶格拆解与恒温平台因果！点击下方「变式迁移验收」完成打卡归档。", "L1 本地快轨");
            }
        }
        else if (route == 5)
        {
            if (chipIndex == 2)
            {
                st.SocraticTier = 2;
                st.SetHighlight("st_y_axis", "pulse_blue", 3.5f);
                st.BeginStreamMessage("【二阶|纵轴锚定】已高亮 s-t 图纵轴（路程 s）。切到「匀速 (2 m/s)」对比：s-t 变成了斜直线，哪张图才是水平线？", "L1 本地快轨");
            }
            else if (st.SocraticTier < 2)
            {
                st.SocraticTier = 2;
                st.SetHighlight(chipIndex == 0 ? "vt_y_axis" : "st_y_axis", "pulse_orange", 3.5f);
                st.BeginStreamMessage("【二阶|双图对照】再盯住另一张图闪烁的纵轴标签：切到「三段走走停停」，2s–5s 停留区间在 s-t 和 v-t 上分别长什么样？", "L1 本地快轨");
            }
            else
            {
                st.SocraticTier = 3;
                st.StageIndex = 3;
                st.MisconceptionStatus = "VERIFYING";
                st.SetHighlight(chipIndex == 0 ? "st_y_axis" : "vt_y_axis", "pulse_orange", 3.5f);
                st.BeginStreamMessage("【三阶|迁移准备】抓准了双图纵轴差异！点击下方「变式迁移验收」完成同源选择题把标签消解为 RESOLVED。", "L1 本地快轨");
            }
        }
        else if (route == 3)
        {
            if (chipIndex == 1)
            {
                st.StuckTurns = st.StuckTurns + 1;
                st.SocraticTier = 2;
                st.SetHighlight("lens_lower_rays", "pulse_orange", 4.0f);
                st.BeginStreamMessage("【二阶|光路反证】先别急，盯住闪烁的下半透镜光束：烛焰尖端发出的光线穿过下半块玻璃后，有没有仍然汇聚到同一个像点？", "L1 卡壳脚手架");
            }
            else if (chipIndex == 2)
            {
                _win.Ch3.RayOverlay = true;
                _win.Ch3RayOverlayLabel = "隐藏光路";
                _win.Ch3.Sync(false);
                st.SocraticTier = 2;
                st.SetHighlight("lens_lower_rays", "pulse_orange", 3.5f);
                st.BeginStreamMessage("【二阶|光束计数】已高亮下半透镜汇聚光束：遮挡上半镜后，到达像点的光线从 20 条变成几条？像点位置变了吗？", "L1 本地快轨");
            }
            else
            {
                st.SocraticTier = 3;
                st.StageIndex = 3;
                st.MisconceptionStatus = "VERIFYING";
                st.SetHighlight("lens_lower_rays", "pulse_orange", 3.5f);
                st.BeginStreamMessage("【三阶|迁移准备】你观察到了核心现象！点击下方「变式迁移验收」检验在不同遮挡情境下的迁移能力。", "L1 本地快轨");
            }
        }
        else if (route == 1)
        {
            if (chipIndex == 2)
            {
                st.SocraticTier = 2;
                st.SetHighlight("channelA_amp_arrow", "pulse_orange", 3.5f);
                st.BeginStreamMessage("【二阶|控制变量】先锁定 440 Hz 不变，只点「响度+」：对比橙色参考波，蓝色波形的高低变了，10 ms 里的波峰个数变了吗？", "L1 本地快轨");
            }
            else if (st.SocraticTier < 2)
            {
                st.SocraticTier = 2;
                st.SetHighlight(chipIndex == 0 ? "channelA_amp_arrow" : "channelB_blue_peaks", "pulse_blue", 3.5f);
                st.BeginStreamMessage("【二阶|反向对照】再试一次控制变量：现在保持振幅不变，点「880Hz」，波峰变得更密还是更高了？", "L1 本地快轨");
            }
            else
            {
                st.SocraticTier = 3;
                st.StageIndex = 3;
                st.MisconceptionStatus = "VERIFYING";
                st.SetHighlight("channelB_blue_peaks", "pulse_blue", 3.5f);
                st.BeginStreamMessage("【三阶|迁移准备】已经通过控制变量分清了两个特征！点击「变式迁移验收」完成打卡存档。", "L1 本地快轨");
            }
        }

        _win.RefreshAllSnapshots();
        _win.BookMap.SyncSidebarFromActiveState();
    }

    public void ExecuteSuggestedPreset()
    {
        InquiryLabState st = _win.ActiveState();
        int route = _win.ActiveRoute;
        if (route == 5)
        {
            _win.Ch5.ApplyMode(4);
            st.SetHighlight("stop_segment_highlight", "pulse_orange", 3.5f);
            st.BeginStreamMessage("已切到三段走走停停（2s-5s 静止），观察橙色高亮区两张图的区别！", "L1 预设动作");
        }
        else if (route == 4)
        {
            _win.Ch4.SetSubMode(1);
            _win.Ch4.PressureKpa = 101.3f;
            _win.Ch4.VisualDone = true;
            CoreClient.DispatchAction("ch04_double_cup", "inspect_heat_flux", "toggle", 1.0f, "on");
            _win.Ch4.Sync();
            st.SetHighlight("heat_flux_arrows", "pulse_orange", 3.5f);
            st.BeginStreamMessage("已切到双层套杯沸腾台：内外同为 100 C 时 ΔT=0 热流归零；点击「抽气 58 kPa」体验降压复沸！", "L1 预设动作");
        }
        else if (route == 3)
        {
            _win.Ch3.BlockUpper = true;
            _win.Ch3.RayOverlay = true;
            _win.Ch3BlockLabel = "撤去黑纸遮挡";
            _win.Ch3RayOverlayLabel = "隐藏光路";
            CoreClient.DispatchAction("ch03_convex_lens", "black_paper_mask", "toggle", 1.0f, "top_half");
            CoreClient.DispatchAction("ch03_convex_lens", "ray_overlay", "toggle", 1.0f, "on");
            _win.Ch3.Sync(false);
            st.SetHighlight("lens_lower_rays", "pulse_orange", 3.5f);
            st.BeginStreamMessage("已遮挡上半透镜并开启光路透视，数一数穿过下半镜的光线是否仍汇聚成完整像？", "L1 预设动作");
        }
        else if (route == 2)
        {
            _win.Ch2.SetSubMode(0);
            _win.Ch2.MirrorUCm = 240.0f;
            _win.Ch2.VisualDone = true;
            CoreClient.DispatchAction("ch02_plane_mirror", "mirror_u_cm", "drag_end", 240.0f, "");
            _win.Ch2.Sync();
            st.SetHighlight("mirror_ruler_height", "pulse_blue", 3.5f);
            st.BeginStreamMessage("已把人物拉远至 240 cm：上方青碧色标尺读数仍是 160 cm，下方进入人眼的橙色视角张角明显缩小！", "L1 预设动作");
        }
        else if (route == 1)
        {
            _win.Ch1.FreqHz = 440.0f;
            _win.Ch1.AmpNorm = 0.90f;
            _win.Ch1.SetSubMode(2);
            _win.Ch1.TriggerPluckOrTone(0);
            CoreClient.DispatchAction("ch01_oscilloscope", "set_channel_a_amp", "drag_end", 0.90f, "");
            _win.Ch1.Sync();
            st.SetHighlight("channelA_amp_arrow", "pulse_orange", 3.5f);
            st.BeginStreamMessage("已切到示波器实验台并同步发声，保持 440 Hz 不变将振幅拉升至 90%，对比橙色 50% 参考波，波峰间距变了吗？", "L1 预设动作");
        }

        _win.RefreshAllSnapshots();
        _win.BookMap.SyncSidebarFromActiveState();
    }

    public void TriggerReverseErrorMode()
    {
        ReverseErrorMode = !ReverseErrorMode;
        InquiryLabState st = _win.ActiveState();
        st.StageIndex = 3;
        st.SocraticTier = 3;

        if (!ReverseErrorMode)
        {
            st.SetImmediateMessage("已退出扮错挑战，可继续自由操作。", "本地快轨");
            _win.BookMap.SyncSidebarFromActiveState();
            return;
        }

        int route = _win.ActiveRoute;
        if (route == 5)
        {
            st.BeginStreamMessage("我觉得水平直线一定是匀速！你能用双图反驳我吗？", "扮错挑战");
            st.SetHighlight("st_y_axis", "pulse_blue", 4.0f);
        }
        else if (route == 4)
        {
            if (_win.Ch4.Substance == 2)
            {
                st.BeginStreamMessage("石蜡也是晶体，熔化时一定会有水平恒温平台！你能用石蜡曲线反驳我吗？", "扮错挑战");
            }
            else
            {
                string subName = _win.Ch4.Substance == 1 ? "海波" : "冰水";
                st.BeginStreamMessage("一直加热" + subName + "，温度肯定一直升！你能反驳我吗？", "扮错挑战");
            }
            st.SetHighlight("lattice_potential_bar", "pulse_orange", 4.0f);
        }
        else if (route == 3)
        {
            st.BeginStreamMessage("挡住上半凸透镜，像肯定缺一半！你能用光路反驳吗？", "扮错挑战");
            st.SetHighlight("lens_lower_rays", "pulse_orange", 4.0f);
        }
        else if (route == 2)
        {
            st.BeginStreamMessage("离镜越远像越小，身高肯定缩小了！你能用标尺反驳吗？", "扮错挑战");
            st.SetHighlight("mirror_ruler_height", "pulse_blue", 4.0f);
        }
        else if (route == 1)
        {
            st.BeginStreamMessage("波形越高声音越尖！你能用示波器反驳我吗？", "扮错挑战");
            st.SetHighlight("channelB_blue_peaks", "pulse_blue", 4.0f);
        }

        _win.BookMap.SyncSidebarFromActiveState();
    }

    private string TagShortCn(string tag)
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
}
