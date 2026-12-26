#include <cmath>
#include <cstdlib>
#include <iostream>
#include <variant>

#include "enjoyclass/DensityEngine.hpp"
#include "enjoyclass/MisconceptionEngine.hpp"

namespace {

void Require(bool cond, const char* msg) {
    if (!cond) {
        std::cerr << "[FAIL] " << msg << "\n";
        std::exit(1);
    }
}

bool Near(double a, double b, double eps = 1e-2) {
    return std::fabs(a - b) <= eps;
}

} // namespace

int main() {
    using namespace enjoyclass;

    MisconceptionEngine mc;
    DensityEngine engine(DensityLabMode::BalanceMeasure);

    // 1. Mass invariance across Moon & clay/state change
    const auto rPred = engine.DispatchAction(
        ActionEvent{100u, "prediction", "lock_prediction", 0.0, "pred_mass_changes_moon_shape"}, &mc);
    Require(rPred.accepted && !rPred.newlyTriggeredTags.empty(), "mass invariant prediction triggers tag");
    Require(mc.GetRecord(MisconceptionTag::M_PROP_MASS_INVARIANT).status == MisconceptionStatus::Active,
            "M_PROP_MASS_INVARIANT active");

    const double earthMassG = engine.BuildState().massG;
    const double earthWeightN = engine.BuildState().weightN;
    engine.DispatchAction(ActionEvent{200u, "set_planet", "toggle", 0.0, "moon"}, &mc);
    engine.DispatchAction(ActionEvent{300u, "set_state_form", "toggle", 0.0, "clay_boat"}, &mc);
    const auto moonState = engine.BuildState();
    Require(Near(moonState.massG, earthMassG), "mass invariant on Moon and shape change");
    Require(moonState.weightN < earthWeightN * 0.25, "weight drops on Moon");
    Require(mc.GetRecord(MisconceptionTag::M_PROP_MASS_INVARIANT).status == MisconceptionStatus::Verifying,
            "visual gate advances M_PROP_MASS_INVARIANT to Verifying");

    // 1b. v2 mandatory lab: swapped balance pans (left weights / right object)
    Require(Near(DensityEngine::EvalSwappedPanTrueMassG(50.0, 2.4), 47.6),
            "swapped pan true mass equals weights - rider");
    engine.DispatchAction(ActionEvent{320u, "set_rider_g", "drag_end", 3.0, ""}, &mc);
    engine.DispatchAction(ActionEvent{330u, "set_pan_swapped", "toggle", 1.0, "true"}, &mc);
    Require(engine.IsPanSwapped() && engine.BuildState().measuredMassG > earthMassG + 5.0,
            "swapped pan naive reading overstates mass by 2 * rider");
    engine.DispatchAction(ActionEvent{340u, "set_pan_swapped", "toggle", 0.0, "false"}, &mc);

    // 2. Cutting material keeps density slope constant + hollow volume check
    engine.SetLabMode(DensityLabMode::DensityCut);
    const double rho0 = engine.BuildState().densityGCm3;
    engine.DispatchAction(ActionEvent{400u, "set_cut_denom", "drag_end", 4.0, ""}, &mc);
    const auto cutState = engine.BuildState();
    Require(Near(cutState.densityGCm3, rho0), "cutting keeps density constant");
    Require(Near(cutState.massG, earthMassG / 4.0), "mass scales 1/4");
    Require(Near(cutState.volCm3, (earthMassG / 4.0) / rho0), "volume scales 1/4");
    Require(Near(DensityEngine::EvalHollowVolumeCm3(178.0, 30.0, 8.9), 10.0),
            "hollow copper sphere volume = V_total - m/rho = 10 cm3");

    // 3. Water-film error raises measured density; bubbles lower it; liquid wall residue raises it
    engine.SetLabMode(DensityLabMode::DensityError);
    engine.Reset();
    engine.DispatchAction(ActionEvent{500u, "set_measure_order", "toggle", 0.0, "standard"}, &mc);
    const double stdRho = engine.BuildState().measuredDensityGCm3;
    Require(Near(stdRho, 2.70, 0.01), "standard stone density is 2.70 g/cm3");
    engine.DispatchAction(ActionEvent{600u, "set_measure_order", "toggle", 0.0, "dip_first"}, &mc);
    const auto wetState = engine.BuildState();
    Require(wetState.measuredDensityGCm3 > stdRho + 0.05, "water film increases measured density");
    engine.DispatchAction(ActionEvent{700u, "set_measure_order", "toggle", 0.0, "standard"}, &mc);
    engine.DispatchAction(ActionEvent{800u, "set_bubble_vol_cm3", "drag_end", 2.0, ""}, &mc);
    Require(engine.BuildState().measuredDensityGCm3 < stdRho - 0.1, "trapped bubbles lower measured density");
    engine.DispatchAction(ActionEvent{820u, "set_bubble_vol_cm3", "drag_end", 0.0, ""}, &mc);
    engine.DispatchAction(ActionEvent{840u, "set_liquid_residue_ml", "drag_end", 2.0, ""}, &mc);
    Require(engine.BuildState().measuredDensityGCm3 > stdRho + 0.2,
            "beaker wall liquid residue lowers V_meas and biases measured density high");

    const auto snap = engine.Snapshot(&mc);
    Require(std::holds_alternative<DensityState>(snap.domainState), "snapshot holds DensityState");
    Require(snap.ToJson().find("\"kind\":\"density\"") != std::string::npos, "JSON serializes density");

    std::cout << "enjoyclass_density_tests passed.\n";
    return 0;
}
