#pragma once

#include <cstdint>
#include <string>
#include <string_view>

#include "enjoyclass/ILabEngine.hpp"

namespace enjoyclass {

enum class DensityLabMode : std::uint8_t {
    BalanceMeasure = 0, // ch06_balance_measure (6.1)
    DensityCut = 1,     // ch06_density_cut     (6.2)
    DensityError = 2,   // ch06_density_error   (6.3)
    Attributes = 3,     // bench_204            (6.4)
};

// Deterministic Chapter 6 Physical Properties Engine (C++17, zero-dependency, /GR- safe).
class DensityEngine final : public ILabEngine {
public:
    static constexpr double kDefaultEarthG = 10.0;
    static constexpr double kMoonG = 1.63;

    explicit DensityEngine(DensityLabMode mode = DensityLabMode::BalanceMeasure);

    [[nodiscard]] std::string_view ChapterId() const noexcept override { return "g8b_ch06"; }
    [[nodiscard]] std::string_view LabId() const noexcept override;
    void Reset() override;
    LabDispatchResult DispatchAction(
        const ActionEvent& action,
        MisconceptionEngine* misconceptions = nullptr) override;
    [[nodiscard]] PhysicsSnapshot Snapshot(
        const MisconceptionEngine* misconceptions = nullptr) const override;

    void SetLabMode(DensityLabMode mode) noexcept;
    [[nodiscard]] DensityLabMode LabMode() const noexcept { return labMode_; }

    void SetMaterial(std::string_view material) noexcept;
    void SetPlanet(std::string_view planet) noexcept;
    void SetStateForm(std::string_view stateForm) noexcept;
    void SetGravityConstant(double g) noexcept;
    void SetCutDenominator(int denom) noexcept;
    void SetRiderG(double riderG) noexcept;
    void SetPanSwapped(bool swapped) noexcept;
    void SetMeasureOrder(std::string_view order) noexcept;
    void SetWaterFilmG(double filmG) noexcept;
    void SetBubbleVolCm3(double bubbleCm3) noexcept;
    void SetLiquidResidueMl(double residueMl) noexcept;
    void SetAttributeKey(std::string_view key) noexcept;

    [[nodiscard]] bool IsPanSwapped() const noexcept { return panSwapped_; }
    [[nodiscard]] double LiquidResidueMl() const noexcept { return liquidResidueMl_; }
    // Left-weight / right-object balance error correction: m_true = m_weights - m_rider.
    [[nodiscard]] static double EvalSwappedPanTrueMassG(double weightsG, double riderG) noexcept;
    // Hollow sphere check: V_hollow = max(0, V_total - m / rho_material).
    [[nodiscard]] static double EvalHollowVolumeCm3(double massG, double totalVolCm3, double materialRhoGCm3) noexcept;

    [[nodiscard]] DensityState BuildState() const;

private:
    void RefreshMaterialDefaults() noexcept;
    void CheckVisualGates(std::string_view controlId, MisconceptionEngine* misconceptions);

    DensityLabMode labMode_ = DensityLabMode::BalanceMeasure;
    std::string material_ = "copper";
    std::string stateForm_ = "solid";
    std::string planet_ = "earth";
    double earthG_ = kDefaultEarthG;
    double baseMassG_ = 178.0;
    double baseDensityGCm3_ = 8.9;
    double riderG_ = 0.0;
    bool panSwapped_ = false;
    int cutDenominator_ = 1;
    std::string measureOrder_ = "standard";
    double waterFilmG_ = 0.0;
    double bubbleVolCm3_ = 0.0;
    double liquidResidueMl_ = 0.0;
    std::string attributeKey_ = "conductivity";

    bool visitedMoon_ = false;
    bool visitedStateOrShape_ = false;
    bool visitedCut_ = false;
    bool visitedDipFirst_ = false;
    bool visitedStandard_ = false;

    PhysicsSnapshot sessionSnapshot_{};
};

} // namespace enjoyclass
