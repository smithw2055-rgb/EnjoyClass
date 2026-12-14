#include <cmath>
#include <cstdlib>
#include <iostream>
#include <string>

#include "enjoyclass/MisconceptionEngine.hpp"
#include "enjoyclass/ThermalPhaseEngine.hpp"

namespace {

bool NearlyEqual(double a, double b, double eps = 1e-2) {
    return std::fabs(a - b) <= eps;
}

void Require(bool condition, const char* message) {
    if (!condition) {
        std::cerr << "[FAIL] " << message << "\n";
        std::exit(1);
    }
}

} // namespace

int main() {
    using namespace enjoyclass;

    // 1. Exp 1 (ch04_crystal_melt): Crystal plateau vs amorphous paraffin + heater off stalls melting
    {
        ThermalPhaseEngine eng(ThermalLabMode::CrystalMelt);
        MisconceptionEngine misc;
        Require(eng.ChapterId() == "g8a_ch04" && eng.LabId() == "ch04_crystal_melt", "Ch4 Exp 1 IDs");

        const auto pred = eng.DispatchAction(
            ActionEvent{1000u, "prediction", "lock_prediction", 0.0, "pred_phase_temp_keeps_rising"}, &misc);
        Require(pred.accepted && pred.newlyTriggeredTags.size() == 1u &&
                pred.newlyTriggeredTags[0] == MisconceptionTag::M_PHASE_TEMP_RISE,
                "prediction locks M_PHASE_TEMP_RISE");

        // Ice starts at -10C; 50W * 40s = 2000J reaches 0C, next 20s (1000J) melts 50% at locked 0.0C
        Require(eng.DispatchAction(ActionEvent{1500u, "advance_time_s", "drag_end", 60.0, ""}, &misc).accepted,
                "advance into melting plateau");
        const PhysicsSnapshot midSnap = eng.Snapshot(&misc);
        const auto* thMid = std::get_if<ThermalState>(&midSnap.domainState);
        Require(thMid != nullptr, "ThermalState active");
        Require(NearlyEqual(thMid->tempC, 0.0, 0.05), "ice temperature locked at 0.0 C during BC plateau");
        Require(thMid->kineticBarLocked, "kinetic bar locked during crystal plateau");
        Require(thMid->phase == "solid_liquid", "coexistence phase during plateau");
        Require(NearlyEqual(thMid->latticePotentialRatio, 0.50, 0.02), "50% lattice broken");
        Require(midSnap.IsVisualCheckAchieved("bc_plateau_energy_inspected"), "plateau visual gate achieved");

        // Turning off heater stalls melting immediately (must keep absorbing heat)
        Require(eng.DispatchAction(ActionEvent{2000u, "toggle_heater", "toggle", 0.0, "off"}, &misc).accepted,
                "turn heater off");
        Require(eng.DispatchAction(ActionEvent{2500u, "advance_time_s", "drag_end", 30.0, ""}, &misc).accepted,
                "advance with heater off");
        const PhysicsSnapshot offSnap = eng.Snapshot(&misc);
        const auto* thOff = std::get_if<ThermalState>(&offSnap.domainState);
        Require(NearlyEqual(thOff->latticePotentialRatio, 0.50, 0.01), "melting stalls when heater is off");

        // Sample curves: Hypo (48C crystal) has horizontal plateau, Paraffin has zero plateau points
        const auto hypoCurve = ThermalPhaseEngine::SampleMeltingCurve(ThermalSubstance::Hypo, 50.0, 100.0, 51u);
        std::size_t hypoPlateauPts = 0u;
        for (const auto& pt : hypoCurve) {
            if (pt.inMeltingPlateau) {
                Require(NearlyEqual(pt.tempC, 48.0, 0.05), "hypo plateau locked at 48.0C");
                ++hypoPlateauPts;
            }
        }
        Require(hypoPlateauPts >= 5u, "hypo curve has distinct horizontal plateau");

        const auto paraffinCurve = ThermalPhaseEngine::SampleMeltingCurve(ThermalSubstance::Paraffin, 50.0, 80.0, 41u);
        for (std::size_t i = 1u; i < paraffinCurve.size(); ++i) {
            Require(!paraffinCurve[i].inMeltingPlateau, "amorphous paraffin has no melting plateau");
            Require(paraffinCurve[i].tempC >= paraffinCurve[i - 1u].tempC, "paraffin warms monotonically");
        }
    }

    // 2. Exp 2 (ch04_double_cup): Zero deltaT => zero heat flux & no inner boiling; depressurize => ~85C reboil
    {
        Require(NearlyEqual(ThermalPhaseEngine::ComputeBoilingPointC(101.325), 100.0, 0.1),
                "1 atm boiling point == 100.0 C");
        const double bpLow = ThermalPhaseEngine::ComputeBoilingPointC(58.0);
        Require(bpLow >= 83.5 && bpLow <= 86.0, "58 kPa lowers boiling point to ~85 C");
        const double bpHigh = ThermalPhaseEngine::ComputeBoilingPointC(150.0);
        Require(bpHigh >= 110.0 && bpHigh <= 113.0, "150 kPa raises boiling point to ~111.5 C");

        const auto eqCup = ThermalPhaseEngine::EvaluateDoubleCup(100.0, 100.0, 101.325);
        Require(NearlyEqual(eqCup.deltaTC, 0.0, 1e-6), "equal 100C cup has deltaT == 0");
        Require(NearlyEqual(eqCup.heatFluxW, 0.0, 1e-6), "zero deltaT => zero heat flux");
        Require(!eqCup.innerBoiling, "inner tube at 100C inside 100C bath cannot boil");

        const auto depressurized = ThermalPhaseEngine::EvaluateDoubleCup(100.0, 100.0, 58.0);
        Require(depressurized.deltaTC > 14.0, "depressurization creates positive deltaT");
        Require(depressurized.heatFluxW > 50.0, "positive heat flux enters inner tube");
        Require(depressurized.innerBoiling, "inner tube boils under syringe depressurization");

        ThermalPhaseEngine eng(ThermalLabMode::DoubleCup);
        MisconceptionEngine misc;
        Require(eng.DispatchAction(
            ActionEvent{1000u, "prediction", "lock_prediction", 0.0, "pred_phase_inner_cup_boils"}, &misc).accepted,
            "lock double cup prediction");
        Require(eng.DispatchAction(ActionEvent{1200u, "inspect_heat_flux", "toggle", 1.0, "on"}, &misc).accepted,
                "inspect zero heat flux");
        const PhysicsSnapshot zeroSnap = eng.Snapshot(&misc);
        Require(zeroSnap.IsVisualCheckAchieved("zero_delta_t_flux_observed"), "zero_delta_t_flux_observed achieved");
        Require(misc.TryResolve(MisconceptionTag::M_PHASE_BOIL_AT_100, true, zeroSnap.visualChecks),
                "M_PHASE_BOIL_AT_100 resolves via dual gate");

        Require(eng.DispatchAction(ActionEvent{1800u, "set_pressure_kpa", "drag_end", 58.0, ""}, &misc).accepted,
                "depressurize inner tube to 58 kPa");
        const PhysicsSnapshot boilSnap = eng.Snapshot(&misc);
        Require(boilSnap.IsVisualCheckAchieved("depressurized_reboil_observed"), "depressurized reboil observed");
        Require(boilSnap.ToJson().find("\"inner_boiling\":true") != std::string::npos, "JSON inner_boiling true");
    }

    // 3. Exp 3 (ch04_white_gas): Kettle transparent vapor gap vs upward droplets; popsicle downward droplets
    {
        const auto gap = ThermalPhaseEngine::EvaluateWhiteGas(WhiteGasScene::Kettle, 20.0, MagnifierZone::ZoneAGap);
        Require(!gap.isVisibleWhiteGas && gap.phaseCode == "vapor", "spout gap is invisible water vapor");
        Require(gap.flowDirectionCode == "upward", "kettle white gas flows upward");

        const auto cloud = ThermalPhaseEngine::EvaluateWhiteGas(WhiteGasScene::Kettle, 20.0, MagnifierZone::ZoneBCloud);
        Require(cloud.isVisibleWhiteGas && cloud.phaseCode == "condensed_droplets", "3cm cloud is liquid droplets");

        const auto pop = ThermalPhaseEngine::EvaluateWhiteGas(WhiteGasScene::Popsicle, 32.0, MagnifierZone::ZoneBCloud);
        Require(pop.isVisibleWhiteGas && pop.flowDirectionCode == "downward", "popsicle white gas sinks downward");

        ThermalPhaseEngine eng(ThermalLabMode::WhiteGas);
        MisconceptionEngine misc;
        Require(eng.DispatchAction(
            ActionEvent{1000u, "prediction", "lock_prediction", 0.0, "pred_phase_white_gas_vapor"}, &misc).accepted,
            "lock white gas prediction");
        Require(eng.DispatchAction(ActionEvent{1300u, "magnifier_zone", "toggle", 0.0, "zone_b_cloud"}, &misc).accepted,
                "move magnifier to zone_b_cloud");
        const PhysicsSnapshot snap = eng.Snapshot(&misc);
        Require(snap.IsVisualCheckAchieved("kettle_gap_magnified"), "kettle_gap_magnified visual gate achieved");
        Require(misc.GetRecord(MisconceptionTag::M_PHASE_WHITE_GAS).status == MisconceptionStatus::Verifying,
                "M_PHASE_WHITE_GAS promoted to Verifying");
        Require(eng.BuildCompactSnapshotJson(InquiryStage::MicroModelView, MisconceptionTag::M_PHASE_WHITE_GAS).size() <= 512u,
                "compact thermal snapshot <= 512B");
    }

    std::cout << "enjoyclass_thermal_phase_tests passed (Ch4 Crystal Melt, Double Cup & White Gas verified).\n";
    return 0;
}
