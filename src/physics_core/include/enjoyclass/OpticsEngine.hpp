#pragma once

#include <cstdint>
#include <string>
#include <string_view>

#include "enjoyclass/ILabEngine.hpp"

namespace enjoyclass {

enum class LensRegime : std::uint8_t {
    Beyond2F = 0,       // u > 2f: real, inverted, diminished (camera)
    At2F = 1,           // u == 2f: real, inverted, equal size (focal calibration)
    BetweenFAnd2F = 2,  // f < u < 2f: real, inverted, magnified (projector)
    AtFocus = 3,        // u == f: parallel refracted rays, no image
    WithinF = 4,        // u < f: virtual, upright, magnified (magnifier, v < 0)
};

enum class LensBlockMask : std::uint8_t {
    None = 0,
    TopHalf = 1,
    BottomHalf = 2,
    Center = 3,
};

struct LensImagingResult {
    double fCm = 10.0;
    double uCm = 25.0;
    double vCm = 16.67;         // Positive for real image, negative for virtual image, 0 when at focus
    double magnification = 0.0; // m = -v / u (negative = inverted, positive = upright)
    double screenXCm = 16.67;
    double blurRadius = 0.0;    // 0 at sharp real focus; grows linearly with |screenXCm - vCm|
    LensRegime regime = LensRegime::Beyond2F;
    bool isAtFocus = false;
    bool isReal = true;
    bool screenHasRealImage = true;
    std::uint32_t raysTotal = 20u;
    std::uint32_t raysReachingImage = 20u;
    double imageBrightnessRatio = 1.0;
    double imageCompleteness = 1.0; // Always 1.0 for partial aperture blocking when an image forms
    std::string_view imageTypeCode = "real_inverted_diminished";
};

// Deterministic Chapter 3 Convex Lens Engine (Thin-Lens Gaussian Imaging + Aperture Ray Blocking).
class OpticsEngine final : public ILabEngine {
public:
    static constexpr double kDefaultRaysTotal = 20.0;
    static constexpr double kFocusEpsilonCm = 0.25;
    static constexpr double kTwoFEpsilonCm = 0.40;
    static constexpr double kDefocusBlurSlope = 0.22;

    OpticsEngine();

    // ILabEngine unified contract
    [[nodiscard]] std::string_view ChapterId() const noexcept override { return "g8a_ch03"; }
    [[nodiscard]] std::string_view LabId() const noexcept override { return "ch03_convex_lens"; }
    void Reset() override;
    LabDispatchResult DispatchAction(
        const ActionEvent& action,
        MisconceptionEngine* misconceptions = nullptr) override;
    [[nodiscard]] PhysicsSnapshot Snapshot(
        const MisconceptionEngine* misconceptions = nullptr) const override;

    // Direct deterministic configuration
    void Configure(double fCm, double uCm, double screenXCm) noexcept;
    void SetFocalLength(double fCm) noexcept;
    void SetObjectDistance(double uCm) noexcept;
    void SetScreenPosition(double screenXCm) noexcept;
    void AutoFocusScreen() noexcept;
    void SetBlockMask(LensBlockMask mask) noexcept { blockMask_ = mask; }
    void SetRayOverlay(bool enabled) noexcept { rayOverlayOn_ = enabled; }
    void SetEyeView(bool enabled) noexcept { eyeViewOn_ = enabled; }

    [[nodiscard]] LensImagingResult Evaluate() const noexcept;
    [[nodiscard]] static LensImagingResult EvaluateThinLens(
        double fCm,
        double uCm,
        double screenXCm,
        LensBlockMask mask = LensBlockMask::None,
        std::uint32_t raysTotal = 20u) noexcept;

    [[nodiscard]] OpticsState BuildOpticsState() const;

    // Compact <= 512B JSON snapshot for AeroGUI2 UiDataBus slots.
    [[nodiscard]] std::string BuildCompactSnapshotJson(
        InquiryStage stage,
        MisconceptionTag activeTag) const;

private:
    double fCm_ = 10.0;
    double uCm_ = 25.0;
    double screenXCm_ = 16.67;
    LensBlockMask blockMask_ = LensBlockMask::None;
    bool rayOverlayOn_ = false;
    bool eyeViewOn_ = false;
    std::uint32_t raysTotal_ = 20u;
    PhysicsSnapshot sessionSnapshot_{};
};

} // namespace enjoyclass
