#pragma once

#include <cstdint>
#include <string>
#include <string_view>

#include "enjoyclass/math/CoordTransformEngine.hpp"
#include "enjoyclass/math/FractionEqEngine.hpp"
#include "enjoyclass/math/Grade9CapstoneEngine.hpp"
#include "enjoyclass/math/InverseFuncEngine.hpp"
#include "enjoyclass/math/LinearFunctionEngine.hpp"
#include "enjoyclass/math/MathMisconceptionEngine.hpp"
#include "enjoyclass/math/MathTutorGuardrail.hpp"
#include "enjoyclass/math/ParallelogramEngine.hpp"
#include "enjoyclass/math/PythagorasFoldEngine.hpp"
#include "enjoyclass/math/RadicalEngine.hpp"
#include "enjoyclass/math/RealNumberEngine.hpp"
#include "enjoyclass/math/StatsProbEngine.hpp"
#include "enjoyclass/math/TriangleProofEngine.hpp"

namespace enjoyclass::math {

class MathCoachSessionManager {
public:
    explicit MathCoachSessionManager(std::string studentId = "student_default");

    [[nodiscard]] const std::string& StudentId() const noexcept { return studentId_; }
    [[nodiscard]] std::string_view ActiveCoachId() const noexcept;

    bool SwitchCoach(std::string_view coachId);
    void ResetActiveCoach();

    MathCoachDispatchResult DispatchAction(const MathActionEvent& action);
    [[nodiscard]] MathSnapshot CurrentSnapshot() const;

    [[nodiscard]] MathMisconceptionEngine& Misconceptions() noexcept { return misconceptions_; }
    [[nodiscard]] const MathMisconceptionEngine& Misconceptions() const noexcept { return misconceptions_; }

    // Dual-gate resolution: requires visual check observed + consecutive transfer passes (>= 2).
    bool TryResolveTag(
        std::string_view tagCode,
        bool transferPassed,
        std::uint64_t timestampMs,
        std::uint8_t passIncrement = 1u);

    [[nodiscard]] MathInputCheckResult CheckStudentInput(std::string_view utterance) const;
    MathGuardrailReport SanitizeTutorOutput(
        std::string_view activeTagCode,
        std::uint8_t socraticTier,
        MathTutorTurnOutput& output) const;

private:
    IMathCoachEngine* FindEngineForCoach(std::string_view coachId) noexcept;

    std::string studentId_;
    MathMisconceptionEngine misconceptions_;
    MathTutorGuardrail guardrail_;

    TriangleProofEngine triangle_;
    RealNumberEngine realNumber_;
    PythagorasFoldEngine pythagoras_;
    CoordTransformEngine coord_;
    LinearFunctionEngine linearFunc_;
    // G8B (Grade 8 Spring) 5 engines
    StatsProbEngine statsProb_;
    ParallelogramEngine parallelogram_;
    FractionEqEngine fractionEq_;
    InverseFuncEngine inverseFunc_;
    RadicalEngine radical_;
    // G9 Zhongkao Capstone engine (ZK-M01..ZK-M08, unlockStage = 12)
    Grade9CapstoneEngine grade9_;
    IMathCoachEngine* activeEngine_ = nullptr;
};

} // namespace enjoyclass::math
