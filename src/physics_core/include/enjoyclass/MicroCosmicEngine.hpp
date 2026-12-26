#pragma once

#include <cstdint>
#include <string>
#include <string_view>

#include "enjoyclass/ILabEngine.hpp"

namespace enjoyclass {

enum class MicroCosmicLabMode : std::uint8_t {
    MoleculeZoom = 0,   // ch10_molecule_zoom (10.1)
    Electrostatic = 1,  // ch10_electrostatic (10.2)
    AtomStructure = 2,  // bench_219          (10.3)
    SolarSystem = 3,    // bench_220          (10.4)
    UniverseScale = 4,  // bench_221          (10.5)
};

// Deterministic Chapter 10 Particles-to-Universe Engine (C++17, zero-dependency, /GR- safe).
// Models log10 scale hierarchy (-10 m molecule to 26 m cosmos), airflow vs Brownian motion,
// strict electron/proton conservation during rubbing, and electrostatic induction polarization.
class MicroCosmicEngine final : public ILabEngine {
public:
    static constexpr int kInitialTotalProtons = 10000;
    static constexpr int kInitialTotalElectrons = 10000;
    static constexpr int kElectronsPerRub = 50;

    explicit MicroCosmicEngine(MicroCosmicLabMode mode = MicroCosmicLabMode::MoleculeZoom);

    [[nodiscard]] std::string_view ChapterId() const noexcept override { return "g8b_ch10"; }
    [[nodiscard]] std::string_view LabId() const noexcept override;
    void Reset() override;
    LabDispatchResult DispatchAction(
        const ActionEvent& action,
        MisconceptionEngine* misconceptions = nullptr) override;
    [[nodiscard]] PhysicsSnapshot Snapshot(
        const MisconceptionEngine* misconceptions = nullptr) const override;

    void SetLabMode(MicroCosmicLabMode mode) noexcept;
    [[nodiscard]] MicroCosmicLabMode LabMode() const noexcept { return labMode_; }

    void SetLogScale(double logScale) noexcept;
    void SetAirflowOn(bool on) noexcept;
    void SetRubPair(std::string_view pair) noexcept;
    void SetRubCount(int count) noexcept;
    void SetRodDistCm(double distCm) noexcept;

    [[nodiscard]] MicroCosmicState BuildState() const;

private:
    void CheckVisualGates(MisconceptionEngine* misconceptions);

    MicroCosmicLabMode labMode_ = MicroCosmicLabMode::MoleculeZoom;
    double logScale_ = -5.0;
    bool airflowOn_ = true;
    std::string rubPair_ = "glass_silk";
    int rubCount_ = 0;
    double rodDistCm_ = 10.0;

    bool sawMolecularScale_ = false;
    bool sawAirflowOff_ = false;
    bool sawRubLedger_ = false;
    bool sawNearInduction_ = false;

    PhysicsSnapshot sessionSnapshot_{};
};

} // namespace enjoyclass
