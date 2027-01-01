#include "enjoyclass/math/StatsProbEngine.hpp"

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

StatsProbEngine::StatsProbEngine() { SelectCoach("math_ch06_stat_survey"); }

bool StatsProbEngine::SupportsCoach(std::string_view coachId) const noexcept {
    return coachId == "math_ch06_stat_survey" ||
           coachId == "math_ch06_stat_charts" ||
           coachId == "math_ch06_stat_freq" ||
           coachId == "math_ch06_stat_hist" ||
           coachId == "math_ch07_prob_events" ||
           coachId == "math_ch07_prob_chance" ||
           coachId == "math_ch07_prob_freq" ||
           coachId == "MODEL-M09";
}

bool StatsProbEngine::SelectCoach(std::string_view coachId) {
    if (!SupportsCoach(coachId)) return false;
    if (coachId == "math_ch06_stat_survey") fsm_.Configure("math_ch06_stat_survey", "math_stat_survey", 6u, 6u, false, "fig_ch06_survey");
    else if (coachId == "math_ch06_stat_charts") fsm_.Configure("math_ch06_stat_charts", "math_stat_charts", 6u, 6u, false, "fig_ch06_charts");
    else if (coachId == "math_ch06_stat_freq") fsm_.Configure("math_ch06_stat_freq", "math_stat_freq", 6u, 6u, false, "fig_ch06_freq");
    else if (coachId == "math_ch06_stat_hist") fsm_.Configure("math_ch06_stat_hist", "math_stat_hist", 6u, 6u, false, "fig_ch06_hist");
    else if (coachId == "math_ch07_prob_events") fsm_.Configure("math_ch07_prob_events", "math_prob_events", 7u, 7u, false, "fig_ch07_events");
    else if (coachId == "math_ch07_prob_chance") fsm_.Configure("math_ch07_prob_chance", "math_prob_chance", 7u, 7u, false, "fig_ch07_chance");
    else if (coachId == "MODEL-M09") fsm_.Configure("MODEL-M09", "math_stat_hist", 6u, 7u, false, "fig_model_m09_dual_chart");
    else fsm_.Configure("math_ch07_prob_freq", "math_prob_freq", 7u, 7u, false, "fig_ch07_freq");
    Reset();
    return true;
}

void StatsProbEngine::Reset() {
    fsm_.Reset();
    ConfigureActiveTruth();
}

void StatsProbEngine::ConfigureActiveTruth() {
    truth_ = MathTruth{};
    const auto id = fsm_.Meta().coachId;
    if (id == "math_ch06_stat_survey") truth_.algebra.expectedSolutions = {"200"};
    else if (id == "math_ch06_stat_hist") truth_.algebra.expectedSolutions = {"80"};
    else if (id == "MODEL-M09") truth_.algebra.expectedSolutions = {"90", "1140"};
    else if (id == "math_ch07_prob_freq") truth_.algebra.expectedSolutions = {"0.5"};
    else truth_.algebra.expectedSolutions = {"1"};
}

