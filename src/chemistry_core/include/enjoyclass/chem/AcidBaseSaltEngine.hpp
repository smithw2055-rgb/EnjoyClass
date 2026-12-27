#pragma once

#include <cstdint>
#include <string>
#include <string_view>

#include "enjoyclass/chem/IChemLabEngine.hpp"

namespace enjoyclass::chem {

// Covers Chapter 8 (常见的酸、碱、盐) & Chapter 9 (化学与社会发展), Stage 3:
// - chem_ch08_ph_indicator: pH 0-14, wet pH paper dilution error, conc H2SO4 dilution safety alert
// - chem_ch08_neutralization (Hard Gate): 20 mL 1.0 mol/L NaOH + V mL 1.0 mol/L HCl pH-V curve, ΔT peak, H+ + OH- -> H2O ion ledger
// - chem_ch08_metathesis_purify (Hard Gate): Na2CO3 salt-not-base, metathesis ↓/↑/H2O matrix, purification 3 redlines
// - chem_bench_901..904: Ch9 Energy / Materials (Organic vs Inorganic Carbon sort) / Health / Environment
class AcidBaseSaltEngine final : public IChemLabEngine {
public:
    AcidBaseSaltEngine();

    [[nodiscard]] std::string_view ChapterId() const noexcept override;
    [[nodiscard]] std::string_view LabId() const noexcept override { return activeLabId_; }
    [[nodiscard]] std::uint8_t UnlockStage() const noexcept override { return 3u; }

    bool SupportsLab(std::string_view labId) const noexcept override;
    bool SelectLab(std::string_view labId) override;
    void Reset() override;

    ChemLabDispatchResult DispatchAction(
        const ChemActionEvent& action,
        ChemMisconceptionEngine* misconceptions = nullptr) override;

    [[nodiscard]] ChemistrySnapshot Snapshot(
        const ChemMisconceptionEngine* misconceptions = nullptr) const override;

private:
    void RecomputePhIndicator();
    void RecomputeNeutralization();
    void RecomputeMetathesisPurify();
    void RecomputeSocietyBench();

    std::string activeLabId_ = "chem_ch08_neutralization";
    std::uint64_t lastTs_ = 0u;

    // 8.1 pH & H2SO4 dilution
    double basePh_ = 2.0; // acid=2.0, neutral=7.0, base=12.0
    bool wetPaper_ = false;
    bool waterIntoAcid_ = false;
    bool phChecked_ = false;

    // 8.2 Neutralization titration (Hard Gate): 20 mL 1.0 mol/L NaOH + V mL 1.0 mol/L HCl
    double hclAddedMl_ = 0.0; // 0..40 mL, equivalence at 20.0 mL
    bool neutPredLocked_ = false;
    int neutObservedMask_ = 0; // bit0=V<15, bit1=V==20, bit2=V>25

    // 8.3 Metathesis & Purification (Hard Gate)
    std::string pairId_ = "naoh_cuso4"; // "naoh_cuso4"|"nacl_kno3"|"na2co3_hcl"|"na2co3_caoh2"
    std::string purifyChoice_ = "h2so4"; // remove Na2CO3 from NaCl: "hcl"(pass) | "h2so4"(new impurity) | "agno3"(consumes NaCl)
    bool na2co3Checked_ = false;
    bool metaPredLocked_ = false;
    int metaObservedMask_ = 0; // bit0=valid_meta, bit1=invalid_no_rxn, bit2=purify_pass

    // 9.x Society & Organic carbon sort
    std::string carbonSample_ = "CH4"; // "CH4"|"C2H5OH"|"CO2"|"CaCO3"
    bool organicSorted_ = false;

    ChemistrySnapshot cached_;
};

} // namespace enjoyclass::chem
