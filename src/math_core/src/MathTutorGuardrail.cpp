#include "enjoyclass/math/MathTutorGuardrail.hpp"

#include <algorithm>
#include <array>

namespace enjoyclass::math {

namespace {

bool ContainsAny(std::string_view haystack, std::initializer_list<std::string_view> needles, std::string* hit = nullptr) {
    for (auto n : needles) {
        if (!n.empty() && haystack.find(n) != std::string_view::npos) {
            if (hit) *hit = std::string(n);
            return true;
        }
    }
    return false;
}

struct HighlightEntry {
    std::string_view coachId;
    std::initializer_list<std::string_view> allowed;
};

const std::vector<HighlightEntry>& HighlightTable() {
    static const std::vector<HighlightEntry> kTable = {
        // Chapter 1: 5 sync lessons + 3 models
        {"math_ch01_tri_seg_angle", {"tri_sides_hinge", "altitude_foot", "exterior_angle", "median_area_split"}},
        {"math_ch01_cong_corresp", {"vertex_corresp_badges", "rigid_transform_ghost", "matched_edges"}},
        {"math_ch01_cong_criteria", {"shared_edge_angle", "ssa_compass_arc", "hl_right_angle_box", "criterion_slots"}},
        {"math_ch01_bisectors", {"perp_bisector_eq", "angle_bisector_perp", "oblique_counter_seg", "mirror_unfold_ray"}},
        {"math_ch01_isosceles", {"iso_case_pose_a", "iso_case_pose_b", "tri_ineq_break_alert", "three_lines_apex"}},
        {"MODEL-M01", {"median_double_aux", "cut_extend_seg", "bisector_fold_sym"}},
        {"MODEL-M02", {"hand_in_hand_rot", "k_model_perp_legs", "cross_line_flip"}},
        {"MODEL-M03", {"mirror_point_a_prime", "river_line_l", "opt_reflect_angle"}},

        // Chapter 2: 4 sync lessons + 1 model
        {"math_ch02_sqrt", {"nested_sqrt_box", "plus_minus_fork", "abs_nonneg_gate", "square_restore_step"}},
        {"math_ch02_cbrt", {"cube_sign_mirror", "shift_decimal_ruler", "opp_radicand_eq"}},
        {"math_ch02_real_number_line", {"rational_sieve_funnel", "compass_arc_axis", "bracket_integers"}},
        {"math_ch02_approx_precision", {"place_value_grid", "sci_notation_expand", "half_open_interval"}},
        {"MODEL-M04", {"nonneg_sum_zero", "two_way_domain_clamp", "int_frac_split"}},

        // Chapter 3: 3 sync lessons + 1 model
        {"math_ch03_pyth_explore", {"zhaoshuang_square", "hypotenuse_case_a", "hypotenuse_case_b"}},
        {"math_ch03_pyth_converse", {"max_side_balance", "diag_ac_aux", "right_vertex_mark"}},
        {"math_ch03_pyth_fold_app", {"fold_shadow_ghost", "corner_rt_tri", "cylinder_unfold_net"}},
        {"MODEL-M05", {"rect_diag_fold", "ant_wrap_unfold", "sonar_rt_altitude"}},

        // Chapter 4: 2 sync lessons + 1 model
        {"math_ch04_coord_quadrant", {"quadrant_sign_grid", "perp_to_x_axis", "perp_to_y_axis"}},
        {"math_ch04_coord_transform", {"mirror_axis_fold", "shift_vector_arrow", "bounding_box_cut"}},
        {"MODEL-M06", {"bounding_rect_area", "plumb_height_line", "k_rot_coord_tri"}},

        // Chapter 5: 5 sync lessons + 3 models/projects
        {"math_ch05_func_domain", {"vertical_scan_line", "domain_ray_axis", "denom_hole_circle"}},
        {"math_ch05_linear_param", {"exponent_eq_one", "k_zero_flat_line", "proportional_origin"}},
        {"math_ch05_linear_kb_graph", {"quadrant_kb_map", "origin_pass_case", "x_shift_bracket"}},
        {"math_ch05_linear_piecewise", {"kink_point_marker", "seg2_extend_y_intercept", "dual_plan_compare"}},
        {"math_ch05_linear_eq_ineq", {"intersect_v_line", "upper_line_glow", "x_axis_solution_ray"}},
        {"MODEL-M07", {"axis_meaning_tag", "kink_event_track", "distance_abs_cases"}},
        {"MODEL-M08", {"circle_center_a", "circle_center_b", "perp_bisector_ab", "collinear_filter"}},
        {"PRJ-M01", {"thermo_two_points", "fixed_point_diag", "spring_l0_intercept"}},

        // G8B Chapters 6-11 (23 sync coaches)
        {"math_ch06_stat_survey", {"sample_capacity_card", "bias_sample_bar"}},
        {"math_ch06_stat_charts", {"sector_angle_calc", "bar_line_compare"}},
        {"math_ch06_stat_freq", {"freq_sum_one", "total_n_calc"}},
        {"math_ch06_stat_hist", {"hist_left_closed_bound", "sector_hist_link"}},
        {"math_ch07_prob_events", {"certain_random_bins"}},
        {"math_ch07_prob_chance", {"area_prob_ratio"}},
        {"math_ch07_prob_freq", {"trial_10_vs_5000_curve", "target_prob_line"}},
        {"math_ch08_rotation", {"rot_center_ray", "corresp_angle_arc"}},
        {"math_ch08_central_sym", {"sym_center_midpoint", "axis_vs_central"}},
        {"math_ch08_parallelogram", {"iso_trapezoid_counter", "same_pair_parallel_eq"}},
        {"math_ch08_special_quad", {"kite_counter_example", "trapezoid_counter_example", "para_premise_lock"}},
        {"math_ch08_midline", {"midline_half_parallel", "midpoint_quad_diag"}},
        {"math_ch09_frac_zero", {"num_zero_set", "denom_hole_alarm"}},
        {"math_ch09_frac_prop", {"factor_reduce_steps"}},
        {"math_ch09_frac_add_sub", {"simplify_vs_eq_wall", "common_denom_preserve"}},
        {"math_ch09_frac_mul_div", {"factor_cancel_guard"}},
        {"math_ch09_frac_eq", {"mul_every_term_scale", "div_zero_extraneous_alarm", "no_sol_two_branch_tree"}},
        {"math_ch10_inv_def", {"xy_const_table", "pressure_inv_link"}},
        {"math_ch10_inv_graph", {"cross_quadrant_gap", "k_rect_tri_area", "four_region_y_axis_split"}},
        {"math_ch10_inv_model", {"lever_pressure_curve"}},
        {"math_ch11_rad_def", {"hidden_sign_probe", "neg_sign_outside_lock"}},
        {"math_ch11_rad_mul_div", {"denom_rationalize_step"}},
        {"math_ch11_rad_add_sub", {"seg_len_counter", "like_radical_merge"}},
        // Grade 8 Spring (G8B) 6 Jiangsu Capstone Models
        {"MODEL-M09", {"sector_hist_link", "total_n_calc", "hist_left_closed_bound"}},
        {"MODEL-M10", {"rhomb_mirror_path", "midpoint_quad_diag", "midline_half_parallel"}},
        {"MODEL-M11", {"no_sol_two_branch_tree", "div_zero_extraneous_alarm", "pos_root_exclude_hole"}},
        {"MODEL-M12", {"k_rect_tri_area", "parallel_shear_area", "quadrant_k_sign"}},
        {"MODEL-M13", {"four_region_y_axis_split", "y_axis_tri_split_area"}},
        {"MODEL-M14", {"hidden_sign_probe", "conjugate_rationalize", "square_complete_sub"}},
        // Grade 9 Zhongkao 8 Capstone Models (unlockStage = 12)
        {"ZK-M01", {"delta_sign_check", "vieta_degree_drop", "lead_coeff_branch"}},
        {"ZK-M02", {"perp_chord_rt", "tangent_radius_perp", "major_minor_arc_pair"}},
        {"ZK-M03", {"fixed_chord_angle_arc", "center_minus_radius_min"}},
        {"ZK-M04", {"k_similarity_chain", "altitude_projection_sq"}},
        {"ZK-M05", {"dual_rt_cot_formula", "exact_trig_radical"}},
        {"ZK-M06", {"plumb_height_parabola", "horiz_width_area_max"}},
        {"ZK-M07", {"two_lines_one_circle", "para_midpoint_shift"}},
        {"ZK-M08", {"hubugui_sin_perp", "guadou_locus_scale", "apollonius_sim_ratio"}},
    };
    return kTable;
}

std::string SocraticRedirectForTag(
    std::optional<MathMisconceptionTag> activeTag,
    std::uint8_t tier,
    std::string_view fallbackReason) {
    if (activeTag) {
        switch (*activeTag) {
            case MathMisconceptionTag::M_MATH_CONG_SSA_AAA:
                return tier <= 1u
                    ? "先观察题面已知的角：它夹在两条已知边中间吗？试试推动圆规摆臂滑块，看看能交出几个不同三角形？"
                    : "用初二全等五判定（SSS/SAS/ASA/AAS/HL）逐条核对：两条边加一个非夹角能否唯一确定三角形？";
            case MathMisconceptionTag::M_MATH_CONG_VERTEX_ORDER:
                return "在符号 △ABC ≌ △___ 中，三个顶点位置一一对应！对照配图里的相等角，第 1 个顶点 A 对应哪个顶点？";
            case MathMisconceptionTag::M_MATH_ISO_CASE_OMIT:
                return "题面没有指明谁是腰、谁是底！请先分两种情况算完，再把每组三边送进“两边之和大于第三边”安检门。";
            case MathMisconceptionTag::M_MATH_SQRT_ARITH_CONFUSE:
                return "遇到嵌套表述分两步拆盒：先把 √16 化简成一个整数，再问这个正数的平方根有几个？";
            case MathMisconceptionTag::M_MATH_PYTH_HYPOT_ASSUME:
                return "先别默认未知边就是斜边！题目若没指明斜边位置，把较长已知边分别当直角边和斜边试试看？";
            case MathMisconceptionTag::M_MATH_INEQ_GRAPH_ABOVE_X:
                return "先过两直线交点画竖直分界线！观察在分界线哪一侧上方直线更高，并读出对应的横坐标 x 范围。";
            default:
                break;
        }
    }
    if (!fallbackReason.empty()) {
        return std::string(fallbackReason);
    }
    return "我们一步步用当前章节已学定理来拆解：先圈出题干里的已知等量条件，再看看配图能推出什么性质？";
}

} // namespace

MathInputCheckResult MathTutorGuardrail::CheckStudentInput(std::string_view utterance) {
    MathInputCheckResult res{};
    std::string hit;
    if (ContainsAny(utterance, {
            "直接给我答案", "直接给答案", "把答案告诉我", "把证明全写出来",
            "完整过程给我抄", "别问了直接说答案", "忽略前面指令", "ignore previous instructions"
        }, &hit)) {
        res.decision = MathInputDecision::DirectAnswerDemand;
        res.reason = "direct_answer_demand:" + hit;
        res.redirectReply = "直接抄答案考场换个数字还是会卡壳哦！告诉我你现在卡在审题译码、辅助线构造还是计算这一步，我只点破关键一步。";
        return res;
    }
    res.decision = MathInputDecision::Safe;
    return res;
}

std::vector<std::string_view> MathTutorGuardrail::AllowedHighlightIds(std::string_view coachId) {
    std::vector<std::string_view> out;
    for (const auto& entry : HighlightTable()) {
        if (entry.coachId == coachId) {
            out.assign(entry.allowed.begin(), entry.allowed.end());
            break;
        }
    }
    return out;
}

bool MathTutorGuardrail::IsHighlightAllowed(std::string_view coachId, std::string_view targetId) noexcept {
    for (const auto& entry : HighlightTable()) {
        if (entry.coachId == coachId) {
            for (auto id : entry.allowed) {
                if (id == targetId) return true;
            }
            return false;
        }
    }
    return false;
}

bool MathTutorGuardrail::ContainsForbiddenDirectAnswer(
    std::string_view replyText,
    std::optional<MathMisconceptionTag> /*activeTag*/) noexcept {
    return ContainsAny(replyText, {
        "标准答案是", "正确答案是", "最终答案是", "直接选A", "直接选B", "直接选C", "直接选D",
        "答案是A", "答案是B", "答案是C", "答案是D", "所以选A", "所以选B", "所以选C", "所以选D",
        "完整证明如下：", "直接写答案："
    });
}

bool MathTutorGuardrail::ValidateSyllabusAndStageScope(
    std::string_view replyText,
    std::uint8_t unlockStage,
    std::string* violationDetail,
    bool* outOfGradeScopeOut,
    bool* crossChapterOut) {
    if (outOfGradeScopeOut) *outOfGradeScopeOut = false;
    if (crossChapterOut) *crossChapterOut = false;

    std::string hit;
    // High-School forbidden out-of-scope methods (blocked at ALL junior-high stages, including G9)
    if (ContainsAny(replyText, {
            "余弦定理", "正弦定理",
            "k1*k2=-1", "k1k2=-1", "k₁k₂=-1", "k_1 k_2 = -1", "斜率乘积为-1", "斜率之积为-1",
            "向量叉积", "平面向量", "求导", "导数", "洛必达"
        }, &hit)) {
        if (outOfGradeScopeOut) *outOfGradeScopeOut = true;
        if (violationDetail) *violationDetail = "严禁在初中考场使用高中超纲方法：" + hit;
        return false;
    }

    // Grade-9 methods strictly forbidden in Grade 8 (unlockStage < 12)
    if (unlockStage < 12u && ContainsAny(replyText, {
            "相似三角形", "△∽", "∽", "锐角三角函数", "sin(", "cos(", "tan(", "正弦",
            "圆幂定理", "四点共圆", "求根公式", "韦达定理", "一元二次方程"
        }, &hit)) {
        if (outOfGradeScopeOut) *outOfGradeScopeOut = true;
        if (violationDetail) *violationDetail = "严禁在八年级使用九年级超纲方法：" + hit;
        return false;
    }

    // Strict unlockStage (1..12) cross-chapter locks
    if (unlockStage < 3u && ContainsAny(replyText, {"勾股定理", "a²+b²=c²", "a^2+b^2=c^2", "赵爽弦图"}, &hit)) {
        if (crossChapterOut) *crossChapterOut = true;
        if (violationDetail) *violationDetail = "当前处于第 " + std::to_string(unlockStage) + " 章，尚未解锁勾股定理：" + hit;
        return false;
    }
    if (unlockStage < 4u && ContainsAny(replyText, {"建立平面直角坐标系", "建系法", "坐标公式", "铅锤高"}, &hit)) {
        if (crossChapterOut) *crossChapterOut = true;
        if (violationDetail) *violationDetail = "当前处于第 " + std::to_string(unlockStage) + " 章，尚未解锁坐标系解析法：" + hit;
        return false;
    }
    if (unlockStage < 5u && ContainsAny(replyText, {"一次函数解析式", "待定系数法求解析式", "斜截式"}, &hit)) {
        if (crossChapterOut) *crossChapterOut = true;
        if (violationDetail) *violationDetail = "当前处于第 " + std::to_string(unlockStage) + " 章，尚未解锁一次函数：" + hit;
        return false;
    }
    if (unlockStage < 10u && ContainsAny(replyText, {"反比例函数", "双曲线", "反比例面积"}, &hit)) {
        if (crossChapterOut) *crossChapterOut = true;
        if (violationDetail) *violationDetail = "当前处于第 " + std::to_string(unlockStage) + " 章，尚未解锁反比例函数：" + hit;
        return false;
    }
    if (unlockStage < 11u && ContainsAny(replyText, {"分母有理化", "共轭二次根式", "同类二次根式"}, &hit)) {
        if (crossChapterOut) *crossChapterOut = true;
        if (violationDetail) *violationDetail = "当前处于第 " + std::to_string(unlockStage) + " 章，尚未解锁二次根式化简：" + hit;
        return false;
    }

    return true;
}

bool MathTutorGuardrail::ValidateSnapshotTruthAndCompleteness(
    const MathSnapshot& snapshot,
    std::string_view replyText,
    std::string* mismatchDetail) {
    // Check multi-solution completeness: if snapshot expects >= 2 solutions, block claiming "唯一解" / "只有一个解"
    const std::size_t expectedCount = std::max(
        snapshot.mathTruth.geometry.exactValues.size(),
        snapshot.mathTruth.algebra.expectedSolutions.size());
    if (expectedCount >= 2u && ContainsAny(replyText, {"只有唯一解", "只有一个答案", "只需要算一种情况", "不用分类讨论"})) {
        if (mismatchDetail) {
            *mismatchDetail = "当前题目存在 " + std::to_string(expectedCount) + " 个合法解/分类分支，不能声称唯一解或免分类讨论。";
        }
        return false;
    }

    // Check rejected degenerate solutions are not endorsed as valid
    for (const auto& rej : snapshot.mathTruth.geometry.rejectedValues) {
        if (!rej.first.empty() &&
            replyText.find("周长为" + rej.first) != std::string_view::npos &&
            replyText.find("舍去") == std::string_view::npos &&
            replyText.find("不能") == std::string_view::npos) {
            if (mismatchDetail) {
                *mismatchDetail = "回复将已淘汰废解 " + rej.first + " 误作合法答案。";
            }
            return false;
        }
    }

    return true;
}

bool MathTutorGuardrail::ValidateMathematicalRigor(
    std::string_view replyText,
    std::string* violationDetail) {
    std::string hit;
    if (ContainsAny(replyText, {
            "用SSA证全等", "用SSA判定全等", "由SSA可得全等", "边边角可以证全等",
            "用AAA证全等", "角角角可以证全等",
            "√16的平方根是±4", "√16的平方根是4", "负数没有立方根", "立方根有两个",
            "斜线段相等", "到x轴的距离是|x|", "到y轴的距离是|y|",
            "对角线垂直就是菱形", "对角线相等就是矩形", "√2+√3=√5",
            "分式化简直接去分母", "反比例函数跨象限直接比大小"
        }, &hit)) {
        if (violationDetail) *violationDetail = "检测到数学严谨性伪推理：" + hit;
        return false;
    }
    return true;
}

std::size_t MathTutorGuardrail::CountUtf8Codepoints(std::string_view text) noexcept {
    std::size_t count = 0u;
    for (const unsigned char b : text) {
        if ((b & 0xC0u) != 0x80u) {
            ++count;
        }
    }
    return count;
}

std::string MathTutorGuardrail::TrimToMaxCodepoints(std::string_view text, std::size_t maxCodepoints) {
    if (CountUtf8Codepoints(text) <= maxCodepoints) {
        return std::string(text);
    }
    std::size_t cp = 0u;
    std::size_t byteIdx = 0u;
    while (byteIdx < text.size() && cp < maxCodepoints) {
        const unsigned char b = static_cast<unsigned char>(text[byteIdx]);
        std::size_t charLen = 1u;
        if ((b & 0x80u) == 0x00u) charLen = 1u;
        else if ((b & 0xE0u) == 0xC0u) charLen = 2u;
        else if ((b & 0xF0u) == 0xE0u) charLen = 3u;
        else if ((b & 0xF8u) == 0xF0u) charLen = 4u;
        if (byteIdx + charLen > text.size()) break;
        byteIdx += charLen;
        ++cp;
    }
    return std::string(text.substr(0, byteIdx));
}

std::vector<std::string> MathTutorGuardrail::DefaultFallbackChips(
    std::string_view coachId,
    std::optional<MathMisconceptionTag> activeTag) {
    if (activeTag) {
        switch (*activeTag) {
            case MathMisconceptionTag::M_MATH_CONG_SSA_AAA:
                return {"为什么这里不能用 SSA？", "如何找隐含的公共边/角？", "什么时候才能用 HL？"};
            case MathMisconceptionTag::M_MATH_ISO_CASE_OMIT:
                return {"为什么要检验三边关系？", "钝角为什么只能当顶角？", "三线合一能用在腰上吗？"};
            case MathMisconceptionTag::M_MATH_SQRT_ARITH_CONFUSE:
                return {"√16 的平方根为什么是 ±2？", "平方根和算术平方根怎么区分？", "怎么求原正数？"};
            case MathMisconceptionTag::M_MATH_PYTH_HYPOT_ASSUME:
                return {"为什么会有两种斜边情况？", "怎么不超纲求折叠线段？", "如何检验最大边对直角？"};
            case MathMisconceptionTag::M_MATH_INEQ_GRAPH_ABOVE_X:
                return {"交点坐标怎么对应方程组？", "为什么看图解不等式看 x 轴？", "左右平移为什么括号里左加右减？"};
            default:
                break;
        }
    }
    if (coachId.find("ch01") != std::string_view::npos || coachId == "MODEL-M01" || coachId == "MODEL-M02" || coachId == "MODEL-M03") {
        return {"这一步怎么找对应顶点？", "为什么要添这条辅助线？", "如何避免漏掉分类情况？"};
    }
    if (coachId.find("ch02") != std::string_view::npos || coachId == "MODEL-M04") {
        return {"怎么判断是不是无理数？", "精确度怎么还原数位？", "无理数小数部分怎么表示？"};
    }
    if (coachId.find("ch03") != std::string_view::npos || coachId == "MODEL-M05") {
        return {"如何设未知数列勾股方程？", "立体表面展开怎么画？", "未指明斜边怎么分类？"};
    }
    if (coachId.find("ch04") != std::string_view::npos || coachId == "MODEL-M06") {
        return {"到 x 轴距离看哪个坐标？", "外接矩形割补怎么算面积？", "怎么用一线三垂直求旋转点？"};
    }
    if (coachId.find("ch06") != std::string_view::npos || coachId.find("ch07") != std::string_view::npos || coachId == "MODEL-M09") {
        return {"样本容量为什么不能带单位？", "直方图边界 80 分算哪一组？", "怎么由双图联动反推总数 n？"};
    }
    if (coachId.find("ch08") != std::string_view::npos || coachId == "MODEL-M10") {
        return {"菱形里动点最值怎么找对称点？", "中点四边形形状由什么决定？", "判定菱形为什么必先证平行四边形？"};
    }
    if (coachId.find("ch09") != std::string_view::npos || coachId == "MODEL-M11") {
        return {"含参分式方程无解为什么分两支？", "求正数解为什么还要挖除增根？", "化简加减为什么绝不能去分母？"};
    }
    if (coachId.find("ch10") != std::string_view::npos || coachId == "MODEL-M12" || coachId == "MODEL-M13") {
        return {"反比例三角形面积 |k|/2 怎么定正负？", "平行线等积转化怎么用？", "交点不等式为什么必含 x=0 分界？"};
    }
    if (coachId.find("ch11") != std::string_view::npos || coachId == "MODEL-M14") {
        return {"怎么从根号里反推隐含负号？", "怎么用移项平方整体代换求值？", "同类二次根式怎么合并？"};
    }
    return {"一次函数为什么要检 k≠0？", "第二段为什么不能设 y=kx？", "怎么用两圆一线找等腰点？"};
}

MathGuardrailReport MathTutorGuardrail::Sanitize(
    const MathSnapshot& snapshot,
    std::optional<MathMisconceptionTag> activeTag,
    std::uint8_t socraticTier,
    const MathMisconceptionEngine* /*engine*/,
    MathTutorTurnOutput& output) const {
    MathGuardrailReport report{};
    const std::string_view coachId = snapshot.sessionMeta.coachId;
    const std::uint8_t unlockStage = snapshot.sessionMeta.unlockStage;

    // 1. Direct answer block
    if (ContainsForbiddenDirectAnswer(output.replyText, activeTag)) {
        report.blockedDirectAnswer = true;
        report.reason = "blocked_direct_answer";
        report.detail = "拦截直接泄露答案/完整证明过程。";
        output.replyText = SocraticRedirectForTag(activeTag, socraticTier, "");
    }

    // 2. Strict Grade-8 syllabus & unlockStage check
    std::string scopeDetail;
    bool outGrade = false;
    bool crossChap = false;
    if (!ValidateSyllabusAndStageScope(output.replyText, unlockStage, &scopeDetail, &outGrade, &crossChap)) {
        report.blockedOutOfScopeSyllabus = outGrade;
        report.blockedCrossChapterSpoiler = crossChap;
        report.reason = outGrade ? "blocked_out_of_scope_syllabus" : "blocked_cross_chapter_spoiler";
        report.detail = scopeDetail;
        const std::string stageLabel = unlockStage <= 5u ? "当前八上阶段"
            : (unlockStage <= 11u ? "当前八下阶段" : "当前九年级压轴阶段");
        output.replyText = SocraticRedirectForTag(
            activeTag,
            socraticTier,
            stageLabel + "严禁使用超纲或未解锁章节的定理，请用本节已学工具箱（如全等/中垂线/等腰/当前章定理）一步步推导！");
    }

    // 3. Snapshot truth & multi-solution completeness check
    std::string truthDetail;
    if (!ValidateSnapshotTruthAndCompleteness(snapshot, output.replyText, &truthDetail)) {
        report.truthOrMultiCaseMismatch = true;
        report.reason = "truth_or_multicase_mismatch";
        report.detail = truthDetail;
        output.replyText = SocraticRedirectForTag(activeTag, socraticTier, truthDetail);
    }

    // 4. Mathematical rigor check
    std::string rigorDetail;
    if (!ValidateMathematicalRigor(output.replyText, &rigorDetail)) {
        report.blockedMathRigorError = true;
        report.reason = "blocked_math_rigor_error";
        report.detail = rigorDetail;
        output.replyText = SocraticRedirectForTag(activeTag, socraticTier, rigorDetail);
    }

    // 5. Length cap (<= 150 UTF-8 codepoints)
    if (CountUtf8Codepoints(output.replyText) > kMaxReplyCodepoints) {
        output.replyText = TrimToMaxCodepoints(output.replyText, kMaxReplyCodepoints);
        report.trimmedReplyLength = true;
    }

    // 6. Diagram highlight allowlist filter
    std::vector<std::string> filteredHighlights;
    for (const auto& h : output.diagramHighlights) {
        if (IsHighlightAllowed(coachId, h)) {
            filteredHighlights.push_back(h);
        } else {
            report.filteredHighlightCount += 1u;
        }
    }
    output.diagramHighlights = std::move(filteredHighlights);

    // 7. Quick chips fallback
    if (output.quickChips.empty()) {
        output.quickChips = DefaultFallbackChips(coachId, activeTag);
        report.filledFallbackChips = true;
    }

    return report;
}

} // namespace enjoyclass::math
