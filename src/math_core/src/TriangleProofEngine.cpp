#include "enjoyclass/math/TriangleProofEngine.hpp"

#include <cmath>
#include <vector>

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

std::vector<double> ParseDoublesFromList(std::string_view text) {
    std::vector<double> out;
    const auto vals = AlgebraicEquivChecker::ParseSolutionList(text);
    for (const auto& v : vals) {
        out.push_back(v.ToDouble());
    }
    return out;
}

} // namespace

TriangleProofEngine::TriangleProofEngine() {
    SelectCoach("math_ch01_tri_seg_angle");
}

bool TriangleProofEngine::SupportsCoach(std::string_view coachId) const noexcept {
    return coachId == "math_ch01_tri_seg_angle" ||
           coachId == "math_ch01_cong_corresp" ||
           coachId == "math_ch01_cong_criteria" ||
           coachId == "math_ch01_bisectors" ||
           coachId == "math_ch01_isosceles" ||
           coachId == "MODEL-M01" ||
           coachId == "MODEL-M02" ||
           coachId == "MODEL-M03";
}

bool TriangleProofEngine::SelectCoach(std::string_view coachId) {
    if (!SupportsCoach(coachId)) {
        return false;
    }
    if (coachId == "math_ch01_tri_seg_angle") {
        fsm_.Configure("math_ch01_tri_seg_angle", "math_tri_seg_angle", 1u, 1u, false, "fig_ch01_tri_seg_angle");
    } else if (coachId == "math_ch01_cong_corresp") {
        fsm_.Configure("math_ch01_cong_corresp", "math_tri_congruent_prop", 1u, 1u, false, "fig_ch01_cong_corresp");
    } else if (coachId == "math_ch01_cong_criteria") {
        fsm_.Configure("math_ch01_cong_criteria", "math_tri_congruent_crit", 1u, 1u, true, "fig_ch01_cong_criteria");
    } else if (coachId == "math_ch01_bisectors") {
        fsm_.Configure("math_ch01_bisectors", "math_tri_bisectors", 1u, 1u, false, "fig_ch01_bisectors");
    } else if (coachId == "math_ch01_isosceles") {
        fsm_.Configure("math_ch01_isosceles", "math_tri_isosceles", 1u, 1u, true, "fig_ch01_isosceles");
    } else if (coachId == "MODEL-M01") {
        fsm_.Configure("MODEL-M01", "math_tri_congruent_crit", 1u, 1u, false, "fig_model_m01_aux");
    } else if (coachId == "MODEL-M02") {
        fsm_.Configure("MODEL-M02", "math_tri_congruent_crit", 1u, 1u, false, "fig_model_m02_hand");
    } else {
        fsm_.Configure("MODEL-M03", "math_tri_bisectors", 1u, 1u, false, "fig_model_m03_mirror");
    }
    Reset();
    return true;
}

void TriangleProofEngine::Reset() {
    fsm_.Reset();
    hasRightAngleProven_ = false;
    observedCaseA_ = false;
    observedCaseB_ = false;
    ConfigureActiveTruth();
}

void TriangleProofEngine::ConfigureActiveTruth() {
    truth_ = MathTruth{};
    const auto id = fsm_.Meta().coachId;
    if (id == "math_ch01_tri_seg_angle") {
        truth_.geometry.exactValues = {"5", "7", "9"};
        truth_.algebra.domainSpec = "4 < x < 10";
        truth_.algebra.expectedSolutions = {"60", "20"};
    } else if (id == "math_ch01_cong_corresp") {
        truth_.geometry.congruenceMap = "ABC->ADE";
        truth_.geometry.exactValues = {"ADE"};
    } else if (id == "math_ch01_cong_criteria") {
        truth_.geometry.congruenceMap = "ABC->ADC";
        truth_.geometry.exactValues = {"SAS", "HL"};
        truth_.geometry.rejectedValues = {{"SSA", "非夹角圆规摆臂出现一锐一钝两解"}};
    } else if (id == "math_ch01_bisectors") {
        truth_.geometry.validAuxLineId = "aux_perp_to_side";
        truth_.geometry.exactValues = {"12"};
    } else if (id == "math_ch01_isosceles") {
        truth_.geometry.exactValues = {"17"};
        truth_.geometry.rejectedValues = {{"13", "3+3<7 violates triangle inequality"}};
        truth_.algebra.expectedSolutions = {"17"};
        truth_.algebra.rejectedSolutions = {{"13", "3,3,7 不满足两边之和大于第三边"}};
    } else if (id == "MODEL-M01") {
        truth_.geometry.congruenceMap = "ACD->EBD";
        truth_.geometry.validAuxLineId = "aux_double_median";
        truth_.algebra.domainSpec = "2 < AD < 7";
        truth_.geometry.exactValues = {"2 < AD < 7"};
    } else if (id == "MODEL-M02") {
        truth_.geometry.congruenceMap = "AOC->BOD";
        truth_.geometry.validAuxLineId = "aux_hand_in_hand";
        truth_.geometry.exactValues = {"60", "AD+BE", "|AD-BE|"};
    } else if (id == "MODEL-M03") {
        truth_.geometry.validAuxLineId = "aux_mirror_fixed_point";
        truth_.geometry.exactValues = {"6"};
    }
}

