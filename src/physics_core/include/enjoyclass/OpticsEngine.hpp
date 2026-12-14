#pragma once

#include <cstdint>
#include <string>
#include <string_view>

#include "enjoyclass/ILabEngine.hpp"

namespace enjoyclass {

enum class OpticsLabMode : std::uint8_t {
    ConvexLens = 0,           // ch03_convex_lens (Chapter 3)
    PlaneMirror = 1,          // ch02_plane_mirror (Chapter 2 Exp 1)
    ReflectionProtractor = 2, // ch02_reflection_protractor (Chapter 2 Exp 2)
    PinholeShadow = 3,        // ch02_pinhole_shadow (Chapter 2 Exp 3)
    DispersionColor = 4,      // ch02_dispersion_color (Chapter 2 Exp 4)
};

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

// Chapter 2 Exp 1: Dual-perspective plane mirror result
struct PlaneMirrorResult {
    double objectHeightCm = 160.0;
    double imageHeightCm = 160.0; // Always equals objectHeightCm
    double uCm = 80.0;
    double vCm = 80.0;            // Always equals uCm
    double mirrorTiltDeg = 90.0;
    double visualAngleDeg = 53.1; // 2 * atan(h / (2 * (u + v))) in degrees
    bool screenHasImage = false;  // Virtual image cannot form on screen
    bool coincidesOnTable = true; // True only when glass plate is upright (~90 deg)
};

// Chapter 2 Exp 2: Law of reflection & rotating mirror result
struct ReflectionResult {
    double surfaceAngleDeg = 30.0;        // Angle between incident ray and mirror surface
    double incidentAngleDeg = 60.0;       // Angle between incident ray and normal (0 deg axis)
    double reflectedAngleDeg = 60.0;      // Always equals incidentAngleDeg
    double mirrorRotationDeg = 0.0;       // Mirror rotation delta_theta
    double normalRotationDeg = 0.0;       // Normal rotates by delta_theta
    double reflectedDeflectionDeg = 0.0;  // Reflected ray rotates by 2 * delta_theta
    bool screenFolded = false;
    bool coplanarVisible = true;          // False when right half-screen is folded back
    bool diffuseSurface = false;          // True for rough paper (each micro-facet still obeys r = i)
};

// Chapter 2 Exp 3: Pinhole aperture sweep & shadow contrast result
struct PinholeResult {
    double apertureMm = 2.0;
    double uCm = 20.0;
    double vCm = 30.0;
    double imageMagnification = 1.5; // v / u by similar triangles
    double blurFactor = 0.02;        // [0, 1] monotonic with apertureMm
    bool imageInverted = true;
    bool shapeIndependentOfAperture = true; // True for sharp pinhole (apertureMm <= 8 mm)
    std::string_view regimeCode = "sharp_pinhole_image";
};

// Chapter 2 Exp 4: Prism dispersion & object color filter result
struct DispersionColorResult {
    bool prismActive = true;
    bool secondPrismRecombine = false;
    double redDeviationDeg = 37.2;
    double violetDeviationDeg = 41.8;
    std::uint8_t illuminationR = 255u;
    std::uint8_t illuminationG = 255u;
    std::uint8_t illuminationB = 255u;
    std::string_view perceivedColor = "red";
};

// Deterministic Chapter 2 (Light Phenomena) & Chapter 3 (Convex Lens) Optics Engine.
class OpticsEngine final : public ILabEngine {
public:
    static constexpr double kDefaultRaysTotal = 20.0;
    static constexpr double kFocusEpsilonCm = 0.25;
    static constexpr double kTwoFEpsilonCm = 0.40;
    static constexpr double kDefocusBlurSlope = 0.22;

    explicit OpticsEngine(OpticsLabMode mode = OpticsLabMode::ConvexLens);

    // ILabEngine unified contract
    [[nodiscard]] std::string_view ChapterId() const noexcept override;
    [[nodiscard]] std::string_view LabId() const noexcept override;
    void Reset() override;
    LabDispatchResult DispatchAction(
        const ActionEvent& action,
        MisconceptionEngine* misconceptions = nullptr) override;
    [[nodiscard]] PhysicsSnapshot Snapshot(
        const MisconceptionEngine* misconceptions = nullptr) const override;

