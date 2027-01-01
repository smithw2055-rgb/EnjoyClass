#include "enjoyclass/math/FractionEqEngine.hpp"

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

FractionEqEngine::FractionEqEngine() { SelectCoach("math_ch09_frac_eq"); }

bool FractionEqEngine::SupportsCoach(std::string_view coachId) const noexcept {
    return coachId == "math_ch09_frac_zero" ||
           coachId == "math_ch09_frac_prop" ||
           coachId == "math_ch09_frac_add_sub" ||
           coachId == "math_ch09_frac_mul_div" ||
           coachId == "math_ch09_frac_eq" ||
           coachId == "MODEL-M11";
}

bool FractionEqEngine::SelectCoach(std::string_view coachId) {
    if (!SupportsCoach(coachId)) return false;
    if (coachId == "math_ch09_frac_zero") fsm_.Configure("math_ch09_frac_zero", "math_frac_concept", 9u, 9u, false, "fig_ch09_zero");
    else if (coachId == "math_ch09_frac_prop") fsm_.Configure("math_ch09_frac_prop", "math_frac_prop", 9u, 9u, false, "fig_ch09_prop");
    else if (coachId == "math_ch09_frac_add_sub") fsm_.Configure("math_ch09_frac_add_sub", "math_frac_add_sub", 9u, 9u, false, "fig_ch09_add");
    else if (coachId == "math_ch09_frac_mul_div") fsm_.Configure("math_ch09_frac_mul_div", "math_frac_mul_div", 9u, 9u, false, "fig_ch09_mul");
    else if (coachId == "MODEL-M11") fsm_.Configure("MODEL-M11", "math_frac_equation", 9u, 9u, false, "fig_model_m11_param_no_sol");
    else fsm_.Configure("math_ch09_frac_eq", "math_frac_equation", 9u, 9u, true, "fig_ch09_eq");
    Reset();
    return true;
}

void FractionEqEngine::Reset() {
    fsm_.Reset();
    checkedExtraneous_ = false;
    ConfigureActiveTruth();
}

void FractionEqEngine::ConfigureActiveTruth() {
    truth_ = MathTruth{};
    const auto id = fsm_.Meta().coachId;
    if (id == "math_ch09_frac_zero") {
        // (x^2 - 4) / (x - 2) = 0 -> x = -2 only (x = 2 makes denom 0)
        truth_.algebra.expectedSolutions = {"-2"};
        truth_.algebra.rejectedSolutions = {{"2", "分母 x-2=0 无意义，须舍去"}};
    } else if (id == "math_ch09_frac_eq") {
        // Parametric no-solution: (m-1)x = 2 where x=1 is extraneous -> m=1 (0*x=2) OR m=3 (x=1 extraneous)
        truth_.algebra.expectedSolutions = {"1", "3"};
    } else if (id == "MODEL-M11") {
        truth_.algebra.expectedSolutions = {"1", "3"};
        truth_.algebra.domainSpec = "m > 1 且 m != 3";
    } else {
        truth_.algebra.expectedSolutions = {"1"};
    }
}

