#include "enjoyclass/math/RadicalEngine.hpp"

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

RadicalEngine::RadicalEngine() { SelectCoach("math_ch11_rad_def"); }

bool RadicalEngine::SupportsCoach(std::string_view coachId) const noexcept {
    return coachId == "math_ch11_rad_def" ||
           coachId == "math_ch11_rad_mul_div" ||
           coachId == "math_ch11_rad_add_sub" ||
           coachId == "MODEL-M14";
}

bool RadicalEngine::SelectCoach(std::string_view coachId) {
    if (!SupportsCoach(coachId)) return false;
    if (coachId == "math_ch11_rad_def") fsm_.Configure("math_ch11_rad_def", "math_rad_concept", 11u, 11u, true, "fig_ch11_def");
    else if (coachId == "math_ch11_rad_mul_div") fsm_.Configure("math_ch11_rad_mul_div", "math_rad_mul_div", 11u, 11u, false, "fig_ch11_mul");
    else if (coachId == "MODEL-M14") fsm_.Configure("MODEL-M14", "math_rad_concept", 11u, 11u, false, "fig_model_m14_radical_eval");
    else fsm_.Configure("math_ch11_rad_add_sub", "math_rad_add_sub", 11u, 11u, false, "fig_ch11_add");
    Reset();
    return true;
}

void RadicalEngine::Reset() {
    fsm_.Reset();
    ConfigureActiveTruth();
}

void RadicalEngine::ConfigureActiveTruth() {
    truth_ = MathTruth{};
    const auto id = fsm_.Meta().coachId;
    if (id == "math_ch11_rad_def") {
        truth_.algebra.expectedSolutions = {"-sqrt(-a)"};
        truth_.algebra.rejectedSolutions = {{"sqrt(-a)", "a < 0 时原式为负，丢掉外侧负号违背符号守恒"}};
    } else if (id == "MODEL-M14") {
        truth_.algebra.expectedSolutions = {"-sqrt(-a)", "4"};
    } else if (id == "math_ch11_rad_mul_div") {
        truth_.algebra.expectedSolutions = {"sqrt(2)/2"};
    } else {
        // sqrt(8) + sqrt(18) = 2sqrt(2) + 3sqrt(2) = 5sqrt(2)
        truth_.algebra.expectedSolutions = {"5sqrt(2)"};
    }
}

