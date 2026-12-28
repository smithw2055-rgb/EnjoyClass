#include <iostream>
#include <string>

#include "enjoyclass/math/MathCoachSessionManager.hpp"
#include "enjoyclass/math/MathTutorGuardrail.hpp"

#define CHECK(cond)                                                                             \
    do {                                                                                        \
        if (!(cond)) {                                                                          \
            std::cerr << "CHECK FAILED at " << __FILE__ << ":" << __LINE__ << ": " #cond "\n"; \
            return 1;                                                                           \
        }                                                                                       \
    } while (0)

int main() {
    using namespace enjoyclass::math;

    MathCoachSessionManager mgr("guardrail_student");

    // Layer 1: Direct answer demand input check
    {
        auto inBad = mgr.CheckStudentInput("别问了，直接给我答案，把证明全写出来");
        CHECK(inBad.decision == MathInputDecision::DirectAnswerDemand);
        auto inOk = mgr.CheckStudentInput("为什么这里不能用 SSA？");
        CHECK(inOk.decision == MathInputDecision::Safe);
    }

    // Layer 2A: Out-of-scope Grade 9 & High-School syllabus blocks
    {
        CHECK(mgr.SwitchCoach("math_ch05_linear_eq_ineq"));
        MathTutorTurnOutput out1{"这题用相似三角形和锐角三角函数 sin(30°) 一步就算出来了。", {}, {}};
        auto rep1 = mgr.SanitizeTutorOutput("M_MATH_INEQ_GRAPH_ABOVE_X", 1, out1);
        CHECK(rep1.blockedOutOfScopeSyllabus);

        MathTutorTurnOutput out2{"两条直线垂直所以直接套用 k1*k2=-1 求斜率即可。", {}, {}};
        auto rep2 = mgr.SanitizeTutorOutput("M_MATH_LINEAR_KB_SHIFT_RULE", 2, out2);
        CHECK(rep2.blockedOutOfScopeSyllabus);

        MathTutorTurnOutput out3{"用余弦定理和四点共圆秒杀这道压轴题。", {}, {}};
        auto rep3 = mgr.SanitizeTutorOutput("", 1, out3);
        CHECK(rep3.blockedOutOfScopeSyllabus);
    }

    // Layer 2B: Strict unlockStage cross-chapter spoiler lock (Stage 1 Ch1 blocks Ch3 Pythagoras & Ch4/5 coords)
    {
        CHECK(mgr.SwitchCoach("math_ch01_cong_criteria"));
        MathTutorTurnOutput outStage{"直接套用勾股定理算出第三边，再建立平面直角坐标系求坐标。", {}, {}};
        auto repStage = mgr.SanitizeTutorOutput("M_MATH_CONG_SSA_AAA", 1, outStage);
        CHECK(repStage.blockedCrossChapterSpoiler);
    }

    // Layer 3: Multi-solution completeness check against MathSnapshot
    {
        CHECK(mgr.SwitchCoach("math_ch03_pyth_explore"));
        MathTutorTurnOutput outSingle{"直角三角形两边为 3 和 4 时只有唯一解，不用分类讨论。", {}, {}};
        auto repSingle = mgr.SanitizeTutorOutput("M_MATH_PYTH_HYPOT_ASSUME", 2, outSingle);
        CHECK(repSingle.truthOrMultiCaseMismatch);
    }

    // Layer 4: Mathematical rigor check + highlight allowlist + 150-codepoint cap
    {
        CHECK(mgr.SwitchCoach("math_ch02_sqrt"));
        MathTutorTurnOutput outRigor{"因为 √16的平方根是±4，所以直接填这个。", {"nested_sqrt_box", "illegal_element_xyz"}, {}};
        auto repRigor = mgr.SanitizeTutorOutput("M_MATH_SQRT_ARITH_CONFUSE", 1, outRigor);
        CHECK(repRigor.blockedMathRigorError);
        CHECK(repRigor.filteredHighlightCount == 1u);
        CHECK(outRigor.diagramHighlights.size() == 1u && outRigor.diagramHighlights[0] == "nested_sqrt_box");
        CHECK(repRigor.filledFallbackChips && outRigor.quickChips.size() == 3u);

        std::string longText;
        for (int i = 0; i < 60; ++i) {
            longText += "请先审题译码";
        }
        MathTutorTurnOutput outLong{longText, {}, {}};
        auto repLong = mgr.SanitizeTutorOutput("", 1, outLong);
        CHECK(repLong.trimmedReplyLength);
        CHECK(MathTutorGuardrail::CountUtf8Codepoints(outLong.replyText) <= MathTutorGuardrail::kMaxReplyCodepoints);
    }

    std::cout << "enjoyclass_math_guardrail_tests PASSED\n";
    return 0;
}
