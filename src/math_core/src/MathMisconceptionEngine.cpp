#include "enjoyclass/math/MathMisconceptionEngine.hpp"

#include <algorithm>
#include <sstream>

#include "enjoyclass/math/MathSnapshot.hpp"

namespace enjoyclass::math {

namespace {

constexpr std::array<MathTagMetadata, MathMisconceptionEngine::kTagCount> kTagCatalog{{
    // G8A Chapter 1: 三角形 (9)
    {MathMisconceptionTag::M_MATH_TRI_INEQ_IGNORE, 1, "M_MATH_TRI_INEQ_IGNORE", "tri_hinge_closure_fail",
     "求三角形第三边或周长时忽略 |a-b| < c < a+b 两端三边不等式约束", "", ""},
    {MathMisconceptionTag::M_MATH_TRI_ALTITUDE_OUT, 1, "M_MATH_TRI_ALTITUDE_OUT", "tri_obtuse_ext_altitude",
     "误以为三角形三条高都在形内，忽略钝角三角形高落在对边延长线形外", "", ""},
    {MathMisconceptionTag::M_MATH_CONG_VERTEX_ORDER, 1, "M_MATH_CONG_VERTEX_ORDER", "cong_vertex_align_mismatch",
     "书写全等符号 △ABC ≌ △DEF 时对应顶点字母错位或混淆符号与文字分类", "", ""},
    {MathMisconceptionTag::M_MATH_CONG_SSA_AAA, 1, "M_MATH_CONG_SSA_AAA", "cong_ssa_compass_two_triangles",
     "把 SSA（边边角）或 AAA（角角角）误当作全等三角形判定公理", "", ""},
    {MathMisconceptionTag::M_MATH_CONG_HL_NON_RIGHT, 1, "M_MATH_CONG_HL_NON_RIGHT", "cong_hl_missing_right_angle",
     "未先证明两个三角形是直角三角形（缺少 90°/Rt△ 声明）便直接套用 HL", "", ""},
    {MathMisconceptionTag::M_MATH_BISECTOR_NO_PERP, 1, "M_MATH_BISECTOR_NO_PERP", "bisector_perp_vs_oblique",
     "看到角平分线就认为到两边任意斜线段相等，遗漏垂直于两边的距离前提", "phy_opt_reflection", ""},
    {MathMisconceptionTag::M_MATH_SHORTEST_PATH_SAME, 1, "M_MATH_SHORTEST_PATH_SAME", "shortest_path_mirror_unfold",
     "将军饮马最短路径问题中在同侧直接连线或误对动点而非定点作轴对称", "phy_opt_plane_mirror", ""},
    {MathMisconceptionTag::M_MATH_ISO_CASE_OMIT, 1, "M_MATH_ISO_CASE_OMIT", "iso_two_cases_and_filter",
     "等腰三角形未指明腰/底或顶角/底角时漏分类讨论或忘用三边关系/内角和剔除废解", "", ""},
    {MathMisconceptionTag::M_MATH_ISO_3LINES_NON_APEX, 1, "M_MATH_ISO_3LINES_NON_APEX", "iso_three_lines_apex_only",
     "把等腰三角形三线合一误套在腰上中线、腰上高或底角平分线上", "", ""},

    // G8A Chapter 2: 实数的初步认识 (5)
    {MathMisconceptionTag::M_MATH_SQRT_ARITH_CONFUSE, 2, "M_MATH_SQRT_ARITH_CONFUSE", "sqrt_nested_wording_box",
     "混淆平方根与算术平方根，遇到“√16的平方根”跳过首层化简直接答 ±4 或 4", "", ""},
    {MathMisconceptionTag::M_MATH_SQRT_SQUARE_ABS, 2, "M_MATH_SQRT_SQUARE_ABS", "sqrt_abs_nonnegative_gate",
     "化简 √(a²) 时漏加绝对值直接脱帽写为 a 导致算术平方根出现负值", "", ""},
    {MathMisconceptionTag::M_MATH_CBRT_SIGN_CONFUSE, 2, "M_MATH_CBRT_SIGN_CONFUSE", "cbrt_unique_sign_match",
     "把平方根的双值或负数无实根规则误套至立方根", "", ""},
    {MathMisconceptionTag::M_MATH_IRRATIONAL_FRAC_PI, 2, "M_MATH_IRRATIONAL_FRAC_PI", "real_rational_irrational_sieve",
     "误把 π/2、√3/3 等伪分数归入有理数，或把 22/7、有限小数当作无理数", "", ""},
    {MathMisconceptionTag::M_MATH_APPROX_TRAILING_ZERO, 2, "M_MATH_APPROX_TRAILING_ZERO", "approx_place_value_ruler",
     "认为近似数 2.40 与 2.4 精确度相同或判错科学记数法 3.20×10⁴ 的精确数位", "", "chem_intro_method"},

    // G8A Chapter 3: 勾股定理 (3)
    {MathMisconceptionTag::M_MATH_PYTH_HYPOT_ASSUME, 3, "M_MATH_PYTH_HYPOT_ASSUME", "pyth_two_hypotenuse_cases",
     "直角三角形未指明斜边与直角边时默认第三边为斜边而漏掉另一直角边解", "", ""},
    {MathMisconceptionTag::M_MATH_PYTH_MAX_SIDE_CHECK, 3, "M_MATH_PYTH_MAX_SIDE_CHECK", "pyth_converse_max_side",
     "用勾股逆定理时不先找最大边检验平方和，或找错最大边正对的直角顶点", "", ""},
    {MathMisconceptionTag::M_MATH_PYTH_FOLD_EQ_MISS, 3, "M_MATH_PYTH_FOLD_EQ_MISS", "pyth_fold_shadow_triangle",
     "折叠问题中遗漏对称全等相等线段，未能构造 x²+a²=(L-x)² 勾股方程", "phy_sound_propagation", ""},

    // G8A Chapter 4: 平面直角坐标系 (2)
    {MathMisconceptionTag::M_MATH_COORD_AXIS_DIST_SWAP, 4, "M_MATH_COORD_AXIS_DIST_SWAP", "coord_dist_perp_swap",
     "将点 P(x,y) 到 x 轴的距离 |y| 与到 y 轴的距离 |x| 颠倒或漏正负象限多解", "", ""},
    {MathMisconceptionTag::M_MATH_COORD_SYM_SHIFT_SIGN, 4, "M_MATH_COORD_SYM_SHIFT_SIGN", "coord_mirror_and_shift",
     "关于 x/y 轴对称坐标变号记反，或图形平移时漏对全部顶点同步加减向量", "phy_opt_plane_mirror", ""},

    // G8A Chapter 5: 一次函数 (5)
    {MathMisconceptionTag::M_MATH_FUNC_MULTI_Y_DOMAIN, 5, "M_MATH_FUNC_MULTI_Y_DOMAIN", "func_vertical_line_and_domain",
     "忽视函数单值对应（如误认 y²=x 为函数）或复合定义域漏挖空分母零点", "", ""},
    {MathMisconceptionTag::M_MATH_LINEAR_K_ZERO_MISS, 5, "M_MATH_LINEAR_K_ZERO_MISS", "linear_k_zero_flat_degenerate",
     "含参一次函数求参数时只解指数=1，遗漏一次项系数 k≠0 的退化约束", "", ""},
    {MathMisconceptionTag::M_MATH_LINEAR_KB_SHIFT_RULE, 5, "M_MATH_LINEAR_KB_SHIFT_RULE", "linear_shift_x_vs_y",
     "左右平移直线时误把左加右减直接加到常数项 b 而非自变量括号 k(x±h)+b 内", "phy_motion_st_vt_graph", ""},
    {MathMisconceptionTag::M_MATH_PIECEWISE_SLOPE_ORIGIN, 5, "M_MATH_PIECEWISE_SLOPE_ORIGIN", "piecewise_segment_two_points",
     "分段一次函数把不过原点的第二段误设 y=kx，或混淆纵轴路程与两车间距含义", "phy_phase_melting", ""},
    {MathMisconceptionTag::M_MATH_INEQ_GRAPH_ABOVE_X, 5, "M_MATH_INEQ_GRAPH_ABOVE_X", "linear_ineq_upper_region",
     "看双直线图象解不等式时左右区间写反或误写成关于纵坐标 y 的不等式", "", ""},

    // G8B Blueprint Tags (16)
    {MathMisconceptionTag::M_MATH_STAT_SAMPLE_SIZE, 6, "M_MATH_STAT_SAMPLE_SIZE", "stat_sample_capacity_card",
     "混淆样本与样本容量（样本容量为纯数字不带单位）或忽略抽样代表性", "", ""},
    {MathMisconceptionTag::M_MATH_STAT_HIST_BOUND, 6, "M_MATH_STAT_HIST_BOUND", "stat_hist_sector_link",
     "混用频数直方图与条形图或忽略组距边界上限不在内", "", ""},
    {MathMisconceptionTag::M_MATH_PROB_SMALL_TRIAL, 7, "M_MATH_PROB_SMALL_TRIAL", "prob_frequency_convergence",
     "把大数定律稳定概率误解为少量试验必然严格按比例出现（赌徒谬误）", "", ""},
    {MathMisconceptionTag::M_MATH_PARA_DIAG_CRIT, 8, "M_MATH_PARA_DIAG_CRIT", "para_isosceles_trapezoid_counter",
     "误把一组对边平行另一组对边相等当作平行四边形判定（等腰梯形反例）", "", ""},
    {MathMisconceptionTag::M_MATH_RECT_RHOMB_PREM, 8, "M_MATH_RECT_RHOMB_PREM", "rect_rhomb_kite_trapezoid",
     "判定矩形/菱形时遗漏先是平行四边形的前提条件", "", ""},
    {MathMisconceptionTag::M_MATH_ROT_ANGLE_MISIDENT, 8, "M_MATH_ROT_ANGLE_MISIDENT", "rot_center_ray_angle",
     "把旋转前后两图形缝隙夹角误认为旋转角", "", ""},
    {MathMisconceptionTag::M_MATH_MIDLINE_AUX_MISS, 8, "M_MATH_MIDLINE_AUX_MISS", "midline_half_parallel_slide",
     "遇多中点不知构造三角形中位线或混淆中位线与中线", "", ""},
    {MathMisconceptionTag::M_MATH_FRAC_ZERO_DENOM, 9, "M_MATH_FRAC_ZERO_DENOM", "frac_zero_denom_hole",
     "求分式值为 0 时只令分子=0而遗漏检验分母≠0", "", ""},
    {MathMisconceptionTag::M_MATH_FRAC_DROP_DENOM, 9, "M_MATH_FRAC_DROP_DENOM", "frac_simplify_vs_eq_wall",
     "分式加减化简时错误套用解方程去分母导致原式扩大", "", ""},
    {MathMisconceptionTag::M_MATH_FRAC_EQ_EXTRANEOUS, 9, "M_MATH_FRAC_EQ_EXTRANEOUS", "frac_eq_extraneous_alarm",
     "解分式方程去分母时整式项漏乘公分母或忘检验增根", "", ""},
    {MathMisconceptionTag::M_MATH_FRAC_EQ_NO_SOL_2CASE, 9, "M_MATH_FRAC_EQ_NO_SOL_2CASE", "frac_eq_no_sol_two_branch",
     "含参分式方程无解漏掉整式方程本身无解分支只算增根分支", "", ""},
    {MathMisconceptionTag::M_MATH_INV_CROSS_QUAD_MONO, 10, "M_MATH_INV_CROSS_QUAD_MONO", "inv_cross_quadrant_gap",
     "比较反比例函数两点纵坐标时忽略在每个象限内前提而跨象限直接比大小", "", ""},
    {MathMisconceptionTag::M_MATH_INV_K_AREA_HALF, 10, "M_MATH_INV_K_AREA_HALF", "inv_k_rect_tri_area",
     "混淆反比例函数矩形面积 |k| 与三角形面积 |k|/2 或定 k 忘负号", "", ""},
    {MathMisconceptionTag::M_MATH_INV_LIN_4INTERVALS, 10, "M_MATH_INV_LIN_4INTERVALS", "inv_linear_four_regions",
     "一次与反比例交点解不等式时遗漏 y 轴 x=0 渐近断开分界线", "", ""},
    {MathMisconceptionTag::M_MATH_RAD_HIDDEN_SIGN, 11, "M_MATH_RAD_HIDDEN_SIGN", "rad_hidden_sign_probe",
     "含参二次根式移入根号时忽视被开方数隐含符号丢掉外侧负号", "", ""},
    {MathMisconceptionTag::M_MATH_RAD_ADD_UNDER_ROOT, 11, "M_MATH_RAD_ADD_UNDER_ROOT", "rad_add_segment_counter",
     "二次根式加减直接把被开方数相加或未化最简根式误判非同类", "", ""},
}};

int StatusPriority(MathMisconceptionStatus status) noexcept {
    switch (status) {
        case MathMisconceptionStatus::Relapsed: return 0;
        case MathMisconceptionStatus::Active: return 1;
        case MathMisconceptionStatus::CounterEvidenceObserved: return 2;
        case MathMisconceptionStatus::Cleared: return 3;
        case MathMisconceptionStatus::Unseen: return 4;
    }
    return 5;
}

} // namespace

const MathTagMetadata& GetMathTagMetadata(MathMisconceptionTag tag) noexcept {
    const auto idx = static_cast<std::size_t>(tag);
    if (idx >= kTagCatalog.size()) {
        return kTagCatalog[0];
    }
    return kTagCatalog[idx];
}

std::optional<MathMisconceptionTag> ParseMathTagCode(std::string_view code) noexcept {
    for (const auto& meta : kTagCatalog) {
        if (meta.code == code) {
            return meta.tag;
        }
    }
    return std::nullopt;
}

std::string_view MathTagCode(MathMisconceptionTag tag) noexcept {
    return GetMathTagMetadata(tag).code;
}

MathMisconceptionEngine::MathMisconceptionEngine() noexcept {
    Reset();
}

void MathMisconceptionEngine::Reset() noexcept {
    for (std::size_t i = 0; i < kTagCount; ++i) {
        records_[i] = MathMisconceptionRecord{};
        records_[i].tag = static_cast<MathMisconceptionTag>(i);
    }
}

bool MathMisconceptionEngine::Trigger(
    MathMisconceptionTag tag,
    MathTriggerSource source,
    std::uint64_t timestampMs) noexcept {
    const auto idx = static_cast<std::size_t>(tag);
    if (idx >= kTagCount) {
        return false;
    }
    auto& rec = records_[idx];
    const bool wasCleared = (rec.status == MathMisconceptionStatus::Cleared);
    rec.lastTriggerSource = source;
    rec.triggerCount += 1u;
    rec.consecutiveTransferPasses = 0u;
    rec.lastUpdatedMs = timestampMs;

    if (wasCleared) {
        rec.status = MathMisconceptionStatus::Relapsed;
        rec.relapseCount += 1u;
        rec.visualCheckAchieved = false;
        rec.socraticTier = 2u;
    } else if (rec.status == MathMisconceptionStatus::Unseen) {
        rec.status = MathMisconceptionStatus::Active;
        rec.socraticTier = 1u;
    } else if (rec.status == MathMisconceptionStatus::CounterEvidenceObserved) {
        rec.status = MathMisconceptionStatus::Active;
    }
    return true;
}

bool MathMisconceptionEngine::RecordVisualCheck(
    std::string_view checkId,
    std::uint64_t timestampMs) noexcept {
    bool updated = false;
    for (std::size_t i = 0; i < kTagCount; ++i) {
        const auto& meta = kTagCatalog[i];
        if (meta.requiredVisualCheckId != checkId) {
            continue;
        }
        auto& rec = records_[i];
        rec.visualCheckAchieved = true;
        rec.lastUpdatedMs = timestampMs;
        if (rec.status == MathMisconceptionStatus::Active ||
            rec.status == MathMisconceptionStatus::Relapsed) {
            rec.status = MathMisconceptionStatus::CounterEvidenceObserved;
        }
        updated = true;
    }
    return updated;
}

void MathMisconceptionEngine::AdvanceSocraticStuckTurn(
    MathMisconceptionTag tag,
    std::uint64_t timestampMs) noexcept {
    const auto idx = static_cast<std::size_t>(tag);
    if (idx >= kTagCount) {
        return;
    }
    auto& rec = records_[idx];
    rec.stuckTurns = static_cast<std::uint8_t>(std::min<int>(rec.stuckTurns + 1, 10));
    if (rec.socraticTier < 3u) {
        rec.socraticTier = static_cast<std::uint8_t>(rec.socraticTier + 1u);
    }
    rec.lastUpdatedMs = timestampMs;
}

bool MathMisconceptionEngine::TryResolve(
    MathMisconceptionTag tag,
    bool transferPassed,
    std::uint64_t timestampMs,
    std::uint8_t passIncrement) noexcept {
    const auto idx = static_cast<std::size_t>(tag);
    if (idx >= kTagCount) {
        return false;
    }
    auto& rec = records_[idx];
    rec.lastUpdatedMs = timestampMs;

    if (!transferPassed) {
        rec.consecutiveTransferPasses = 0u;
        if (rec.status == MathMisconceptionStatus::Cleared) {
            rec.status = MathMisconceptionStatus::Relapsed;
            rec.relapseCount += 1u;
            rec.visualCheckAchieved = false;
        } else if (rec.status == MathMisconceptionStatus::Unseen) {
            rec.status = MathMisconceptionStatus::Active;
            rec.triggerCount += 1u;
        }
        return false;
    }

    if (!rec.visualCheckAchieved) {
        // Gate 1 (counter-example visual observation) not yet observed.
        return false;
    }

    const std::uint8_t inc = (passIncrement == 0u) ? 1u : passIncrement;
    const int nextStreak = static_cast<int>(rec.consecutiveTransferPasses) + static_cast<int>(inc);
    rec.consecutiveTransferPasses = static_cast<std::uint8_t>(std::min(nextStreak, 10));

    if (rec.consecutiveTransferPasses >= kRequiredTransferStreak) {
        rec.status = MathMisconceptionStatus::Cleared;
        rec.stuckTurns = 0u;
        return true;
    }

    if (rec.status == MathMisconceptionStatus::Active ||
        rec.status == MathMisconceptionStatus::Relapsed) {
        rec.status = MathMisconceptionStatus::CounterEvidenceObserved;
    }
    return false;
}

const MathMisconceptionRecord& MathMisconceptionEngine::Record(MathMisconceptionTag tag) const noexcept {
    const auto idx = static_cast<std::size_t>(tag);
    if (idx >= kTagCount) {
        return records_[0];
    }
    return records_[idx];
}

std::vector<MathMisconceptionRecord> MathMisconceptionEngine::PrioritySortedBook() const {
    std::vector<MathMisconceptionRecord> out;
    out.reserve(kTagCount);
    for (const auto& rec : records_) {
        if (rec.status != MathMisconceptionStatus::Unseen) {
            out.push_back(rec);
        }
    }
    std::sort(out.begin(), out.end(), [](const MathMisconceptionRecord& a, const MathMisconceptionRecord& b) {
        const int pa = StatusPriority(a.status);
        const int pb = StatusPriority(b.status);
        if (pa != pb) {
            return pa < pb;
        }
        if (a.lastUpdatedMs != b.lastUpdatedMs) {
            return a.lastUpdatedMs > b.lastUpdatedMs;
        }
        return static_cast<std::uint8_t>(a.tag) < static_cast<std::uint8_t>(b.tag);
    });
    return out;
}

std::string MathMisconceptionEngine::BookToJson() const {
    const auto book = PrioritySortedBook();
    std::ostringstream os;
    os << "{\"schemaVersion\":\"math-book-1.0\",\"entries\":[";
    for (std::size_t i = 0; i < book.size(); ++i) {
        const auto& rec = book[i];
        const auto& meta = GetMathTagMetadata(rec.tag);
        if (i > 0) {
            os << ",";
        }
        os << "{"
           << "\"tagId\":\"" << JsonEscape(meta.code) << "\","
           << "\"chapter\":" << static_cast<int>(meta.chapter) << ","
           << "\"status\":\"" << StatusCode(rec.status) << "\","
           << "\"triggerSource\":\"" << TriggerSourceCode(rec.lastTriggerSource) << "\","
           << "\"socraticTier\":" << static_cast<int>(rec.socraticTier) << ","
           << "\"triggerCount\":" << rec.triggerCount << ","
           << "\"relapseCount\":" << rec.relapseCount << ","
           << "\"visualCheckAchieved\":" << (rec.visualCheckAchieved ? "true" : "false") << ","
           << "\"requiredVisualCheckId\":\"" << JsonEscape(meta.requiredVisualCheckId) << "\","
           << "\"consecutiveTransferPasses\":" << static_cast<int>(rec.consecutiveTransferPasses) << ","
           << "\"summaryZh\":\"" << JsonEscape(meta.summaryZh) << "\","
           << "\"physicsLinkId\":\"" << JsonEscape(meta.physicsLinkId) << "\","
           << "\"chemLinkId\":\"" << JsonEscape(meta.chemLinkId) << "\","
           << "\"lastUpdatedMs\":" << rec.lastUpdatedMs
           << "}";
    }
    os << "]}";
    return os.str();
}

} // namespace enjoyclass::math
