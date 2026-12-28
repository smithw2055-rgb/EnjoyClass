#include "enjoyclass/math/LinearFunctionEngine.hpp"

#include "enjoyclass/math/AlgebraicEquivChecker.hpp"

namespace enjoyclass::math {

namespace {

void TriggerTag(
    MathMisconceptionEngine* misconceptions,
    MathCoachDispatchResult& res,
    MathMisconceptionTag tag,
    MathTriggerSource source,
    std::uint64_t ts) {
    res.newlyTriggeredTags.push_back(tag);
    if (misconceptions) {
        misconceptions->Trigger(tag, source, ts);
    }
}

void ObserveVisual(
    ProblemStepStateMachine& fsm,
    MathMisconceptionEngine* misconceptions,
    std::string checkId,
    std::uint64_t ts) {
    fsm.RecordCounterEvidenceObserved(checkId, ts);
    if (misconceptions) {
        misconceptions->RecordVisualCheck(checkId, ts);
    }
}

} // namespace

LinearFunctionEngine::LinearFunctionEngine() {
    SelectCoach("math_ch05_func_domain");
}

bool LinearFunctionEngine::SupportsCoach(std::string_view coachId) const noexcept {
    return coachId == "math_ch05_func_domain" ||
           coachId == "math_ch05_linear_param" ||
           coachId == "math_ch05_linear_kb_graph" ||
           coachId == "math_ch05_linear_piecewise" ||
           coachId == "math_ch05_linear_eq_ineq" ||
           coachId == "MODEL-M07" ||
           coachId == "MODEL-M08" ||
           coachId == "PRJ-M01";
}

bool LinearFunctionEngine::SelectCoach(std::string_view coachId) {
    if (!SupportsCoach(coachId)) return false;
    if (coachId == "math_ch05_func_domain") {
        fsm_.Configure("math_ch05_func_domain", "math_func_concept", 5u, 5u, false, "fig_ch05_domain");
    } else if (coachId == "math_ch05_linear_param") {
        fsm_.Configure("math_ch05_linear_param", "math_func_linear_def", 5u, 5u, false, "fig_ch05_param");
    } else if (coachId == "math_ch05_linear_kb_graph") {
        fsm_.Configure("math_ch05_linear_kb_graph", "math_func_linear_graph", 5u, 5u, false, "fig_ch05_kb_shift");
    } else if (coachId == "math_ch05_linear_piecewise") {
        fsm_.Configure("math_ch05_linear_piecewise", "math_func_linear_model", 5u, 5u, false, "fig_ch05_piecewise");
    } else if (coachId == "math_ch05_linear_eq_ineq") {
        fsm_.Configure("math_ch05_linear_eq_ineq", "math_func_eq_ineq", 5u, 5u, true, "fig_ch05_eq_ineq");
    } else if (coachId == "MODEL-M07") {
        fsm_.Configure("MODEL-M07", "math_func_linear_model", 5u, 5u, false, "fig_model_m07_dual_car");
    } else if (coachId == "MODEL-M08") {
        fsm_.Configure("MODEL-M08", "math_func_eq_ineq", 5u, 5u, false, "fig_model_m08_two_circles");
    } else {
        fsm_.Configure("PRJ-M01", "math_func_linear_model", 5u, 5u, false, "fig_prj_m01_thermo_spring");
    }
    Reset();
    return true;
}

void LinearFunctionEngine::Reset() {
    fsm_.Reset();
    scannedLeftSide_ = false;
    scannedRightSide_ = false;
    ConfigureActiveTruth();
}

void LinearFunctionEngine::ConfigureActiveTruth() {
    truth_ = MathTruth{};
    const auto id = fsm_.Meta().coachId;
    if (id == "math_ch05_func_domain") {
        truth_.algebra.domainSpec = "x >= -2 且 x != 1";
        truth_.algebra.expectedSolutions = {"x >= -2 且 x != 1"};
    } else if (id == "math_ch05_linear_param") {
        truth_.algebra.expectedSolutions = {"-3"};
        truth_.algebra.rejectedSolutions = {{"3", "m=3 时一次项系数 m-3=0 退化为常值水平线"}};
    } else if (id == "math_ch05_linear_kb_graph") {
        truth_.algebra.hasLinearFormula = true;
        truth_.algebra.linearK = -2.0;
        truth_.algebra.linearB = 6.0;
        truth_.algebra.linearFormulaText = "y=-2x+6";
        truth_.algebra.expectedSolutions = {"y=-2x+6"};
    } else if (id == "math_ch05_linear_piecewise") {
        truth_.algebra.hasLinearFormula = true;
        truth_.algebra.linearK = 4.0;
        truth_.algebra.linearB = -15.0;
        truth_.algebra.linearFormulaText = "y=4x-15";
        truth_.algebra.domainSpec = "x > 15";
        truth_.algebra.expectedSolutions = {"y=4x-15"};
    } else if (id == "math_ch05_linear_eq_ineq") {
        truth_.algebra.domainSpec = "x < -1";
        truth_.algebra.expectedSolutions = {"x < -1"};
    } else if (id == "MODEL-M07") {
        // Dual-car piecewise s-t: Car A rests at 60 km for t in [1,2], Car B: s=100t-100 for t in [1,4]
        // Meet at t = 1.6 h (8/5 h); distance 20 km at t in {1.4, 1.8, 4.75} h.
        truth_.algebra.hasLinearFormula = true;
        truth_.algebra.linearK = 80.0;
        truth_.algebra.linearB = -100.0;
        truth_.algebra.linearFormulaText = "y=80x-100";
        truth_.algebra.expectedSolutions = {"1.6", "1.4", "1.8", "4.75"};
    } else if (id == "MODEL-M08") {
        // Two circles & one line on x-axis for A(4,0), B(0,3), AB=5: x in {-1, 9, -4, 7/8}
        truth_.algebra.hasLinearFormula = true;
        truth_.algebra.linearK = -0.75;
        truth_.algebra.linearB = 3.0;
        truth_.algebra.linearFormulaText = "y=-3/4x+3";
        truth_.algebra.expectedSolutions = {"-1", "9", "-4", "7/8"};
        truth_.algebra.rejectedSolutions = {{"4", "与点 A(4,0) 重合，不能构成三角形"}};
    } else {
        // PRJ-M01: thermometer (4->0, 94->100) => T_true = (10/9)T_read - 40/9; fixed point = 40
        truth_.algebra.hasLinearFormula = true;
        truth_.algebra.linearK = 10.0 / 9.0;
        truth_.algebra.linearB = -40.0 / 9.0;
        truth_.algebra.linearFormulaText = "y=10/9x-40/9";
        truth_.algebra.expectedSolutions = {"30", "40"};
    }
}

MathCoachDispatchResult LinearFunctionEngine::DispatchAction(
    const MathActionEvent& action,
    MathMisconceptionEngine* misconceptions) {
    MathCoachDispatchResult res{};
    fsm_.SetTimestamp(action.timestampMs);
    const auto id = fsm_.Meta().coachId;

    if (action.eventType == "reset") {
        Reset();
        res.accepted = true;
        res.feedbackMessage = "已重置第 5 章一次函数教练台状态。";
        return res;
    }
    if (action.eventType == "request_hint") {
        const auto tier = fsm_.RequestNextHintTier();
        res.accepted = true;
        res.feedbackMessage = "已解锁第 " + std::to_string(tier) + " 阶一次函数启发提示。";
        return res;
    }
    if (action.eventType == "pose_param") {
        fsm_.SetPoseParam(action.numericValue);
        if (id == "math_ch05_linear_eq_ineq") {
            if (action.numericValue < 0.45) {
                scannedLeftSide_ = true;
                fsm_.SetCasePose(true, false);
                res.feedbackMessage = "扫描尺位于交点左侧（x < -1）：l1 在 l2 上方，y1 - y2 > 0！";
            } else if (action.numericValue > 0.55) {
                scannedRightSide_ = true;
                fsm_.SetCasePose(false, true);
                res.feedbackMessage = "扫描尺位于交点右侧（x > -1）：l1 落于 l2 下方，y1 - y2 < 0！";
            } else {
                res.feedbackMessage = "扫描尺精准停在交点 P(-1, 2)：y1 = y2 = 2！";
            }
            if (scannedLeftSide_ && scannedRightSide_) {
                ObserveVisual(fsm_, misconceptions, "linear_ineq_upper_region", action.timestampMs);
            }
        } else {
            res.feedbackMessage = "已更新函数图像演示参数。";
        }
        res.accepted = true;
        return res;
    }
    if (action.eventType == "lock_prediction") {
        fsm_.LockPrediction(action.stringValue);
        if (id == "math_ch05_linear_eq_ineq" && (action.stringValue == "y_gt_2" || action.stringValue == "x_gt_neg1")) {
            TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_INEQ_GRAPH_ABOVE_X, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
        }
        res.accepted = true;
        res.feedbackMessage = "已锁存直觉预判，请拖动竖直扫描尺在交点左右两侧取证！";
        return res;
    }
    if (action.eventType == "observe_counter") {
        ObserveVisual(fsm_, misconceptions, action.stringValue, action.timestampMs);
        res.accepted = true;
        res.feedbackMessage = "已完成函数反例配图观察。";
        return res;
    }
    if (action.eventType == "consolidate_rule") {
        const bool ok = (action.stringValue == "rule_correct" || action.numericValue >= 1.0);
        const bool cleared = fsm_.ConsolidateHardGateRule(ok);
        res.accepted = cleared;
        res.feedbackMessage = cleared
            ? "防错判据归纳通过！5.5 一次函数与不等式硬门禁已放行。"
            : "请先完成预测锁存并在交点左右两侧完成扫描尺取证！";
        return res;
    }
    if (action.eventType == "decode_clue") {
        fsm_.RecordDecodedClue(action.controlId, action.stringValue, 1u);
        res.accepted = true;
        res.feedbackMessage = "审题译码成功：" + action.stringValue;
        return res;
    }
    if (action.eventType == "select_strategy") {
        const std::string_view strat = action.stringValue;
        if (id == "math_ch05_func_domain" && strat == "y2_eq_x_is_func") {
            fsm_.RecordStrategySelection(std::string(strat), false, "func_vertical_line_and_domain",
                "反例警告：对 y²=x，竖直扫描线 x=4 交出 y=2 和 y=-2 两个点，违背“唯一确定”单值定义！");
            TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_FUNC_MULTI_Y_DOMAIN, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
            ObserveVisual(fsm_, misconceptions, "func_vertical_line_and_domain", action.timestampMs);
            return res;
        }
        if (id == "math_ch05_linear_param" && strat == "ignore_k_nonzero") {
            fsm_.RecordStrategySelection(std::string(strat), false, "k_zero_degenerate",
                "反例警告：代入 m=3 时一次项系数 m-3=0，图像瞬间坍缩为常值水平线 y=4，不再是一次函数！");
            TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_LINEAR_K_ZERO_MISS, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
            ObserveVisual(fsm_, misconceptions, "linear_k_zero_flat_degenerate", action.timestampMs);
            return res;
        }
        if (id == "math_ch05_linear_piecewise" && strat == "seg2_proportional") {
            fsm_.RecordStrategySelection(std::string(strat), false, "piecewise_segment_two_points",
                "反例警告：反向延长第二段直线交 y 轴于 (0,-15) 而不经过原点，必须设 y=kx+b 并代入两个端点！");
            TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_PIECEWISE_SLOPE_ORIGIN, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
            ObserveVisual(fsm_, misconceptions, "piecewise_segment_two_points", action.timestampMs);
            return res;
        }
        fsm_.RecordStrategySelection(std::string(strat), true, "none", "破题策略正确，进入核心解析式/解集核验。");
        res.accepted = true;
        return res;
    }

    if (action.eventType == "submit_slot") {
        if (id == "math_ch05_func_domain") {
            const auto check = AlgebraicEquivChecker::CompareInequality(action.stringValue, "x >= -2 且 x != 1");
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.matched, 0u, check.detail, check.matched);
            if (!check.matched) {
                TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_FUNC_MULTI_Y_DOMAIN, MathTriggerSource::StepSlotValidator, action.timestampMs);
                ObserveVisual(fsm_, misconceptions, "func_vertical_line_and_domain", action.timestampMs);
            }
            res.accepted = check.matched;
            res.feedbackMessage = check.detail;
            return res;
        }
        if (id == "math_ch05_linear_param") {
            const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"-3"});
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
            if (!check.allMatched) {
                TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_LINEAR_K_ZERO_MISS, MathTriggerSource::StepSlotValidator, action.timestampMs);
                ObserveVisual(fsm_, misconceptions, "linear_k_zero_flat_degenerate", action.timestampMs);
                fsm_.SetCounterExample("k_zero_degenerate", true);
            }
            res.accepted = check.allMatched;
            res.feedbackMessage = check.allMatched ? "正确！m²-8=1 得 m=±3，剔除使 k=m-3=0 的 m=3，唯一解 m=-3。" : "别忘了检验一次项系数 m-3 ≠ 0！代入 m=3 会导致一次项归零。";
            return res;
        }
        if (id == "math_ch05_linear_kb_graph") {
            bool notSimp = false;
            const bool ok = AlgebraicEquivChecker::AreLinearFormulasEquivalent(
                action.stringValue, Rational(-2, 1), Rational(6, 1), true, &notSimp);
            std::string msg = ok
                ? "正确！右移 2 下移 1 得 y = -2(x-2) + 3 - 1 = -2x + 6。"
                : (notSimp ? "方向等价！请把括号展开并合并常数项化为最简斜截式 y = kx + b。"
                           : "左右平移应对自变量 x 加括号左加右减：y = -2(x-2)+3-1，不是直接把 -2 加在常数项上！");
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, ok, 0u, msg, ok);
            if (!ok && !notSimp) {
                TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_LINEAR_KB_SHIFT_RULE, MathTriggerSource::StepSlotValidator, action.timestampMs);
                ObserveVisual(fsm_, misconceptions, "linear_shift_x_vs_y", action.timestampMs);
                fsm_.SetCounterExample("linear_shift_x_vs_y", true);
            }
            res.accepted = ok;
            res.feedbackMessage = msg;
            return res;
        }
        if (id == "math_ch05_linear_piecewise") {
            const bool ok = AlgebraicEquivChecker::AreLinearFormulasEquivalent(
                action.stringValue, Rational(4, 1), Rational(-15, 1), true);
            std::string msg = ok
                ? "正确！代入 (15,45) 与 (20,65) 解得第二段解析式 y = 4x - 15 (x > 15)。"
                : "第二段不过原点，请设 y=kx+b 并代入拐点 (15,45) 和 (20,65) 联立求解！";
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, ok, 0u, msg, ok);
            if (!ok) {
                TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_PIECEWISE_SLOPE_ORIGIN, MathTriggerSource::StepSlotValidator, action.timestampMs);
                ObserveVisual(fsm_, misconceptions, "piecewise_segment_two_points", action.timestampMs);
                fsm_.SetCounterExample("piecewise_segment_two_points", true);
            }
            res.accepted = ok;
            res.feedbackMessage = msg;
            return res;
        }
        if (id == "math_ch05_linear_eq_ineq") {
            const auto check = AlgebraicEquivChecker::CompareInequality(action.stringValue, "x < -1");
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.matched, 0u, check.detail, check.matched);
            if (!check.matched) {
                TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_INEQ_GRAPH_ABOVE_X, MathTriggerSource::StepSlotValidator, action.timestampMs);
                ObserveVisual(fsm_, misconceptions, "linear_ineq_upper_region", action.timestampMs);
                fsm_.SetCounterExample("wrong_ineq_side", true);
            } else {
                ObserveVisual(fsm_, misconceptions, "linear_ineq_upper_region", action.timestampMs);
            }
            res.accepted = check.matched;
            res.feedbackMessage = check.matched ? "正确！在交点 P(-1,2) 左侧 l1 高于 l2，故解集为 x < -1。" : check.detail;
            return res;
        }
        if (id == "MODEL-M08") {
            const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"-1", "9", "-4", "7/8"});
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
            if (!check.allMatched) {
                TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_ISO_CASE_OMIT, MathTriggerSource::StepSlotValidator, action.timestampMs);
            }
            res.accepted = check.allMatched;
            res.feedbackMessage = check.allMatched
                ? "完美通过「两圆一线」全分支核验！4 个精确横坐标：-1, 9（圆A）, -4（圆B舍重合）, 7/8（中垂线）。"
                : check.detail;
            return res;
        }
        if (id == "PRJ-M01") {
            const std::vector<std::string_view> target = (action.controlId == "read_31_true")
                ? std::vector<std::string_view>{"30"}
                : std::vector<std::string_view>{"40"};
            const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, target);
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
            res.accepted = check.allMatched;
            res.feedbackMessage = check.allMatched
                ? (action.controlId == "read_31_true" ? "正确！示数 31℃ 对应真实温度 30℃。" : "正确！联立 T_真 = T_示 解得唯一准确不动点 40℃！")
                : check.detail;
            return res;
        }
        // MODEL-M07: dual-car piecewise s-t meeting time (1.6 h = 8/5 h) & 20 km spacing times (1.4, 1.8, 4.75 h)
        if (action.controlId == "dist_20km") {
            const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"1.4", "1.8", "4.75"});
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
            res.accepted = check.allMatched;
            res.feedbackMessage = check.allMatched
                ? "正确！两车相距 20 km 的三个合法时刻为 1.4 h、1.8 h 与乙先到站后的 4.75 h。"
                : "请按三段区间逐一检核，别漏掉乙到 B 地后甲继续追近的末段解 4.75 h！";
            return res;
        }
        const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"1.6"});
        fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
        res.accepted = check.allMatched;
        res.feedbackMessage = check.allMatched
            ? "正确！甲在 t∈[1,2] 停于 60 km 处，令乙车 100t - 100 = 60 得相遇时刻 t = 1.6 h（8/5 h）。"
            : "请检查甲车停留平台 t∈[1,2]（s_甲=60）与乙车 s_乙=100t-100 的交点时刻！";
        return res;
    }

    res.accepted = false;
    res.feedbackMessage = "未识别的操作事件。";
    return res;
}

MathSnapshot LinearFunctionEngine::Snapshot(const MathMisconceptionEngine* misconceptions) const {
    MathSnapshot snap{};
    fsm_.PopulateSnapshot(snap, misconceptions);
    snap.mathTruth = truth_;
    return snap;
}

} // namespace enjoyclass::math
