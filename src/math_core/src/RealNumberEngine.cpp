#include "enjoyclass/math/RealNumberEngine.hpp"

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

RealNumberEngine::RealNumberEngine() {
    SelectCoach("math_ch02_sqrt");
}

bool RealNumberEngine::SupportsCoach(std::string_view coachId) const noexcept {
    return coachId == "math_ch02_sqrt" ||
           coachId == "math_ch02_cbrt" ||
           coachId == "math_ch02_real_number_line" ||
           coachId == "math_ch02_approx_precision" ||
           coachId == "MODEL-M04";
}

bool RealNumberEngine::SelectCoach(std::string_view coachId) {
    if (!SupportsCoach(coachId)) return false;
    if (coachId == "math_ch02_sqrt") {
        fsm_.Configure("math_ch02_sqrt", "math_real_sqrt", 2u, 2u, true, "fig_ch02_sqrt");
    } else if (coachId == "math_ch02_cbrt") {
        fsm_.Configure("math_ch02_cbrt", "math_real_cbrt", 2u, 2u, false, "fig_ch02_cbrt");
    } else if (coachId == "math_ch02_real_number_line") {
        fsm_.Configure("math_ch02_real_number_line", "math_real_set", 2u, 2u, false, "fig_ch02_real_axis");
    } else if (coachId == "math_ch02_approx_precision") {
        fsm_.Configure("math_ch02_approx_precision", "math_real_approx", 2u, 2u, false, "fig_ch02_approx");
    } else {
        fsm_.Configure("MODEL-M04", "math_real_set", 2u, 2u, false, "fig_model_m04_nonneg");
    }
    Reset();
    return true;
}

void RealNumberEngine::Reset() {
    fsm_.Reset();
    unboxedInnerSqrt_ = false;
    ConfigureActiveTruth();
}

void RealNumberEngine::ConfigureActiveTruth() {
    truth_ = MathTruth{};
    const auto id = fsm_.Meta().coachId;
    if (id == "math_ch02_sqrt") {
        truth_.algebra.expectedSolutions = {"2", "-2"};
        truth_.algebra.rejectedSolutions = {{"4", "跳过了“先化简√16=4再求平方根”的双层嵌套"}, {"-4", "将√16误当成16直接开方"}};
    } else if (id == "math_ch02_cbrt") {
        truth_.algebra.expectedSolutions = {"2"};
        truth_.algebra.rejectedSolutions = {{"-2", "立方根与原数同号且唯一"}};
    } else if (id == "math_ch02_real_number_line") {
        truth_.algebra.expectedSolutions = {"1+sqrt(5)", "1-sqrt(5)"};
    } else if (id == "math_ch02_approx_precision") {
        truth_.algebra.domainSpec = "52.35 <= m < 52.45";
        truth_.algebra.expectedSolutions = {"百位"};
    } else {
        truth_.algebra.expectedSolutions = {"2sqrt(2)", "-2sqrt(2)"};
        truth_.algebra.domainSpec = "x = 3";
    }
}

