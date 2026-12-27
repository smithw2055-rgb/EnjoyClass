#pragma once

#include <array>
#include <cstdint>
#include <string>
#include <string_view>

#include "enjoyclass/chem/IChemLabEngine.hpp"

namespace enjoyclass::chem {

// Covers Chapter 1 (Intro & Basic Ops, Stage 1) and Chapter 4 (Reactions, Conservation & Equations, Stage 3):
// - chem_bench_101: Chemistry in life showcase
// - chem_ch01_change_prop: Physical vs chemical change + property vs change pairs
// - chem_ch01_lab_ops: Graduated cylinder parallax (read & measure modes) + alcohol lamp safety
// - chem_ch04_burn_cond: Copper sheet white/red P + underwater P + fixed ignition point redline
// - chem_ch04_mass_balance (Hard Gate): Open vs rigid closed vs balloon buoyancy + atom ledger
// - chem_ch04_eq_balancer: Interactive equation balancer + subscript-edit trap + stoichiometry calculator
class ReactionStoichEngine final : public IChemLabEngine {
public:
    ReactionStoichEngine();

    [[nodiscard]] std::string_view ChapterId() const noexcept override;
    [[nodiscard]] std::string_view LabId() const noexcept override { return activeLabId_; }
    [[nodiscard]] std::uint8_t UnlockStage() const noexcept override;

    bool SupportsLab(std::string_view labId) const noexcept override;
    bool SelectLab(std::string_view labId) override;
    void Reset() override;

    ChemLabDispatchResult DispatchAction(
        const ChemActionEvent& action,
        ChemMisconceptionEngine* misconceptions = nullptr) override;

    [[nodiscard]] ChemistrySnapshot Snapshot(
        const ChemMisconceptionEngine* misconceptions = nullptr) const override;

private:
    void RecomputeCh1Showcase();
    void RecomputeChangeProp();
    void RecomputeLabOps();
    void RecomputeBurnCond();
    void RecomputeMassBalance();
    void RecomputeEqBalancer();

    std::string activeLabId_ = "chem_ch01_lab_ops";
    std::uint64_t lastTs_ = 0u;

    // 1.1 & 1.2
    std::string sampleId_ = "water_boil"; // "bulb_glow"|"water_boil"|"iodine_subl"|"candle_burn"|"cu2oh2co3_heat"|"mg_burn"
    bool propChangePaired_ = false;
    int changeObservedMask_ = 0;

    // 1.3 Lab ops (graduated cylinder parallax)
    std::string cylMode_ = "read"; // "read" | "measure"
    double targetMl_ = 50.0;
    double viewAngleDeg_ = 0.0; // [-30, +30], >0 looking down (俯视), <0 looking up (仰视)
    bool lampUnsafeTriggered_ = false;
    bool parallaxChecked_ = false;

    // 4.1 Combustion conditions
    double waterTempC_ = 80.0;
    bool o2FlowUnderwater_ = false;
    bool waterExtinguishApplied_ = false;
    double woodTempC_ = 320.0;

    // 4.2 Mass conservation (Hard Gate)
    std::string massScenario_ = "na2co3_hcl"; // "fe_cuso4"|"na2co3_hcl"|"mg_burn"
    std::string vesselMode_ = "open";         // "open"|"closed_rigid"|"closed_balloon"
    double na2co3MassG_ = 10.6;
    double hclSolutionMassG_ = 100.0;
    bool reacted_ = false;
    bool massPredLocked_ = false;
    int massObservedMask_ = 0; // bit0=open, bit1=closed_rigid
    bool microLensActive_ = true;

    // 4.3 Equation balancer & stoichiometry
    std::string eqId_ = "rxn_p_o2"; // "rxn_p_o2"|"rxn_h2o_elec"|"rxn_fe_o2"|"rxn_caco3_hcl"
    std::array<int, 4> userCoeffs_{{1, 1, 1, 1}};
    std::string userCondition_ = "点燃";
    bool userGasArrow_ = false;
    bool subscriptMutationAttempted_ = false;
    double stoichReactantMassG_ = 10.0;

    ChemistrySnapshot cached_;
};

} // namespace enjoyclass::chem
