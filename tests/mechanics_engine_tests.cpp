#include <cmath>
#include <cstdlib>
#include <iostream>
#include <variant>

#include "enjoyclass/MechanicsEngine.hpp"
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
    MechanicsEngine engine(MechanicsLabMode::GravitySlope);

    // 1. Default g=10 N/kg and 9.8 switch + vertical plumb line
    Require(Near(engine.BuildState().weightN, 20.0), "2kg weight at g=10 is 20N");
    engine.DispatchAction(ActionEvent{100u, "set_slope_deg", "drag_end", 30.0, ""}, &mc);
    const auto slope = engine.BuildState();
    Require(Near(slope.plumbAngleDeg, 0.0), "gravity plumb line stays strictly vertical");
    Require(Near(slope.normalN, 20.0 * std::cos(30.0 * 3.141592653589793 / 180.0), 0.05), "normal = G cos(theta)");
    engine.DispatchAction(ActionEvent{150u, "set_gravity", "toggle", 9.8, ""}, &mc);
    Require(Near(engine.BuildState().weightN, 19.6), "g=9.8 switch updates weight to 19.6N");
    engine.DispatchAction(ActionEvent{160u, "set_gravity", "toggle", 10.0, ""}, &mc);

    // 2. Piecewise static/kinetic friction switch & walking driving friction
    engine.SetLabMode(MechanicsLabMode::FrictionBench);
    engine.Reset();
    engine.DispatchAction(ActionEvent{200u, "set_pull_n", "drag_end", 3.0, ""}, &mc);
    auto fric = engine.BuildState();
    Require(!fric.sliding && Near(fric.frictionN, 3.0), "static friction equals 3N pull");
    engine.DispatchAction(ActionEvent{300u, "set_pull_n", "drag_end", 8.0, ""}, &mc);
    fric = engine.BuildState();
    Require(fric.sliding && Near(fric.frictionN, 5.0), "kinetic friction locks at mu*N = 5N under 8N pull");
    Require(Near(fric.accelMs2, 1.5), "excess 3N accelerates 2kg block at 1.5 m/s2");
    engine.DispatchAction(ActionEvent{350u, "set_walk_push", "toggle", 1.0, "true"}, &mc);
    Require(engine.BuildState().frictionDirection == "forward", "walking push-off static friction points forward");

    // 3. Balance vs interaction: removing table kills support/reaction synchronously
    engine.SetLabMode(MechanicsLabMode::BalancePair);
    engine.DispatchAction(ActionEvent{400u, "set_table_present", "toggle", 0.0, "false"}, &mc);
    const auto bal = engine.BuildState();
    Require(!bal.supportForceActive && !bal.reactionForceActive && Near(bal.weightN, 20.0),
            "removing table kills support/reaction while gravity persists");

    // 4. Galileo zero-mu infinite glide
    engine.SetLabMode(MechanicsLabMode::GalileoTrack);
    engine.DispatchAction(ActionEvent{500u, "set_mu", "drag_end", 0.0, ""}, &mc);
    const auto gal = engine.BuildState();
    Require(gal.infiniteGlide && Near(gal.accelMs2, 0.0), "zero friction yields zero deceleration and infinite glide");

    // 5. Inertia depends solely on mass, not speed
    engine.SetLabMode(MechanicsLabMode::InertiaBrake);
    engine.DispatchAction(ActionEvent{600u, "set_mass_kg", "drag_end", 2.0, ""}, &mc);
    engine.DispatchAction(ActionEvent{610u, "set_ref_mass_kg", "drag_end", 1.0, ""}, &mc);
    engine.DispatchAction(ActionEvent{620u, "set_brake_n", "drag_end", 10.0, ""}, &mc);
    const auto in = engine.BuildState();
    Require(Near(in.accelMag, 5.0) && Near(in.refAccelMag, 10.0), "same brake force gives inverse-mass deceleration");

    const auto snap = engine.Snapshot(&mc);
    Require(std::holds_alternative<MechanicsState>(snap.domainState), "snapshot holds MechanicsState");
    Require(snap.ToJson().find("\"kind\":\"mechanics\"") != std::string::npos, "JSON serializes mechanics");

    std::cout << "enjoyclass_mechanics_tests passed.\n";
    return 0;
}
