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
    MechanicsEngine engine(MechanicsLabMode::ElasticSpring);

    // 0. v2 mandatory lab: dual-end equal pull on spring dynamometer still reads single tension F
    engine.DispatchAction(ActionEvent{50u, "set_spring_pull_n", "drag_end", 5.0, ""}, &mc);
    engine.DispatchAction(ActionEvent{60u, "set_both_ends_pull", "toggle", 1.0, "true"}, &mc);
    Require(engine.IsBothEndsPullMode() && Near(engine.SpringDynamometerReadingN(), 5.0),
            "dual-end 5N pull reads 5N (not 10N or 0N)");

    // 1. Default g=10 N/kg and 9.8 switch + vertical plumb line
    engine.SetLabMode(MechanicsLabMode::GravitySlope);
    Require(Near(engine.BuildState().weightN, 20.0), "2kg weight at g=10 is 20N");
    engine.DispatchAction(ActionEvent{100u, "set_slope_deg", "drag_end", 30.0, ""}, &mc);
    const auto slope = engine.BuildState();
    Require(Near(slope.plumbAngleDeg, 0.0), "gravity plumb line stays strictly vertical");
    Require(Near(slope.normalN, 20.0 * std::cos(30.0 * 3.141592653589793 / 180.0), 0.05), "normal = G cos(theta)");
    engine.DispatchAction(ActionEvent{150u, "set_gravity", "toggle", 9.8, ""}, &mc);
    Require(Near(engine.BuildState().weightN, 19.6), "g=9.8 switch updates weight to 19.6N");
    engine.DispatchAction(ActionEvent{160u, "set_gravity", "toggle", 10.0, ""}, &mc);

    // 2. Piecewise static/kinetic friction + pulling-board improved lab + contact area invariance
    engine.SetLabMode(MechanicsLabMode::FrictionBench);
    engine.Reset();
    engine.DispatchAction(ActionEvent{200u, "set_pull_n", "drag_end", 3.0, ""}, &mc);
    auto fric = engine.BuildState();
    Require(!fric.sliding && Near(fric.frictionN, 3.0), "static friction equals 3N pull");
    engine.DispatchAction(ActionEvent{300u, "set_pull_n", "drag_end", 8.0, ""}, &mc);
    fric = engine.BuildState();
    Require(fric.sliding && Near(fric.frictionN, 5.0), "kinetic friction locks at mu*N = 5N under 8N pull");
    Require(Near(fric.accelMs2, 1.5), "excess 3N accelerates 2kg block at 1.5 m/s2");
    engine.DispatchAction(ActionEvent{320u, "set_contact_sideways", "toggle", 1.0, "true"}, &mc);
    Require(engine.IsContactAreaSideways() && Near(engine.BuildState().frictionN, 5.0),
            "flipping block sideways does not change sliding friction");
    engine.DispatchAction(ActionEvent{330u, "set_pull_board_mode", "toggle", 1.0, "true"}, &mc);
    const auto boardFric = engine.BuildState();
    Require(engine.IsPullBoardMode() && Near(boardFric.frictionN, 5.0) && Near(boardFric.accelMs2, 0.0),
            "pulling lower board holds block static with steady reading equal to kinetic friction");
    engine.DispatchAction(ActionEvent{340u, "set_pull_board_mode", "toggle", 0.0, "false"}, &mc);
    engine.DispatchAction(ActionEvent{350u, "set_walk_push", "toggle", 1.0, "true"}, &mc);
    Require(engine.BuildState().frictionDirection == "forward", "walking push-off static friction points forward");

    // 3. Balance vs interaction + v2 lightweight cardboard equilibrium (twist & cut)
    engine.SetLabMode(MechanicsLabMode::BalancePair);
    Require(engine.IsCardboardEquilibrium(), "uncut untwisted cardboard starts in equilibrium");
    engine.DispatchAction(ActionEvent{380u, "set_cardboard_twist_deg", "drag_end", 30.0, ""}, &mc);
    Require(!engine.IsCardboardEquilibrium(), "twisting cardboard breaks collinearity equilibrium");
    engine.DispatchAction(ActionEvent{385u, "set_cardboard_twist_deg", "drag_end", 0.0, ""}, &mc);
    engine.DispatchAction(ActionEvent{390u, "set_cardboard_cut", "toggle", 1.0, "true"}, &mc);
    Require(!engine.IsCardboardEquilibrium(), "cutting cardboard breaks same-body equilibrium");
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
