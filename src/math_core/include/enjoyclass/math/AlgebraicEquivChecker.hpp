#pragma once

#include <cstdint>
#include <optional>
#include <string>
#include <string_view>
#include <vector>

namespace enjoyclass::math {

struct Rational {
    std::int64_t num = 0;
    std::int64_t den = 1; // Always > 0, gcd(|num|, den) == 1

    constexpr Rational() noexcept = default;
    Rational(std::int64_t n, std::int64_t d = 1) noexcept;

    [[nodiscard]] double ToDouble() const noexcept { return static_cast<double>(num) / static_cast<double>(den); }
    [[nodiscard]] bool IsZero() const noexcept { return num == 0; }
    [[nodiscard]] bool operator==(const Rational& rhs) const noexcept { return num == rhs.num && den == rhs.den; }
    [[nodiscard]] bool operator!=(const Rational& rhs) const noexcept { return !(*this == rhs); }
    [[nodiscard]] bool operator<(const Rational& rhs) const noexcept { return num * rhs.den < rhs.num * den; }
    [[nodiscard]] Rational operator+(const Rational& rhs) const noexcept;
    [[nodiscard]] Rational operator-(const Rational& rhs) const noexcept;
    [[nodiscard]] Rational operator*(const Rational& rhs) const noexcept;
    [[nodiscard]] Rational operator/(const Rational& rhs) const noexcept;
};

// Canonical exact value of form: rationalPart + radicalCoeff * sqrt(radicand)
// where radicand >= 1 is square-free (radicand == 1 implies pure rational, radicalCoeff == 0).
struct ExactValue {
    Rational rationalPart{};
    Rational radicalCoeff{};
    std::int64_t radicand = 1;
    bool hadUnsimplifiedRadical = false;

    [[nodiscard]] double ToDouble() const noexcept;
    [[nodiscard]] bool operator==(const ExactValue& rhs) const noexcept;
    [[nodiscard]] bool operator!=(const ExactValue& rhs) const noexcept { return !(*this == rhs); }
};

struct LinearFormula {
    Rational k{};
    Rational b{};
    bool isSimplifiedSlopeIntercept = true;
};

struct SolutionSetCheckResult {
    bool allMatched = false;
    std::uint8_t missingCount = 0u;
    std::uint8_t extraCount = 0u;
    bool hasUnsimplifiedRadical = false;
    bool parseError = false;
    std::string detail;
};

struct InequalityCheckResult {
    bool matched = false;
    bool wrongVariableY = false;
    bool reversedDirection = false;
    bool boundaryInclusivityMismatch = false;
    bool missingHoleExclusion = false;
    std::string detail;
};

class AlgebraicEquivChecker final {
public:
    // Parses an exact single expression such as "5", "-3/4", "1.5", "sqrt(7)", "2√3", "1+√5", "√13-3".
    [[nodiscard]] static std::optional<ExactValue> ParseExactValue(std::string_view expr);

    // Parses one or more exact values separated by ',', ';', "或", and expands "±v" / "+-v" into {+v, -v}.
    [[nodiscard]] static std::vector<ExactValue> ParseSolutionList(
        std::string_view text,
        bool* hadUnsimplifiedOut = nullptr,
        bool* parseErrorOut = nullptr);

    // Compares an unordered multi-solution submission against expected canonical strings.
    [[nodiscard]] static SolutionSetCheckResult CompareSolutionSet(
        std::string_view submittedText,
        const std::vector<std::string_view>& expectedExpressions,
        bool requireSimplifiedRadicals = true);

    // Parses a linear function formula in x & y, supporting slope-intercept and shifted forms:
    // e.g. "y=2x-5", "y=-5+2x", "y=2(x-3)+1", "y=-3/4x+3".
    [[nodiscard]] static std::optional<LinearFormula> ParseLinearFormula(std::string_view expr);

    // Checks exact equivalence of two linear function formulas.
    [[nodiscard]] static bool AreLinearFormulasEquivalent(
        std::string_view submittedExpr,
        const Rational& expectedK,
        const Rational& expectedB,
        bool requireSimplified = false,
        bool* notSimplifiedOut = nullptr);

    // Compares normalized inequality / domain expressions:
    // e.g. "x < -1", "x >= -2 且 x != 1", "2 < AD < 7", "52.35 <= m < 52.45".
    [[nodiscard]] static InequalityCheckResult CompareInequality(
        std::string_view submittedExpr,
        std::string_view expectedExpr);
};

} // namespace enjoyclass::math
