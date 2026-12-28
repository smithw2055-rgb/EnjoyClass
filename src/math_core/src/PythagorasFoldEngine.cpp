#include "enjoyclass/math/PythagorasFoldEngine.hpp"

#include "enjoyclass/math/AlgebraicEquivChecker.hpp"
#include "enjoyclass/math/GeometryProofValidator.hpp"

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

PythagorasFoldEngine::PythagorasFoldEngine() {
    SelectCoach("math_ch03_pyth_explore");
}

bool PythagorasFoldEngine::SupportsCoach(std::string_view coachId) const noexcept {
    return coachId == "math_ch03_pyth_explore" ||
           coachId == "math_ch03_pyth_converse" ||
           coachId == "math_ch03_pyth_fold_app" ||
           coachId == "MODEL-M05";
}

bool PythagorasFoldEngine::SelectCoach(std::string_view coachId) {
    if (!SupportsCoach(coachId)) return false;
    if (coachId == "math_ch03_pyth_explore") {
        fsm_.Configure("math_ch03_pyth_explore", "math_pyth_theorem", 3u, 3u, true, "fig_ch03_pyth_explore");
    } else if (coachId == "math_ch03_pyth_converse") {
        fsm_.Configure("math_ch03_pyth_converse", "math_pyth_converse", 3u, 3u, false, "fig_ch03_pyth_converse");
    } else if (coachId == "math_ch03_pyth_fold_app") {
        fsm_.Configure("math_ch03_pyth_fold_app", "math_pyth_application", 3u, 3u, false, "fig_ch03_pyth_fold");
    } else {
        fsm_.Configure("MODEL-M05", "math_pyth_application", 3u, 3u, false, "fig_model_m05_fold_net");
    }
    Reset();
    return true;
}

void PythagorasFoldEngine::Reset() {
    fsm_.Reset();
    zhaoShuangVerified_ = false;
    diagAcAdded_ = false;
    ConfigureActiveTruth();
}

void PythagorasFoldEngine::ConfigureActiveTruth() {
    truth_ = MathTruth{};
    const auto id = fsm_.Meta().coachId;
    if (id == "math_ch03_pyth_explore") {
        truth_.geometry.exactValues = {"5", "sqrt(7)"};
        truth_.algebra.expectedSolutions = {"5", "sqrt(7)"};
    } else if (id == "math_ch03_pyth_converse") {
        truth_.geometry.validAuxLineId = "aux_connect_ac";
        truth_.geometry.exactValues = {"36"};
        truth_.algebra.expectedSolutions = {"36"};
    } else if (id == "math_ch03_pyth_fold_app") {
        truth_.geometry.validAuxLineId = "aux_fold_rt_efc";
        truth_.geometry.exactValues = {"3"};
        truth_.algebra.expectedSolutions = {"3"};
    } else {
        truth_.geometry.validAuxLineId = "aux_unfold_cylinder";
        truth_.geometry.exactValues = {"10"};
        truth_.algebra.expectedSolutions = {"10"};
    }
}

