#pragma once

#include <string>
#include <string_view>
#include <vector>

#include "enjoyclass/MisconceptionEngine.hpp"
#include "enjoyclass/PhysicsSnapshot.hpp"

namespace enjoyclass {

struct LabDispatchResult {
    bool accepted = false;
    std::string errorMessage;
    std::vector<MisconceptionTag> newlyTriggeredTags;
};

// Unified deterministic simulation engine contract (zero-RTTI, /GR- safe).
// All chapter engines (Acoustics, Optics, Thermal, Kinematics...) implement this thin boundary
// so UI shells, storage, and AI tutors consume a single authoritative PhysicsSnapshot v2.0.
class ILabEngine {
public:
    virtual ~ILabEngine() = default;

    [[nodiscard]] virtual std::string_view ChapterId() const noexcept = 0;
    [[nodiscard]] virtual std::string_view LabId() const noexcept = 0;

    virtual void Reset() = 0;

    virtual LabDispatchResult DispatchAction(
        const ActionEvent& action,
        MisconceptionEngine* misconceptions = nullptr) = 0;

    [[nodiscard]] virtual PhysicsSnapshot Snapshot(
        const MisconceptionEngine* misconceptions = nullptr) const = 0;
};

} // namespace enjoyclass
