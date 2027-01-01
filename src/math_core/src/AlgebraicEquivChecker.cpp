#include "enjoyclass/math/AlgebraicEquivChecker.hpp"

#include <algorithm>
#include <algorithm>
#include <cctype>
#include <cmath>
#include <cstdlib>
#include <numeric>

namespace enjoyclass::math {

namespace {

std::int64_t Abs64(std::int64_t v) noexcept {
    return v < 0 ? -v : v;
}

std::int64_t Gcd64(std::int64_t a, std::int64_t b) noexcept {
    a = Abs64(a);
    b = Abs64(b);
    while (b != 0) {
        const std::int64_t t = a % b;
        a = b;
        b = t;
    }
    return a == 0 ? 1 : a;
}

std::string ReplaceAll(std::string s, std::string_view from, std::string_view to) {
    if (from.empty()) return s;
    std::size_t pos = 0;
    while ((pos = s.find(from, pos)) != std::string::npos) {
        s.replace(pos, from.size(), to);
        pos += to.size();
    }
    return s;
}

std::string StripSpaces(std::string_view s) {
    std::string out;
    out.reserve(s.size());
    for (unsigned char c : s) {
        if (!std::isspace(c)) {
            out.push_back(static_cast<char>(c));
        }
    }
    return out;
}

std::string NormalizeMathUnicode(std::string_view input) {
    std::string s(input);
    s = ReplaceAll(s, "（", "(");
    s = ReplaceAll(s, "）", ")");
    s = ReplaceAll(s, "＋", "+");
    s = ReplaceAll(s, "－", "-");
    s = ReplaceAll(s, "−", "-");
    s = ReplaceAll(s, "—", "-");
    s = ReplaceAll(s, "×", "*");
    s = ReplaceAll(s, "·", "*");
    s = ReplaceAll(s, "÷", "/");
    s = ReplaceAll(s, "＝", "=");
    s = ReplaceAll(s, "√", "sqrt");
    s = ReplaceAll(s, "≥", ">=");
    s = ReplaceAll(s, "≤", "<=");
    s = ReplaceAll(s, "≠", "!=");
    s = ReplaceAll(s, "＜", "<");
    s = ReplaceAll(s, "＞", ">");
    s = ReplaceAll(s, "，", ",");
    s = ReplaceAll(s, "；", ";");
    s = ReplaceAll(s, "、", ",");
    s = ReplaceAll(s, "±", "+-");
    return s;
}

// Factors n = squareFactor^2 * squareFree
void FactorSquareFree(std::int64_t n, std::int64_t& squareFactor, std::int64_t& squareFree) noexcept {
    squareFactor = 1;
    squareFree = n;
    if (n <= 0) {
        squareFree = 0;
        return;
    }
    for (std::int64_t p = 2; p * p <= squareFree; ++p) {
        while (squareFree % (p * p) == 0) {
            squareFree /= (p * p);
            squareFactor *= p;
        }
    }
}

// Parses non-negative integer or decimal or fraction "a", "a.b", "a/b" starting at pos.
std::optional<Rational> ParseUnsignedRational(const std::string& s, std::size_t& pos) {
    if (pos >= s.size() || !std::isdigit(static_cast<unsigned char>(s[pos]))) {
        return std::nullopt;
    }
    std::size_t start = pos;
    while (pos < s.size() && std::isdigit(static_cast<unsigned char>(s[pos]))) {
        ++pos;
    }
    std::int64_t whole = std::stoll(s.substr(start, pos - start));
    Rational val(whole, 1);

    if (pos < s.size() && s[pos] == '.') {
        ++pos;
        std::size_t fStart = pos;
        while (pos < s.size() && std::isdigit(static_cast<unsigned char>(s[pos]))) {
            ++pos;
        }
        if (pos == fStart) return std::nullopt;
        std::int64_t frac = std::stoll(s.substr(fStart, pos - fStart));
        std::int64_t scale = 1;
        for (std::size_t k = 0; k < (pos - fStart); ++k) {
            scale *= 10;
        }
        val = Rational(whole * scale + frac, scale);
    }

    if (pos < s.size() && s[pos] == '/') {
        const std::size_t slashPos = pos;
        ++pos;
        std::size_t dStart = pos;
        while (pos < s.size() && std::isdigit(static_cast<unsigned char>(s[pos]))) {
            ++pos;
        }
        if (pos == dStart) {
            pos = slashPos;
            return val;
        }
        std::int64_t denom = std::stoll(s.substr(dStart, pos - dStart));
        if (denom == 0) return std::nullopt;
        val = val / Rational(denom, 1);
    }
    return val;
}

// Parses a signed rational or sqrt term: e.g. "+2sqrt(3)", "-sqrt7", "3/2", "sqrt(12)/2"
struct ParsedTerm {
    bool isRadical = false;
    Rational coeff{0, 1};
    std::int64_t radicand = 1;
    bool unsimplified = false;
};

std::optional<ParsedTerm> ParseSingleTerm(const std::string& s, std::size_t& pos) {
    if (pos >= s.size()) return std::nullopt;
    int sign = 1;
    while (pos < s.size() && (s[pos] == '+' || s[pos] == '-')) {
        if (s[pos] == '-') sign = -sign;
        ++pos;
    }
    if (pos >= s.size()) return std::nullopt;

    Rational lead(sign, 1);
    bool hasLeadNum = false;
    if (std::isdigit(static_cast<unsigned char>(s[pos]))) {
        auto r = ParseUnsignedRational(s, pos);
        if (!r) return std::nullopt;
        lead = lead * (*r);
        hasLeadNum = true;
    }

    if (pos < s.size() && s[pos] == '*') {
        ++pos;
    }

    if (pos + 4 <= s.size() && s.compare(pos, 4, "sqrt") == 0) {
        pos += 4;
        bool parens = false;
        if (pos < s.size() && s[pos] == '(') {
            parens = true;
            ++pos;
        }
        std::size_t radStart = pos;
        while (pos < s.size() && std::isdigit(static_cast<unsigned char>(s[pos]))) {
            ++pos;
        }
        if (pos == radStart) return std::nullopt;
        std::int64_t rawRad = std::stoll(s.substr(radStart, pos - radStart));
        if (rawRad < 0) return std::nullopt;
        if (parens) {
            if (pos >= s.size() || s[pos] != ')') return std::nullopt;
            ++pos;
        }

        // Optional trailing "/denom"
        if (pos < s.size() && s[pos] == '/') {
            ++pos;
            auto den = ParseUnsignedRational(s, pos);
            if (!den || den->IsZero()) return std::nullopt;
            lead = lead / (*den);
        }

        std::int64_t sqFactor = 1;
        std::int64_t sqFree = 1;
        FactorSquareFree(rawRad, sqFactor, sqFree);
        ParsedTerm t{};
        t.unsimplified = (sqFactor > 1 || rawRad == 0 || rawRad == 1);
        if (sqFree == 0) {
            t.isRadical = false;
            t.coeff = Rational(0, 1);
            t.radicand = 1;
        } else if (sqFree == 1) {
            t.isRadical = false;
            t.coeff = lead * Rational(sqFactor, 1);
            t.radicand = 1;
        } else {
            t.isRadical = true;
            t.coeff = lead * Rational(sqFactor, 1);
            t.radicand = sqFree;
        }
        return t;
    }

    if (!hasLeadNum) return std::nullopt;
    ParsedTerm t{};
    t.isRadical = false;
    t.coeff = lead;
    t.radicand = 1;
    return t;
}

std::string NormalizeInequalityClause(std::string_view raw) {
    std::string s = StripSpaces(NormalizeMathUnicode(raw));
    // Collapse double spaces and lowercase variable names (except keeping semantics)
    return s;
}

} // namespace

Rational::Rational(std::int64_t n, std::int64_t d) noexcept {
    if (d == 0) {
        num = 0;
        den = 1;
        return;
    }
    if (d < 0) {
        n = -n;
        d = -d;
    }
    const std::int64_t g = Gcd64(n, d);
    num = n / g;
    den = d / g;
}

Rational Rational::operator+(const Rational& rhs) const noexcept {
    return Rational(num * rhs.den + rhs.num * den, den * rhs.den);
}

Rational Rational::operator-(const Rational& rhs) const noexcept {
    return Rational(num * rhs.den - rhs.num * den, den * rhs.den);
}

Rational Rational::operator*(const Rational& rhs) const noexcept {
    return Rational(num * rhs.num, den * rhs.den);
}

Rational Rational::operator/(const Rational& rhs) const noexcept {
    if (rhs.num == 0) return Rational(0, 1);
    return Rational(num * rhs.den, den * rhs.num);
}

double ExactValue::ToDouble() const noexcept {
    return rationalPart.ToDouble() + radicalCoeff.ToDouble() * std::sqrt(static_cast<double>(radicand));
}

bool ExactValue::operator==(const ExactValue& rhs) const noexcept {
    const bool lhsPure = radicalCoeff.IsZero() || radicand <= 1;
    const bool rhsPure = rhs.radicalCoeff.IsZero() || rhs.radicand <= 1;
    if (lhsPure && rhsPure) {
        return rationalPart == rhs.rationalPart;
    }
    if (lhsPure != rhsPure) {
        return false;
    }
    return rationalPart == rhs.rationalPart &&
           radicalCoeff == rhs.radicalCoeff &&
           radicand == rhs.radicand;
}

std::optional<ExactValue> AlgebraicEquivChecker::ParseExactValue(std::string_view expr) {
    std::string s = StripSpaces(NormalizeMathUnicode(expr));
    if (s.empty()) return std::nullopt;
    // Strip optional outer parentheses
    if (s.size() >= 2u && s.front() == '(' && s.back() == ')') {
        s = s.substr(1, s.size() - 2);
    }

    ExactValue acc{};
    std::size_t pos = 0;
    int termCount = 0;
    while (pos < s.size()) {
        auto term = ParseSingleTerm(s, pos);
        if (!term) return std::nullopt;
        ++termCount;
        if (term->unsimplified) {
            acc.hadUnsimplifiedRadical = true;
        }
        if (!term->isRadical) {
            acc.rationalPart = acc.rationalPart + term->coeff;
        } else {
            if (acc.radicalCoeff.IsZero()) {
                acc.radicalCoeff = term->coeff;
                acc.radicand = term->radicand;
            } else if (acc.radicand == term->radicand) {
                acc.radicalCoeff = acc.radicalCoeff + term->coeff;
                if (acc.radicalCoeff.IsZero()) {
                    acc.radicand = 1;
                }
            } else {
                // Multi-radicand sums not supported in single QuadraticSurd
                return std::nullopt;
            }
        }
    }
    if (termCount == 0) return std::nullopt;
    if (acc.radicalCoeff.IsZero()) {
        acc.radicand = 1;
    }
    return acc;
}

std::vector<ExactValue> AlgebraicEquivChecker::ParseSolutionList(
    std::string_view text,
    bool* hadUnsimplifiedOut,
    bool* parseErrorOut) {
    std::vector<ExactValue> results;
    if (hadUnsimplifiedOut) *hadUnsimplifiedOut = false;
    if (parseErrorOut) *parseErrorOut = false;

    std::string norm = NormalizeMathUnicode(text);
    norm = ReplaceAll(norm, "或者", ",");
    norm = ReplaceAll(norm, "或", ",");
    norm = ReplaceAll(norm, "和", ",");
    norm = ReplaceAll(norm, ";", ",");

    // Split by ','
    std::vector<std::string> tokens;
    std::size_t start = 0;
    while (start <= norm.size()) {
        std::size_t comma = norm.find(',', start);
        std::string piece = (comma == std::string::npos)
            ? norm.substr(start)
            : norm.substr(start, comma - start);
        piece = StripSpaces(piece);
        if (!piece.empty()) {
            // Strip optional "x=" or "m=" prefix
            const std::size_t eq = piece.find('=');
            if (eq != std::string::npos && eq + 1 < piece.size()) {
                piece = piece.substr(eq + 1);
            }
            tokens.push_back(piece);
        }
        if (comma == std::string::npos) break;
        start = comma + 1;
    }

    if (tokens.empty()) {
        if (parseErrorOut) *parseErrorOut = true;
        return results;
    }

    auto appendUnique = [&](const ExactValue& v) {
        if (v.hadUnsimplifiedRadical && hadUnsimplifiedOut) {
            *hadUnsimplifiedOut = true;
        }
        for (const auto& existing : results) {
            if (existing == v) return;
        }
        results.push_back(v);
    };

    for (const auto& tok : tokens) {
        const std::size_t pmPos = tok.find("+-");
        if (pmPos != std::string::npos) {
            std::string plusExpr = tok.substr(0, pmPos) + "+" + tok.substr(pmPos + 2);
            std::string minusExpr = tok.substr(0, pmPos) + "-" + tok.substr(pmPos + 2);
            auto v1 = ParseExactValue(plusExpr);
            auto v2 = ParseExactValue(minusExpr);
            if (!v1 || !v2) {
                if (parseErrorOut) *parseErrorOut = true;
                continue;
            }
            appendUnique(*v1);
            appendUnique(*v2);
        } else {
            auto v = ParseExactValue(tok);
            if (!v) {
                if (parseErrorOut) *parseErrorOut = true;
                continue;
            }
            appendUnique(*v);
        }
    }
    return results;
}

SolutionSetCheckResult AlgebraicEquivChecker::CompareSolutionSet(
    std::string_view submittedText,
    const std::vector<std::string_view>& expectedExpressions,
    bool requireSimplifiedRadicals) {
    SolutionSetCheckResult res{};
    bool hadUnsimp = false;
    bool parseErr = false;
    const auto submitted = ParseSolutionList(submittedText, &hadUnsimp, &parseErr);

    std::vector<ExactValue> expected;
    for (auto e : expectedExpressions) {
        auto parsed = ParseExactValue(e);
        if (parsed) expected.push_back(*parsed);
    }

    res.hasUnsimplifiedRadical = hadUnsimp;
    res.parseError = parseErr;

    if (parseErr && submitted.empty()) {
        res.allMatched = false;
        res.missingCount = static_cast<std::uint8_t>(expected.size());
        res.detail = "未能解析你的数值表达式，请使用规范数字、分数或最简根式（如 5, √7 或 ±2）。";
        return res;
    }

    std::uint8_t extra = 0u;
    for (const auto& s : submitted) {
        bool found = false;
        for (const auto& e : expected) {
            if (s == e) {
                found = true;
                break;
            }
        }
        if (!found) extra += 1u;
    }

    std::uint8_t missing = 0u;
    for (const auto& e : expected) {
        bool found = false;
        for (const auto& s : submitted) {
            if (s == e) {
                found = true;
                break;
            }
        }
        if (!found) missing += 1u;
    }

    res.missingCount = missing;
    res.extraCount = extra;

    if (extra > 0u) {
        res.allMatched = false;
        res.detail = "包含 " + std::to_string(extra) + " 个不合法或错误解（请检查近似小数是否代替了精确根式，或存在废解）。";
        return res;
    }
    if (missing > 0u) {
        res.allMatched = false;
        res.detail = "尚缺 " + std::to_string(missing) + " 个合法解，请完整考虑所有符号或分类情况！";
        return res;
    }
    if (requireSimplifiedRadicals && hadUnsimp) {
        res.allMatched = false;
        res.detail = "数值等价，但二次根式尚未化为最简形式（如 √12 须化简为 2√3）。";
        return res;
    }

    res.allMatched = true;
    res.detail = "全部精确解核验通过！";
    return res;
}

std::optional<LinearFormula> AlgebraicEquivChecker::ParseLinearFormula(std::string_view expr) {
    std::string s = StripSpaces(NormalizeMathUnicode(expr));
    if (s.empty()) return std::nullopt;

    // Strip optional "y=" or "y1=" prefix
    const std::size_t eq = s.find('=');
    if (eq != std::string::npos) {
        const std::string lhs = s.substr(0, eq);
        if (lhs.empty() || (lhs[0] != 'y' && lhs[0] != 'Y' && lhs[0] != 'T' && lhs[0] != 'L')) {
            return std::nullopt;
        }
        s = s.substr(eq + 1);
    }
    if (s.empty()) return std::nullopt;

    LinearFormula out{};
    out.k = Rational(0, 1);
    out.b = Rational(0, 1);
    out.isSimplifiedSlopeIntercept = true;

    std::size_t pos = 0;
    int xTermCount = 0;
    int constTermCount = 0;

    while (pos < s.size()) {
        int sign = 1;
        while (pos < s.size() && (s[pos] == '+' || s[pos] == '-')) {
            if (s[pos] == '-') sign = -sign;
            ++pos;
        }
        if (pos >= s.size()) return std::nullopt;

        Rational coeff(sign, 1);
        bool hasNum = false;
        if (std::isdigit(static_cast<unsigned char>(s[pos]))) {
            auto r = ParseUnsignedRational(s, pos);
            if (!r) return std::nullopt;
            coeff = coeff * (*r);
            hasNum = true;
        } else if (s[pos] == '(') {
            // Possibly "-(3/4)x" or "(x-2)"
            const std::size_t closeP = s.find(')', pos);
            if (closeP == std::string::npos) return std::nullopt;
            const std::string inside = s.substr(pos + 1, closeP - pos - 1);
            if (inside.find('x') == std::string::npos && inside.find('X') == std::string::npos) {
                std::size_t p2 = 0;
                int s2 = 1;
                if (!inside.empty() && inside[0] == '-') { s2 = -1; p2 = 1; }
                auto r = ParseUnsignedRational(inside, p2);
                if (!r || p2 != inside.size()) return std::nullopt;
                coeff = coeff * Rational(s2, 1) * (*r);
                hasNum = true;
                pos = closeP + 1;
            }
        }

        if (pos < s.size() && s[pos] == '*') {
            ++pos;
        }

        if (pos < s.size() && s[pos] == '(') {
            // Shifted form e.g. k(x - h) or k(x + h)
            out.isSimplifiedSlopeIntercept = false;
            const std::size_t closeP = s.find(')', pos);
            if (closeP == std::string::npos) return std::nullopt;
            const std::string inside = s.substr(pos + 1, closeP - pos - 1);
            auto inner = ParseLinearFormula(inside);
            if (!inner) return std::nullopt;
            out.k = out.k + coeff * inner->k;
            out.b = out.b + coeff * inner->b;
            pos = closeP + 1;
            ++xTermCount;
            continue;
        }

        if (pos < s.size() && (s[pos] == 'x' || s[pos] == 'X' || s[pos] == 't' || s[pos] == 'F')) {
            ++pos;
            out.k = out.k + coeff;
            ++xTermCount;
            continue;
        }

        if (!hasNum) return std::nullopt;
        out.b = out.b + coeff;
        ++constTermCount;
    }

    if (xTermCount > 1 || constTermCount > 1) {
        out.isSimplifiedSlopeIntercept = false;
    }
    return out;
}

bool AlgebraicEquivChecker::AreLinearFormulasEquivalent(
    std::string_view submittedExpr,
    const Rational& expectedK,
    const Rational& expectedB,
    bool requireSimplified,
    bool* notSimplifiedOut) {
    if (notSimplifiedOut) *notSimplifiedOut = false;
    auto parsed = ParseLinearFormula(submittedExpr);
    if (!parsed) return false;
    if (parsed->k != expectedK || parsed->b != expectedB) {
        return false;
    }
    if (!parsed->isSimplifiedSlopeIntercept) {
        if (notSimplifiedOut) *notSimplifiedOut = true;
        if (requireSimplified) return false;
    }
    return true;
}

InequalityCheckResult AlgebraicEquivChecker::CompareInequality(
    std::string_view submittedExpr,
    std::string_view expectedExpr) {
    InequalityCheckResult res{};
    std::string sub = NormalizeInequalityClause(submittedExpr);
    std::string exp = NormalizeInequalityClause(expectedExpr);

    sub = ReplaceAll(sub, "并且", "且");
    sub = ReplaceAll(sub, "and", "且");
    sub = ReplaceAll(sub, ",", "且");
    exp = ReplaceAll(exp, "并且", "且");
    exp = ReplaceAll(exp, "and", "且");
    exp = ReplaceAll(exp, ",", "且");

    // Check if expected is in terms of x but student wrote y
    if (exp.find('x') != std::string::npos && exp.find('y') == std::string::npos &&
        sub.find('y') != std::string::npos && sub.find('x') == std::string::npos) {
        res.matched = false;
        res.wrongVariableY = true;
        res.detail = "不等式解集应表示自变量 x 的取值范围，而不是纵坐标 y 的范围！";
        return res;
    }

    // Check compound hole exclusion (e.g. "x>=-2且x!=1")
    if (exp.find("!=") != std::string::npos && sub.find("!=") == std::string::npos) {
        res.matched = false;
        res.missingHoleExclusion = true;
        res.detail = "自变量取值范围遗漏了分母不为 0 的挖空条件（!=）！";
        return res;
    }

    // Canonicalize single comparison "a < x" into "x > a" and chained "a <= x < b" -> sorted conjunction
    auto canonicalizeSingle = [](const std::string& clause) -> std::string {
        auto flipOp = [](const std::string& op) -> std::string {
            if (op == "<") return ">";
            if (op == ">") return "<";
            if (op == "<=") return ">=";
            if (op == ">=") return "<=";
            return op;
        };
        // Chained inequality FIRST: val1 op1 var op2 val2 -> two sorted single clauses joined by 且
        auto findOpAt = [](const std::string& s, std::size_t start, std::size_t& outLen) -> std::size_t {
            for (std::size_t i = start; i < s.size(); ++i) {
                if (i + 1 < s.size() && ((s[i] == '<' && s[i + 1] == '=') || (s[i] == '>' && s[i + 1] == '='))) {
                    outLen = 2; return i;
                }
                if (s[i] == '<' || s[i] == '>') { outLen = 1; return i; }
            }
            outLen = 0; return std::string::npos;
        };
        std::size_t l1 = 0, l2 = 0, l3 = 0;
        const std::size_t p1 = findOpAt(clause, 0, l1);
        if (p1 != std::string::npos) {
            const std::size_t p2 = findOpAt(clause, p1 + l1, l2);
            if (p2 != std::string::npos && findOpAt(clause, p2 + l2, l3) == std::string::npos) {
                const std::string v1 = clause.substr(0, p1);
                const std::string op1 = clause.substr(p1, l1);
                const std::string mid = clause.substr(p1 + l1, p2 - (p1 + l1));
                const std::string op2 = clause.substr(p2, l2);
                const std::string v2 = clause.substr(p2 + l2);
                std::string c1 = mid + flipOp(op1) + v1;
                std::string c2 = mid + op2 + v2;
                if (c2 < c1) std::swap(c1, c2);
                return c1 + "且" + c2;
            }
        }
        // Single comparison: "val op var" -> "var flipOp val"
        for (const std::string op : {"<=", ">=", "<", ">", "!="}) {
            const std::size_t idx = clause.find(op);
            if (idx != std::string::npos && clause.find(op, idx + op.size()) == std::string::npos) {
                const std::string lhs = clause.substr(0, idx);
                const std::string rhs = clause.substr(idx + op.size());
                if (!lhs.empty() && (std::isdigit(static_cast<unsigned char>(lhs[0])) || lhs[0] == '-') &&
                    !rhs.empty() && std::isalpha(static_cast<unsigned char>(rhs[0]))) {
                    return rhs + flipOp(op) + lhs;
                }
            }
        }
        return clause;
    };

    auto canonicalizeCompound = [&](const std::string& exprIn) -> std::string {
        // Split on "或" first (OR branches), then "且" (AND clauses), sort canonically
        auto splitBy = [](const std::string& text, const std::string& delim) {
            std::vector<std::string> parts;
            std::size_t start = 0;
            while (start <= text.size()) {
                const std::size_t pos = text.find(delim, start);
                if (pos == std::string::npos) {
                    parts.push_back(text.substr(start));
                    break;
                }
                parts.push_back(text.substr(start, pos - start));
                start = pos + delim.size();
            }
            return parts;
        };
        std::vector<std::string> orParts = splitBy(ReplaceAll(exprIn, "or", "或"), "或");
        for (std::string& br : orParts) {
            std::vector<std::string> andParts = splitBy(br, "且");
            for (std::string& cl : andParts) cl = canonicalizeSingle(cl);
            std::sort(andParts.begin(), andParts.end());
            std::string joined;
            for (std::size_t i = 0; i < andParts.size(); ++i) {
                if (i > 0) joined += "且";
                joined += andParts[i];
            }
            br = joined;
        }
        std::sort(orParts.begin(), orParts.end());
        std::string out;
        for (std::size_t i = 0; i < orParts.size(); ++i) {
            if (i > 0) out += "或";
            out += orParts[i];
        }
        return out;
    };

    const std::string subCanon = canonicalizeCompound(sub);
    const std::string expCanon = canonicalizeCompound(exp);

    if (subCanon == expCanon) {
        res.matched = true;
        res.detail = "不等式/取值范围核验完全正确！";
        return res;
    }

    // Check reversed direction (e.g. x > -1 vs x < -1)
    auto flipDir = [](std::string s) {
        s = ReplaceAll(s, "<=", "__LE__");
        s = ReplaceAll(s, ">=", "<=");
        s = ReplaceAll(s, "__LE__", ">=");
        s = ReplaceAll(s, "<", "__LT__");
        s = ReplaceAll(s, ">", "<");
        s = ReplaceAll(s, "__LT__", ">");
        return s;
    };
    if (flipDir(subCanon) == expCanon) {
        res.matched = false;
        res.reversedDirection = true;
        res.detail = "不等号方向写反了！请核对图像高低或不等式两边同乘负数是否变号。";
        return res;
    }

    // Check strict vs inclusive mismatch (e.g. x > -2 vs x >= -2)
    auto stripEq = [](std::string s) {
        s = ReplaceAll(s, "<=", "<");
        s = ReplaceAll(s, ">=", ">");
        return s;
    };
    if (stripEq(subCanon) == stripEq(expCanon)) {
        res.matched = false;
        res.boundaryInclusivityMismatch = true;
        res.detail = "区间端点的开闭（是否取等号 <= / >=）存在偏差，请检验边界值能否取到！";
        return res;
    }

    res.matched = false;
    res.detail = "取值范围与标准解集不一致，请重新核对临界点与不等号方向。";
    return res;
}

} // namespace enjoyclass::math