MathCoachDispatchResult PythagorasFoldEngine::DispatchAction(
    const MathActionEvent& action,
    MathMisconceptionEngine* misconceptions) {
    MathCoachDispatchResult res{};
    fsm_.SetTimestamp(action.timestampMs);
    const auto id = fsm_.Meta().coachId;

    if (action.eventType == "reset") {
        Reset();
        res.accepted = true;
        res.feedbackMessage = "已重置第 3 章勾股定理教练台状态。";
        return res;
    }
    if (action.eventType == "request_hint") {
        const auto tier = fsm_.RequestNextHintTier();
        res.accepted = true;
        res.feedbackMessage = "已解锁第 " + std::to_string(tier) + " 阶勾股定理启发提示。";
        return res;
    }
    if (action.eventType == "pose_param") {
        fsm_.SetPoseParam(action.numericValue);
        if (id == "math_ch03_pyth_explore") {
            fsm_.SetCasePose(action.numericValue < 0.5, action.numericValue >= 0.5);
            if (action.numericValue >= 0.5) {
                zhaoShuangVerified_ = true;
                ObserveVisual(fsm_, misconceptions, "pyth_two_hypotenuse_cases", action.timestampMs);
                res.feedbackMessage = "双构型切换：当 4 作斜边时，另一直角边为 √(4²-3²)=√7！";
            } else {
                res.feedbackMessage = "构型①：3、4 同为直角边，斜边为 5。";
            }
        } else if (id == "math_ch03_pyth_fold_app" && action.numericValue >= 0.5) {
            ObserveVisual(fsm_, misconceptions, "pyth_fold_shadow_triangle", action.timestampMs);
            res.feedbackMessage = "纸片翻折重影对齐：AF=AB=6，EF=BE=x，锁定 Rt△EFC 三边 (4, x, 8-x)！";
        } else {
            res.feedbackMessage = "已更新勾股/翻折动态配图姿态。";
        }
        res.accepted = true;
        return res;
    }
    if (action.eventType == "lock_prediction") {
        fsm_.LockPrediction(action.stringValue);
        if (id == "math_ch03_pyth_explore" && action.stringValue == "only_5") {
            TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_PYTH_HYPOT_ASSUME, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
        }
        res.accepted = true;
        res.feedbackMessage = "已锁存直觉预判，请在双构型配图中检验未定斜边情形。";
        return res;
    }
    if (action.eventType == "observe_counter") {
        ObserveVisual(fsm_, misconceptions, action.stringValue, action.timestampMs);
        res.accepted = true;
        res.feedbackMessage = "已完成双构型/反例配图取证。";
        return res;
    }
    if (action.eventType == "consolidate_rule") {
        const bool ok = (action.stringValue == "rule_correct" || action.numericValue >= 1.0);
        const bool cleared = fsm_.ConsolidateHardGateRule(ok);
        res.accepted = cleared;
        res.feedbackMessage = cleared
            ? "防错判据归纳通过！3.1 勾股定理硬门禁已放行。"
            : "请先完成预测锁存与未定斜边双构型取证。";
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
        if (id == "math_ch03_pyth_explore" && strat == "assume_4_leg_only") {
            fsm_.RecordStrategySelection(std::string(strat), false, "missing_case_branch",
                "反例警告：题目未指明 4 是直角边还是斜边，单按直角边算会漏掉 √7 这一解！");
            TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_PYTH_HYPOT_ASSUME, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
            ObserveVisual(fsm_, misconceptions, "pyth_two_hypotenuse_cases", action.timestampMs);
            return res;
        }
        if (id == "math_ch03_pyth_converse") {
            if (strat == "direct_area_no_right_proof" || strat == "wrong_max_side") {
                fsm_.RecordStrategySelection(std::string(strat), false, "pyth_converse_max_side",
                    "反例警告：必须先连接对角线 AC=5，找出最大边 AD=13 并验 5²+12²=13² 证出 ∠ACD=90°，才能套直角三角形面积公式！");
                TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_PYTH_MAX_SIDE_CHECK, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
                ObserveVisual(fsm_, misconceptions, "pyth_converse_max_side", action.timestampMs);
                return res;
            }
            diagAcAdded_ = true;
            fsm_.RecordStrategySelection(std::string(strat), true, "none", "辅助线成功：连接 AC 得 AC=5，再由最大边 13 检验逆定理证 ∠ACD=90°！");
            res.accepted = true;
            return res;
        }
        if (id == "math_ch03_pyth_fold_app" && strat == "guess_without_eq") {
            fsm_.RecordStrategySelection(std::string(strat), false, "pyth_fold_shadow_triangle",
                "死胡同：折纸题不能靠目测比例，应设 BE=x，利用折后全等 EF=x、EC=8-x 在 Rt△EFC 中列勾股方程！");
            TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_PYTH_FOLD_EQ_MISS, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
            ObserveVisual(fsm_, misconceptions, "pyth_fold_shadow_triangle", action.timestampMs);
            return res;
        }
        fsm_.RecordStrategySelection(std::string(strat), true, "none", "建模策略正确，请完成核心勾股计算。");
        res.accepted = true;
        return res;
    }

    if (action.eventType == "submit_slot") {
        if (id == "math_ch03_pyth_explore") {
            if (action.controlId == "zhaoshuang_inner_area") {
                const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"1"});
                fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, false);
                zhaoShuangVerified_ = check.allMatched;
                res.accepted = check.allMatched;
                res.feedbackMessage = check.allMatched ? "正确！a²+b²=13, a=2 ⇒ b=3，中间小正方形面积 (b-a)²=1。" : check.detail;
                return res;
            }
            const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"5", "sqrt(7)"});
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
            if (!check.allMatched) {
                TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_PYTH_HYPOT_ASSUME, MathTriggerSource::StepSlotValidator, action.timestampMs);
                ObserveVisual(fsm_, misconceptions, "pyth_two_hypotenuse_cases", action.timestampMs);
                fsm_.SetCounterExample("missing_case_branch", true);
            } else {
                ObserveVisual(fsm_, misconceptions, "pyth_two_hypotenuse_cases", action.timestampMs);
            }
            res.accepted = check.allMatched;
            res.feedbackMessage = check.allMatched ? "双解核验全过！第三边为 5（4作直角边）或 √7（4作斜边）。" : check.detail;
            return res;
        }
        if (id == "math_ch03_pyth_converse") {
            if (action.controlId == "right_vertex") {
                const bool ok = (action.stringValue == "C" || action.stringValue == "ACD");
                fsm_.RecordSlotSubmission(action.controlId, action.stringValue, ok, 0u,
                    ok ? "正确！最大边 AD=13 正对直角顶点 C（∠ACD=90°）。" : "直角必须对着三条边中的最大边 AD=13！", false);
                if (!ok) {
                    TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_PYTH_MAX_SIDE_CHECK, MathTriggerSource::StepSlotValidator, action.timestampMs);
                    ObserveVisual(fsm_, misconceptions, "pyth_converse_max_side", action.timestampMs);
                }
                res.accepted = ok;
                res.feedbackMessage = fsm_.Progress().diagnosticMessage;
                return res;
            }
            const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"36"});
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
            if (!check.allMatched) {
                TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_PYTH_MAX_SIDE_CHECK, MathTriggerSource::StepSlotValidator, action.timestampMs);
            }
            res.accepted = check.allMatched;
            res.feedbackMessage = check.allMatched ? "正确！S△ABC=6，S△ACD=30，总面积 36。" : check.detail;
            return res;
        }
        if (id == "math_ch03_pyth_fold_app") {
            const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"3"});
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
            if (!check.allMatched) {
                TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_PYTH_FOLD_EQ_MISS, MathTriggerSource::StepSlotValidator, action.timestampMs);
                ObserveVisual(fsm_, misconceptions, "pyth_fold_shadow_triangle", action.timestampMs);
                fsm_.SetCounterExample("pyth_fold_shadow_triangle", true);
            }
            res.accepted = check.allMatched;
            res.feedbackMessage = check.allMatched ? "正确！解勾股方程 x²+4²=(8-x)² 得 BE = 3。" : "检查 Rt△EFC 的三边：FC=10-6=4，EC=8-x，EF=x，列方程 x²+16=(8-x)²。";
            return res;
        }
        if (id == "MODEL-M05") {
            const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"10"});
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
            res.accepted = check.allMatched;
            res.feedbackMessage = check.allMatched ? "正确！绕半圈展开宽度为 12/2=6 cm，高 8 cm，最短路程 √(6²+8²)=10 cm。" : check.detail;
            return res;
        }
    }

    res.accepted = false;
    res.feedbackMessage = "未识别的操作事件。";
    return res;
}

MathSnapshot PythagorasFoldEngine::Snapshot(const MathMisconceptionEngine* misconceptions) const {
    MathSnapshot snap{};
    fsm_.PopulateSnapshot(snap, misconceptions);
    snap.mathTruth = truth_;
    return snap;
}

} // namespace enjoyclass::math
