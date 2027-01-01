#include "enjoyclass/math/ParallelogramEngine.hpp"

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

ParallelogramEngine::ParallelogramEngine() { SelectCoach("math_ch08_special_quad"); }

bool ParallelogramEngine::SupportsCoach(std::string_view coachId) const noexcept {
    return coachId == "math_ch08_rotation" ||
           coachId == "math_ch08_central_sym" ||
           coachId == "math_ch08_parallelogram" ||
           coachId == "math_ch08_special_quad" ||
           coachId == "math_ch08_midline" ||
           coachId == "MODEL-M10";
}

bool ParallelogramEngine::SelectCoach(std::string_view coachId) {
    if (!SupportsCoach(coachId)) return false;
    if (coachId == "math_ch08_rotation") fsm_.Configure("math_ch08_rotation", "math_para_rotation", 8u, 8u, false, "fig_ch08_rot");
    else if (coachId == "math_ch08_central_sym") fsm_.Configure("math_ch08_central_sym", "math_para_central_sym", 8u, 8u, false, "fig_ch08_sym");
    else if (coachId == "math_ch08_parallelogram") fsm_.Configure("math_ch08_parallelogram", "math_para_parallelogram", 8u, 8u, false, "fig_ch08_para");
    else if (coachId == "math_ch08_special_quad") fsm_.Configure("math_ch08_special_quad", "math_para_special", 8u, 8u, true, "fig_ch08_special");
    else if (coachId == "MODEL-M10") fsm_.Configure("MODEL-M10", "math_para_midline", 8u, 8u, false, "fig_model_m10_rhomb_midquad");
    else fsm_.Configure("math_ch08_midline", "math_para_midline", 8u, 8u, false, "fig_ch08_midline");
    Reset();
    return true;
}

void ParallelogramEngine::Reset() {
    fsm_.Reset();
    provedParallelogram_ = false;
    ConfigureActiveTruth();
}

void ParallelogramEngine::ConfigureActiveTruth() {
    truth_ = MathTruth{};
    const auto id = fsm_.Meta().coachId;
    if (id == "math_ch08_rotation") truth_.geometry.exactValues = {"60"};
    else if (id == "math_ch08_midline") truth_.geometry.exactValues = {"5"};
    else if (id == "MODEL-M10") truth_.geometry.exactValues = {"2sqrt(3)"};
    else truth_.geometry.exactValues = {"parallelogram_plus_perp"};
}

