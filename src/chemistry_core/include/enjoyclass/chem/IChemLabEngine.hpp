#pragma once

#include <cstdint>
#include <string>
#include <string_view>
#include <vector>

#include "enjoyclass/chem/ChemMisconceptionEngine.hpp"
#include "enjoyclass/chem/ChemistrySnapshot.hpp"

namespace enjoyclass::chem {

struct ChemLabDispatchResult {
    bool accepted = false;
    std::string errorMessage;
    std::vector<ChemMisconceptionTag> newlyTriggeredTags;
};

// Unified zero-RTTI chemistry simulation interface.
class IChemLabEngine {
public:
    virtual ~IChemLabEngine() = default;

    [[nodiscard]] virtual std::string_view ChapterId() const noexcept = 0;
    [[nodiscard]] virtual std::string_view LabId() const noexcept = 0;
    [[nodiscard]] virtual std::uint8_t UnlockStage() const noexcept = 0;

    virtual bool SupportsLab(std::string_view labId) const noexcept = 0;
    virtual bool SelectLab(std::string_view labId) = 0;
    virtual void Reset() = 0;

    virtual ChemLabDispatchResult DispatchAction(
        const ChemActionEvent& action,
        ChemMisconceptionEngine* misconceptions = nullptr) = 0;

    [[nodiscard]] virtual ChemistrySnapshot Snapshot(
        const ChemMisconceptionEngine* misconceptions = nullptr) const = 0;
};

} // namespace enjoyclass::chem
