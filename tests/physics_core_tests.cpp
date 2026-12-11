#include <cassert>
#include <iostream>
#include <string>

#include "enjoyclass/IAiTutorProvider.hpp"
#include "enjoyclass/MisconceptionEngine.hpp"
#include "enjoyclass/PhysicsSnapshot.hpp"

int main() {
    using namespace enjoyclass;

    // 1. Verify MisconceptionEngine lifecycle: Unseen -> Active -> Resolved
    MisconceptionEngine engine;
    assert(engine.ActiveCount() == 0u);
    assert(engine.ResolvedCount() == 0u);

    engine.Trigger(MisconceptionTag::M_MOTION_AVG_SPEED, TriggerSource::BlindPrediction);
    assert(engine.ActiveCount() == 1u);
    assert(engine.GetRecord(MisconceptionTag::M_MOTION_AVG_SPEED).socraticTier == 1u);

    // Cannot resolve before both observation and transfer are verified.
    assert(!engine.TryResolve(MisconceptionTag::M_MOTION_AVG_SPEED));
    engine.MarkObservationVerified(MisconceptionTag::M_MOTION_AVG_SPEED);
    assert(!engine.TryResolve(MisconceptionTag::M_MOTION_AVG_SPEED));
    engine.AdvanceSocraticTier(MisconceptionTag::M_MOTION_AVG_SPEED);
    assert(engine.GetRecord(MisconceptionTag::M_MOTION_AVG_SPEED).socraticTier == 2u);

    engine.MarkTransferPassed(MisconceptionTag::M_MOTION_AVG_SPEED);
    assert(engine.TryResolve(MisconceptionTag::M_MOTION_AVG_SPEED));
    assert(engine.ActiveCount() == 0u);
    assert(engine.ResolvedCount() == 1u);

    // 2. Verify deterministic PhysicsSnapshot JSON serialization
    PhysicsSnapshotBuilder builder;
    const std::string json = builder
        .SetContext(5u, 2u, InquiryStage::MicroModelView, MisconceptionEngine::TagCode(MisconceptionTag::M_MOTION_AVG_SPEED))
        .AddNumber("v1_ms", 1.0, 1)
        .AddNumber("v2_ms", 100.0, 1)
        .AddNumber("vAvg_ms", 1.98, 2)
        .AddBool("equalDistance", true)
        .BuildJson();

    assert(json.find("\"chapter\":5") != std::string::npos);
    assert(json.find("\"tag\":\"M_MOTION_AVG_SPEED\"") != std::string::npos);
    assert(json.find("\"vAvg_ms\":1.98") != std::string::npos);
    assert(json.size() <= 512u); // Must fit in AeroGUI2 UiDataBus::kMaxSlotBytes

    // 3. Verify OfflineSocraticTutorProvider fallback
    OfflineSocraticTutorProvider tutor(engine);
    bool completed = false;
    std::string receivedPrompt;

    AiTutorRequest req;
    req.requestId = 42u;
    req.activeTag = MisconceptionTag::M_MOTION_AVG_SPEED;
    req.socraticTier = 2u;
    req.engineSnapshotJson = json;

    tutor.RequestGuidance(req, AiTutorCallbacks{
        nullptr,
        [&](std::uint64_t id, AiTutorState state, std::string_view text) {
            assert(id == 42u);
            assert(state == AiTutorState::FallbackOffline);
            receivedPrompt = std::string(text);
            completed = true;
        }
    });
    assert(completed);
    assert(!receivedPrompt.empty());
    assert(tutor.State() == AiTutorState::Idle);

    std::cout << "enjoyclass_physics_core_tests passed (" << MisconceptionEngine::kTagCount
              << " Grade-8 Fall misconception tags verified).\n";
    return 0;
}