MathCoachDispatchResult ParallelogramEngine::DispatchAction(const MathActionEvent& action, MathMisconceptionEngine* misconceptions) {
    MathCoachDispatchResult res{};
    fsm_.SetTimestamp(action.timestampMs);
    const auto id = fsm_.Meta().coachId;

    if (action.eventType == "reset") { Reset(); res.accepted = true; return res; }
    if (action.eventType == "pose_param") {
        fsm_.SetPoseParam(action.numericValue);
        if (id == "math_ch08_special_quad" && action.numericValue >= 0.5) {
            ObserveVisual(fsm_, misconceptions, "rect_rhomb_kite_trapezoid", action.timestampMs);
            fsm_.SetCounterExample("rect_rhomb_kite_trapezoid", true);
            res.feedbackMessage = "反例展示：普通筝形对角线垂直却非菱形，等腰梯形对角线相等却非矩形！必须先证是平行四边形！";
        } else if (id == "math_ch08_parallelogram" && action.numericValue >= 0.5) {
            ObserveVisual(fsm_, misconceptions, "para_isosceles_trapezoid_counter", action.timestampMs);
            fsm_.SetCounterExample("para_isosceles_trapezoid_counter", true);
            res.feedbackMessage = "摆臂反例：一组对边平行、另一组对边相等可摆出等腰梯形，不能判定平行四边形！";
        }
        res.accepted = true;
        return res;
    }
    if (action.eventType == "lock_prediction") {
        fsm_.LockPrediction(action.stringValue);
        if (id == "math_ch08_special_quad" && action.stringValue == "diag_perp_is_rhombus") {
            TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_RECT_RHOMB_PREM, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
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
        res.feedbackMessage = res.accepted ? "8.4 ★ 特殊平行四边形前提硬门禁已解除！" : "请先完成筝形/梯形反例取证并选对判定前提。";
        return res;
    }
    if (action.eventType == "decode_clue") {
        if (action.controlId == "proved_parallelogram") provedParallelogram_ = true;
        fsm_.RecordDecodedClue(action.controlId, action.stringValue, 1u);
        res.accepted = true;
        return res;
    }
    if (action.eventType == "select_strategy") {
        if (id == "math_ch08_parallelogram" && action.stringValue == "one_parallel_other_equal") {
            fsm_.RecordStrategySelection(action.stringValue, false, "para_isosceles_trapezoid_counter",
                "死胡同反例：一组对边平行、另一组对边相等可能是等腰梯形！应证明同一组对边平行且相等。");
            TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_PARA_DIAG_CRIT, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
            ObserveVisual(fsm_, misconceptions, "para_isosceles_trapezoid_counter", action.timestampMs);
            return res;
        }
        if (id == "math_ch08_special_quad" && (action.stringValue == "diag_perp_only" || action.stringValue == "diag_equal_only")) {
            fsm_.RecordStrategySelection(action.stringValue, false, "rect_rhomb_kite_trapezoid",
                "反例拦截：仅凭对角线垂直/相等不能定菱形/矩形（筝形与等腰梯形反例）！必须先证明是平行四边形（对角线互相平分）。");
            TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_RECT_RHOMB_PREM, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
            ObserveVisual(fsm_, misconceptions, "rect_rhomb_kite_trapezoid", action.timestampMs);
            return res;
        }
        if (id == "math_ch08_rotation" && action.stringValue == "gap_angle") {
            fsm_.RecordStrategySelection(action.stringValue, false, "rot_center_ray_angle",
                "反例警告：旋转角是对应点与旋转中心连线的夹角，不是两图形之间的缝隙夹角！");
            TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_ROT_ANGLE_MISIDENT, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
            ObserveVisual(fsm_, misconceptions, "rot_center_ray_angle", action.timestampMs);
            return res;
        }
        if (id == "math_ch08_midline" && action.stringValue == "ignore_midpoints") {
            fsm_.RecordStrategySelection(action.stringValue, false, "midline_half_parallel_slide",
                "提示：见到两个中点应立刻连接构造三角形中位线（平行第三边且等于第三边的一半）！");
            TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_MIDLINE_AUX_MISS, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
            ObserveVisual(fsm_, misconceptions, "midline_half_parallel_slide", action.timestampMs);
            return res;
        }
        fsm_.RecordStrategySelection(action.stringValue, true, "none", "构造与判定前提完备！");
        res.accepted = true;
        return res;
    }
    if (action.eventType == "submit_slot") {
        if (id == "math_ch08_special_quad") {
            const bool ok = provedParallelogram_ && (action.stringValue == "rhombus" || action.stringValue == "rect" || action.stringValue == "square");
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, ok, 0u,
                ok ? "判定严密：已先证平行四边形，再加垂直/相等判定条件！" : "缺少平行四边形前提！请先译码/证明对角线互相平分。", ok);
            if (!ok) {
                TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_RECT_RHOMB_PREM, MathTriggerSource::StepSlotValidator, action.timestampMs);
                ObserveVisual(fsm_, misconceptions, "rect_rhomb_kite_trapezoid", action.timestampMs);
            }
            res.accepted = ok;
            res.feedbackMessage = fsm_.Progress().diagnosticMessage;
            return res;
        }
        if (id == "math_ch08_central_sym") {
            const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"180"});
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
            res.accepted = check.allMatched;
            res.feedbackMessage = check.detail;
            return res;
        }
        if (id == "math_ch08_parallelogram") {
            std::string sNorm = action.stringValue;
            const bool ok = (sNorm == "AB∥CD" || sNorm == "AB//CD" || sNorm == "AB=CD");
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, ok, 0u,
                ok ? "正确！一组对边平行且相等必须是同一组对边。" : "请写出同一组对边平行或相等关系（如 AB∥CD）。", ok);
            res.accepted = ok;
            res.feedbackMessage = fsm_.Progress().diagnosticMessage;
            return res;
        }
        if (id == "MODEL-M10") {
            const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"2sqrt(3)"}, true);
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
            res.accepted = check.allMatched;
            res.feedbackMessage = check.allMatched ? "压轴破局正确！由菱形对称得 PC+PE=PA+PE ≥ AE=2√3！" : "提示：作点 C 关于对角线 BD 的对称点 A，连 AE 求等边三角形的高 2√3！";
            return res;
        }
        const std::vector<std::string_view> exp = (id == "math_ch08_rotation")
            ? std::vector<std::string_view>{"60"}
            : std::vector<std::string_view>{"5"};
        const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, exp);
        fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
        res.accepted = check.allMatched;
        res.feedbackMessage = check.detail;
        return res;
    }
    return res;
}

MathSnapshot ParallelogramEngine::Snapshot(const MathMisconceptionEngine* misconceptions) const {
    MathSnapshot snap{};
    fsm_.PopulateSnapshot(snap, misconceptions);
    snap.mathTruth = truth_;
    return snap;
}

} // namespace enjoyclass::math
