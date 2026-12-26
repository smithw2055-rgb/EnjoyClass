#pragma once

#include <algorithm>
#include <cmath>
#include <string_view>

namespace enjoyclass {

// Decoupled deterministic Chapter 9 Pressure & Buoyancy solvers (C++17, zero-dependency, /GR- safe).
// Separates pressure mechanics (9.1-9.3) from buoyancy & floating equilibrium (9.4-9.5 + PRJ-06/09).
struct Ch9PressureSolver {
    static constexpr double kPi = 3.14159265358979323846;
    static constexpr double kWaterDensityKgM3 = 1000.0;
    static constexpr double kMercuryDensityKgM3 = 13600.0;

    [[nodiscard]] static double EvalSolidPressN(
        std::string_view placementMode,
        double weightN,
        double slopeDeg,
        double handForceN) noexcept {
        if (placementMode == "inclined") {
            return weightN * std::cos(slopeDeg * kPi / 180.0);
        }
        if (placementMode == "pressed_down") {
            return weightN + handForceN;
        }
        if (placementMode == "wall_press") {
            return handForceN;
        }
        return weightN;
    }

    [[nodiscard]] static double EvalLiquidPressurePa(
        double liquidDensityKgM3,
        double g,
        double depthCm) noexcept {
        return liquidDensityKgM3 * g * (depthCm / 100.0);
    }

    // U-tube manometer self-check: if the rubber hose leaks air, delta-h collapses to ~0 regardless of depth.
    [[nodiscard]] static double EvalUTubeDeltaHCm(
        double pressurePa,
        double g,
        bool airLeak) noexcept {
        if (airLeak || g <= 1e-6) {
            return 0.0;
        }
        return (pressurePa / (kWaterDensityKgM3 * g)) * 100.0;
    }

    // Torricelli vertical column height: independent of tilt/diameter, lowered when air enters the top vacuum.
    [[nodiscard]] static double EvalTorricelliMmHg(
        double pOutKpa,
        double g,
        double trappedAirKpa = 0.0) noexcept {
        const double netPa = std::max(0.0, (pOutKpa - std::max(0.0, trappedAirKpa)) * 1000.0);
        return (g > 1e-6) ? (netPa / (kMercuryDensityKgM3 * g)) * 1000.0 : 0.0;
    }

    // Bernoulli pressure drop delta-p = 0.5 * rho * (v_top^2 - v_bottom^2) driving airfoil lift.
    [[nodiscard]] static double EvalBernoulliLiftPa(
        double fluidDensityKgM3,
        double vBottomMs,
        double vTopMs) noexcept {
        return 0.5 * fluidDensityKgM3 * (vTopMs * vTopMs - vBottomMs * vBottomMs);
    }
};

struct Ch9BuoyancySolver {
    static constexpr double kWaterDensityKgM3 = 1000.0;

    static void EvalWinchImmersed(
        double winchDepthCm,
        double blockHeightCm,
        double blockAreaCm2,
        double liquidDensityKgM3,
        double g,
        double& outVDispL,
        double& outFBuoyN,
        bool& outSubmerged) noexcept {
        const double immersedH = std::max(0.0, std::min(blockHeightCm, winchDepthCm));
        const double vDispM3 = (blockAreaCm2 * 1e-4) * (immersedH * 1e-2);
        outVDispL = vDispM3 * 1000.0;
        outFBuoyN = liquidDensityKgM3 * g * vDispM3;
        outSubmerged = (winchDepthCm >= blockHeightCm - 1e-6);
    }

    // Archimedes 4-step procedure error model:
    // - overflowCupFull == false: water must first rise to the spout, so collected G_disp is biased low.
    // - reverseBucketOrder == true: measuring the wet empty bucket after pouring adds residue to G_bucket,
    //   making G_disp = G_total - G_bucket biased low.
    [[nodiscard]] static double EvalArchimedesMeasuredGDispN(
        double trueFBuoyN,
        bool overflowCupFull,
        bool reverseBucketOrder,
        double bucketResidueN = 0.25) noexcept {
        double measured = overflowCupFull ? trueFBuoyN : (trueFBuoyN * 0.72);
        if (reverseBucketOrder) {
            measured = std::max(0.0, measured - std::max(0.0, bucketResidueN));
        }
        return measured;
    }

    static double EvalStoneBoatDeltaMm(
        double stoneMassKg,
        double stoneDensityKgM3,
        double liquidDensityKgM3,
        double poolAreaM2,
        bool stoneDropped,
        double& outBoatVDispL,
        double& outStoneVDispL) noexcept {
        const double boatVDispM3 = stoneMassKg / std::max(1.0, liquidDensityKgM3);
        const double stoneVDispM3 = stoneMassKg / std::max(1.0, stoneDensityKgM3);
        outBoatVDispL = boatVDispM3 * 1000.0;
        outStoneVDispL = stoneVDispM3 * 1000.0;
        if (!stoneDropped || poolAreaM2 <= 1e-6) {
            return 0.0;
        }
        return ((stoneVDispM3 - boatVDispM3) / poolAreaM2) * 1000.0;
    }

    // Floating pure ice melting in liquid:
    // - Pure water (rho == 1000): V_melt == V_disp -> delta_h == 0 mm.
    // - Brine (rho > 1000): V_melt = m/1000 > V_disp = m/rho -> water level rises (+delta_h > 0).
    [[nodiscard]] static double EvalFloatingIceMeltDeltaMm(
        double iceMassKg,
        double liquidDensityKgM3,
        double poolAreaM2) noexcept {
        if (poolAreaM2 <= 1e-6 || liquidDensityKgM3 <= 1.0) {
            return 0.0;
        }
        const double vDispM3 = iceMassKg / liquidDensityKgM3;
        const double vMeltM3 = iceMassKg / kWaterDensityKgM3;
        return ((vMeltM3 - vDispM3) / poolAreaM2) * 1000.0;
    }

    // PRJ-06 Hydrometer immersion depth h = m / (rho * S), strictly inverse to liquid density.
    [[nodiscard]] static double EvalHydrometerDepthCm(
        double hydrometerMassG,
        double crossSectionCm2,
        double liquidDensityGCm3) noexcept {
        if (crossSectionCm2 <= 1e-6 || liquidDensityGCm3 <= 1e-6) {
            return 0.0;
        }
        return hydrometerMassG / (liquidDensityGCm3 * crossSectionCm2);
    }
};

} // namespace enjoyclass