MathCoachDispatchResult RealNumberEngine::DispatchAction(
    const MathActionEvent& action,
    MathMisconceptionEngine* misconceptions) {
    MathCoachDispatchResult res{};
    fsm_.SetTimestamp(action.timestampMs);
    const auto id = fsm_.Meta().coachId;

    if (action.eventType == "reset") {
        Reset();
        res.accepted = true;
        res.feedbackMessage = "已重置第 2 章实数教练台状态。";
        return res;
    }
    if (action.eventType == "request_hint") {
        const auto tier = fsm_.RequestNextHintTier();
        res.accepted = true;
        res.feedbackMessage = "已解锁第 " + std::to_string(tier) + " 阶实数启发提示。";
        return res;
    }
    if (action.eventType == "pose_param") {
        fsm_.SetPoseParam(action.numericValue);
        if (id == "math_ch02_sqrt" && action.numericValue >= 0.5) {
            unboxedInnerSqrt_ = true;
            ObserveVisual(fsm_, misconceptions, "sqrt_nested_wording_box", action.timestampMs);
            res.feedbackMessage = "双层拆盒完成：√16 = 4 → 再求 4 的平方根分叉出 +2 与 -2！";
        } else {
            res.feedbackMessage = "已更新数轴/拆盒配图进度。";
        }
        res.accepted = true;
        return res;
    }
    if (action.eventType == "lock_prediction") {
        fsm_.LockPrediction(action.stringValue);
        if (id == "math_ch02_sqrt" && (action.stringValue == "pm4" || action.stringValue == "pos4")) {
            TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_SQRT_ARITH_CONFUSE, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
        }
        res.accepted = true;
        res.feedbackMessage = "已锁存初始直觉预判，请进入双层拆盒取证。";
        return res;
    }
    if (action.eventType == "observe_counter") {
        ObserveVisual(fsm_, misconceptions, action.stringValue, action.timestampMs);
        res.accepted = true;
        res.feedbackMessage = "已完成反例配图观察。";
        return res;
    }
    if (action.eventType == "consolidate_rule") {
        const bool ok = (action.stringValue == "rule_correct" || action.numericValue >= 1.0);
        const bool cleared = fsm_.ConsolidateHardGateRule(ok);
        res.accepted = cleared;
        res.feedbackMessage = cleared
            ? "防错铁律归纳通过！2.1 硬门禁已放行。"
            : "请先完成预测锁存与双层拆盒取证，并选择正确的平方根/算术平方根区分判据。";
        return res;
    }
    if (action.eventType == "decode_clue") {
        fsm_.RecordDecodedClue(action.controlId, action.stringValue, 1u);
        if (id == "math_ch02_sqrt" && action.controlId == "unbox_sqrt16") {
            unboxedInnerSqrt_ = true;
        }
        res.accepted = true;
        res.feedbackMessage = "审题译码成功：" + action.stringValue;
        return res;
    }
    if (action.eventType == "select_strategy") {
        const std::string_view strat = action.stringValue;
        if (id == "math_ch02_sqrt" && strat == "roots_equal_eq") {
            fsm_.RecordStrategySelection(std::string(strat), false, "sqrt_nested_wording_box",
                "反例警告：同一正数的两个不同平方根互为相反数（相加=0），不能直接列相等！");
            TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_SQRT_ARITH_CONFUSE, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
            ObserveVisual(fsm_, misconceptions, "sqrt_nested_wording_box", action.timestampMs);
            return res;
        }
        if (id == "math_ch02_real_number_line" && strat == "pi_over_3_rational") {
            fsm_.RecordStrategySelection(std::string(strat), false, "real_rational_irrational_sieve",
                "反例警告：π/3 虽带分数线，但分子 π 不是整数，它仍是无限不循环小数（无理数）！");
            TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_IRRATIONAL_FRAC_PI, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
            ObserveVisual(fsm_, misconceptions, "real_rational_irrational_sieve", action.timestampMs);
            return res;
        }
        fsm_.RecordStrategySelection(std::string(strat), true, "none", "策略正确，请完成精确数值/表达式填空。");
        res.accepted = true;
        return res;
    }

    if (action.eventType == "submit_slot") {
        if (id == "math_ch02_sqrt") {
            if (action.controlId == "sqrt_neg5_sq") {
                const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"5"});
                fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
                if (!check.allMatched) {
                    TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_SQRT_SQUARE_ABS, MathTriggerSource::StepSlotValidator, action.timestampMs);
                    ObserveVisual(fsm_, misconceptions, "sqrt_abs_nonnegative_gate", action.timestampMs);
                }
                res.accepted = check.allMatched;
                res.feedbackMessage = check.allMatched ? "正确！√((-5)²)=|-5|=5，算术平方根恒非负。" : "算术平方根结果不能为负，√(a²)=|a|！";
                return res;
            }
            if (action.controlId == "restore_original_num") {
                const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"9"});
                fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
                if (!check.allMatched) {
                    TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_SQRT_ARITH_CONFUSE, MathTriggerSource::StepSlotValidator, action.timestampMs);
                }
                res.accepted = check.allMatched;
                res.feedbackMessage = check.allMatched ? "正确！求出 a=-1 后代回平方根 -3，再平方还原得原正数 9！" : "求出 a=-1 后别停下！题目问的是原正数，还要把平方根再平方。";
                return res;
            }
            const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"2", "-2"});
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
            if (!check.allMatched) {
                TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_SQRT_ARITH_CONFUSE, MathTriggerSource::StepSlotValidator, action.timestampMs);
                ObserveVisual(fsm_, misconceptions, "sqrt_nested_wording_box", action.timestampMs);
                fsm_.SetCounterExample("sqrt_nested_wording_box", true);
            } else {
                ObserveVisual(fsm_, misconceptions, "sqrt_nested_wording_box", action.timestampMs);
            }
            res.accepted = check.allMatched;
            res.feedbackMessage = check.allMatched ? "完全正确！先算 √16=4，再求 4 的平方根得 ±2。" : "请先拆开第一层 √16=4，再求正数 4 的两个平方根！";
            return res;
        }
        if (id == "math_ch02_cbrt") {
            const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"2"});
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
            if (!check.allMatched) {
                TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_CBRT_SIGN_CONFUSE, MathTriggerSource::StepSlotValidator, action.timestampMs);
                ObserveVisual(fsm_, misconceptions, "cbrt_unique_sign_match", action.timestampMs);
                fsm_.SetCounterExample("cbrt_unique_sign_match", true);
            }
            res.accepted = check.allMatched;
            res.feedbackMessage = check.allMatched ? "正确！立方根保号且唯一，结果为 2。" : "注意立方根与原数符号一致且只有一个实数根（无 ± 双解）。";
            return res;
        }
        if (id == "math_ch02_real_number_line") {
            if (action.controlId == "frac_part_sqrt13") {
                const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"sqrt(13)-3"});
                fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
                res.accepted = check.allMatched;
                res.feedbackMessage = check.allMatched ? "正确！3 < √13 < 4，小数部分必须保持精确表达 √13 - 3。" : "不能用近似小数 0.6 代替精确无理数小数部分，应写成 原数 - 整数部分！";
                return res;
            }
            const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"1+sqrt(5)", "1-sqrt(5)"});
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
            if (!check.allMatched) {
                TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_IRRATIONAL_FRAC_PI, MathTriggerSource::StepSlotValidator, action.timestampMs);
                ObserveVisual(fsm_, misconceptions, "real_rational_irrational_sieve", action.timestampMs);
            }
            res.accepted = check.allMatched;
            res.feedbackMessage = check.allMatched ? "正确！以 A(1) 为圆心半径 √5 向左右交数轴于 1±√5。" : check.detail;
            return res;
        }
        if (id == "math_ch02_approx_precision") {
            if (action.controlId == "place_value") {
                const bool ok = (action.stringValue == "百位" || action.stringValue == "hundreds");
                fsm_.RecordSlotSubmission(action.controlId, action.stringValue, ok, 0u,
                    ok ? "正确！3.20×10⁴=32000，末位有效数字 0 位于百位。" : "请把 3.20×10⁴ 还原为 32000，看末位 0 站在哪一个数位格！", ok);
                if (!ok) {
                    TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_APPROX_TRAILING_ZERO, MathTriggerSource::StepSlotValidator, action.timestampMs);
                    ObserveVisual(fsm_, misconceptions, "approx_place_value_ruler", action.timestampMs);
                    fsm_.SetCounterExample("approx_place_value_ruler", true);
                }
                res.accepted = ok;
                res.feedbackMessage = fsm_.Progress().diagnosticMessage;
                return res;
            }
            const auto check = AlgebraicEquivChecker::CompareInequality(action.stringValue, "52.35 <= m < 52.45");
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.matched, 0u, check.detail, check.matched);
            if (!check.matched) {
                TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_APPROX_TRAILING_ZERO, MathTriggerSource::StepSlotValidator, action.timestampMs);
                ObserveVisual(fsm_, misconceptions, "approx_place_value_ruler", action.timestampMs);
            }
            res.accepted = check.matched;
            res.feedbackMessage = check.detail;
            return res;
        }
        if (id == "MODEL-M04") {
            // SuKe 2024 G8A teaches square roots before G8B Ch11 radical simplification: accept both ±√8 and ±2√2!
            const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"2sqrt(2)", "-2sqrt(2)"}, false);
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
            if (!check.allMatched) {
                TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_SQRT_ARITH_CONFUSE, MathTriggerSource::StepSlotValidator, action.timestampMs);
            }
            res.accepted = check.allMatched;
            res.feedbackMessage = check.detail;
            return res;
        }
    }

    res.accepted = false;
    res.feedbackMessage = "未识别的操作事件。";
    return res;
}

MathSnapshot RealNumberEngine::Snapshot(const MathMisconceptionEngine* misconceptions) const {
    MathSnapshot snap{};
    fsm_.PopulateSnapshot(snap, misconceptions);
    snap.mathTruth = truth_;
    return snap;
}

} // namespace enjoyclass::math