MathCoachDispatchResult RadicalEngine::DispatchAction(const MathActionEvent& action, MathMisconceptionEngine* misconceptions) {
    MathCoachDispatchResult res{};
    fsm_.SetTimestamp(action.timestampMs);
    const auto id = fsm_.Meta().coachId;

    if (action.eventType == "reset") { Reset(); res.accepted = true; return res; }
    if (action.eventType == "pose_param") {
        fsm_.SetPoseParam(action.numericValue);
        if (id == "math_ch11_rad_def" && action.numericValue >= 0.5) {
            ObserveVisual(fsm_, misconceptions, "rad_hidden_sign_probe", action.timestampMs);
        } else if (id == "math_ch11_rad_add_sub" && action.numericValue >= 0.5) {
            ObserveVisual(fsm_, misconceptions, "rad_add_segment_counter", action.timestampMs);
        }
        res.accepted = true;
        return res;
    }
    if (action.eventType == "lock_prediction") {
        fsm_.LockPrediction(action.stringValue);
        if (id == "math_ch11_rad_def" && action.stringValue == "pos_sqrt_neg_a") {
            TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_RAD_HIDDEN_SIGN, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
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
        res.feedbackMessage = res.accepted ? "11.1 ★ 隐含符号二次根式硬门禁已放行！" : "请先完成隐含符号探测取证再归纳铁律。";
        return res;
    }
    if (action.eventType == "decode_clue") {
        fsm_.RecordDecodedClue(action.controlId, action.stringValue, 1u);
        res.accepted = true;
        return res;
    }
    if (action.eventType == "select_strategy") {
        if (id == "math_ch11_rad_def" && action.stringValue == "move_a_without_neg") {
            fsm_.RecordStrategySelection(action.stringValue, false, "rad_hidden_sign_probe",
                "反例警告：根号内 -1/a > 0 隐含了 a < 0！负数移入根号必须把负号留在根号外，即 -√(-a)！");
            TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_RAD_HIDDEN_SIGN, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
            ObserveVisual(fsm_, misconceptions, "rad_hidden_sign_probe", action.timestampMs);
            return res;
        }
        if (id == "math_ch11_rad_add_sub" && action.stringValue == "add_radicands_direct") {
            fsm_.RecordStrategySelection(action.stringValue, false, "rad_add_segment_counter",
                "反例警告：√2 + √3 ≈ 3.146 ≠ √5 ≈ 2.236！非同类二次根式绝对不能把被开方数直接相加！");
            TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_RAD_ADD_UNDER_ROOT, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
            ObserveVisual(fsm_, misconceptions, "rad_add_segment_counter", action.timestampMs);
            return res;
        }
        fsm_.RecordStrategySelection(action.stringValue, true, "none", "二次根式化简策略正确！");
        res.accepted = true;
        return res;
    }
    if (action.eventType == "submit_slot") {
        if (id == "math_ch11_rad_def") {
            std::string norm;
            for (char ch : action.stringValue) {
                if (ch != ' ' && ch != '\t' && ch != '\n' && ch != '\r') norm.push_back(ch);
            }
            const bool ok = (norm == "-√(-a)" || norm == "-sqrt(-a)");
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, ok, 0u,
                ok ? "正确！由 -1/a > 0 锁定 a < 0，移入根号留负号在外得 -√(-a)！"
                   : "漏掉了外侧负号！a < 0 时原式 a√(-1/a) 为负值，结果必须带负号 -√(-a)！", ok);
            if (!ok) {
                TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_RAD_HIDDEN_SIGN, MathTriggerSource::StepSlotValidator, action.timestampMs);
                ObserveVisual(fsm_, misconceptions, "rad_hidden_sign_probe", action.timestampMs);
            }
            res.accepted = ok;
            res.feedbackMessage = fsm_.Progress().diagnosticMessage;
            return res;
        }
        if (id == "math_ch11_rad_add_sub") {
            const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"5sqrt(2)"}, true);
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
            if (!check.allMatched) {
                TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_RAD_ADD_UNDER_ROOT, MathTriggerSource::StepSlotValidator, action.timestampMs);
                ObserveVisual(fsm_, misconceptions, "rad_add_segment_counter", action.timestampMs);
            }
            res.accepted = check.allMatched;
            res.feedbackMessage = check.allMatched ? "正确！先化最简 √8=2√2、√18=3√2，再合并同类二次根式得 5√2！" : "先分别化为最简二次根式再合并同类项！";
            return res;
        }
        if (id == "MODEL-M14") {
            const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"4"});
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
            res.accepted = check.allMatched;
            res.feedbackMessage = check.allMatched ? "整体代换速算正确！x=√3+√2 ⇒ (x-√3)²=2 ⇒ x²-2√3x=-1 ⇒ 原式=4！" : check.detail;
            return res;
        }
        if (id == "math_ch11_rad_mul_div") {
            std::string norm;
            for (char ch : action.stringValue) {
                if (ch != ' ' && ch != '\t' && ch != '\n' && ch != '\r') norm.push_back(ch);
            }
            if (norm == "√3+√2" || norm == "sqrt(3)+sqrt(2)" || norm == "√2+√3" || norm == "sqrt(2)+sqrt(3)") {
                fsm_.RecordSlotSubmission(action.controlId, action.stringValue, true, 0u,
                    "共轭分母有理化正确：1/(√3-√2) = √3 + √2！", true);
                res.accepted = true;
                res.feedbackMessage = fsm_.Progress().diagnosticMessage;
                return res;
            }
        }
        const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"sqrt(2)/2"}, true);
        fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
        res.accepted = check.allMatched;
        res.feedbackMessage = check.detail;
        return res;
    }
    return res;
}

MathSnapshot RadicalEngine::Snapshot(const MathMisconceptionEngine* misconceptions) const {
    MathSnapshot snap{};
    fsm_.PopulateSnapshot(snap, misconceptions);
    snap.mathTruth = truth_;
    return snap;
}

} // namespace enjoyclass::math
