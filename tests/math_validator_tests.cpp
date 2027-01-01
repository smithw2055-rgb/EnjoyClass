#include <iostream>

#include "enjoyclass/math/AlgebraicEquivChecker.hpp"
#include "enjoyclass/math/GeometryProofValidator.hpp"

#define CHECK(cond)                                                                             \
    do {                                                                                        \
        if (!(cond)) {                                                                          \
            std::cerr << "CHECK FAILED at " << __FILE__ << ":" << __LINE__ << ": " #cond "\n"; \
            return 1;                                                                           \
        }                                                                                       \
    } while (0)

int main() {
    using namespace enjoyclass::math;

    const auto proof = [](const char* task, const char* text) {
        return GeometryProofValidator::CheckLessonProof(task, text).valid;
    };
    CHECK(proof("fold", "AB=AE,AC=AC,@BAC=@EAC;ABC=AEC;SAS"));
    CHECK(!proof("fold", "AB=AE,AC=AC,@BAC=@EAC;ABC=ACE;SAS"));
    CHECK(proof("cut", "AB=AE,AD=AD,@BAD=@EAD;ABD=AED;SAS"));
    CHECK(!proof("cut", "AB=AE,AD=AD,@BAD=@EAD;ABD=ADE;SAS"));
    CHECK(proof("mirror", "AH=XH,HP=HP,@AHP=@XHP;AHP=XHP;SAS"));
    CHECK(!proof("mirror", "AH=XH,HP=HP,@HAP=@HXP;AHP=XHP;SAS"));
    CHECK(proof("midpoint", "HG∥FE;EF=GH;BD+AC"));
    CHECK(!proof("midpoint", "HG∥FE;EH=FG;BD+AC"));
    CHECK(proof("tangent", "∠ODA=∠CAD;OD//AC;OD⊥DE"));
    CHECK(!proof("tangent", "∠ODA=∠CAD;OD//AC;OD//DE"));
    CHECK(proof("included", "AB=DE,AC=DF,∠A=∠D;ABC=DEF;SAS"));
    CHECK(!proof("included", "AB=DE,AC=DF,∠B=∠E;ABC=DEF;SAS"));
    CHECK(proof("median", "∠BDE=∠CDA,DE=DA,BD=CD;△BDE≌△CDA;SAS"));
    CHECK(!proof("median", "DE=DA,BD=CD;ACD=EBD;SAS"));
    CHECK(!proof("median", "DE=DA,BD=CD,BD=CD;ACD=EBD;SAS"));
    CHECK(!proof("median", "∠BDE=∠CDA,DE=DA,BD=CD;ACD=EDB;SAS"));
    CHECK(!proof("median", "∠BDE=∠CDA,DE=DA,BD=CD;ACD=EBD;SSA"));
    CHECK(proof("rotation", "OA=OB,OC=OD,@AOC=@BOD;OAC=OBD;SAS"));
    CHECK(proof("perpendicular", "@ADC=@CEB,@CAD=@BCE,AC=BC;ADC=CEB;AAS"));
    CHECK(proof("altitude", "@ADC=@CDB,@ACD=@CBD;ADC~CDB;AA"));
    CHECK(!proof("altitude", "@ADC=@CDB,@ACD=@CBD;ADC=CDB;AA"));
    CHECK(proof("inversion", "OP/OB=OQ/OP,@POQ=@BOP;OPQ~OBP;SAS"));
    CHECK(proof("order", "△ADE") && !proof("order", "AED"));
    CHECK(proof("right-criterion", "hl") && !proof("right-criterion", "SSA"));
    CHECK(proof("parallel", "DC∥BA") && !proof("parallel", "BC//AD"));
    CHECK(proof("bisect", "互相平分") && !proof("bisect", "垂直"));
    CHECK(proof("iso", "17") && !proof("iso", "13,17"));
    CHECK(proof("right-sides", "sqrt(7),5") && !proof("right-sides", "5,2.64575"));

    // 1. Congruence vertex order: exact match, 6 synchronized permutations, and mismatch rejection
    {
        auto ok = GeometryProofValidator::CheckCongruenceOrder("ABC", "DEF", "ABC", "DEF", true);
        CHECK(ok.valid);

        auto perm = GeometryProofValidator::CheckCongruenceOrder("ABC", "DEF", "BCA", "EFD", false);
        CHECK(perm.valid);

        auto swapPerm = GeometryProofValidator::CheckCongruenceOrder("ABC", "DEF", "FDE", "CAB", false);
        CHECK(swapPerm.valid);

        auto bad = GeometryProofValidator::CheckCongruenceOrder("ABC", "DEF", "ABC", "EDF", true);
        CHECK(!bad.valid);
        CHECK(bad.code == GeometryCheckCode::VertexOrderMismatch);
        CHECK(bad.triggeredTag == MathMisconceptionTag::M_MATH_CONG_VERTEX_ORDER);
    }

    // 2. Congruence criteria: SSA/AAA blocked, HL without right angle blocked, SAS/HL valid
    {
        auto ssa = GeometryProofValidator::CheckCongruenceCriterion("SSA", false, false);
        CHECK(!ssa.valid && ssa.code == GeometryCheckCode::InvalidSsaPseudoProof);
        CHECK(ssa.triggeredTag == MathMisconceptionTag::M_MATH_CONG_SSA_AAA);

        auto nonIncSas = GeometryProofValidator::CheckCongruenceCriterion("SAS", false, false);
        CHECK(!nonIncSas.valid && nonIncSas.code == GeometryCheckCode::InvalidSsaPseudoProof);

        auto hlNoRight = GeometryProofValidator::CheckCongruenceCriterion("HL", false, false);
        CHECK(!hlNoRight.valid && hlNoRight.code == GeometryCheckCode::MissingRightAngleForHl);
        CHECK(hlNoRight.triggeredTag == MathMisconceptionTag::M_MATH_CONG_HL_NON_RIGHT);

        auto hlOk = GeometryProofValidator::CheckCongruenceCriterion("HL", false, true);
        CHECK(hlOk.valid);
    }

    // 3. Isosceles side & angle classification with degenerate filtering
    {
        // Sides 3, 7 -> 13 is invalid (3+3<7), only 17 is valid
        auto retainedBad = GeometryProofValidator::ValidateIsoscelesPerimeters(3.0, 7.0, {13.0, 17.0});
        CHECK(!retainedBad.valid && retainedBad.code == GeometryCheckCode::RetainedInvalidCase);

        auto good37 = GeometryProofValidator::ValidateIsoscelesPerimeters(3.0, 7.0, {17.0});
        CHECK(good37.valid);

        // Sides 4, 7 -> both 15 and 18 are valid; submitting only 18 misses 1 case
        auto miss47 = GeometryProofValidator::ValidateIsoscelesPerimeters(4.0, 7.0, {18.0});
        CHECK(!miss47.valid && miss47.code == GeometryCheckCode::MissingValidCase && miss47.missingCases == 1u);

        auto good47 = GeometryProofValidator::ValidateIsoscelesPerimeters(4.0, 7.0, {15.0, 18.0});
        CHECK(good47.valid);

        // Angle 100 deg -> cannot be base angle; base angle is uniquely 40 deg
        auto badObtuseBase = GeometryProofValidator::ValidateIsoscelesBaseAngles(100.0, {40.0, 100.0});
        CHECK(!badObtuseBase.valid && badObtuseBase.code == GeometryCheckCode::RetainedInvalidCase);
        auto okObtuse = GeometryProofValidator::ValidateIsoscelesBaseAngles(100.0, {40.0});
        CHECK(okObtuse.valid);

        // Angle 70 deg -> base angle can be 55 or 70
        auto miss70 = GeometryProofValidator::ValidateIsoscelesBaseAngles(70.0, {55.0});
        CHECK(!miss70.valid && miss70.missingCases == 1u);
        auto ok70 = GeometryProofValidator::ValidateIsoscelesBaseAngles(70.0, {55.0, 70.0});
        CHECK(ok70.valid);
    }

    // 4. Algebraic exact value, simplified radical check, multi-solution set, linear formula & inequality
    {
        auto v1 = AlgebraicEquivChecker::ParseExactValue("sqrt(7)");
        auto v2 = AlgebraicEquivChecker::ParseExactValue("√7");
        CHECK(v1 && v2 && *v1 == *v2);

        auto unsimp = AlgebraicEquivChecker::ParseExactValue("√12");
        auto simp = AlgebraicEquivChecker::ParseExactValue("2√3");
        CHECK(unsimp && simp && *unsimp == *simp && unsimp->hadUnsimplifiedRadical);

        // Reject decimal approximation 2.65 for sqrt(7)
        auto approxFail = AlgebraicEquivChecker::CompareSolutionSet("5, 2.65", {"5", "sqrt(7)"});
        CHECK(!approxFail.allMatched);

        // Unordered multi-solution set with ± expansion
        auto pmOk = AlgebraicEquivChecker::CompareSolutionSet("±2", {"2", "-2"});
        CHECK(pmOk.allMatched);
        auto pythOk = AlgebraicEquivChecker::CompareSolutionSet("√7 或 5", {"5", "sqrt(7)"});
        CHECK(pythOk.allMatched);

        // Reject unsimplified sqrt(8) when requireSimplifiedRadicals=true
        auto unsimpCheck = AlgebraicEquivChecker::CompareSolutionSet("±√8", {"2sqrt(2)", "-2sqrt(2)"}, true);
        CHECK(!unsimpCheck.allMatched && unsimpCheck.hasUnsimplifiedRadical);

        // Linear formula equivalence (shifted vs slope-intercept)
        bool notSimp = false;
        CHECK(AlgebraicEquivChecker::AreLinearFormulasEquivalent("y = -2(x-2) + 3 - 1", Rational(-2, 1), Rational(6, 1), false, &notSimp));
        CHECK(notSimp);
        CHECK(!AlgebraicEquivChecker::AreLinearFormulasEquivalent("y = -2(x-2) + 3 - 1", Rational(-2, 1), Rational(6, 1), true, &notSimp));
        CHECK(AlgebraicEquivChecker::AreLinearFormulasEquivalent("y = 6 - 2x", Rational(-2, 1), Rational(6, 1), true));

        // Inequality checks: wrong variable y, reversed direction, missing hole
        auto wrongY = AlgebraicEquivChecker::CompareInequality("y > 2", "x < -1");
        CHECK(!wrongY.matched && wrongY.wrongVariableY);
        auto revDir = AlgebraicEquivChecker::CompareInequality("x > -1", "x < -1");
        CHECK(!revDir.matched && revDir.reversedDirection);
        auto missHole = AlgebraicEquivChecker::CompareInequality("x >= -2", "x >= -2 且 x != 1");
        CHECK(!missHole.matched && missHole.missingHoleExclusion);
        auto okDom = AlgebraicEquivChecker::CompareInequality("x ≥ -2 且 x ≠ 1", "x >= -2 且 x != 1");
        CHECK(okDom.matched);
        // Chained reversed & reordered compound inequalities
        CHECK(AlgebraicEquivChecker::CompareInequality("52.45 > m >= 52.35", "52.35 <= m < 52.45").matched);
        CHECK(AlgebraicEquivChecker::CompareInequality("x != 1 且 x >= -2", "-2 <= x 且 x != 1").matched);
        CHECK(AlgebraicEquivChecker::CompareInequality("-2 > x 或 0 < x < 3", "x < -2 或 0 < x < 3").matched);
    }

    std::cout << "enjoyclass_math_validator_tests PASSED\n";
    return 0;
}
