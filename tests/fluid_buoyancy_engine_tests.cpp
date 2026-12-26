#include <cmath>
#include <cstdlib>
#include <iostream>
#include <variant>

#include "enjoyclass/FluidBuoyancyEngine.hpp"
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
    FluidBuoyancyEngine engine(FluidLabMode::SolidPressure);

    // 1. Solid pressure F != G when pressed / inclined / wall-pressed
    engine.DispatchAction(ActionEvent{100u, "set_placement_mode", "toggle", 0.0, "pressed_down"}, &mc);
    engine.DispatchAction(ActionEvent{110u, "set_hand_force_n", "drag_end", 10.0, ""}, &mc);
    Require(Near(engine.BuildState().pressN, 30.0) && Near(engine.BuildState().solidPressurePa, 3000.0, 1.0),
            "hand pressed down gives F=30N, p=3000Pa");
    engine.DispatchAction(ActionEvent{120u, "set_placement_mode", "toggle", 0.0, "wall_press"}, &mc);
    Require(Near(engine.BuildState().pressN, 10.0), "wall press equals hand force 10N independent of G");

    // 2. Liquid pressure independent of vessel shape + v2 U-tube air leak self-check
    engine.SetLabMode(FluidLabMode::LiquidVessels);
    engine.DispatchAction(ActionEvent{200u, "set_depth_cm", "drag_end", 20.0, ""}, &mc);
    engine.DispatchAction(ActionEvent{210u, "set_vessel_shape", "toggle", 0.0, "wide_top"}, &mc);
    const double pWide = engine.BuildState().pressurePa;
    engine.DispatchAction(ActionEvent{220u, "set_vessel_shape", "toggle", 0.0, "cylinder"}, &mc);
    const double pCyl = engine.BuildState().pressurePa;
    engine.DispatchAction(ActionEvent{230u, "set_vessel_shape", "toggle", 0.0, "narrow_tube"}, &mc);
    const double pNar = engine.BuildState().pressurePa;
    Require(Near(pWide, 2000.0, 1.0) && Near(pCyl, pWide, 0.1) && Near(pNar, pWide, 0.1),
            "equal-depth pressure identical across wide, cylinder, narrow vessels");
    engine.DispatchAction(ActionEvent{240u, "set_utube_leak", "toggle", 1.0, "true"}, &mc);
    Require(Near(engine.BuildState().utubeDeltaHCm, 0.0), "leaking U-tube hose collapses delta-h to 0");
    engine.DispatchAction(ActionEvent{250u, "set_utube_leak", "toggle", 0.0, "false"}, &mc);

    // 3. Atmospheric pressure, Torricelli air-bubble bias, and Bernoulli airfoil lift
    engine.SetLabMode(FluidLabMode::AtmosPressure);
    Require(Near(engine.BuildState().torricelliMmHg, 745.0, 1.0), "Torricelli column at g=10 matches 101325/(13600*10)");
    engine.DispatchAction(ActionEvent{280u, "set_tube_air_kpa", "drag_end", 10.0, ""}, &mc);
    Require(engine.BuildState().torricelliMmHg < 680.0, "trapped air in Torricelli tube lowers mercury height");
    engine.DispatchAction(ActionEvent{290u, "set_tube_air_kpa", "drag_end", 0.0, ""}, &mc);
    engine.DispatchAction(ActionEvent{300u, "set_p_in_kpa", "drag_end", 60.0, ""}, &mc);
    Require(Near(engine.BuildState().deltaPKpa, 41.325, 0.1), "deltaP drives suction cup/straw");
    engine.DispatchAction(ActionEvent{310u, "set_cup_sealed", "toggle", 1.0, "true"}, &mc);
    Require(Near(engine.BuildState().deltaPKpa, 0.0, 0.01), "sealing cup blocks external atmospheric push");
    Require(engine.EvalBernoulliLiftPa(10.0, 20.0) > 150.0, "faster top airflow creates positive Bernoulli lift");

    // 4. Archimedes piecewise F_buoy(h) plateau + v2 4-step order & unfilled overflow cup errors
    engine.SetLabMode(FluidLabMode::BuoyancyDepth);
    engine.DispatchAction(ActionEvent{400u, "set_winch_depth_cm", "drag_end", 5.0, ""}, &mc);
    Require(Near(engine.BuildState().fBuoyN, 5.0), "half submerged gives 5N buoyancy");
    engine.DispatchAction(ActionEvent{410u, "set_winch_depth_cm", "drag_end", 10.0, ""}, &mc);
    const double f10 = engine.BuildState().fBuoyN;
    engine.DispatchAction(ActionEvent{420u, "set_winch_depth_cm", "drag_end", 25.0, ""}, &mc);
    const double f25 = engine.BuildState().fBuoyN;
    Require(Near(f10, 10.0) && Near(f25, 10.0) && engine.BuildState().submerged, "submerged buoyancy plateaus at 10N");
    engine.DispatchAction(ActionEvent{430u, "set_overflow_full", "toggle", 0.0, "false"}, &mc);
    Require(engine.BuildState().gDispN < f25 - 1.0, "unfilled overflow cup biases measured G_disp low");
    engine.DispatchAction(ActionEvent{440u, "set_overflow_full", "toggle", 1.0, "true"}, &mc);
    engine.DispatchAction(ActionEvent{450u, "set_reverse_bucket_order", "toggle", 1.0, "true"}, &mc);
    Require(engine.BuildState().gDispN < f25 - 0.1, "wet empty bucket reverse order biases measured G_disp low");

    // 5. Stone thrown from boat + v2 ice melt (pure water vs brine) + PRJ-06 hydrometer non-uniform scale
    engine.SetLabMode(FluidLabMode::FloatBoat);
    engine.DispatchAction(ActionEvent{500u, "set_stone_dropped", "toggle", 1.0, "true"}, &mc);
    const auto boat = engine.BuildState();
    Require(Near(boat.boatVDispL, 2.0) && Near(boat.stoneVDispL, 0.8), "boat vs sunk displaced volumes match CAP-09");
    Require(Near(boat.waterLevelDeltaMm, -6.0, 0.05), "water level drops by exactly 6 mm");

    engine.DispatchAction(ActionEvent{520u, "set_liquid_density", "drag_end", 1000.0, ""}, &mc);
    Require(Near(engine.EvalIceMeltDeltaMm(1.0), 0.0, 1e-3), "floating ice melting in pure water keeps level unchanged");
    const double hWater = engine.EvalHydrometerDepthCm(20.0, 2.0);
    engine.DispatchAction(ActionEvent{530u, "set_liquid_density", "drag_end", 1200.0, ""}, &mc);
    Require(engine.EvalIceMeltDeltaMm(1.0) > 0.5, "floating ice melting in brine raises liquid level");
    const double hBrine = engine.EvalHydrometerDepthCm(20.0, 2.0);
    engine.DispatchAction(ActionEvent{540u, "set_liquid_density", "drag_end", 800.0, ""}, &mc);
    const double hOil = engine.EvalHydrometerDepthCm(20.0, 2.0);
    Require((hOil - hWater) > (hWater - hBrine) + 0.5,
            "PRJ-06 hydrometer scale is non-uniform: sparser at top (low rho), denser at bottom (high rho)");

    const auto snap = engine.Snapshot(&mc);
    Require(std::holds_alternative<FluidBuoyancyState>(snap.domainState), "snapshot holds FluidBuoyancyState");
    Require(snap.ToJson().find("\"kind\":\"fluid_buoyancy\"") != std::string::npos, "JSON serializes fluid_buoyancy");

    std::cout << "enjoyclass_fluid_buoyancy_tests passed.\n";
    return 0;
}
