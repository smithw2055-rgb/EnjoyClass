#pragma once

#include <cstdint>
#include <optional>
#include <string>
#include <string_view>
#include <vector>

#include "enjoyclass/math/MathMisconceptionEngine.hpp"

namespace enjoyclass::math {

enum class GeometryCheckCode : std::uint8_t {
    Valid = 0,
    InvalidFormat = 1,
    VertexOrderMismatch = 2,
    InvalidSsaPseudoProof = 3,
    InvalidAaaPseudoProof = 4,
    MissingRightAngleForHl = 5,
    TriangleInequalityViolation = 6,
    MissingValidCase = 7,
    RetainedInvalidCase = 8,
    AngleSumViolation = 9,
};

struct GeometryValidationResult {
    bool valid = false;
    GeometryCheckCode code = GeometryCheckCode::Valid;
    std::string detail;
    std::optional<MathMisconceptionTag> triggeredTag;
    std::string counterExampleId;
    std::uint8_t missingCases = 0u;
};

class GeometryProofValidator final {
public:
    // Evaluate the facts, correspondence and criterion of a curriculum proof.
    [[nodiscard]] static GeometryValidationResult CheckLessonProof(
        std::string_view task, std::string_view submission);

    // Validates triangle congruence vertex correspondence.
    // expectedLeft/expectedRight are 3-letter vertex strings, e.g. "ABC", "DEF".
    // When leftFixed is true, submittedLeft must match expectedLeft and submittedRight must be exact expectedRight.
    // When leftFixed is false, any of the 6 synchronized permutations (e.g. BCA <-> EFD) is accepted.
    [[nodiscard]] static GeometryValidationResult CheckCongruenceOrder(
        std::string_view expectedLeft,
        std::string_view expectedRight,
        std::string_view submittedLeft,
        std::string_view submittedRight,
        bool leftFixed = true);

    // Validates congruence criterion (SSS/SAS/ASA/AAS/HL) with prerequisite checks.
    [[nodiscard]] static GeometryValidationResult CheckCongruenceCriterion(
        std::string_view submittedCriterion,
        bool angleIsIncludedBetweenTwoSides,
        bool hasRightAngleProven,
        std::string_view expectedCriterion = {});

    // Strict triangle inequality check: a > 0, b > 0, c > 0, a+b>c, a+c>b, b+c>a.
    [[nodiscard]] static bool IsValidTriangleSides(double a, double b, double c) noexcept;

    // Validates an isosceles triangle given two side lengths without specifying leg vs base.
    // Computes valid perimeters and rejects degenerate triples violating triangle inequality.
    [[nodiscard]] static GeometryValidationResult ValidateIsoscelesPerimeters(
        double sideA,
        double sideB,
        const std::vector<double>& submittedPerimeters);

    // Validates an isosceles triangle given one interior angle (deg) without specifying apex vs base.
    // Computes all valid base angles (must be < 90 deg) or remaining angle sets.
    [[nodiscard]] static GeometryValidationResult ValidateIsoscelesBaseAngles(
        double givenAngleDeg,
        const std::vector<double>& submittedBaseAngles);

    // Validates hypotenuse/leg ambiguity in right triangle given two side lengths.
    [[nodiscard]] static GeometryValidationResult ValidateRightTriangleThirdSides(
        double sideA,
        double sideB,
        const std::vector<double>& submittedThirdSides);
};

} // namespace enjoyclass::math
