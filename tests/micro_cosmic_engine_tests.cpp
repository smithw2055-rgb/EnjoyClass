#include <cstdlib>
#include <iostream>
#include <variant>

#include "enjoyclass/MicroCosmicEngine.hpp"
#include "enjoyclass/MisconceptionEngine.hpp"

namespace {

void Require(bool cond, const char* msg) {
    if (!cond) {
        std::cerr << "[FAIL] " << msg << "\n";
        std::exit(1);
    }
}

} // namespace

int main() {
    using namespace enjoyclass;

    MisconceptionEngine mc;
    MicroCosmicEngine engine(MicroCosmicLabMode::MoleculeZoom);

    // 1. Dust vs molecular scale, airflow off, thermal diffusion & coexisting molecular forces
    Require(engine.BuildState().scaleLabel == "dust_particle", "starts at dust scale");
    engine.DispatchAction(ActionEvent{100u, "set_airflow", "toggle", 0.0, "false"}, &mc);
    Require(engine.BuildState().dustSettling, "dust settles with airflow off");
    engine.DispatchAction(ActionEvent{200u, "set_log_scale", "drag_end", -10.0, ""}, &mc);
    Require(engine.BuildState().brownianVisible && engine.BuildState().scaleLabel == "water_molecule",
            "molecular scale reveals thermal motion");

    const double coldRate = engine.EvalDiffusionRateFactor();
    engine.DispatchAction(ActionEvent{210u, "set_water_temp_c", "drag_end", 80.0, ""}, &mc);
    Require(engine.EvalDiffusionRateFactor() > coldRate * 2.0, "hot water accelerates molecular diffusion");

    double attrClose = 0.0, repClose = 0.0, attrFar = 0.0, repFar = 0.0;
    MicroCosmicEngine::EvalMolecularForcePair(0.85, attrClose, repClose);
    MicroCosmicEngine::EvalMolecularForcePair(1.25, attrFar, repFar);
    Require(attrClose > 0.0 && repClose > attrClose, "compressed molecules keep attraction while repulsion dominates");
    Require(repFar > 0.0 && attrFar > repFar, "stretched molecules keep repulsion while attraction dominates");

    // 2. Strict charge conservation during friction, induction, and v2 electroscope deflection
    engine.SetLabMode(MicroCosmicLabMode::Electrostatic);
    engine.DispatchAction(ActionEvent{300u, "set_rub_pair", "toggle", 0.0, "glass_silk"}, &mc);
    engine.DispatchAction(ActionEvent{310u, "set_rub_count", "drag_end", 10.0, ""}, &mc);
    auto es = engine.BuildState();
    Require(es.totalProtons == MicroCosmicEngine::kInitialTotalProtons &&
            es.totalElectrons == MicroCosmicEngine::kInitialTotalElectrons,
            "total protons and electrons strictly conserved");
    Require(es.rodNetCharge == +500 && es.clothNetCharge == -500 &&
            (es.rodNetCharge + es.clothNetCharge) == 0,
            "glass loses 500e- to silk, net sum zero");

    // Same-sign charge widens electroscope angle; equal opposite charge neutralizes to 0 deg
    engine.DispatchAction(ActionEvent{315u, "set_electroscope_charge", "drag_end", 300.0, ""}, &mc);
    const double baseDeg = engine.EvalElectroscopeLeafDeg(false);
    const double sameDeg = engine.EvalElectroscopeLeafDeg(true);
    Require(sameDeg > baseDeg + 10.0, "touching same-sign rod widens electroscope foil angle");
    engine.DispatchAction(ActionEvent{318u, "set_electroscope_charge", "drag_end", -500.0, ""}, &mc);
    Require(engine.EvalElectroscopeLeafDeg(true) < 0.01, "equal opposite charge collapses electroscope foils to zero");

    engine.DispatchAction(ActionEvent{320u, "set_rod_dist_cm", "drag_end", 3.0, ""}, &mc);
    es = engine.BuildState();
    Require(es.paperAttracted && es.paperNearCharge == "negative",
            "neutral paper polarizes negative near positive glass rod");

    const auto snap = engine.Snapshot(&mc);
    Require(std::holds_alternative<MicroCosmicState>(snap.domainState), "snapshot holds MicroCosmicState");
    Require(snap.ToJson().find("\"kind\":\"micro_cosmic\"") != std::string::npos, "JSON serializes micro_cosmic");

    std::cout << "enjoyclass_micro_cosmic_tests passed.\n";
    return 0;
}
