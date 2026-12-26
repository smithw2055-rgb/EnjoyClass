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
// Models log10 scale hierarchy (-15 m nucleus to 26 m cosmos), airflow vs thermal diffusion,
// coexisting intermolecular attraction/repulsion, strict electron/proton conservation,
// electrostatic induction, and gold-leaf electroscope deflection.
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
    void SetWaterTempC(double tempC) noexcept;
    void SetRubPair(std::string_view pair) noexcept;
    void SetRubCount(int count) noexcept;
    void SetRodDistCm(double distCm) noexcept;
    void SetElectroscopeInitCharge(int chargeUnits) noexcept;

    // Diffusion rate multiplier increases monotonically with temperature.
    [[nodiscard]] double EvalDiffusionRateFactor() const noexcept;
    // Coexisting attraction & repulsion curves (both strictly > 0 for r > 0; net = 0 at r/r0 = 1).
    static void EvalMolecularForcePair(double rOverR0, double& outAttraction, double& outRepulsion) noexcept;
    // Gold-leaf electroscope deflection angle (deg): same-sign widens, opposite-sign shrinks/reopens.
    [[nodiscard]] double EvalElectroscopeLeafDeg(bool rodContacted) const noexcept;

    [[nodiscard]] MicroCosmicState BuildState() const;

private:
    void CheckVisualGates(MisconceptionEngine* misconceptions);

    MicroCosmicLabMode labMode_ = MicroCosmicLabMode::MoleculeZoom;
    double logScale_ = -5.0;
    bool airflowOn_ = true;
    double waterTempC_ = 20.0;
    std::string rubPair_ = "glass_silk";
    int rubCount_ = 0;
    double rodDistCm_ = 10.0;
    int electroscopeInitCharge_ = 0;

    bool sawMolecularScale_ = false;
    bool sawAirflowOff_ = false;
    bool sawRubLedger_ = false;
    bool sawNearInduction_ = false;

    PhysicsSnapshot sessionSnapshot_{};
};

} // namespace enjoyclass