MathCoachDispatchResult FractionEqEngine::DispatchAction(const MathActionEvent& action, MathMisconceptionEngine* misconceptions) {
    MathCoachDispatchResult res{};
    fsm_.SetTimestamp(action.timestampMs);
    const auto id = fsm_.Meta().coachId;

    if (action.eventType == "reset") { Reset(); res.accepted = true; return res; }
    if (action.eventType == "pose_param") {
        fsm_.SetPoseParam(action.numericValue);
        if (id == "math_ch09_frac_eq") {
            checkedExtraneous_ = true;
            ObserveVisual(fsm_, misconceptions, "frac_eq_extraneous_alarm", action.timestampMs);
            if (action.numericValue >= 0.5) {
                ObserveVisual(fsm_, misconceptions, "frac_eq_no_sol_two_branch", action.timestampMs);
            }
        }
        res.accepted = true;
        return res;
    }
    if (action.eventType == "lock_prediction") {
        fsm_.LockPrediction(action.stringValue);
        if (id == "math_ch09_frac_eq" && action.stringValue == "only_extraneous_branch") {
            TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_FRAC_EQ_NO_SOL_2CASE, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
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
        res.feedbackMessage = res.accepted ? "9.5 ★ 分式方程增根与含参双分支硬门禁已放行！" : "请先完成增根÷0警报与无解双分支取证。";
        return res;
    }
    if (action.eventType == "decode_clue") {
        fsm_.RecordDecodedClue(action.controlId, action.stringValue, 1u);
        res.accepted = true;
        return res;
    }
    if (action.eventType == "select_strategy") {
        if (id == "math_ch09_frac_add_sub" && action.stringValue == "drop_denominator") {
            fsm_.RecordStrategySelection(action.stringValue, false, "frac_simplify_vs_eq_wall",
                "红墙拦截：分式加减化简不是解方程！绝不能“去分母”，必须通分保值保留最简公分母！");
            TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_FRAC_DROP_DENOM, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
            ObserveVisual(fsm_, misconceptions, "frac_simplify_vs_eq_wall", action.timestampMs);
            return res;
        }
        if (id == "math_ch09_frac_eq" && action.stringValue == "miss_const_term_mul") {
            fsm_.RecordStrategySelection(action.stringValue, false, "frac_eq_extraneous_alarm",
                "天平失衡：去分母时方程两边的每一项（含常数项/整式项）都必须乘以最简公分母！");
            TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_FRAC_EQ_EXTRANEOUS, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
            ObserveVisual(fsm_, misconceptions, "frac_eq_extraneous_alarm", action.timestampMs);
            return res;
        }
        fsm_.RecordStrategySelection(action.stringValue, true, "none", "分式变形策略正确！");
        res.accepted = true;
        return res;
    }
    if (action.eventType == "submit_slot") {
        if (id == "math_ch09_frac_zero") {
            const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"-2"});
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
            if (!check.allMatched) {
                TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_FRAC_ZERO_DENOM, MathTriggerSource::StepSlotValidator, action.timestampMs);
                ObserveVisual(fsm_, misconceptions, "frac_zero_denom_hole", action.timestampMs);
            }
            res.accepted = check.allMatched;
            res.feedbackMessage = check.allMatched ? "正确！x²-4=0 得 ±2，代入分母剔除使 x-2=0 的 x=2，唯一解 x=-2！" : "别忘了验分母 x-2 ≠ 0！";
            return res;
        }
        if (id == "math_ch09_frac_eq" || id == "MODEL-M11") {
            // Parametric no-solution: m=1 (0*x=2 no solution) AND m=3 (x=1 extraneous)
            const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"1", "3"});
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
            if (!check.allMatched) {
                TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_FRAC_EQ_NO_SOL_2CASE, MathTriggerSource::StepSlotValidator, action.timestampMs);
                ObserveVisual(fsm_, misconceptions, "frac_eq_no_sol_two_branch", action.timestampMs);
                fsm_.SetCounterExample("frac_eq_no_sol_two_branch", true);
            } else {
                ObserveVisual(fsm_, misconceptions, "frac_eq_no_sol_two_branch", action.timestampMs);
            }
            res.accepted = check.allMatched;
            res.feedbackMessage = check.allMatched ? "双分支全覆盖！m=1（整式方程无解）与 m=3（产生增根 x=1）缺一不可！" : "含参分式方程无解分两大支：① 整式方程系数为 0 无解（m=1）；② 整式有解但为增根（m=3）！";
            return res;
        }
        const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"1"});
        fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
        res.accepted = check.allMatched;
        res.feedbackMessage = check.detail;
        return res;
    }
    return res;
}

MathSnapshot FractionEqEngine::Snapshot(const MathMisconceptionEngine* misconceptions) const {
    MathSnapshot snap{};
    fsm_.PopulateSnapshot(snap, misconceptions);
    snap.mathTruth = truth_;
    return snap;
}

} // namespace enjoyclass::math
