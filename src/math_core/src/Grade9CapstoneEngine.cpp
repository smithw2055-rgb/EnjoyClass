#include "enjoyclass/math/Grade9CapstoneEngine.hpp"

#include "enjoyclass/math/AlgebraicEquivChecker.hpp"

namespace enjoyclass::math {

Grade9CapstoneEngine::Grade9CapstoneEngine() { SelectCoach("ZK-M01"); }

bool Grade9CapstoneEngine::SupportsCoach(std::string_view coachId) const noexcept {
    return coachId == "ZK-M01" ||
           coachId == "ZK-M02" ||
           coachId == "ZK-M03" ||
           coachId == "ZK-M04" ||
           coachId == "ZK-M05" ||
           coachId == "ZK-M06" ||
           coachId == "ZK-M07" ||
           coachId == "ZK-M08";
}

bool Grade9CapstoneEngine::SelectCoach(std::string_view coachId) {
    if (!SupportsCoach(coachId)) return false;
    if (coachId == "ZK-M01") fsm_.Configure("ZK-M01", "math_g9_quadratic", 12u, 12u, false, "fig_zk_m01_quad");
    else if (coachId == "ZK-M02") fsm_.Configure("ZK-M02", "math_g9_circle_tangent", 12u, 12u, false, "fig_zk_m02_circle");
    else if (coachId == "ZK-M03") fsm_.Configure("ZK-M03", "math_g9_hidden_circle", 12u, 12u, false, "fig_zk_m03_hidden");
    else if (coachId == "ZK-M04") fsm_.Configure("ZK-M04", "math_g9_similarity", 12u, 12u, false, "fig_zk_m04_sim");
    else if (coachId == "ZK-M05") fsm_.Configure("ZK-M05", "math_g9_trig", 12u, 12u, false, "fig_zk_m05_trig");
    else if (coachId == "ZK-M06") fsm_.Configure("ZK-M06", "math_g9_parabola_area", 12u, 12u, false, "fig_zk_m06_area");
    else if (coachId == "ZK-M07") fsm_.Configure("ZK-M07", "math_g9_parabola_exist", 12u, 12u, false, "fig_zk_m07_exist");
    else fsm_.Configure("ZK-M08", "math_g9_extremum", 12u, 12u, false, "fig_zk_m08_extremum");
    Reset();
    return true;
}

void Grade9CapstoneEngine::Reset() {
    fsm_.Reset();
    ConfigureActiveTruth();
}

void Grade9CapstoneEngine::ConfigureActiveTruth() {
    truth_ = MathTruth{};
    const auto id = fsm_.Meta().coachId;
    if (id == "ZK-M01") truth_.algebra.expectedSolutions = {"7"};
    else if (id == "ZK-M02") truth_.geometry.exactValues = {"40", "140"};
    else if (id == "ZK-M03") truth_.geometry.exactValues = {"sqrt(5)-1"};
    else if (id == "ZK-M04") truth_.geometry.exactValues = {"6"};
    else if (id == "ZK-M05") truth_.geometry.exactValues = {"20sqrt(3)"};
    else if (id == "ZK-M06") truth_.algebra.expectedSolutions = {"8"};
    else if (id == "ZK-M07") truth_.algebra.expectedSolutions = {"3"};
    else truth_.geometry.exactValues = {"2sqrt(3)"};
}

MathCoachDispatchResult Grade9CapstoneEngine::DispatchAction(
    const MathActionEvent& action,
    MathMisconceptionEngine* /*misconceptions*/) {
    MathCoachDispatchResult res{};
    fsm_.SetTimestamp(action.timestampMs);
    const auto id = fsm_.Meta().coachId;

    if (action.eventType == "reset") { Reset(); res.accepted = true; return res; }
    if (action.eventType == "pose_param") {
        fsm_.SetPoseParam(action.numericValue);
        res.accepted = true;
        return res;
    }
    if (action.eventType == "decode_clue") {
        fsm_.RecordDecodedClue(action.controlId, action.stringValue, 1u);
        res.accepted = true;
        return res;
    }
    if (action.eventType == "select_strategy") {
        fsm_.RecordStrategySelection(action.stringValue, true, "none", "中考压轴构造策略选定！");
        res.accepted = true;
        return res;
    }
    if (action.eventType == "submit_slot") {
        if (id == "ZK-M02") {
            const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"40", "140"});
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
            res.accepted = check.allMatched;
            res.feedbackMessage = check.allMatched ? "圆周角优劣弧双解完备：40° 或 140°！" : "别忘了同弦所对圆周角在优弧与劣弧上互补（40° 与 140°）！";
            return res;
        }
        if (id == "ZK-M03") {
            const bool ok = (action.stringValue == "√5-1" || action.stringValue == "sqrt(5)-1");
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, ok, ok ? 0u : 1u,
                ok ? "一箭穿心最短距验真通过：OC - r = √5 - 1！" : "请用圆心距减去半径 r：√(2²+1²) - 1 = √5 - 1！", ok);
            res.accepted = ok;
            res.feedbackMessage = fsm_.Progress().diagnosticMessage;
            return res;
        }
        const std::vector<std::string_view> target =
            (id == "ZK-M01") ? std::vector<std::string_view>{"7"} :
            (id == "ZK-M04") ? std::vector<std::string_view>{"6"} :
            (id == "ZK-M05") ? std::vector<std::string_view>{"20sqrt(3)"} :
            (id == "ZK-M06") ? std::vector<std::string_view>{"8"} :
            (id == "ZK-M07") ? std::vector<std::string_view>{"3"} :
                               std::vector<std::string_view>{"2sqrt(3)"};
        const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, target, true);
        fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
        res.accepted = check.allMatched;
        res.feedbackMessage = check.detail;
        return res;
    }
    return res;
}

MathSnapshot Grade9CapstoneEngine::Snapshot(const MathMisconceptionEngine* misconceptions) const {
    MathSnapshot snap{};
    fsm_.PopulateSnapshot(snap, misconceptions);
    snap.mathTruth = truth_;
    return snap;
}

} // namespace enjoyclass::math