MathCoachDispatchResult TriangleProofEngine::DispatchAction(
    const MathActionEvent& action,
    MathMisconceptionEngine* misconceptions) {
    MathCoachDispatchResult res{};
    fsm_.SetTimestamp(action.timestampMs);
    const std::string_view id = fsm_.Meta().coachId;

    if (action.eventType == "reset") {
        Reset();
        res.accepted = true;
        res.feedbackMessage = "已重置当前题目拆解状态。";
        return res;
    }
    if (action.eventType == "request_hint") {
        const auto tier = fsm_.RequestNextHintTier();
        res.accepted = true;
        res.feedbackMessage = "已解锁第 " + std::to_string(tier) + " 阶渐进启发提示。";
        return res;
    }
    if (action.eventType == "pose_param") {
        fsm_.SetPoseParam(action.numericValue);
        if (id == "math_ch01_cong_criteria" && action.numericValue >= 0.5) {
            ObserveVisual(fsm_, misconceptions, "cong_ssa_compass_two_triangles", action.timestampMs);
            fsm_.SetCounterExample("ssa_ambiguous_swing", true);
            res.feedbackMessage = "圆规摆臂交射线于 C1、C2 两点，已取证 SSA 不能唯一确定全等！";
        } else if (id == "math_ch01_tri_seg_angle" && action.numericValue >= 0.6) {
            ObserveVisual(fsm_, misconceptions, "tri_obtuse_ext_altitude", action.timestampMs);
            fsm_.SetCasePose(false, true);
            res.feedbackMessage = "钝角三角形的高滑落至底边延长线形外，夹角变为差值 40°-20°=20°！";
        } else if (id == "math_ch01_isosceles") {
            if (action.numericValue < 0.5) {
                observedCaseA_ = true;
                fsm_.SetCasePose(true, false);
                fsm_.SetCounterExample("triangle_ineq_fail", true);
                res.feedbackMessage = "情况①（3为腰）：3+3=6<7，两短腰无法首尾闭合！";
            } else {
                observedCaseB_ = true;
                fsm_.SetCasePose(false, true);
                fsm_.SetCounterExample("none", false);
                res.feedbackMessage = "情况②（7为腰）：7+3>7 合法闭合，周长为 17！";
            }
            if (observedCaseA_ && observedCaseB_) {
                ObserveVisual(fsm_, misconceptions, "iso_two_cases_and_filter", action.timestampMs);
            }
        } else if (id == "MODEL-M02") {
            fsm_.SetCasePose(action.numericValue < 0.5, action.numericValue >= 0.5);
            res.feedbackMessage = action.numericValue < 0.5
                ? "同侧一线三垂直构型：DE = AD + BE。"
                : "穿线异侧一线三垂直构型：DE = |AD - BE|。";
        } else {
            res.feedbackMessage = "已更新动态配图姿态参数。";
        }
        res.accepted = true;
        return res;
    }

    // Hard-gate Step 1: Lock blind prediction
    if (action.eventType == "lock_prediction") {
        fsm_.LockPrediction(action.stringValue);
        if (id == "math_ch01_cong_criteria" && action.stringValue == "ssa_always_congruent") {
            TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_CONG_SSA_AAA, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
        } else if (id == "math_ch01_isosceles" && action.stringValue == "two_perimeters_13_17") {
            TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_ISO_CASE_OMIT, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
        }
        res.accepted = true;
        res.feedbackMessage = "已锁存你的初始直觉预判，请继续用配图取证。";
        return res;
    }

    // Hard-gate Step 2: Explicit counter-evidence observation
    if (action.eventType == "observe_counter") {
        ObserveVisual(fsm_, misconceptions, action.stringValue, action.timestampMs);
        res.accepted = true;
        res.feedbackMessage = "已完成反例/多分支配图取证。";
        return res;
    }

    // Hard-gate Step 3: Rule consolidation
    if (action.eventType == "consolidate_rule") {
        const bool ok = (action.stringValue == "rule_correct" || action.numericValue >= 1.0);
        const bool cleared = fsm_.ConsolidateHardGateRule(ok);
        res.accepted = cleared;
        res.feedbackMessage = cleared
            ? "防错判据归纳正确！硬门禁已解除，同构变式迁移题已放行。"
            : "尚未完成前置预测/反例取证，或防错判据有误，请重新核对。";
        return res;
    }

    // Stage 1: Condition decoding
    if (action.eventType == "decode_clue") {
        if (action.controlId == "right_angle_proven") {
            hasRightAngleProven_ = true;
        }
        fsm_.RecordDecodedClue(action.controlId, action.stringValue, 1u);
        fsm_.SetHighlightedElements({action.controlId});
        res.accepted = true;
        res.feedbackMessage = "审题译码成功：" + action.stringValue;
        return res;
    }

    // Stage 2: Strategy / auxiliary line selection
    if (action.eventType == "select_strategy") {
        const std::string_view strat = action.stringValue;
        if (id == "math_ch01_tri_seg_angle") {
            if (strat == "altitude_inside_only") {
                fsm_.RecordStrategySelection(std::string(strat), false, "obtuse_altitude_outside",
                    "钝角三角形中腰上的高在三角形外部延长线上！不能只画形内高。");
                TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_TRI_ALTITUDE_OUT, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
                ObserveVisual(fsm_, misconceptions, "tri_obtuse_ext_altitude", action.timestampMs);
                return res;
            }
            fsm_.RecordStrategySelection(std::string(strat), true, "none", "策略正确：同时考虑三边不等式两界与锐角/钝角高线双姿态。");
            res.accepted = true;
            return res;
        }
        if (id == "math_ch01_cong_criteria") {
            if (strat == "add_ssa" || strat == "add_aaa") {
                fsm_.RecordStrategySelection(std::string(strat), false, "ssa_ambiguous_swing",
                    "死胡同反例：该补充条件构成 SSA/AAA，圆规摆臂可画出两个不全等三角形！");
                TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_CONG_SSA_AAA, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
                ObserveVisual(fsm_, misconceptions, "cong_ssa_compass_two_triangles", action.timestampMs);
                return res;
            }
            fsm_.RecordStrategySelection(std::string(strat), true, "none", "策略正确：补充夹角构成 SAS 或先证直角再用 HL。");
            res.accepted = true;
            return res;
        }
        if (id == "math_ch01_bisectors") {
            if (strat == "oblique_equal") {
                fsm_.RecordStrategySelection(std::string(strat), false, "oblique_not_perp",
                    "反例警告：角平分线性质仅对“垂线段距离”成立，斜线段长度大于垂线段！");
                TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_BISECTOR_NO_PERP, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
                ObserveVisual(fsm_, misconceptions, "bisector_perp_vs_oblique", action.timestampMs);
                return res;
            }
            if (strat == "connect_same_side" || strat == "mirror_moving_point") {
                fsm_.RecordStrategySelection(std::string(strat), false, "shortest_path_mirror_unfold",
                    "死胡同反例：同侧直连不经过河岸，对动点作对称也无法固定目标！应对定点作关于直线的轴对称。");
                TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_SHORTEST_PATH_SAME, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
                ObserveVisual(fsm_, misconceptions, "shortest_path_mirror_unfold", action.timestampMs);
                return res;
            }
            fsm_.RecordStrategySelection(std::string(strat), true, "none", "辅助线构造正确：向角两边作垂线或对定点作轴对称！");
            res.accepted = true;
            return res;
        }
        if (id == "math_ch01_isosceles") {
            if (strat == "three_lines_on_leg") {
                fsm_.RecordStrategySelection(std::string(strat), false, "iso_three_lines_apex_only",
                    "反例警告：非等边等腰三角形中，“三线合一”仅对顶角平分线与底边上的中线、高成立，腰上三线不重合！");
                TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_ISO_3LINES_NON_APEX, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
                ObserveVisual(fsm_, misconceptions, "iso_three_lines_apex_only", action.timestampMs);
                return res;
            }
            fsm_.RecordStrategySelection(std::string(strat), true, "none", "策略正确：先分腰/底或顶角/底角讨论，再过三边关系与内角和安检门。");
            res.accepted = true;
            return res;
        }
        if (id == "MODEL-M01") {
            if (strat == "draw_parallel_midline") {
                fsm_.RecordStrategySelection(std::string(strat), false, "dead_end_strategy",
                    "死胡同：八上尚未学习中位线，无法直接建立边长等量关系。试试延长中线一倍构造八字全等！");
                return res;
            }
            fsm_.RecordStrategySelection(std::string(strat), true, "none", "构造成功：倍长中线 AD 至 E 使 DE=AD，连接 BE 构造 △ACD ≌ △EBD (SAS)！");
            res.accepted = true;
            return res;
        }
        if (id == "MODEL-M03") {
            if (strat == "connect_same_side" || strat == "mirror_moving_point") {
                fsm_.RecordStrategySelection(std::string(strat), false, "shortest_path_mirror_unfold",
                    "反例：必须对角内定点 P 分别关于两边 OM、ON 作两次轴对称得 P1、P2！");
                TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_SHORTEST_PATH_SAME, MathTriggerSource::StepDecodeStrategy, action.timestampMs);
                ObserveVisual(fsm_, misconceptions, "shortest_path_mirror_unfold", action.timestampMs);
                return res;
            }
            fsm_.RecordStrategySelection(std::string(strat), true, "none", "构造成功：作定点对称并转化为两点间线段最短（等边三角形边长=6）。");
            res.accepted = true;
            return res;
        }
        fsm_.RecordStrategySelection(std::string(strat), true, "none", "破题策略已选定，进入核心推理步。");
        res.accepted = true;
        return res;
    }

    // Stage 3: Deterministic proof & slot validation
    if (action.eventType == "submit_slot") {
        if (id == "math_ch01_tri_seg_angle") {
            if (action.controlId == "odd_third_sides") {
                const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"5", "7", "9"});
                fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
                if (!check.allMatched) {
                    TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_TRI_INEQ_IGNORE, MathTriggerSource::StepSlotValidator, action.timestampMs);
                    ObserveVisual(fsm_, misconceptions, "tri_hinge_closure_fail", action.timestampMs);
                    fsm_.SetCounterExample("triangle_ineq_fail", true);
                }
                res.accepted = check.allMatched;
                res.feedbackMessage = check.detail;
                return res;
            }
            if (action.controlId == "altitude_angle") {
                const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"60", "20"});
                fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
                if (!check.allMatched) {
                    TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_TRI_ALTITUDE_OUT, MathTriggerSource::StepSlotValidator, action.timestampMs);
                    ObserveVisual(fsm_, misconceptions, "tri_obtuse_ext_altitude", action.timestampMs);
                    fsm_.SetCounterExample("obtuse_altitude_outside", true);
                }
                res.accepted = check.allMatched;
                res.feedbackMessage = check.detail;
                return res;
            }
        }
        if (id == "math_ch01_cong_corresp") {
            const auto check = GeometryProofValidator::CheckCongruenceOrder("ABC", "ADE", "ABC", action.stringValue, true);
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.valid, 0u, check.detail, check.valid);
            if (!check.valid && check.triggeredTag) {
                TriggerTag(misconceptions, res, *check.triggeredTag, MathTriggerSource::StepSlotValidator, action.timestampMs);
                ObserveVisual(fsm_, misconceptions, check.counterExampleId, action.timestampMs);
                fsm_.SetCounterExample("cong_vertex_align_mismatch", true);
            }
            res.accepted = check.valid;
            res.feedbackMessage = check.detail;
            return res;
        }
        if (id == "math_ch01_cong_criteria") {
            const bool angleIncluded = (action.controlId != "non_included_angle");
            const auto check = GeometryProofValidator::CheckCongruenceCriterion(
                action.stringValue, angleIncluded, hasRightAngleProven_);
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.valid, 0u, check.detail, check.valid);
            if (!check.valid && check.triggeredTag) {
                TriggerTag(misconceptions, res, *check.triggeredTag, MathTriggerSource::StepSlotValidator, action.timestampMs);
                ObserveVisual(fsm_, misconceptions, check.counterExampleId, action.timestampMs);
                fsm_.SetCounterExample(
                    check.code == GeometryCheckCode::MissingRightAngleForHl ? "hl_missing_right_angle" : "ssa_ambiguous_swing",
                    true);
            }
            res.accepted = check.valid;
            res.feedbackMessage = check.detail;
            return res;
        }
        if (id == "math_ch01_isosceles") {
            if (action.controlId == "base_angle_100") {
                const auto vals = ParseDoublesFromList(action.stringValue);
                const auto check = GeometryProofValidator::ValidateIsoscelesBaseAngles(100.0, vals);
                fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.valid, check.missingCases, check.detail, check.valid);
                if (!check.valid && check.triggeredTag) {
                    TriggerTag(misconceptions, res, *check.triggeredTag, MathTriggerSource::StepSlotValidator, action.timestampMs);
                    ObserveVisual(fsm_, misconceptions, check.counterExampleId, action.timestampMs);
                    fsm_.SetCounterExample("triangle_ineq_fail", true);
                }
                res.accepted = check.valid;
                res.feedbackMessage = check.detail;
                return res;
            }
            // Default: sides 3 and 7 perimeter check (or 4 and 7 when controlId == "perim_4_7")
            const double sA = (action.controlId == "perim_4_7") ? 4.0 : 3.0;
            const double sB = 7.0;
            const auto vals = ParseDoublesFromList(action.stringValue);
            const auto check = GeometryProofValidator::ValidateIsoscelesPerimeters(sA, sB, vals);
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.valid, check.missingCases, check.detail, check.valid);
            if (!check.valid && check.triggeredTag) {
                TriggerTag(misconceptions, res, *check.triggeredTag, MathTriggerSource::StepSlotValidator, action.timestampMs);
                ObserveVisual(fsm_, misconceptions, check.counterExampleId, action.timestampMs);
                fsm_.SetCounterExample("triangle_ineq_fail", true);
            } else if (check.valid) {
                ObserveVisual(fsm_, misconceptions, "iso_two_cases_and_filter", action.timestampMs);
            }
            res.accepted = check.valid;
            res.feedbackMessage = check.detail;
            return res;
        }
        if (id == "MODEL-M01") {
            const auto check = AlgebraicEquivChecker::CompareInequality(action.stringValue, "2 < AD < 7");
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.matched, 0u, check.detail, check.matched);
            if (!check.matched) {
                TriggerTag(misconceptions, res, MathMisconceptionTag::M_MATH_TRI_INEQ_IGNORE, MathTriggerSource::StepSlotValidator, action.timestampMs);
            }
            res.accepted = check.matched;
            res.feedbackMessage = check.matched ? "正确！4 < 2AD < 14，除以 2 得 2 < AD < 7。" : "请检查：在 △ABE 中先求 4 < 2AD < 14，别忘了两边同除以 2！";
            return res;
        }
        if (id == "MODEL-M03") {
            const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, {"6"});
            fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
            res.accepted = check.allMatched;
            res.feedbackMessage = check.allMatched ? "正确！∠P1OP2=60° 且 OP1=OP2=6，最小周长等于等边三角形底边 P1P2=6。" : check.detail;
            return res;
        }

        // Generic slot validation for 1.4 bisectors & MODEL-M02
        const auto expected = truth_.geometry.exactValues.empty()
            ? std::vector<std::string_view>{"12"}
            : std::vector<std::string_view>{truth_.geometry.exactValues.front()};
        const auto check = AlgebraicEquivChecker::CompareSolutionSet(action.stringValue, expected);
        fsm_.RecordSlotSubmission(action.controlId, action.stringValue, check.allMatched, check.missingCount, check.detail, check.allMatched);
        res.accepted = check.allMatched;
        res.feedbackMessage = check.detail;
        return res;
    }

    res.accepted = false;
    res.feedbackMessage = "未知操作事件类型。";
    return res;
}

MathSnapshot TriangleProofEngine::Snapshot(const MathMisconceptionEngine* misconceptions) const {
    MathSnapshot snap{};
    fsm_.PopulateSnapshot(snap, misconceptions);
    snap.mathTruth = truth_;
    return snap;
}

} // namespace enjoyclass::math
