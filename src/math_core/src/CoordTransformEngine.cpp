#include "enjoyclass/math/CoordTransformEngine.hpp"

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

std::string CleanCoordPair(std::string_view raw) {
    std::string out;
    for (unsigned char ch : raw) {
        if (ch == ' ' || ch == '\t' || ch == '(' || ch == ')') continue;
        out.push_back(static_cast<char>(ch));
    }
    return out;
}

} // namespace

CoordTransformEngine::CoordTransformEngine() {
    SelectCoach("math_ch04_coord_quadrant");
}

bool CoordTransformEngine::SupportsCoach(std::string_view coachId) const noexcept {
    return coachId == "math_ch04_coord_quadrant" ||
           coachId == "math_ch04_coord_transform" ||
           coachId == "MODEL-M06";
}

bool CoordTransformEngine::SelectCoach(std::string_view coachId) {
    if (!SupportsCoach(coachId)) return false;
    if (coachId == "math_ch04_coord_quadrant") {
        fsm_.Configure("math_ch04_coord_quadrant", "math_coord_point", 4u, 4u, false, "fig_ch04_quadrant");
    } else if (coachId == "math_ch04_coord_transform") {
        fsm_.Configure("math_ch04_coord_transform", "math_coord_transform", 4u, 4u, false, "fig_ch04_transform");
    } else {
        fsm_.Configure("MODEL-M06", "math_coord_transform", 4u, 4u, false, "fig_model_m06_area_rot");
    }
    Reset();
    return true;
}

void CoordTransformEngine::Reset() {
    fsm_.Reset();
    ConfigureActiveTruth();
}

void CoordTransformEngine::ConfigureActiveTruth() {
    truth_ = MathTruth{};
    const auto id = fsm_.Meta().coachId;
    if (id == "math_ch04_coord_quadrant") {
        truth_.algebra.expectedSolutions = {"(0,-3)", "(16,5)"};
    } else if (id == "math_ch04_coord_transform") {
        truth_.algebra.expectedSolutions = {"(3,-4)", "(-3,4)"};
    } else {
        // A(-1,4), B(-4,-1), C(2,1) -> area = 12; A(1,4), B(3,1) rot 90 deg around B -> (6,3) or (0,-1)
        truth_.geometry.exactValues = {"12"};
        truth_.algebra.expectedSolutions = {"12", "(6,3)", "(0,-1)"};
    }
}

