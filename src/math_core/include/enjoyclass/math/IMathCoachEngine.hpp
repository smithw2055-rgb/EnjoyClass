#pragma once

#include <cstdint>
#include <string>
#include <string_view>
#include <vector>

#include "enjoyclass/math/MathMisconceptionEngine.hpp"
#include "enjoyclass/math/MathSnapshot.hpp"

namespace enjoyclass::math {

struct MathCoachDispatchResult {
    bool accepted = false;
    std::string feedbackMessage;
    std::vector<MathMisconceptionTag> newlyTriggeredTags;
};

// Unified zero-RTTI mathematics problem-coach engine interface.
class IMathCoachEngine {
public:
    virtual ~IMathCoachEngine() = default;

    [[nodiscard]] virtual std::string_view ChapterId() const noexcept = 0;
    [[nodiscard]] virtual std::string_view CoachId() const noexcept = 0;
    [[nodiscard]] virtual std::string_view ConceptId() const noexcept = 0;
    [[nodiscard]] virtual std::uint8_t UnlockStage() const noexcept = 0;
    [[nodiscard]] virtual bool IsHardGate() const noexcept = 0;

    virtual bool SupportsCoach(std::string_view coachId) const noexcept = 0;
    virtual bool SelectCoach(std::string_view coachId) = 0;
    virtual void Reset() = 0;

    virtual MathCoachDispatchResult DispatchAction(
        const MathActionEvent& action,
        MathMisconceptionEngine* misconceptions = nullptr) = 0;

    [[nodiscard]] virtual MathSnapshot Snapshot(
        const MathMisconceptionEngine* misconceptions = nullptr) const = 0;
};

} // namespace enjoyclass::math
