#include "enjoyclass/math/InverseFuncEngine.hpp"

#include "enjoyclass/math/AlgebraicEquivChecker.hpp"

namespace enjoyclass::math {

namespace {

void TriggerTag(MathMisconceptionEngine* m, MathCoachDispatchResult& r, MathMisconceptionTag tag, MathTriggerSource src, std::uint64_t ts) {
    r.newlyTriggeredTags.push_back(tag);
    if (m) m->Trigger(tag, src, ts);
}

void ObserveVisual(ProblemStepStateMachine& fsm, MathMisconceptionEngine* m, std::string checkId, std::uint64_t ts) {
    fsm.RecordCounterEvidenceObserved(checkId, ts);
    if (m) m->RecordVisualCheck(checkId, ts);
}

} // namespace

InverseFuncEngine::InverseFuncEngine() { SelectCoach("math_ch10_inv_graph"); }

bool InverseFuncEngine::SupportsCoach(std::string_view coachId) const noexcept {
    return coachId == "math_ch10_inv_def" ||
           coachId == "math_ch10_inv_graph" ||
           coachId == "math_ch10_inv_model" ||
           coachId == "MODEL-M12" ||
           coachId == "MODEL-M13";
}

bool InverseFuncEngine::SelectCoach(std::string_view coachId) {
    if (!SupportsCoach(coachId)) return false;
    if (coachId == "math_ch10_inv_def") fsm_.Configure("math_ch10_inv_def", "math_inv_concept", 10u, 10u, false, "fig_ch10_def");
    else if (coachId == "math_ch10_inv_graph") fsm_.Configure("math_ch10_inv_graph", "math_inv_graph", 10u, 10u, true, "fig_ch10_graph");
    else if (coachId == "MODEL-M12") fsm_.Configure("MODEL-M12", "math_inv_graph", 10u, 10u, false, "fig_model_m12_k_area");
    else if (coachId == "MODEL-M13") fsm_.Configure("MODEL-M13", "math_inv_graph", 10u, 10u, false, "fig_model_m13_four_regions");
    else fsm_.Configure("math_ch10_inv_model", "math_inv_model", 10u, 10u, false, "fig_ch10_model");
    Reset();
    return true;
}

void InverseFuncEngine::Reset() {
    fsm_.Reset();
    ConfigureActiveTruth();
}

void InverseFuncEngine::ConfigureActiveTruth() {
    truth_ = MathTruth{};
    const auto id = fsm_.Meta().coachId;
    if (id == "math_ch10_inv_graph" || id == "MODEL-M12" || id == "MODEL-M13") {
        // y = -6/x -> cross-quadrant comparison y1 > y2 for x1=-2, x2=3; triangle area = |k|/2 = 3;
        // linear > inverse for intersections x=-2, x=3 -> x < -2 or 0 < x < 3 (includes y-axis x=0 split!)
        truth_.algebra.expectedSolutions = {"-6", "3", "5/2"};
        truth_.algebra.domainSpec = "x < -2 或 0 < x < 3";
    } else {
        truth_.algebra.expectedSolutions = {"-6"};
    }
}

MathCoachDispatchResult InverseFuncEngine::DispatchAction(const MathActionEvent& action, MathMisconceptionEngine* misconceptions) {
    MathCoachDispatchResult res{};
    fsm_.SetTimestamp(action.timestampMs);
    const auto id = fsm_.Meta().coachId;

    if (action.eventType == "reset") { Reset(); res.accepted = true; return res; }
    if (action.eventType == "pose_param") {
        fsm_.SetPoseParam(action.numericValue);
        if (id == "math_ch10_inv_graph") {
            ObserveVisual(fsm_, misconceptions, "inv_cross_quadrant_gap", action.timestampMs);
            if (action.numericValue >= 0.5) {
                ObserveVisual(fsm_, misconceptions, "inv_linear_four_regions", action.timestampMs);
            }
        }
        res.accepted = true;
        return res;
    }
    if (action.eventType == "lock_prediction") {
        fsm_.LockPrediction(action.stringValue);
        if (id == "math_ch10_inv_graph" && action.stringValue == "y1_lt_y2_always") {
            TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_INV_CROSS_QUAD_MONO, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
        }
        res.accepted = true;
        return res;
    }
    if (action.eventType == "observe_counter") {
        ObserveVisual(fsm_, misconceptions, action.stringValue, action.timestampMs);
        res.accepted = true;
        return res;
    }
    if (action.eventType == "consolidate_rule") {
        const bool ok = (action.stringValue == "rule_correct" || action.numericValue >= 1.0);
        res.accepted = fsm_.ConsolidateHardGateRule(ok);
        res.feedbackMessage = res.accepted ? "10.2 ★ 反比例象限单调与四区间不等式硬门禁已放行！" : "请先观察跨象限鸿沟与 x=0 四区间分界线。";
        return res;
    }
    if (action.eventType == "decode_clue") {
        fsm_.RecordDecodedClue(action.controlId, action.stringValue, 1u);
        res.accepted = true;
        return res;
    }
    if (action.eventType == "select_strategy") {
        if (action.stringValue == "ignore_quadrant_split") {
            fsm_.RecordStrategySelection(action.stringValue, false, "inv_cross_quadrant_gap",
                "反例警告：y=-6/x 在第二象限为正、第四象限为负，跨越 x=0 时绝不能直接套“y 随 x 增大而增大”！必须强调“在每个象限内”！");
            TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_INV_CROSS_QUAD_MONO, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
            ObserveVisual(fsm_, misconceptions, "inv_cross_quadrant_gap", action.timestampMs);
            return res;
        }
        if (action.stringValue == "merge_across_y_axis") {
            fsm_.RecordStrategySelection(action.stringValue, false, "inv_linear_four_regions",
                "反例警告：双曲线在 y 轴（x=0）处断开！必须用交点 x=-2、x=3 与渐近线 x=0 切出四个区间，不能合并成一段！");
            TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_INV_LIN_4INTERVALS, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
            ObserveVisual(fsm_, misconceptions, "inv_linear_four_regions", action.timestampMs);
            return res;
        }
        fsm_.RecordStrategySelection(action.stringValue, true, "none", "反比例数形结合策略正确！");
        res.accepted = true;
        return res;
    }
    if (action.eventType == "submit_slot") {
        if (action.controlId == "k_from_tri_area3_quad2") {
            // Rt triangle area = |k|/2 = 3 in Quadrant II => k = -6 (not +6 and not -3)
            const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"-6"});
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
            if (!check.allMatched) {
                TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_INV_K_AREA_HALF, MathTriggerSource::StepSlotValidator, action.timestampMs);
                ObserveVisual(fsm_, misconceptions, "inv_k_rect_tri_area", action.timestampMs);
            }
            res.accepted = check.allMatched;
            res.feedbackMessage = check.allMatched ? "正确！S△ = |k|/2 = 3 ⇒ |k|=6，且在第二象限 k < 0，故 k = -6！" : "注意三角形面积是 |k|/2（矩形才是 |k|），且第二象限 k 为负数！";
            return res;
        }
        if (action.controlId == "four_interval_ineq") {
            const auto check = AlgebraicEquivChecker::CompareInequality(action.stringValue, "x<-2或0<x<3");
            const bool correctIntervals = check.matched;
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, correctIntervals, correctIntervals ? 0u : 1u,
                correctIntervals ? "正确！牢牢守住 y 轴 x=0 渐近分界线，完整写出两段不连续解集！"
                             : "请检查各区间的函数大小！应拆成 x < -2 或 0 < x < 3 两段！", correctIntervals);
            if (!correctIntervals) {
                TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_INV_LIN_4INTERVALS, MathTriggerSource::StepSlotValidator, action.timestampMs);
                ObserveVisual(fsm_, misconceptions, "inv_linear_four_regions", action.timestampMs);
            }
            res.accepted = correctIntervals;
            res.feedbackMessage = fsm_.Progress().diagnosticMessage;
            return res;
        }
        if (id == "math_ch10_inv_def" && action.controlId.empty()) {
            const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"-2"});
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
            res.accepted = check.allMatched;
            res.feedbackMessage = check.detail;
            return res;
        }
        if (id == "math_ch10_inv_model" && action.controlId.empty()) {
            const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"0.4"});
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
            res.accepted = check.allMatched;
            res.feedbackMessage = check.detail;
            return res;
        }
        if (action.controlId == "triangle_aob_area") {
            const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"5/2"});
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
            res.accepted = check.allMatched;
            res.feedbackMessage = check.allMatched ? "正确！借 y 轴截距 D(0,1) 拆分为左右两三角形：S△AOB = 1/2×1×(2+3) = 5/2！" : check.detail;
            return res;
        }
        const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"-6"});
        fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
        res.accepted = check.allMatched;
        res.feedbackMessage = check.detail;
        return res;
    }
    return res;
}

MathSnapshot InverseFuncEngine::Snapshot(const MathMisconceptionEngine* misconceptions) const {
    MathSnapshot snap{};
    fsm_.PopulateSnapshot(snap, misconceptions);
    snap.mathTruth = truth_;
    return snap;
}

} // namespace enjoyclass::math