MathCoachDispatchResult StatsProbEngine::DispatchAction(const MathActionEvent& action, MathMisconceptionEngine* misconceptions) {
    MathCoachDispatchResult res{};
    fsm_.SetTimestamp(action.timestampMs);
    const auto id = fsm_.Meta().coachId;

    if (action.eventType == "reset") { Reset(); res.accepted = true; return res; }
    if (action.eventType == "pose_param") {
        fsm_.SetPoseParam(action.numericValue);
        if (id == "math_ch07_prob_freq" && action.numericValue >= 0.5) {
            ObserveVisual(fsm_, misconceptions, "prob_frequency_convergence", action.timestampMs);
        }
        res.accepted = true;
        res.feedbackMessage = "已更新统计/概率模拟试验次数。";
        return res;
    }
    if (action.eventType == "decode_clue") {
        fsm_.RecordDecodedClue(action.controlId, action.stringValue, 1u);
        res.accepted = true;
        return res;
    }
    if (action.eventType == "select_strategy") {
        if (id == "math_ch06_stat_survey" && action.stringValue == "sample_size_with_unit") {
            fsm_.RecordStrategySelection(action.stringValue, false, "stat_sample_capacity_card",
                "反例警告：样本容量是纯数字（如 200），绝不能带“名/人/个”等单位！");
            TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_STAT_SAMPLE_SIZE, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
            ObserveVisual(fsm_, misconceptions, "stat_sample_capacity_card", action.timestampMs);
            return res;
        }
        if (id == "math_ch06_stat_hist" && action.stringValue == "include_upper_bound") {
            fsm_.RecordStrategySelection(action.stringValue, false, "stat_hist_sector_link",
                "反例警告：频数直方图分组遵循“含左不含右（上限不在内）”，边界值 80 应归入下一组 [80, 90)！");
            TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_STAT_HIST_BOUND, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
            ObserveVisual(fsm_, misconceptions, "stat_hist_sector_link", action.timestampMs);
            return res;
        }
        if (id == "math_ch07_prob_freq" && action.stringValue == "gambler_fallacy") {
            fsm_.RecordStrategySelection(action.stringValue, false, "prob_frequency_convergence",
                "反例警告：硬币无记忆！连出 4 次正面后第 5 次正反概率仍是 0.5，大数定律仅在大量重复试验中收敛！");
            TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_PROB_SMALL_TRIAL, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
            ObserveVisual(fsm_, misconceptions, "prob_frequency_convergence", action.timestampMs);
            return res;
        }
        fsm_.RecordStrategySelection(action.stringValue, true, "none", "策略正确，进入数值核验。");
        res.accepted = true;
        return res;
    }
    if (action.eventType == "submit_slot") {
        if (id == "math_ch06_stat_survey") {
            // Reject unit suffixes like "200名/人/个/户/支/分"
            if (action.stringValue.find("名") != std::string::npos || action.stringValue.find("人") != std::string::npos ||
                action.stringValue.find("个") != std::string::npos || action.stringValue.find("户") != std::string::npos ||
                action.stringValue.find("支") != std::string::npos || action.stringValue.find("分") != std::string::npos) {
                TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_STAT_SAMPLE_SIZE, MathTriggerSource::StepSlotValidator, action.timestampMs);
                ObserveVisual(fsm_, misconceptions, "stat_sample_capacity_card", action.timestampMs);
                res.accepted = false;
                res.feedbackMessage = "样本容量必须是纯数字 200，不能带单位！";
                return res;
            }
            const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"200"});
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
            res.accepted = check.allMatched;
            res.feedbackMessage = check.allMatched ? "正确！样本容量为纯数字 200。" : check.detail;
            return res;
        }
        if (id == "math_ch06_stat_charts" || id == "math_ch06_stat_freq") {
            const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"90"});
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
            res.accepted = check.allMatched;
            res.feedbackMessage = check.detail;
            return res;
        }
        if (id == "math_ch07_prob_events") {
            const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"0"});
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
            res.accepted = check.allMatched;
            res.feedbackMessage = check.detail;
            return res;
        }
        if (id == "math_ch07_prob_chance") {
            const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"3/10"});
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
            res.accepted = check.allMatched;
            res.feedbackMessage = check.detail;
            return res;
        }
        if (id == "math_ch07_prob_freq") {
            const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"0.5"});
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
            res.accepted = check.allMatched;
            res.feedbackMessage = check.detail;
            return res;
        }
        if (id == "MODEL-M09") {
            const std::vector<std::string_view> target = (action.controlId == "estimate_total")
                ? std::vector<std::string_view>{"1140"}
                : std::vector<std::string_view>{"90"};
            const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, target);
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
            res.accepted = check.allMatched;
            res.feedbackMessage = check.allMatched ? "双图联动补全正确：样本容量 n=90，全校估测 80 分及以上约 1140 人！" : check.detail;
            return res;
        }
        const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"80"});
        fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
        res.accepted = check.allMatched;
        res.feedbackMessage = check.detail;
        return res;
    }
    return res;
}

MathSnapshot StatsProbEngine::Snapshot(const MathMisconceptionEngine* misconceptions) const {
    MathSnapshot snap{};
    fsm_.PopulateSnapshot(snap, misconceptions);
    snap.mathTruth = truth_;
    return snap;
}

} // namespace enjoyclass::math
