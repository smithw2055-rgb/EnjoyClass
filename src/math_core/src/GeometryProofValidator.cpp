#include "enjoyclass/math/GeometryProofValidator.hpp"

#include <algorithm>
#include <cctype>
#include <cmath>
#include <sstream>
#include <set>
#include "enjoyclass/math/AlgebraicEquivChecker.hpp"

namespace enjoyclass::math {

namespace {

std::string CleanUpperAlpha(std::string_view input) {
    std::string out;
    out.reserve(input.size());
    for (unsigned char ch : input) {
        if (std::isalpha(ch)) {
            out.push_back(static_cast<char>(std::toupper(ch)));
        }
    }
    return out;
}

bool HasThreeDistinctLetters(const std::string& s) noexcept {
    return s.size() == 3u && s[0] != s[1] && s[1] != s[2] && s[0] != s[2];
}

bool ContainsApprox(const std::vector<double>& list, double target, double eps = 1e-4) noexcept {
    for (double v : list) {
        if (std::fabs(v - target) <= eps) {
            return true;
        }
    }
    return false;
}

std::vector<double> DeduplicateApprox(const std::vector<double>& input, double eps = 1e-4) {
    std::vector<double> out;
    for (double v : input) {
        if (!ContainsApprox(out, v, eps)) {
            out.push_back(v);
        }
    }
    return out;
}

GeometryValidationResult Verdict(bool valid, std::string message) {
    GeometryValidationResult result;
    result.valid = valid;
    result.code = valid ? GeometryCheckCode::Valid : GeometryCheckCode::InvalidFormat;
    result.detail = std::move(message);
    return result;
}

std::string ProofText(std::string_view input) {
    std::string text;
    for (unsigned char c : input) {
        if (c == ' ' || c == '\t' || c == '\r') continue;
        text += c >= 'a' && c <= 'z' ? static_cast<char>(c - 'a' + 'A') : static_cast<char>(c);
    }
    for (const auto& pair : std::vector<std::pair<std::string, std::string>>{
            {"，", ","}, {"；", ";"}, {"、", ","}, {"\n", ";"}, {"＝", "="},
            {"≌", "="}, {"≅", "="}, {"∽", "~"}, {"∼", "~"}, {"∥", "//"}, {"⊥", "#"},
            {"△", ""}, {"Δ", ""}, {"∠", "@"}, {"°", ""}}) {
        std::size_t pos = 0;
        while ((pos = text.find(pair.first, pos)) != std::string::npos) {
            text.replace(pos, pair.first.size(), pair.second);
            pos += pair.second.size();
        }
    }
    return text;
}

// Segment orientation and angle ray order are immaterial, but the middle vertex is not.
std::string CanonicalQuantity(std::string value) {
    if (value.size() == 2 && value[0] > value[1]) std::swap(value[0], value[1]);
    if (value.size() == 4 && value[0] == '@' && value[1] > value[3]) std::swap(value[1], value[3]);
    return value;
}

std::string Equality(std::string fact) {
    const auto i = fact.find('=');
    if (i == std::string::npos) return fact;
    auto a = CanonicalQuantity(fact.substr(0, i)), b = CanonicalQuantity(fact.substr(i + 1));
    return a < b ? a + "=" + b : b + "=" + a;
}

// Compare unoriented lines without treating a parallel claim as perpendicular.
bool LineRelation(std::string_view fact, std::string_view op, std::string expected) {
    return fact.size() == 4 + op.size() && fact.substr(2, op.size()) == op &&
        Equality(std::string(fact.substr(0, 2)) + "=" + std::string(fact.substr(2 + op.size()))) == expected;
}

struct ProofSpec {
    const char* task;
    const char* left;
    const char* right;
    const char* criterion;
    std::vector<std::string> facts;
};

} // namespace

GeometryValidationResult GeometryProofValidator::CheckLessonProof(
    std::string_view task, std::string_view submission) {
    if (submission.empty() || submission.size() > 512)
        return Verdict(false, "请输入本步的已知条件、对应关系和判定依据。");
    const auto text = ProofText(submission);
    if (task == "tangent" || task == "midpoint") {
        std::istringstream fields(text);
        std::string first, second, conclusion;
        std::getline(fields, first, ';');
        std::getline(fields, second, ';');
        std::getline(fields, conclusion);
        if (task == "tangent") {
            if (Equality(first) != Equality("@ODA=@CAD"))
                return Verdict(false, "先用等腰三角形与角平分线推出一对内错角相等。");
            if (!LineRelation(second, "//", "AC=DO"))
                return Verdict(false, "由内错角相等推出半径与 AC 的位置关系。");
            bool ok = LineRelation(conclusion, "#", "DE=DO");
            return Verdict(ok, ok ? "D 在圆上，且半径 OD 垂直 DE，切线成立。" : "由 DE 垂直 AC 推出切点处半径与 DE 的关系。");
        }
        bool opposite = LineRelation(first, "//", "EF=GH") && Equality(second) == "EF=GH";
        opposite |= LineRelation(first, "//", "EH=FG") && Equality(second) == "EH=FG";
        if (!opposite) return Verdict(false, "中位线定理应当导出同一组对边平行且等长。");
        bool ok = conclusion == "AC+BD" || conclusion == "BD+AC";
        return Verdict(ok, ok ? "一组对边平行且相等，周长为两条原对角线长度之和。" : "再用中位线长为对应对角线的一半计算周长。");
    }
    if (task == "order") {
        if (text.size() == 3 && CleanUpperAlpha(text) == text)
            return CheckCongruenceOrder("ABC", "ADE", "ABC", text);
        if (text.size() != 7 || text[3] != '=') return Verdict(false, "请填写右端三个顶点或完整全等式。");
        return CheckCongruenceOrder("ABC", "ADE", text.substr(0, 3), text.substr(4), true);
    }
    if (task == "right-criterion") {
        if (CleanUpperAlpha(text) != text) return Verdict(false, "请填写判定依据的字母缩写。");
        return CheckCongruenceCriterion(text, false, true, "HL");
    }
    if (task == "parallel") {
        bool ok = text.size() == 6 && text.substr(2, 2) == "//" &&
                  Equality(text.substr(0, 2) + "=" + text.substr(4)) == "AB=CD";
        return Verdict(ok, ok ? "同一组对边平行且相等。" : "平行和相等必须落在同一组对边上。");
    }
    if (task == "bisect") {
        bool ok = text == "平分" || text == "互相平分" || text == "相互平分";
        return Verdict(ok, ok ? "两条对角线互相平分且垂直。" : "只有垂直还可能是筝形，请检查两个中点。");
    }
    if (task == "iso" || task == "right-sides") {
        bool parseError = false, unsimplified = false;
        const auto parsed = AlgebraicEquivChecker::ParseSolutionList(submission, &unsimplified, &parseError);
        if (parseError || unsimplified || parsed.empty()) return Verdict(false, "请用整数或最简根式列出所有解。");
        std::vector<double> values;
        for (const auto& v : parsed) values.push_back(v.ToDouble());
        if (task == "iso") return ValidateIsoscelesPerimeters(3, 7, values);
        const auto cases = ValidateRightTriangleThirdSides(3, 4, values);
        if (!cases.valid) return cases;
        const auto exact = AlgebraicEquivChecker::CompareSolutionSet(submission, {"5", "sqrt(7)"});
        return Verdict(exact.allMatched, exact.detail);
    }

    // Conditions are specific to each construction, not facts supplied by the student
    // as unchecked assumptions. AA is a similarity criterion, never congruence.
    static const ProofSpec tasks[] = {
        {"included", "ABC", "DEF", "SAS", {"AB=DE", "AC=DF", "@BAC=@EDF"}},
        {"fold", "ABC", "AEC", "SAS", {"AB=AE", "AC=AC", "@BAC=@EAC"}},
        {"cut", "ABD", "AED", "SAS", {"AB=AE", "AD=AD", "@BAD=@EAD"}},
        {"mirror", "AHP", "XHP", "SAS", {"AH=XH", "HP=HP", "@AHP=@XHP"}},
        {"median", "ACD", "EBD", "SAS", {"AD=ED", "CD=BD", "@ADC=@EDB"}},
        {"rotation", "OAC", "OBD", "SAS", {"OA=OB", "OC=OD", "@AOC=@BOD"}},
        {"perpendicular", "ADC", "CEB", "AAS", {"@ADC=@CEB", "@CAD=@BCE", "AC=CB"}},
        {"altitude", "ADC", "CDB", "AA", {"@ADC=@CDB", "@ACD=@CBD"}},
        {"inversion", "OPQ", "OBP", "SAS", {"OP/OB=OQ/OP", "@POQ=@BOP"}},
    };
    for (const auto& spec : tasks) {
        if (task != spec.task) continue;
        const auto first = text.find(';'), last = text.rfind(';');
        if (first == last || text.find(';', first + 1) != last)
            return Verdict(false, "分三段填写：条件等式（逗号分隔）；三角形关系；判定依据。");
        const auto criterion = text.substr(last + 1);
        const auto relation = text.substr(first + 1, last - first - 1);
        const bool similar = task == "altitude" || task == "inversion";
        if (relation.size() != 7 || relation[3] != (similar ? '~' : '='))
            return Verdict(false, similar ? "请用 ∽ 或 ~ 写相似三角形。" : "请用 ≌ 或 = 写全等三角形。");
        auto order = CheckCongruenceOrder(spec.left, spec.right, relation.substr(0, 3), relation.substr(4), false);
        if (!order.valid) {
            if (similar) order.detail = "相似三角形对应顶点顺序有误，先对齐相等的角。";
            return order;
        }
        if (criterion != spec.criterion) {
            if (similar || CleanUpperAlpha(criterion) != criterion)
                return Verdict(false, "判定依据与已知边角不符，请检查比例或相等的角。");
            return CheckCongruenceCriterion(criterion, true, false, spec.criterion);
        }
        std::set<std::string> remaining;
        for (const auto& fact : spec.facts) remaining.insert(Equality(fact));
        std::istringstream fields(text.substr(0, first));
        std::string fact;
        while (std::getline(fields, fact, ',')) {
            if (task == "included" && (fact == "@A=@D" || fact == "@D=@A")) fact = "@BAC=@EDF";
            if (!remaining.erase(Equality(fact))) {
                if (!similar && criterion == "SAS" && fact.find('@') != std::string::npos)
                    return CheckCongruenceCriterion("SAS", false, false);
                return Verdict(false, "条件重复或与本题构造不符，请核对 " + fact + "。");
            }
        }
        if (!remaining.empty() || first == 0 || text[first - 1] == ',')
            return Verdict(false, "证明缺少独立条件，请逐项核对对应边和对应角。");
        return Verdict(true, similar ? "相似证明成立，顶点顺序和判定依据正确。" : "全等证明成立，已核对对应边角及判定依据。");
    }
    return Verdict(false, "当前题目没有对应的证明规则。");
}

GeometryValidationResult GeometryProofValidator::CheckCongruenceOrder(
    std::string_view expectedLeft,
    std::string_view expectedRight,
    std::string_view submittedLeft,
    std::string_view submittedRight,
    bool leftFixed) {
    GeometryValidationResult res{};
    const std::string expL = CleanUpperAlpha(expectedLeft);
    const std::string expR = CleanUpperAlpha(expectedRight);
    const std::string subL = CleanUpperAlpha(submittedLeft);
    const std::string subR = CleanUpperAlpha(submittedRight);

    if (!HasThreeDistinctLetters(expL) || !HasThreeDistinctLetters(expR) ||
        !HasThreeDistinctLetters(subL) || !HasThreeDistinctLetters(subR)) {
        res.valid = false;
        res.code = GeometryCheckCode::InvalidFormat;
        res.detail = "三角形顶点记号需由 3 个互异英文字母构成（如 ABC 与 DEF）。";
        return res;
    }

    if (leftFixed && subL != expL) {
        res.valid = false;
        res.code = GeometryCheckCode::VertexOrderMismatch;
        res.triggeredTag = MathMisconceptionTag::M_MATH_CONG_VERTEX_ORDER;
        res.counterExampleId = "cong_vertex_align_mismatch";
        res.detail = "左式固定为 △" + expL + "，请保持左式顶点顺序并核对右式对应顶点。";
        return res;
    }

    // Build expected vertex bijection: expL[i] -> expR[i]
    auto mapLeftToRight = [&](char v) -> char {
        for (std::size_t i = 0; i < 3u; ++i) {
            if (expL[i] == v) return expR[i];
        }
        return '\0';
    };

    // Check if submittedLeft is a permutation of expL and every position maps consistently.
    std::string mismatchEdge;
    bool allLeftInExpected = true;
    for (std::size_t i = 0; i < 3u; ++i) {
        const char expectedTarget = mapLeftToRight(subL[i]);
        if (expectedTarget == '\0') {
            allLeftInExpected = false;
            break;
        }
        if (subR[i] != expectedTarget) {
            const std::size_t nextIdx = (i + 1u) % 3u;
            std::string leftEdge;
            leftEdge.push_back(subL[i]);
            leftEdge.push_back(subL[nextIdx]);
            std::string wrongRightEdge;
            wrongRightEdge.push_back(subR[i]);
            wrongRightEdge.push_back(subR[nextIdx]);
            mismatchEdge = leftEdge + " 误对应了 " + wrongRightEdge +
                           "（顶点 " + std::string(1, subL[i]) + " 应对应 " + std::string(1, expectedTarget) + "）";
            break;
        }
    }

    if (allLeftInExpected && mismatchEdge.empty()) {
        res.valid = true;
        res.code = GeometryCheckCode::Valid;
        res.detail = "全等对应顶点字母顺序完全对齐：△" + subL + " ≌ △" + subR + "。";
        return res;
    }

    // Also allow swapped left/right triangle when !leftFixed (e.g. △DEF ≌ △ABC)
    if (!leftFixed) {
        auto mapRightToLeft = [&](char v) -> char {
            for (std::size_t i = 0; i < 3u; ++i) {
                if (expR[i] == v) return expL[i];
            }
            return '\0';
        };
        bool reverseMatch = true;
        for (std::size_t i = 0; i < 3u; ++i) {
            if (mapRightToLeft(subL[i]) != subR[i] || mapRightToLeft(subL[i]) == '\0') {
                reverseMatch = false;
                break;
            }
        }
        if (reverseMatch) {
            res.valid = true;
            res.code = GeometryCheckCode::Valid;
            res.detail = "全等对应顶点字母顺序完全对齐：△" + subL + " ≌ △" + subR + "。";
            return res;
        }
    }

    res.valid = false;
    res.code = GeometryCheckCode::VertexOrderMismatch;
    res.triggeredTag = MathMisconceptionTag::M_MATH_CONG_VERTEX_ORDER;
    res.counterExampleId = "cong_vertex_align_mismatch";
    res.detail = mismatchEdge.empty()
        ? "全等对应顶点字母不匹配，请逐一核对每对相等角与相等边所对应的顶点位置。"
        : ("对应顶点字母错位：" + mismatchEdge + "。");
    return res;
}

GeometryValidationResult GeometryProofValidator::CheckCongruenceCriterion(
    std::string_view submittedCriterion,
    bool angleIsIncludedBetweenTwoSides,
    bool hasRightAngleProven,
    std::string_view expectedCriterion) {
    GeometryValidationResult res{};
    const std::string crit = CleanUpperAlpha(submittedCriterion);
    const std::string exp = CleanUpperAlpha(expectedCriterion);

    if (crit == "SSA" || crit == "ASS") {
        res.valid = false;
        res.code = GeometryCheckCode::InvalidSsaPseudoProof;
        res.triggeredTag = MathMisconceptionTag::M_MATH_CONG_SSA_AAA;
        res.counterExampleId = "cong_ssa_compass_two_triangles";
        res.detail = "SSA（边边角）不能判定一般三角形全等！观察圆规摆臂反例：同一边边角可交出锐角与钝角两个不全等三角形。";
        return res;
    }
    if (crit == "AAA") {
        res.valid = false;
        res.code = GeometryCheckCode::InvalidAaaPseudoProof;
        res.triggeredTag = MathMisconceptionTag::M_MATH_CONG_SSA_AAA;
        res.counterExampleId = "cong_ssa_compass_two_triangles";
        res.detail = "AAA（角角角）只能保持形状相同，边长可以按比例缩放，不能判定全等！";
        return res;
    }
    if (crit == "SAS" && !angleIsIncludedBetweenTwoSides) {
        res.valid = false;
        res.code = GeometryCheckCode::InvalidSsaPseudoProof;
        res.triggeredTag = MathMisconceptionTag::M_MATH_CONG_SSA_AAA;
        res.counterExampleId = "cong_ssa_compass_two_triangles";
        res.detail = "所选相等的角不是两条已知边的夹角，这实际上构成了 SSA 伪证，不能套用 SAS！";
        return res;
    }
    if (crit == "HL" && !hasRightAngleProven) {
        res.valid = false;
        res.code = GeometryCheckCode::MissingRightAngleForHl;
        res.triggeredTag = MathMisconceptionTag::M_MATH_CONG_HL_NON_RIGHT;
        res.counterExampleId = "cong_hl_missing_right_angle";
        res.detail = "使用 HL 定理前必须先证明两个三角形都是直角三角形（先写出 90° 条件并冠以 Rt△）！";
        return res;
    }
    if (crit != "SSS" && crit != "SAS" && crit != "ASA" && crit != "AAS" && crit != "HL") {
        res.valid = false;
        res.code = GeometryCheckCode::InvalidFormat;
        res.detail = "请从五大合法全等判定公理（SSS / SAS / ASA / AAS / HL）中选择依据。";
        return res;
    }
    if (!exp.empty() && crit != exp) {
        res.valid = false;
        res.code = GeometryCheckCode::InvalidFormat;
        res.detail = "你选择的 " + crit + " 与当前已知边角组合不匹配，请核对题面已译码的边和角。";
        return res;
    }

    res.valid = true;
    res.code = GeometryCheckCode::Valid;
    res.detail = "判定依据 " + crit + " 条件完备且合法！";
    return res;
}

bool GeometryProofValidator::IsValidTriangleSides(double a, double b, double c) noexcept {
    constexpr double kEps = 1e-9;
    return a > kEps && b > kEps && c > kEps &&
           (a + b > c + kEps) && (a + c > b + kEps) && (b + c > a + kEps);
}

GeometryValidationResult GeometryProofValidator::ValidateIsoscelesPerimeters(
    double sideA,
    double sideB,
    const std::vector<double>& submittedPerimeters) {
    GeometryValidationResult res{};
    std::vector<double> validPerims;
    std::vector<double> invalidPerims;

    // Case 1: sideA is the leg (sideA, sideA, sideB)
    const double p1 = 2.0 * sideA + sideB;
    if (IsValidTriangleSides(sideA, sideA, sideB)) {
        validPerims.push_back(p1);
    } else {
        invalidPerims.push_back(p1);
    }

    // Case 2: sideB is the leg (sideB, sideB, sideA)
    if (std::fabs(sideA - sideB) > 1e-6) {
        const double p2 = 2.0 * sideB + sideA;
        if (IsValidTriangleSides(sideB, sideB, sideA)) {
            validPerims.push_back(p2);
        } else {
            invalidPerims.push_back(p2);
        }
    }

    const auto cleaned = DeduplicateApprox(submittedPerimeters);
    for (double s : cleaned) {
        if (ContainsApprox(invalidPerims, s)) {
            res.valid = false;
            res.code = GeometryCheckCode::RetainedInvalidCase;
            res.triggeredTag = MathMisconceptionTag::M_MATH_ISO_CASE_OMIT;
            res.counterExampleId = "iso_two_cases_and_filter";
            res.detail = "保留了违背三角形三边关系（两边之和大于第三边）的废解！请检查两腰之和是否严格大于底边。";
            return res;
        }
        if (!ContainsApprox(validPerims, s)) {
            res.valid = false;
            res.code = GeometryCheckCode::TriangleInequalityViolation;
            res.triggeredTag = MathMisconceptionTag::M_MATH_TRI_INEQ_IGNORE;
            res.counterExampleId = "tri_hinge_closure_fail";
            res.detail = "周长数值与两种等腰分类构型均不符，请重新核对腰长与底边长。";
            return res;
        }
    }

    std::uint8_t missing = 0u;
    for (double vp : validPerims) {
        if (!ContainsApprox(cleaned, vp)) {
            missing += 1u;
        }
    }
    if (missing > 0u) {
        res.valid = false;
        res.code = GeometryCheckCode::MissingValidCase;
        res.missingCases = missing;
        res.triggeredTag = MathMisconceptionTag::M_MATH_ISO_CASE_OMIT;
        res.counterExampleId = "iso_two_cases_and_filter";
        res.detail = "尚缺 " + std::to_string(missing) + " 种合法分类情况！未指明腰或底时须分情况讨论并逐一验三边关系。";
        return res;
    }

    res.valid = true;
    res.code = GeometryCheckCode::Valid;
    res.detail = "等腰三角形分类讨论完备，且已严格完成三边不等式安检！";
    return res;
}

GeometryValidationResult GeometryProofValidator::ValidateIsoscelesBaseAngles(
    double givenAngleDeg,
    const std::vector<double>& submittedBaseAngles) {
    GeometryValidationResult res{};
    if (givenAngleDeg <= 0.0 || givenAngleDeg >= 180.0) {
        res.valid = false;
        res.code = GeometryCheckCode::AngleSumViolation;
        res.detail = "三角形内角必须严格介于 0° 与 180° 之间。";
        return res;
    }

    std::vector<double> validBaseAngles;
    // Case 1: givenAngle is apex angle -> base = (180 - given) / 2
    validBaseAngles.push_back((180.0 - givenAngleDeg) * 0.5);
    // Case 2: givenAngle is base angle -> valid iff 2 * given < 180 (i.e. given < 90)
    const bool canBeBase = (givenAngleDeg < 90.0 - 1e-6);
    if (canBeBase && std::fabs(givenAngleDeg - validBaseAngles[0]) > 1e-4) {
        validBaseAngles.push_back(givenAngleDeg);
    }

    const auto cleaned = DeduplicateApprox(submittedBaseAngles);
    for (double s : cleaned) {
        if (!canBeBase && std::fabs(s - givenAngleDeg) <= 1e-4) {
            res.valid = false;
            res.code = GeometryCheckCode::RetainedInvalidCase;
            res.triggeredTag = MathMisconceptionTag::M_MATH_ISO_CASE_OMIT;
            res.counterExampleId = "iso_two_cases_and_filter";
            res.detail = "等腰三角形的底角必须是锐角（< 90°）！若将 ≥90° 的角当作底角，两底角之和将 ≥180°，违背内角和定理。";
            return res;
        }
        if (!ContainsApprox(validBaseAngles, s)) {
            res.valid = false;
            res.code = GeometryCheckCode::AngleSumViolation;
            res.triggeredTag = MathMisconceptionTag::M_MATH_ISO_CASE_OMIT;
            res.counterExampleId = "iso_two_cases_and_filter";
            res.detail = "提交的底角度数不符合内角和 180° 约束，请重新计算。";
            return res;
        }
    }

    std::uint8_t missing = 0u;
    for (double va : validBaseAngles) {
        if (!ContainsApprox(cleaned, va)) {
            missing += 1u;
        }
    }
    if (missing > 0u) {
        res.valid = false;
        res.code = GeometryCheckCode::MissingValidCase;
        res.missingCases = missing;
        res.triggeredTag = MathMisconceptionTag::M_MATH_ISO_CASE_OMIT;
        res.counterExampleId = "iso_two_cases_and_filter";
        res.detail = "尚缺 " + std::to_string(missing) + " 种合法底角情况！请分别讨论已知角为顶角与底角两种情形。";
        return res;
    }

    res.valid = true;
    res.code = GeometryCheckCode::Valid;
    res.detail = "等腰三角形角度分类讨论与锐角底角安检全部通过！";
    return res;
}

GeometryValidationResult GeometryProofValidator::ValidateRightTriangleThirdSides(
    double sideA,
    double sideB,
    const std::vector<double>& submittedThirdSides) {
    GeometryValidationResult res{};
    if (sideA <= 0.0 || sideB <= 0.0) {
        res.valid = false;
        res.code = GeometryCheckCode::InvalidFormat;
        res.detail = "直角三角形边长必须为正数。";
        return res;
    }

    std::vector<double> validSides;
    // Case 1: both legs -> hypotenuse = sqrt(a^2 + b^2)
    validSides.push_back(std::sqrt(sideA * sideA + sideB * sideB));
    // Case 2: larger side is hypotenuse -> other leg = sqrt(|a^2 - b^2|) if a != b
    if (std::fabs(sideA - sideB) > 1e-6) {
        const double hi = std::max(sideA, sideB);
        const double lo = std::min(sideA, sideB);
        validSides.push_back(std::sqrt(hi * hi - lo * lo));
    }

    const auto cleaned = DeduplicateApprox(submittedThirdSides, 1e-3);
    for (double s : cleaned) {
        if (!ContainsApprox(validSides, s, 1e-3)) {
            res.valid = false;
            res.code = GeometryCheckCode::InvalidFormat;
            res.triggeredTag = MathMisconceptionTag::M_MATH_PYTH_HYPOT_ASSUME;
            res.counterExampleId = "pyth_two_hypotenuse_cases";
            res.detail = "提交的第三边数值不满足勾股定理关系，请核对两直角边平方和与斜边平方。";
            return res;
        }
    }

    std::uint8_t missing = 0u;
    for (double vs : validSides) {
        if (!ContainsApprox(cleaned, vs, 1e-3)) {
            missing += 1u;
        }
    }
    if (missing > 0u) {
        res.valid = false;
        res.code = GeometryCheckCode::MissingValidCase;
        res.missingCases = missing;
        res.triggeredTag = MathMisconceptionTag::M_MATH_PYTH_HYPOT_ASSUME;
        res.counterExampleId = "pyth_two_hypotenuse_cases";
        res.detail = "尚缺 " + std::to_string(missing) + " 种情况！题目未指明较长边是否为斜边，需分“两直角边”与“已知较长边作斜边”两类讨论。";
        return res;
    }

    res.valid = true;
    res.code = GeometryCheckCode::Valid;
    res.detail = "未定斜边双构型已全部覆盖并通过勾股定理核验！";
    return res;
}

} // namespace enjoyclass::math
