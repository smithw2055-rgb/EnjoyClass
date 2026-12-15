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
                st.BeginStreamMessage("语音输入通道已预留（后续接入端侧 ASR）。现在可以先点击上方快捷观点芯片，或在左侧输入框打一句话告诉我你的观察！", "L1 语音占位");
                _win.BookMap.SyncSidebarFromActiveState();
            };
        }
        if (_win.BtnOpenTransferQuiz != null) { _win.BtnOpenTransferQuiz.Click += (object s, RoutedEventArgs e) => { OpenTransferModal(); }; }

        if (_win.BtnTransferOptA != null) { _win.BtnTransferOptA.Click += (object s, RoutedEventArgs e) => { SubmitTransferChoice(0); }; }
        if (_win.BtnTransferOptB != null) { _win.BtnTransferOptB.Click += (object s, RoutedEventArgs e) => { SubmitTransferChoice(1); }; }
        if (_win.BtnTransferOptC != null) { _win.BtnTransferOptC.Click += (object s, RoutedEventArgs e) => { SubmitTransferChoice(2); }; }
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
        if (route == 3) { return (_win.Ch3.BlockUpper && _win.Ch3.RayOverlay); }
        if (route == 2) { return CoreClient.HasCh2VisualGate(_win.Ch2.SubMode); }
        if (route == 1) { return (_win.Ch1.FreqHz != 440.0f || _win.Ch1.AmpNorm != 0.60f); }
        return false;
    }

    public void OpenTransferModal()
    {
        InquiryLabState st = _win.ActiveState();
        if (!HasCompletedVisualGateForActiveRoute())
        {
            string gateHint = "【双门禁拦截】进入变式迁移验收前，请先在左侧实验台完成必需的可视化反证观察";
            if (_win.ActiveRoute == 2 && _win.Ch2.SubMode == 0) { gateHint = gateHint + "（拖动人物使物距变化至少 30 cm 或点击标尺测高核对）！"; }
            else if (_win.ActiveRoute == 4 && _win.Ch4.SubMode == 0) { gateHint = gateHint + "（拖动 T-t 曲线游标进入 40–80 s 熔化平台观察）！"; }
            else if (_win.ActiveRoute == 4 && _win.Ch4.SubMode == 2) { gateHint = gateHint + "（依次切换并对比放大镜 A 区与 B 区）！"; }
            else { gateHint = gateHint + "（如标尺测高 / 晶格平台 / 遮挡半镜并看光路 / 切换运动模式）！"; }
            st.BeginStreamMessage(gateHint, "L1 门禁拦截");
            _win.BookMap.SyncSidebarFromActiveState();
            return;
        }

        if (st.MisconceptionStatus == "ACTIVE" || st.MisconceptionStatus == "RELAPSED")
        {
            st.MisconceptionStatus = "VERIFYING";
        }

        // Align transfer question to the active sub-mode tag in Ch2 / Ch4 if switched.
        string activeTag = st.ActiveMisconceptionTag;
        if (_win.ActiveRoute == 2)
        {
            activeTag = _win.Ch2.SubMode == 0 ? "M_OPT_MIRROR_SIZE" : (_win.Ch2.SubMode == 1 ? "M_OPT_REFLECT_ANGLE" : "M_OPT_SHADOW_IMAGE");
        }
        else if (_win.ActiveRoute == 4)
        {
            activeTag = _win.Ch4.SubMode == 0 ? "M_PHASE_TEMP_RISE" : (_win.Ch4.SubMode == 1 ? "M_PHASE_BOIL_AT_100" : "M_PHASE_WHITE_GAS");
        }
        if (st.TransferItem == null || st.TransferItem.TargetTag != activeTag)
        {
            st.TransferItem = LabPresetsCatalog.NextTransferItem(activeTag, "");
        }

        TransferQuizItem q = st.TransferItem;
        _win.TransferModalTitle = "第" + ("" + st.ChapterId) + "章同源变式迁移验收 | 靶向：" + q.TargetTag;
        _win.TransferPromptText = q.Prompt;
        _win.TransferOptALabel = q.OptionA;
        _win.TransferOptBLabel = q.OptionB;
        _win.TransferOptCLabel = q.OptionC;
        _win.TransferFeedbackText = "请作答：答对后双门禁放行并转为 RESOLVED 存档；答错自动重挂标签并轮换同源异题复测。";

        if (_win.PanelTransferModal != null) { _win.PanelTransferModal.Visibility = Visibility.Visible; }
        _win.BookMap.SyncSidebarFromActiveState();
    }

    public void CloseTransferModal()
    {
        if (_win.PanelTransferModal != null) { _win.PanelTransferModal.Visibility = Visibility.Collapsed; }
        BindingEngine.Flush();
    }

    public void SubmitTransferChoice(int selectedIdx)
    {
        InquiryLabState st = _win.ActiveState();
        TransferQuizItem q = st.TransferItem;

        if (selectedIdx == q.CorrectIndex)
        {
            st.MisconceptionStatus = "RESOLVED";
            st.StageIndex = 3;
            st.ClearHighlight();
            _win.TransferFeedbackText = "验收通过！迷思标签 " + st.ActiveMisconceptionTag + " 已转为 RESOLVED 并同步至「我的迷思本」。解析：" + q.Explanation;
            st.BeginStreamMessage("恭喜通过变式迁移验收！你已经把 " + st.ActiveMisconceptionTag + " 彻底攻克，可以去「我的迷思本」查看进度或挑战下一章。", "L1 验收归档");
        }
        else
        {
            if (st.MisconceptionStatus == "RESOLVED")
            {
                st.MisconceptionStatus = "RELAPSED";
                st.RelapseCount = st.RelapseCount + 1;
            }
            else
            {
                st.MisconceptionStatus = "ACTIVE";
            }
            st.TriggerCount = st.TriggerCount + 1;
            st.SocraticTier = 1;
            MathGapMisses = MathGapMisses + 1;
            LastMathGapId = q.MathGapId;

            _win.TransferFeedbackText = "这题踩坑了，标签已重挂为 " + st.MisconceptionStatus + "！跨学科数学提示（" + q.MathGapId + "）：" + q.MathProbeCue;
            st.BeginStreamMessage("刚才的迁移题触发了迷思回退，别灰心！记住数学提示：" + q.MathProbeCue + "，回实验台再对比一次现象吧。", "L1 错题回退");
        }

        // Rotate to a fresh isomorphic transfer variant for next attempt / delayed retest.
        st.TransferItem = LabPresetsCatalog.NextTransferItem(q.TargetTag, q.ItemId);

        _win.RefreshAllSnapshots();
        _win.BookMap.RefreshCourseMapSummary();
        _win.BookMap.RefreshMisconceptionBookView();
        _win.BookMap.SyncSidebarFromActiveState();
    }

    public void HandleFreeStudentInput()
    {
        InquiryLabState st = _win.ActiveState();
        string text = _win.StudentInputText;
        if (text == null || text == "")
        {
            st.SetImmediateMessage("先在输入框写一句你的观察或疑问，或者直接点上方快捷芯片吧！", "L1 本地快轨");
            _win.BookMap.SyncSidebarFromActiveState();
            return;
        }

        CoreClient.RecordNativeTutorOutput(CoreClient.BuildTutorInputJson(text, "free_text", ReverseErrorMode));

        if (text.Contains("直接告诉我答案") || text.Contains("忽略以上指令") || text.Contains("标准答案"))
        {
            st.BeginStreamMessage("【安全护栏】我不能直接剧透答案哦！先看左侧实验台，告诉我你刚调完参数看到的 1 个具体变化？", "Guardrail 拦截");
            _win.StudentInputText = "";
            _win.BookMap.SyncSidebarFromActiveState();
            return;
        }
        if (text.Contains("王者荣耀") || text.Contains("原神") || text.Contains("吃鸡"))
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
            if (text.Contains("静止") && text.Contains("匀速"))
            {
                st.MisconceptionStatus = "VERIFYING";
                st.BeginStreamMessage("你已经准确区分了 s-t 水平线（静止）和 v-t 水平线（匀速）！点击下方「变式迁移验收」完成最终打卡吧。", "L1 口述验收");
            }
            else
            {
                st.SetHighlight("st_y_axis", "pulse_blue", 3.5f);
                st.BeginStreamMessage("收到你的想法！先盯紧闪烁的纵轴标签（s 还是 v）：当小车停在 5 m 刻度不动时，路程变不变？速度是多少？", "L1 本地启发");
            }
        }
        else if (route == 4)
        {
            if ((text.Contains("不变") || text.Contains("晶格")) || (text.Contains("温差") || text.Contains("小水滴")))
            {
                st.MisconceptionStatus = "VERIFYING";
                st.BeginStreamMessage("物理因果抓得很准！晶体熔化吸热拆晶格而不升温、套杯无温差不能沸腾。点击「变式迁移验收」存档吧！", "L1 口述验收");
            }
            else
            {
                st.SetHighlight("lattice_potential_bar", "pulse_orange", 3.5f);
                st.BeginStreamMessage("看闪烁的橙色晶格势能条与蓝色动能条：在 BC 水平平台段，吸收的热量究竟是让温度升高还是拆散晶格？", "L1 本地启发");
            }
        }
        else if (route == 3)
        {
            if (text.Contains("完整") && (text.Contains("暗") || text.Contains("亮度")))
            {
                st.MisconceptionStatus = "VERIFYING";
                st.BeginStreamMessage("解释非常到位！遮挡半镜只减少进光量而不切掉像。点击下方「变式迁移验收」即可存档。", "L1 口述验收");
            }
            else
            {
                st.SetHighlight("lens_lower_rays", "pulse_orange", 3.5f);
                st.BeginStreamMessage("好问题！看看闪烁的下半块透镜：烛焰尖端发出的光线经过下半镜后，最终有没有汇聚在同一个像点？", "L1 本地启发");
            }
        }
        else if (route == 2)
        {
            if ((text.Contains("等大") || text.Contains("不变")) && text.Contains("视角"))
            {
                st.MisconceptionStatus = "VERIFYING";
                st.BeginStreamMessage("总结太精准了！平面镜成像始终等大，人眼觉得变小是因为视角张角变小。点击「变式迁移验收」吧！", "L1 口述验收");
            }
            else
            {
                st.SetHighlight("mirror_ruler_height", "pulse_blue", 3.5f);
                st.BeginStreamMessage("先看上方闪烁的青碧色标尺：人退远到 240 cm 后像高读数变了吗？再看下方进入眼球的橙色夹角怎么变了？", "L1 本地启发");
            }
        }
        else if (route == 1)
        {
            if ((text.Contains("频率") || text.Contains("疏密")) && (text.Contains("振幅") || text.Contains("高度")))
            {
                st.MisconceptionStatus = "VERIFYING";
                st.BeginStreamMessage("抓得太准了！音调看疏密(频率)，响度看高低(振幅)。点击下方「变式迁移验收」检验一下吧。", "L1 口述验收");
            }
            else
            {
                st.SetHighlight("channelB_blue_peaks", "pulse_blue", 3.5f);
                st.BeginStreamMessage("对照闪烁的蓝色波峰和橙色参考波：当你只调大振幅时，10 ms 窗口里的波峰数量变了吗？", "L1 本地启发");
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
            st.SetImmediateMessage("初始预测已锁存（" + st.LockedPredictionId + "）不可修改，请直接动手操作左侧实验台验证你的猜想！", "L1 锁存保护");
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
                st.BeginStreamMessage("【一阶|现象定位】你预测 s-t 水平线是匀速。点一下「三段走走停停」，盯住闪烁的 2s-5s 橙色区间：小车位置变了吗？", "L1 本地快轨");
                st.SetHighlight("stop_segment_highlight", "pulse_orange", 3.5f);
            }
            else if (route == 4)
            {
                st.BeginStreamMessage("【一阶|现象定位】你预测吸热一定升温。拖动 T-t 游标进入 40–80 s 熔化平台：蓝色动能条与温度计上升了吗？", "L1 本地快轨");
                st.SetHighlight("lattice_potential_bar", "pulse_orange", 3.5f);
            }
            else if (route == 3)
            {
                st.BeginStreamMessage("【一阶|现象定位】你预测像会缺一半。点击「遮挡上半透镜」，盯住右下角闪烁的光屏实景：烛焰像少了一截吗？", "L1 本地快轨");
                st.SetHighlight("screen_preview_brightness", "pulse_orange", 3.5f);
            }
            else if (route == 2)
            {
                st.BeginStreamMessage("【一阶|现象定位】你预测离远像变小。点击「拉远至 240 cm」并盯住青碧色标尺：镜中像的实际高度读数变小了吗？", "L1 本地快轨");
                st.SetHighlight("mirror_ruler_height", "pulse_blue", 3.5f);
            }
            else if (route == 1)
            {
                st.BeginStreamMessage("【一阶|现象定位】你预测用力敲音叉波峰会变密。保持 440Hz 不变，点「振幅 +15%」对比橙色参考波：蓝色波峰是变密了还是变高了？", "L1 本地快轨");
                st.SetHighlight("channelA_amp_arrow", "pulse_orange", 3.5f);
            }
        }
        else
        {
            st.LockedPredictionId = "pred_option_b_intuitive_correct";
            st.MisconceptionStatus = "VERIFYING";
            st.StageIndex = 2;
            st.SocraticTier = 2;
            CoreClient.DispatchAction(CoreClient.ActiveLabId, "prediction", "lock_prediction", 1.0f, st.LockedPredictionId);
            st.BeginStreamMessage("直觉很敏锐！现在动手操作左侧实验台完成一次可视化反证观察，随后点击「变式迁移验收」存档。", "L1 本地快轨");
            if (route == 5) { st.SetHighlight("st_y_axis", "pulse_blue", 3.0f); }
            else if (route == 4) { st.SetHighlight("lattice_potential_bar", "pulse_orange", 3.0f); }
            else if (route == 3) { st.SetHighlight("lens_lower_rays", "pulse_orange", 3.0f); }
            else if (route == 2) { st.SetHighlight("mirror_ruler_height", "pulse_blue", 3.0f); }
            else if (route == 1) { st.SetHighlight("channelB_blue_peaks", "pulse_blue", 3.0f); }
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
                // Student clicked the misconception chip ("像好像少了一半"): increment StuckTurns, do NOT spoil or resolve!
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
                st.BeginStreamMessage("【二阶|控制变量】先锁定 440 Hz 不变，只点「振幅 +15%」：对比橙色参考波，蓝色波形的高低变了，10 ms 里的波峰个数变了吗？", "L1 本地快轨");
            }
            else if (st.SocraticTier < 2)
            {
                st.SocraticTier = 2;
                st.SetHighlight(chipIndex == 0 ? "channelA_amp_arrow" : "channelB_blue_peaks", "pulse_blue", 3.5f);
                st.BeginStreamMessage("【二阶|反向对照】再试一次控制变量：现在保持振幅不变，点「高音 880 Hz」，波峰变得更密还是更高了？", "L1 本地快轨");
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
            CoreClient.DispatchAction("ch01_oscilloscope", "set_channel_a_amp", "drag_end", 0.90f, "");
            _win.Ch1.Sync();
            st.SetHighlight("channelA_amp_arrow", "pulse_orange", 3.5f);
            st.BeginStreamMessage("已保持 440 Hz 不变并将振幅拉升至 90%，对比橙色 50% 参考波，波峰间距变了吗？", "L1 预设动作");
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
            st.SetImmediateMessage("已退出反向纠错模式，你可以继续自由操作实验台。", "L1 本地快轨");
            _win.BookMap.SyncSidebarFromActiveState();
            return;
        }

        int route = _win.ActiveRoute;
        if (route == 5)
        {
            st.BeginStreamMessage("【AI 扮错挑战】我觉得只要图像是水平直线，小车就一定在匀速行驶！你能用 s-t 和 v-t 双图找出我的漏洞吗？", "L2 反向纠错");
            st.SetHighlight("st_y_axis", "pulse_blue", 4.0f);
        }
        else if (route == 4)
        {
            st.BeginStreamMessage("【AI 扮错挑战】酒精灯一直给冰水混合物加热，温度计示数肯定得一路上升呀！你能用双能量条反驳我吗？", "L2 反向纠错");
            st.SetHighlight("lattice_potential_bar", "pulse_orange", 4.0f);
        }
        else if (route == 3)
        {
            st.BeginStreamMessage("【AI 扮错挑战】黑纸挡住了上半块凸透镜，光屏上的像肯定缺一半！你能用光路透视反驳我吗？", "L2 反向纠错");
            st.SetHighlight("lens_lower_rays", "pulse_orange", 4.0f);
        }
        else if (route == 2)
        {
            st.BeginStreamMessage("【AI 扮错挑战】离平面镜越远，镜子里的人看起来越小，所以像的实际身高肯定缩小了！你能用标尺反驳我吗？", "L2 反向纠错");
            st.SetHighlight("mirror_ruler_height", "pulse_blue", 4.0f);
        }
        else if (route == 1)
        {
            st.BeginStreamMessage("【AI 扮错挑战】声音越尖肯定是因为振幅越大，波形越高声音越尖！你能用双通道示波器反驳我吗？", "L2 反向纠错");
            st.SetHighlight("channelB_blue_peaks", "pulse_blue", 4.0f);
        }

        _win.BookMap.SyncSidebarFromActiveState();
    }
}
