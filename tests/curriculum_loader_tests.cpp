#include <cstdlib>
#include <iostream>
#include <string>

#include "enjoyclass/CurriculumAssetLoader.hpp"
#include "enjoyclass/PhysicsSnapshot.hpp"

namespace {

void Require(bool condition, const char* message) {
    if (!condition) {
        std::cerr << "[FAIL] " << message << "\n";
        std::exit(1);
    }
}

} // namespace

int main() {
    using namespace enjoyclass;

    CurriculumAssetLoader loader;
    const std::string root = std::string(ENJOYCLASS_CURRICULUM_ROOT);
    const std::size_t loadedCount = loader.LoadCurriculumRoot(root);

    // 1. All 86 transfer items (32 G8A + 54 G8B) across 10 chapters loaded from real Resources/curriculum/transfer/*.json
    Require(loadedCount == 86u, "expected 86 transfer items across 10 chapters (32 G8A + 54 G8B)");
    Require(loader.TransferItems().size() == 86u, "stored transfer item count == 86");
    Require(loader.QuestionsForChapter(1).size() == 6u, "Ch1 has 6 transfer items");
    Require(loader.QuestionsForChapter(2).size() == 8u, "Ch2 has 8 transfer items");
    Require(loader.QuestionsForChapter(3).size() == 6u, "Ch3 has 6 transfer items");
    Require(loader.QuestionsForChapter(4).size() == 6u, "Ch4 has 6 transfer items");
    Require(loader.QuestionsForChapter(5).size() == 6u, "Ch5 has 6 transfer items");
    Require(loader.QuestionsForChapter(6).size() == 9u, "Ch6 has 9 transfer items");
    Require(loader.QuestionsForChapter(7).size() == 9u, "Ch7 has 9 transfer items");
    Require(loader.QuestionsForChapter(8).size() == 9u, "Ch8 has 9 transfer items");
    Require(loader.QuestionsForChapter(9).size() == 18u, "Ch9 has 18 transfer items");
    Require(loader.QuestionsForChapter(10).size() == 9u, "Ch10 has 9 transfer items");

    // 2. Non-repeating isomorphic question rotation on retest
    const auto q1 = loader.SelectQuestionForTag("M_MOTION_GRAPH_CONFUSE");
    Require(q1.has_value(), "SelectQuestionForTag returns first Ch5 graph item");
    const auto q2 = loader.SelectQuestionForTag("M_MOTION_GRAPH_CONFUSE", q1->itemId);
    Require(q2.has_value() && q2->itemId != q1->itemId, "retest rotates to a different Ch5 graph item");

    const auto qColor = loader.SelectQuestionForTag("M_OPT_COLOR_DISPERSION");
    Require(qColor.has_value() && qColor->itemId == "tr_ch2_dispersion_color_01",
            "M_OPT_COLOR_DISPERSION maps cleanly to transfer question");
    const auto qColor2 = loader.SelectQuestionForTag("M_OPT_COLOR_DISPERSION", qColor->itemId);
    Require(qColor2.has_value() && qColor2->itemId == "tr_ch2_dispersion_color_02",
            "M_OPT_COLOR_DISPERSION rotates to second isomorphic question");
    const std::string qJson = CurriculumAssetLoader::SerializeTransferItemJson(*qColor);
    Require(qJson.find("\"target_tag\":\"M_OPT_COLOR_DISPERSION\"") != std::string::npos, "serialized JSON has target_tag");
    Require(qJson.find("\"math_gap_id\":\"math_rgb_set_filter\"") != std::string::npos, "serialized JSON preserves math_gap_id");

    // 3. Merged tutor_rules_g8a.json + tutor_rules_g8b.json cover all 33 misconception tags & lab whitelists
    Require(loader.HasLoadedRules(), "merged tutor_rules_g8a + g8b loaded");
    Require(loader.Rules().tagRules.size() == 33u, "merged tutor rules define all 33 misconception tags (15 G8A + 18 G8B)");
    Require(loader.Rules().IsHighlightAllowed("ch09_buoyancy_depth", "fbuoy_h_chart"), "G8B highlight whitelist allows fbuoy_h_chart");
    Require(loader.Rules().IsHighlightAllowed("ch03_convex_lens", "lens_lower_rays"), "data-driven highlight whitelist allows lens_lower_rays");
    Require(!loader.Rules().IsHighlightAllowed("ch03_convex_lens", "fake_widget"), "data-driven highlight whitelist rejects fake_widget");
    Require(loader.Rules().ContainsForbiddenPhrase("结论：标准答案是B", "M_LENS_HALF_BLOCK"), "global banned phrase caught");
    Require(loader.Rules().ContainsForbiddenPhrase("其实像仍然完整，只是变暗。", "M_LENS_HALF_BLOCK"), "tag banned phrase caught");

    // 4. Snapshot-grounded template interpolation
    const auto* ch2Rule = loader.Rules().FindTagRule("M_OPT_MIRROR_SIZE");
    Require(ch2Rule != nullptr && !ch2Rule->tier1Template.empty(), "M_OPT_MIRROR_SIZE template loaded");
    PhysicsSnapshot snap;
    snap.chapterId = "g8a_ch02";
    snap.labId = "ch02_plane_mirror";
    OpticsPhenomenaState pm;
    pm.subMode = "plane_mirror";
    pm.uCm = 240.0;
    pm.imageHeightCm = 160.0;
    pm.visualAngleDeg = 18.9;
    snap.domainState = pm;

    const std::string rendered = CurriculumAssetLoader::RenderTemplate(ch2Rule->tier1Template, snap);
    Require(rendered.find("240 cm") != std::string::npos, "rendered template interpolates {u_cm}");
    Require(rendered.find("160 cm") != std::string::npos, "rendered template interpolates {image_height_cm}");
    Require(rendered.find('{') == std::string::npos, "no unresolved placeholders remain");

    std::cout << "enjoyclass_curriculum_loader_tests passed (86 transfer items, 33 data-driven tag rules, template rendering verified).\n";
    return 0;
}