    void SetLabMode(OpticsLabMode mode) noexcept;
    [[nodiscard]] OpticsLabMode LabMode() const noexcept { return labMode_; }

    // Chapter 3 Convex Lens direct deterministic configuration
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

    // Chapter 2 Light Phenomena deterministic evaluators
    [[nodiscard]] static PlaneMirrorResult EvaluatePlaneMirror(
        double objectHeightCm,
        double uCm,
        double mirrorTiltDeg = 90.0) noexcept;

    [[nodiscard]] static ReflectionResult EvaluateReflection(
        double surfaceAngleDeg,
        double mirrorRotationDeg = 0.0,
        bool screenFolded = false,
        bool diffuseSurface = false) noexcept;

    [[nodiscard]] static PinholeResult EvaluatePinhole(
        double apertureMm,
        double uCm,
        double vCm) noexcept;

    [[nodiscard]] static DispersionColorResult EvaluateDispersionColor(
        std::uint8_t illuminationR,
        std::uint8_t illuminationG,
        std::uint8_t illuminationB,
        std::string_view objectBaseColor,
        bool prismActive = true,
        bool secondPrismRecombine = false) noexcept;

    [[nodiscard]] PlaneMirrorResult CurrentPlaneMirror() const noexcept;
    [[nodiscard]] ReflectionResult CurrentReflection() const noexcept;
    [[nodiscard]] PinholeResult CurrentPinhole() const noexcept;
    [[nodiscard]] DispersionColorResult CurrentDispersionColor() const noexcept;

    [[nodiscard]] OpticsState BuildOpticsState() const;
    [[nodiscard]] OpticsPhenomenaState BuildOpticsPhenomenaState() const;

    // Compact <= 512B JSON snapshot for AeroGUI2 UiDataBus slots.
    [[nodiscard]] std::string BuildCompactSnapshotJson(
        InquiryStage stage,
        MisconceptionTag activeTag) const;

private:
    OpticsLabMode labMode_ = OpticsLabMode::ConvexLens;

    // Chapter 3 Convex Lens state
    double fCm_ = 10.0;
    double uCm_ = 25.0;
    double screenXCm_ = 16.67;
    LensBlockMask blockMask_ = LensBlockMask::None;
    bool rayOverlayOn_ = false;
    bool eyeViewOn_ = false;
    std::uint32_t raysTotal_ = 20u;

    // Chapter 2 Exp 1: Plane Mirror state
    double mirrorObjectHeightCm_ = 160.0;
    double mirrorUCm_ = 80.0;
    double mirrorMinObservedUCm_ = 80.0;
    double mirrorMaxObservedUCm_ = 80.0;
    double mirrorTiltDeg_ = 90.0;

    // Chapter 2 Exp 2: Reflection Protractor state
    double reflectSurfaceAngleDeg_ = 30.0;
    double reflectMirrorRotDeg_ = 0.0;
    bool reflectScreenFolded_ = false;
    bool reflectDiffuseSurface_ = false;

    // Chapter 2 Exp 3: Pinhole & Shadow state
    double pinholeApertureMm_ = 2.0;
    double pinholeMinApertureMm_ = 2.0;
    double pinholeMaxApertureMm_ = 2.0;
    double pinholeUCm_ = 20.0;
    double pinholeVCm_ = 30.0;
    std::string pinholeShape_ = "triangle";
    bool pinholeShadowCompare_ = false;

    // Chapter 2 Exp 4: Dispersion & Color state
    bool prismActive_ = true;
    bool secondPrismRecombine_ = false;
    std::uint8_t illumR_ = 255u;
    std::uint8_t illumG_ = 255u;
    std::uint8_t illumB_ = 255u;
    std::string objectBaseColor_ = "red";

    PhysicsSnapshot sessionSnapshot_{};
};

} // namespace enjoyclass
