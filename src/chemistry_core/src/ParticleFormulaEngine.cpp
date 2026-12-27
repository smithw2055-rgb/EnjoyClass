#include "enjoyclass/chem/ParticleFormulaEngine.hpp"

#include <algorithm>
#include <cmath>
#include <numeric>
#include <sstream>

#include "enjoyclass/chem/SubstanceRegistry.hpp"

namespace enjoyclass::chem {

ParticleFormulaEngine::ParticleFormulaEngine() {
    Reset();
}

bool ParticleFormulaEngine::SupportsLab(std::string_view labId) const noexcept {
    return labId == "chem_ch03_particle_zoom" || labId == "chem_ch03_element_table" ||
           labId == "chem_ch03_valence_builder";
}

bool ParticleFormulaEngine::SelectLab(std::string_view labId) {
    if (!SupportsLab(labId)) {
        return false;
    }
    activeLabId_ = std::string(labId);
    Reset();
    return true;
}

void ParticleFormulaEngine::Reset() {
    microMode_ = "evaporation";
    microLensActive_ = true;
    zoomObservedMask_ = 1;
    grammarMatched_ = false;

    protons_ = 11;
    neutrons_ = 12;
    electrons_ = 11;
    ionIdentityChecked_ = false;

    cationSym_ = "Al";
    cationValence_ = 3;
    cationSub_ = 2;
    anionSym_ = "O";
    anionValence_ = -2;
    anionSub_ = 3;
    formulaCoeff_ = 2;
    inspectedDigitRole_ = "coeff";

    if (activeLabId_ == "chem_ch03_particle_zoom") RecomputeParticleZoom();
    else if (activeLabId_ == "chem_ch03_element_table") RecomputeElementTable();
    else RecomputeValenceBuilder();
}

ChemLabDispatchResult ParticleFormulaEngine::DispatchAction(
    const ChemActionEvent& action,
    ChemMisconceptionEngine* misconceptions) {
    ChemLabDispatchResult res;
    lastTs_ = action.timestampMs;

    auto triggerTag = [&](ChemMisconceptionTag tag, ChemTriggerSource src) {
        if (misconceptions != nullptr) {
            if (misconceptions->Trigger(tag, src, lastTs_)) {
                res.newlyTriggeredTags.push_back(tag);
            }
        }
    };

    if (activeLabId_ == "chem_ch03_particle_zoom") {
        if (action.controlId == "micro_mode") {
            if (action.stringValue == "evaporation" || action.stringValue == "electrolysis" ||
                action.stringValue == "diffusion" || action.stringValue == "mixing") {
                microMode_ = action.stringValue;
                if (microMode_ == "evaporation") zoomObservedMask_ |= 1;
                if (microMode_ == "electrolysis") zoomObservedMask_ |= 2;
                if ((zoomObservedMask_ & 3) == 3 && misconceptions != nullptr) {
                    misconceptions->RecordVisualCheck("evap_vs_elec_particle", lastTs_);
                }
                res.accepted = true;
            }
        } else if (action.controlId == "toggle_micro_lens") {
            microLensActive_ = (action.numericValue != 0.0);
            res.accepted = true;
        } else if (action.controlId == "grammar_check") {
            if (action.stringValue == "macro_element_micro_atom") {
                grammarMatched_ = true;
                if (misconceptions != nullptr) {
                    misconceptions->RecordVisualCheck("macro_micro_grammar_match", lastTs_);
                }
            } else {
                triggerTag(ChemMisconceptionTag::M_CHEM_MACRO_MICRO_MIX, ChemTriggerSource::BlindPrediction);
            }
            res.accepted = true;
        } else if (action.controlId == "predict_molecule_grows") {
            triggerTag(ChemMisconceptionTag::M_CHEM_ATOM_DIVIDE_STATE, ChemTriggerSource::BlindPrediction);
            res.accepted = true;
        }
        if (res.accepted) RecomputeParticleZoom();
    } else if (activeLabId_ == "chem_ch03_element_table") {
        if (action.controlId == "protons") {
            protons_ = std::clamp(static_cast<int>(action.numericValue), 1, 18);
            res.accepted = true;
        } else if (action.controlId == "neutrons") {
            neutrons_ = std::clamp(static_cast<int>(action.numericValue), 0, 22);
            res.accepted = true;
        } else if (action.controlId == "electrons") {
            electrons_ = std::clamp(static_cast<int>(action.numericValue), 0, 18);
            if (electrons_ != protons_) {
                ionIdentityChecked_ = true;
                if (misconceptions != nullptr) {
                    misconceptions->RecordVisualCheck("proton_element_identity", lastTs_);
                }
            }
            res.accepted = true;
        } else if (action.controlId == "predict_ion_changes_element") {
            triggerTag(ChemMisconceptionTag::M_CHEM_ELEM_COUNT_ATOM, ChemTriggerSource::BlindPrediction);
            res.accepted = true;
        }
        if (res.accepted) RecomputeElementTable();
    } else if (activeLabId_ == "chem_ch03_valence_builder") {
        if (action.controlId == "set_pair") {
            if (action.stringValue == "Al_O") { cationSym_ = "Al"; cationValence_ = 3; anionSym_ = "O"; anionValence_ = -2; }
            else if (action.stringValue == "Mg_Cl") { cationSym_ = "Mg"; cationValence_ = 2; anionSym_ = "Cl"; anionValence_ = -1; }
            else if (action.stringValue == "Fe3_O") { cationSym_ = "Fe"; cationValence_ = 3; anionSym_ = "O"; anionValence_ = -2; }
            else if (action.stringValue == "Ca_OH") { cationSym_ = "Ca"; cationValence_ = 2; anionSym_ = "(OH)"; anionValence_ = -1; }
            else { cationSym_ = "H"; cationValence_ = 1; anionSym_ = "O"; anionValence_ = -2; }
            res.accepted = true;
        } else if (action.controlId == "cation_sub") {
            cationSub_ = std::clamp(static_cast<int>(action.numericValue), 1, 6);
            res.accepted = true;
        } else if (action.controlId == "anion_sub") {
            anionSub_ = std::clamp(static_cast<int>(action.numericValue), 1, 6);
            res.accepted = true;
        } else if (action.controlId == "formula_coeff") {
            formulaCoeff_ = std::clamp(static_cast<int>(action.numericValue), 1, 6);
            res.accepted = true;
        } else if (action.controlId == "inspect_digit_role") {
            inspectedDigitRole_ = action.stringValue;
            if (misconceptions != nullptr) {
                misconceptions->RecordVisualCheck("formula_digit_positions", lastTs_);
            }
            res.accepted = true;
        } else if (action.controlId == "check_valence") {
            const int sum = cationValence_ * cationSub_ + anionValence_ * anionSub_;
            if (sum != 0) {
                triggerTag(ChemMisconceptionTag::M_CHEM_VALENCE_SUBSCRIPT, ChemTriggerSource::SimulationActionLog);
            } else if (misconceptions != nullptr) {
                misconceptions->RecordVisualCheck("formula_digit_positions", lastTs_);
            }
            res.accepted = true;
        }
        if (res.accepted) RecomputeValenceBuilder();
    }

    if (!res.accepted) {
        res.errorMessage = "Unsupported action controlId: " + action.controlId;
    }
    return res;
}

void ParticleFormulaEngine::RecomputeParticleZoom() {
    ChemistrySnapshot snap;
    snap.chapterId = "chem_ch03";
    snap.labId = "chem_ch03_particle_zoom";
    snap.timestampMs = lastTs_;
    snap.symbolic.unlockStage = 2u;
    snap.micro.microLensUnlocked = true;
    snap.micro.microLensActive = microLensActive_;
    snap.micro.microMode = microMode_;

    if (microMode_ == "evaporation") {
        snap.macro.temperatureC = 100.0;
        snap.macro.isChemicalChange = false;
        snap.micro.moleculeSpacingLevel = 3;
        snap.micro.moleculesSplit = false;
        snap.symbolic.chemicalFormula = "H2O(液) → H2O(气)";
        snap.macro.phenomenaText = "水蒸发为物理变化：单个水分子的大小与构成完全不变，仅分子间间隔显著增大";
        snap.micro.atomLedger = {{"H", 12, 12}, {"O", 6, 6}};
    } else if (microMode_ == "electrolysis") {
        snap.macro.isChemicalChange = true;
        snap.micro.moleculeSpacingLevel = 3;
        snap.micro.moleculesSplit = true;
        snap.symbolic.chemicalFormula = "H2O → H2 + O2";
        snap.macro.phenomenaText = "水电解为化学变化：水分子分裂为氢原子和氧原子，再重新组合成氢分子和氧分子，原子种类与个数不变";
        snap.micro.atomLedger = {{"H", 12, 12}, {"O", 6, 6}};
    } else if (microMode_ == "diffusion") {
        snap.macro.isChemicalChange = false;
        snap.micro.moleculeSpacingLevel = 3;
        snap.micro.moleculesSplit = false;
        snap.symbolic.chemicalFormula = "NH3";
        snap.macro.phenomenaText = "浓氨水挥发出的氨分子不断运动扩散进入酚酞烧杯，使无色酚酞溶液变红";
    } else {
        snap.macro.isChemicalChange = false;
        snap.macro.liquidVolumeMl = 96.4; // 50 mL alcohol + 50 mL water < 100 mL
        snap.macro.expectedMassG = 100.0;
        snap.micro.moleculeSpacingLevel = 2;
        snap.micro.moleculesSplit = false;
        snap.symbolic.chemicalFormula = "C2H5OH + H2O";
        snap.macro.phenomenaText = "50 mL 酒精与 50 mL 水混合后总体积约 96.4 mL（< 100 mL），直观证明分子之间存在间隔";
    }

    snap.visualChecks = {
        {"evap_vs_elec_particle", (zoomObservedMask_ & 3) == 3, lastTs_},
        {"macro_micro_grammar_match", grammarMatched_, lastTs_}
    };
    cached_ = std::move(snap);
}

void ParticleFormulaEngine::RecomputeElementTable() {
    ChemistrySnapshot snap;
    snap.chapterId = "chem_ch03";
    snap.labId = "chem_ch03_element_table";
    snap.timestampMs = lastTs_;
    snap.symbolic.unlockStage = 2u;
    snap.micro.microLensUnlocked = true;
    snap.micro.microLensActive = true;
    snap.micro.microMode = "atom_builder";
    snap.micro.protons = protons_;
    snap.micro.neutrons = neutrons_;
    snap.micro.electrons = electrons_;

    const auto elem = SubstanceRegistry::Instance().FindElementByNumber(protons_);
    const int netCharge = protons_ - electrons_;
    const int kShell = std::min(electrons_, 2);
    const int lShell = std::min(std::max(0, electrons_ - 2), 8);
    const int mShell = std::max(0, electrons_ - 10);

    std::string sym = elem.has_value() ? std::string(elem->symbol) : "?";
    std::string nameZh = elem.has_value() ? std::string(elem->nameZh) : "未知";
    std::string ionFormula = sym;
    if (netCharge > 0) {
        ionFormula += (netCharge == 1 ? "+" : (std::to_string(netCharge) + "+"));
    } else if (netCharge < 0) {
        ionFormula += (netCharge == -1 ? "-" : (std::to_string(-netCharge) + "-"));
    }

    snap.symbolic.chemicalFormula = ionFormula;
    snap.macro.phenomenaText = "核电荷数(质子数)=" + std::to_string(protons_) + " 决定元素为「" + nameZh +
                               "」；当前净电荷=" + std::to_string(netCharge) + "（改变电子数只变离子不改元素种类）";
    snap.macro.extraMetrics = {
        {"net_charge", static_cast<double>(netCharge)},
        {"shell_1", static_cast<double>(kShell)},
        {"shell_2", static_cast<double>(lShell)},
        {"shell_3", static_cast<double>(mShell)},
        {"mass_number", static_cast<double>(protons_ + neutrons_)}
    };
    snap.visualChecks = {
        {"proton_element_identity", ionIdentityChecked_, lastTs_}
    };
    cached_ = std::move(snap);
}

void ParticleFormulaEngine::RecomputeValenceBuilder() {
    ChemistrySnapshot snap;
    snap.chapterId = "chem_ch03";
    snap.labId = "chem_ch03_valence_builder";
    snap.timestampMs = lastTs_;
    snap.symbolic.unlockStage = 2u;
    snap.micro.microLensUnlocked = true;
    snap.micro.microLensActive = true;
    snap.micro.microMode = "valence_builder";

    const int valenceSum = cationValence_ * cationSub_ + anionValence_ * anionSub_;
    const int subGcd = std::gcd(cationSub_, anionSub_);
    const bool reduced = (subGcd == 1);
    std::ostringstream f;
    f << cationSym_;
    if (cationSub_ > 1) f << cationSub_;
    if (anionSym_ == "(OH)" && anionSub_ == 1) {
        f << "OH";
    } else {
        f << anionSym_;
        if (anionSub_ > 1) f << anionSub_;
    }
    const std::string formula = f.str();
    const double mr = SubstanceRegistry::Instance().ComputeMolarMass(formula);

    snap.symbolic.chemicalFormula = (formulaCoeff_ > 1 ? std::to_string(formulaCoeff_) : "") + formula;
    snap.symbolic.userEquationBalanced = (valenceSum == 0 && reduced);
    snap.symbolic.symbolicDiagnostic = (valenceSum == 0 && reduced)
        ? "正负化合价代数和为 0 且下标为最简整数比，化学式书写正确"
        : (valenceSum == 0
            ? "正负化合价代数和为 0，但下标需化为最简整数比（当前公因数=" + std::to_string(subGcd) + "）"
            : "正负化合价代数和不为 0（当前和=" + std::to_string(valenceSum) + "），请用最小公倍数配平下标");
    snap.macro.faultState = (valenceSum == 0) ? "none" : "unsafe_op";
    snap.macro.phenomenaText = "当前符号 " + snap.symbolic.chemicalFormula + "：前系数表示微粒个数，右下角下标表示单微粒内原子数";
    snap.macro.extraMetrics = {
        {"valence_sum", static_cast<double>(valenceSum)},
        {"molar_mass", mr},
        {"total_cation_atoms", static_cast<double>(formulaCoeff_ * cationSub_)},
        {"total_anion_units", static_cast<double>(formulaCoeff_ * anionSub_)}
    };
    snap.visualChecks = {
        {"formula_digit_positions", valenceSum == 0, lastTs_}
    };
    cached_ = std::move(snap);
}

ChemistrySnapshot ParticleFormulaEngine::Snapshot(const ChemMisconceptionEngine* misconceptions) const {
    ChemistrySnapshot out = cached_;
    if (misconceptions != nullptr) {
        out.activeMisconceptions = misconceptions->PrioritySortedBook();
    }
    return out;
}

} // namespace enjoyclass::chem