MathCoachDispatchResult CoordTransformEngine::DispatchAction(
    const MathActionEvent& action,
    MathMisconceptionEngine* misconceptions) {
    MathCoachDispatchResult res{};
    fsm_.SetTimestamp(action.timestampMs);
    const auto id = fsm_.Meta().coachId;

    if (action.eventType == "reset") {
        Reset();
        res.accepted = true;
        res.feedbackMessage = "已重置第 4 章平面直角坐标系教练台状态。";
        return res;
    }
    if (action.eventType == "request_hint") {
        const auto tier = fsm_.RequestNextHintTier();
        res.accepted = true;
        res.feedbackMessage = "已解锁第 " + std::to_string(tier) + " 阶坐标系启发提示。";
        return res;
    }
    if (action.eventType == "pose_param") {
        fsm_.SetPoseParam(action.numericValue);
        res.accepted = true;
        res.feedbackMessage = "已更新坐标系镜像/平移/割补展示姿态。";
        return res;
    }
    if (action.eventType == "observe_counter") {
        ObserveVisual(fsm_, misconceptions, action.stringValue, action.timestampMs);
        res.accepted = true;
        res.feedbackMessage = "已完成坐标反例配图观察。";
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
        if (id == "math_ch04_coord_quadrant" && strat == "dist_x_is_abs_x") {
            fsm_.RecordStrategySelection(std::string(strat), false, "coord_dist_perp_swap",
                "反例警告：点 P(x,y) 到水平的 x 轴的垂线段是竖直方向，长度等于 |y|，不是 |x|！");
            TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_COORD_AXIS_DIST_SWAP, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
            ObserveVisual(fsm_, misconceptions, "coord_dist_perp_swap", action.timestampMs);
            return res;
        }
        if (id == "math_ch04_coord_transform" && strat == "mirror_x_flip_x") {
            fsm_.RecordStrategySelection(std::string(strat), false, "coord_mirror_and_shift",
                "反例警告：关于 x 轴上下翻折时，横坐标 x 不变，纵坐标 y 变为相反数 -y！");
            TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_COORD_SYM_SHIFT_SIGN, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
            ObserveVisual(fsm_, misconceptions, "coord_mirror_and_shift", action.timestampMs);
            return res;
        }
        fsm_.RecordStrategySelection(std::string(strat), true, "none", "坐标策略正确，进入精确坐标与面积计算。");
        res.accepted = true;
        return res;
    }

    if (action.eventType == "submit_slot") {
        if (id == "math_ch04_coord_quadrant") {
            if (action.controlId == "dist_to_x_axis") {
                const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"4"});
                fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
                if (!check.allMatched) {
                    TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_COORD_AXIS_DIST_SWAP, MathTriggerSource::StepSlotValidator, action.timestampMs);
                    ObserveVisual(fsm_, misconceptions, "coord_dist_perp_swap", action.timestampMs);
                    fsm_.SetCounterExample("coord_dist_perp_swap", true);
                }
                res.accepted = check.allMatched;
                res.feedbackMessage = check.allMatched ? "正确！P(-3,4) 到 x 轴距离是 |y|=4，到 y 轴距离是 |x|=3。" : "注意区分：到 x 轴距离看纵坐标绝对值 |y|！";
                return res;
            }
            const std::string clean = CleanCoordPair(action.stringValue);
            const bool ok = (clean == "0,-3" || clean == "16,5");
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, ok, 0u,
                ok ? "坐标核验正确！" : "请核对 y 轴横坐标为 0、平行 x 轴纵坐标相等及象限符号！", ok);
            if (!ok) {
                TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_COORD_AXIS_DIST_SWAP, MathTriggerSource::StepSlotValidator, action.timestampMs);
                ObserveVisual(fsm_, misconceptions, "coord_dist_perp_swap", action.timestampMs);
            }
            res.accepted = ok;
            res.feedbackMessage = fsm_.Progress().diagnosticMessage;
            return res;
        }
        if (id == "math_ch04_coord_transform") {
            const std::string clean = CleanCoordPair(action.stringValue);
            const bool ok = (action.controlId == "mirror_y_point") ? (clean == "-3,4") : (clean == "3,-4");
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, ok, 0u,
                ok ? "轴对称/平移坐标完全正确！" : "对称坐标变号有误：关于 x 轴对称 (x,-y)，关于 y 轴对称 (-x,y)！", ok);
            if (!ok) {
                TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_COORD_SYM_SHIFT_SIGN, MathTriggerSource::StepSlotValidator, action.timestampMs);
                ObserveVisual(fsm_, misconceptions, "coord_mirror_and_shift", action.timestampMs);
                fsm_.SetCounterExample("coord_mirror_and_shift", true);
            }
            res.accepted = ok;
            res.feedbackMessage = fsm_.Progress().diagnosticMessage;
            return res;
        }
        if (id == "MODEL-M06") {
            if (action.controlId == "rot90_cw_point") {
                const std::string clean = CleanCoordPair(action.stringValue);
                const bool ok = (clean == "6,3");
                fsm_.RecordSlotSubmission(action.controlId, action.stringValue, ok, 0u,
                    ok ? "正确！用 K 字全等搬运 Δx=2, Δy=3，顺时针旋转 90° 得 C(3+3, 1+2)=(6,3)！"
                       : "过旋转中心 B(3,1) 构造一线三垂直 K 字全等，再核对横纵坐标增量方向！", ok);
                res.accepted = ok;
                res.feedbackMessage = fsm_.Progress().diagnosticMessage;
                return res;
            }
            const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"12"});
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
            res.accepted = check.allMatched;
            res.feedbackMessage = check.allMatched ? "正确！6×5 外接矩形减去三块直角三角形 (7.5+4.5+6=18)，面积 S=12！" : check.detail;
            return res;
        }
    }

    res.accepted = false;
    res.feedbackMessage = "未识别的操作事件。";
    return res;
}

MathSnapshot CoordTransformEngine::Snapshot(const MathMisconceptionEngine* misconceptions) const {
    MathSnapshot snap{};
    fsm_.PopulateSnapshot(snap, misconceptions);
    snap.mathTruth = truth_;
    return snap;
}

} // namespace enjoyclass::math
