#include "enjoyclass/CurriculumAssetLoader.hpp"

#include <algorithm>
#include <cctype>
#include <cstdio>
#include <cstdlib>
#include <filesystem>
#include <fstream>
#include <sstream>
#include <utility>
#include <variant>

namespace enjoyclass {

namespace {

std::string ReadFileUtf8(const std::filesystem::path& path) {
    std::ifstream in(path, std::ios::binary);
    if (!in) {
        return {};
    }
    std::ostringstream ss;
    ss << in.rdbuf();
    std::string text = ss.str();
    // Strip UTF-8 BOM if present.
    if (text.size() >= 3u &&
        static_cast<unsigned char>(text[0]) == 0xEFu &&
        static_cast<unsigned char>(text[1]) == 0xBBu &&
        static_cast<unsigned char>(text[2]) == 0xBFu) {
        text.erase(0u, 3u);
    }
    return text;
}

void AppendJsonEscaped(std::string& out, std::string_view value) {
    out.push_back('"');
    for (char ch : value) {
        const auto uc = static_cast<unsigned char>(ch);
        switch (ch) {
            case '"': out += "\\\""; break;
            case '\\': out += "\\\\"; break;
            case '\b': out += "\\b"; break;
            case '\f': out += "\\f"; break;
            case '\n': out += "\\n"; break;
            case '\r': out += "\\r"; break;
            case '\t': out += "\\t"; break;
            default:
                if (uc < 0x20u) {
                    char buf[8];
                    std::snprintf(buf, sizeof(buf), "\\u%04x", static_cast<unsigned int>(uc));
                    out += buf;
                } else {
                    out.push_back(ch);
                }
                break;
        }
    }
    out.push_back('"');
}

void AppendUtf8Codepoint(std::string& out, std::uint32_t cp) {
    if (cp <= 0x7Fu) {
        out.push_back(static_cast<char>(cp));
    } else if (cp <= 0x7FFu) {
        out.push_back(static_cast<char>(0xC0u | (cp >> 6u)));
        out.push_back(static_cast<char>(0x80u | (cp & 0x3Fu)));
    } else if (cp <= 0xFFFFu) {
        out.push_back(static_cast<char>(0xE0u | (cp >> 12u)));
        out.push_back(static_cast<char>(0x80u | ((cp >> 6u) & 0x3Fu)));
        out.push_back(static_cast<char>(0x80u | (cp & 0x3Fu)));
    } else if (cp <= 0x10FFFFu) {
        out.push_back(static_cast<char>(0xF0u | (cp >> 18u)));
        out.push_back(static_cast<char>(0x80u | ((cp >> 12u) & 0x3Fu)));
        out.push_back(static_cast<char>(0x80u | ((cp >> 6u) & 0x3Fu)));
        out.push_back(static_cast<char>(0x80u | (cp & 0x3Fu)));
    }
}

bool ParseHex4(std::string_view json, std::size_t pos, std::uint32_t& out) noexcept {
    if (pos + 4u > json.size()) {
        return false;
    }
    std::uint32_t val = 0u;
    for (std::size_t i = 0u; i < 4u; ++i) {
        const char c = json[pos + i];
        std::uint32_t digit = 0u;
        if (c >= '0' && c <= '9') {
            digit = static_cast<std::uint32_t>(c - '0');
        } else if (c >= 'a' && c <= 'f') {
            digit = static_cast<std::uint32_t>(10 + (c - 'a'));
        } else if (c >= 'A' && c <= 'F') {
            digit = static_cast<std::uint32_t>(10 + (c - 'A'));
        } else {
            return false;
        }
        val = (val << 4u) | digit;
    }
    out = val;
    return true;
}

bool SkipWs(std::string_view s, std::size_t& pos) noexcept {
    while (pos < s.size() && std::isspace(static_cast<unsigned char>(s[pos]))) {
        ++pos;
    }
    return pos < s.size();
}

bool ParseString(std::string_view s, std::size_t& pos, std::string& out) {
    if (!SkipWs(s, pos) || s[pos] != '"') {
        return false;
    }
    ++pos;
    out.clear();
    while (pos < s.size()) {
        const char ch = s[pos++];
        if (ch == '"') {
            return true;
        }
        if (ch == '\\') {
            if (pos >= s.size()) {
                return false;
            }
            const char esc = s[pos++];
            switch (esc) {
                case '"': out.push_back('"'); break;
                case '\\': out.push_back('\\'); break;
                case '/': out.push_back('/'); break;
                case 'b': out.push_back('\b'); break;
                case 'f': out.push_back('\f'); break;
                case 'n': out.push_back('\n'); break;
                case 'r': out.push_back('\r'); break;
                case 't': out.push_back('\t'); break;
                case 'u': {
                    std::uint32_t cp = 0u;
                    if (!ParseHex4(s, pos, cp)) {
                        return false;
                    }
                    pos += 4u;
                    AppendUtf8Codepoint(out, cp);
                    break;
                }
                default: out.push_back(esc); break;
            }
        } else {
            out.push_back(ch);
        }
    }
    return false;
}

// Finds the matching closing bracket/brace for an opening '[' or '{' at pos.
std::optional<std::size_t> FindMatchingDelimiter(std::string_view s, std::size_t openPos) noexcept {
    if (openPos >= s.size()) {
        return std::nullopt;
    }
    const char openCh = s[openPos];
    const char closeCh = (openCh == '{') ? '}' : ((openCh == '[') ? ']' : '\0');
    if (closeCh == '\0') {
        return std::nullopt;
    }
    int depth = 0;
    bool inString = false;
    for (std::size_t i = openPos; i < s.size(); ++i) {
        const char ch = s[i];
        if (inString) {
            if (ch == '\\') {
                ++i;
            } else if (ch == '"') {
                inString = false;
            }
            continue;
        }
        if (ch == '"') {
            inString = true;
        } else if (ch == openCh) {
            ++depth;
        } else if (ch == closeCh) {
            --depth;
            if (depth == 0) {
                return i;
            }
        }
    }
    return std::nullopt;
}

std::optional<std::size_t> FindTopLevelField(std::string_view obj, std::string_view key) {
    std::size_t pos = 0u;
    if (!SkipWs(obj, pos) || obj[pos] != '{') {
        return std::nullopt;
    }
    ++pos;
    int depth = 1;
    bool expectKey = true;
    while (pos < obj.size()) {
        if (!SkipWs(obj, pos)) {
            return std::nullopt;
        }
        const char ch = obj[pos];
        if (ch == '"') {
            if (depth == 1 && expectKey) {
                std::string k;
                if (!ParseString(obj, pos, k)) {
                    return std::nullopt;
                }
                if (!SkipWs(obj, pos) || obj[pos] != ':') {
                    return std::nullopt;
                }
                ++pos;
                if (!SkipWs(obj, pos)) {
                    return std::nullopt;
                }
                if (k == key) {
                    return pos;
                }
                expectKey = false;
            } else {
                std::string dummy;
                if (!ParseString(obj, pos, dummy)) {
                    return std::nullopt;
                }
            }
            continue;
        }
        if (ch == '{' || ch == '[') {
            ++depth;
            ++pos;
            continue;
        }
        if (ch == '}' || ch == ']') {
            --depth;
            ++pos;
            if (depth <= 0) {
                return std::nullopt;
            }
            continue;
        }
        if (ch == ',' && depth == 1) {
            expectKey = true;
            ++pos;
            continue;
        }
        ++pos;
    }
    return std::nullopt;
}

bool ExtractTopString(std::string_view obj, std::string_view key, std::string& out) {
    const auto p = FindTopLevelField(obj, key);
    if (!p.has_value()) {
        return false;
    }
    std::size_t pos = *p;
    return ParseString(obj, pos, out);
}

bool ExtractTopInt(std::string_view obj, std::string_view key, int& out) {
    const auto p = FindTopLevelField(obj, key);
    if (!p.has_value()) {
        return false;
    }
    std::size_t pos = *p;
    if (pos >= obj.size() || (!std::isdigit(static_cast<unsigned char>(obj[pos])) && obj[pos] != '-')) {
        return false;
    }
    std::size_t end = pos;
    if (obj[end] == '-') {
        ++end;
    }
    while (end < obj.size() && std::isdigit(static_cast<unsigned char>(obj[end]))) {
        ++end;
    }
    out = std::atoi(std::string(obj.substr(pos, end - pos)).c_str());
    return true;
}

bool ExtractTopStringArray(std::string_view obj, std::string_view key, std::vector<std::string>& out) {
    const auto p = FindTopLevelField(obj, key);
    if (!p.has_value() || obj[*p] != '[') {
        return false;
    }
    const auto closePos = FindMatchingDelimiter(obj, *p);
    if (!closePos.has_value()) {
        return false;
    }
    std::string_view arr = obj.substr(*p + 1u, *closePos - *p - 1u);
    std::size_t pos = 0u;
    out.clear();
    while (SkipWs(arr, pos)) {
        std::string item;
        if (!ParseString(arr, pos, item)) {
            return false;
        }
        out.push_back(std::move(item));
        if (!SkipWs(arr, pos)) {
            break;
        }
        if (arr[pos] == ',') {
            ++pos;
        }
    }
    return true;
}

std::vector<std::string_view> ExtractTopObjectArray(std::string_view obj, std::string_view key) {
    std::vector<std::string_view> slices;
    const auto p = FindTopLevelField(obj, key);
    if (!p.has_value() || obj[*p] != '[') {
        return slices;
    }
    const auto closeArr = FindMatchingDelimiter(obj, *p);
    if (!closeArr.has_value()) {
        return slices;
    }
    std::size_t pos = *p + 1u;
    while (pos < *closeArr) {
        if (!SkipWs(obj, pos) || pos >= *closeArr) {
            break;
        }
        if (obj[pos] == '{') {
            const auto closeObj = FindMatchingDelimiter(obj, pos);
            if (!closeObj.has_value() || *closeObj > *closeArr) {
                break;
            }
            slices.push_back(obj.substr(pos, *closeObj - pos + 1u));
            pos = *closeObj + 1u;
        } else {
            ++pos;
        }
    }
    return slices;
}

std::string Fmt(double value, int precision = 1) {
    char buf[64];
    std::snprintf(buf, sizeof(buf), "%.*f", precision, value);
    return std::string(buf);
}

void ReplaceAll(std::string& text, std::string_view needle, std::string_view replacement) {
    if (needle.empty()) {
        return;
    }
    std::size_t pos = 0u;
    while ((pos = text.find(needle, pos)) != std::string::npos) {
        text.replace(pos, needle.size(), replacement);
        pos += replacement.size();
    }
}

} // namespace

const TagTutorRule* TutorRuleSet::FindTagRule(std::string_view tagId) const noexcept {
    for (const auto& rule : tagRules) {
        if (rule.tagId == tagId) {
            return &rule;
        }
    }
    return nullptr;
}

bool TutorRuleSet::IsHighlightAllowed(std::string_view labId, std::string_view targetId) const noexcept {
    if (labId.empty() || targetId.empty()) {
        return false;
    }
    for (const auto& lh : labHighlights) {
        if (lh.labId == labId) {
            for (const auto& id : lh.allowedIds) {
                if (id == targetId) {
                    return true;
                }
            }
            return false;
        }
    }
    return false;
}

bool TutorRuleSet::ContainsForbiddenPhrase(std::string_view replyText, std::string_view tagId) const noexcept {
    if (replyText.empty()) {
        return false;
    }
    for (const auto& phrase : globalBannedPhrases) {
        if (!phrase.empty() && replyText.find(phrase) != std::string_view::npos) {
            return true;
        }
    }
    if (!tagId.empty()) {
        if (const auto* rule = FindTagRule(tagId); rule != nullptr) {
            for (const auto& phrase : rule->bannedPhrases) {
                if (!phrase.empty() && replyText.find(phrase) != std::string_view::npos) {
                    return true;
                }
            }
        }
    }
    return false;
}

std::size_t CurriculumAssetLoader::LoadTransferJson(std::string_view jsonText) {
    int chapterId = 0;
    ExtractTopInt(jsonText, "chapterId", chapterId);

    const auto itemObjs = ExtractTopObjectArray(jsonText, "items");
    std::size_t added = 0u;
    for (const auto itemObj : itemObjs) {
        TransferQuestionItem item;
        item.chapterId = chapterId;
        if (!ExtractTopString(itemObj, "id", item.itemId) || item.itemId.empty()) {
            continue;
        }
        ExtractTopString(itemObj, "targetTag", item.targetTag);
        ExtractTopString(itemObj, "prompt", item.prompt);
        ExtractTopString(itemObj, "explanation", item.explanation);

        const auto optObjs = ExtractTopObjectArray(itemObj, "options");
        for (const auto optObj : optObjs) {
            TransferOptionItem opt;
            ExtractTopString(optObj, "key", opt.key);
            ExtractTopString(optObj, "text", opt.text);
            std::string outcome;
            ExtractTopString(optObj, "outcome", outcome);
            opt.isPass = (outcome == "pass");
            ExtractTopString(optObj, "mathGapId", opt.mathGapId);
            item.options.push_back(std::move(opt));
        }

        // Deduplicate by itemId when reloading.
        bool replaced = false;
        for (auto& existing : transferItems_) {
            if (existing.itemId == item.itemId) {
                existing = item;
                replaced = true;
                break;
            }
        }
        if (!replaced) {
            transferItems_.push_back(std::move(item));
        }
        ++added;
    }
    return added;
}

bool CurriculumAssetLoader::LoadTutorRulesJson(std::string_view jsonText) {
    TutorRuleSet parsed;
    ExtractTopStringArray(jsonText, "globalBannedPhrases", parsed.globalBannedPhrases);

    const auto highlightObjs = ExtractTopObjectArray(jsonText, "labHighlights");
    for (const auto obj : highlightObjs) {
        LabHighlightRule lh;
        if (ExtractTopString(obj, "labId", lh.labId) && !lh.labId.empty()) {
            ExtractTopStringArray(obj, "allowed", lh.allowedIds);
            parsed.labHighlights.push_back(std::move(lh));
        }
    }

    const auto tagObjs = ExtractTopObjectArray(jsonText, "tagRules");
    for (const auto obj : tagObjs) {
        TagTutorRule tr;
        if (ExtractTopString(obj, "tagId", tr.tagId) && !tr.tagId.empty()) {
            ExtractTopStringArray(obj, "bannedPhrases", tr.bannedPhrases);
            ExtractTopStringArray(obj, "fallbackChips", tr.fallbackChips);
            ExtractTopString(obj, "tier1Template", tr.tier1Template);
            ExtractTopString(obj, "tier2Template", tr.tier2Template);
            ExtractTopString(obj, "tier3Template", tr.tier3Template);
            parsed.tagRules.push_back(std::move(tr));
        }
    }

    if (parsed.tagRules.empty() && parsed.labHighlights.empty()) {
        return false;
    }
    rules_ = std::move(parsed);
    return true;
}

std::size_t CurriculumAssetLoader::LoadCurriculumRoot(const std::string& curriculumRootDir) {
    namespace fs = std::filesystem;
    std::error_code ec;
    const fs::path root(curriculumRootDir);
    if (!fs::exists(root, ec)) {
        return 0u;
    }

    // 1. Load externalized tutor rules for Grade 8 Fall & Spring (merged cleanly).
    TutorRuleSet merged;
    auto mergeRuleFile = [&](const fs::path& rulesPath) {
        if (!fs::is_regular_file(rulesPath, ec)) {
            return;
        }
        const std::string rulesText = ReadFileUtf8(rulesPath);
        if (rulesText.empty()) {
            return;
        }
        TutorRuleSet saved = std::move(rules_);
        rules_ = TutorRuleSet{};
        if (LoadTutorRulesJson(rulesText)) {
            for (auto& phrase : rules_.globalBannedPhrases) {
                if (std::find(merged.globalBannedPhrases.begin(), merged.globalBannedPhrases.end(), phrase) ==
                    merged.globalBannedPhrases.end()) {
                    merged.globalBannedPhrases.push_back(std::move(phrase));
                }
            }
            for (auto& lh : rules_.labHighlights) {
                merged.labHighlights.push_back(std::move(lh));
            }
            for (auto& tr : rules_.tagRules) {
                merged.tagRules.push_back(std::move(tr));
            }
        }
        rules_ = std::move(saved);
    };
    mergeRuleFile(root / "tutor_rules_g8a.json");
    mergeRuleFile(root / "tutor_rules_g8b.json");
    if (!merged.tagRules.empty() || !merged.labHighlights.empty()) {
        rules_ = std::move(merged);
    }

    // 2. Load all transfer/ch*.json files in deterministic sorted order.
    const fs::path transferDir = root / "transfer";
    if (!fs::is_directory(transferDir, ec)) {
        return 0u;
    }
    std::vector<fs::path> files;
    for (const auto& entry : fs::directory_iterator(transferDir, ec)) {
        if (entry.is_regular_file() && entry.path().extension() == ".json") {
            files.push_back(entry.path());
        }
    }
    std::sort(files.begin(), files.end());

    std::size_t loaded = 0u;
    for (const auto& file : files) {
        const std::string text = ReadFileUtf8(file);
        if (!text.empty()) {
            loaded += LoadTransferJson(text);
        }
    }
    return loaded;
}

std::optional<TransferQuestionItem> CurriculumAssetLoader::SelectQuestionForTag(
    std::string_view tagCode,
    std::string_view excludeItemId) const {
    const TransferQuestionItem* fallbackMatch = nullptr;
    for (const auto& item : transferItems_) {
        if (item.targetTag != tagCode) {
            continue;
        }
        if (!excludeItemId.empty() && item.itemId == excludeItemId) {
            if (fallbackMatch == nullptr) {
                fallbackMatch = &item;
            }
            continue;
        }
        return item;
    }
    if (fallbackMatch != nullptr) {
        return *fallbackMatch;
    }
    return std::nullopt;
}

std::vector<TransferQuestionItem> CurriculumAssetLoader::QuestionsForChapter(int chapterId) const {
    std::vector<TransferQuestionItem> out;
    for (const auto& item : transferItems_) {
        if (item.chapterId == chapterId) {
            out.push_back(item);
        }
    }
    return out;
}

std::string CurriculumAssetLoader::RenderTemplate(
    std::string_view tmpl,
    const PhysicsSnapshot& snapshot) {
    std::string out(tmpl);
    if (const auto* ac = std::get_if<AcousticsState>(&snapshot.domainState)) {
        ReplaceAll(out, "{freq_a_hz}", Fmt(ac->channelAFreqHz, 0));
        ReplaceAll(out, "{freq_b_hz}", Fmt(ac->channelBFreqHz, 0));
        ReplaceAll(out, "{sound_speed_ms}", Fmt(ac->soundSpeedMs, 0));
        ReplaceAll(out, "{audible_db}", Fmt(ac->audibleDb, 1));
    } else if (const auto* ch2 = std::get_if<OpticsPhenomenaState>(&snapshot.domainState)) {
        ReplaceAll(out, "{u_cm}", Fmt(ch2->uCm, 0));
        ReplaceAll(out, "{v_cm}", Fmt(ch2->vCm, 0));
        ReplaceAll(out, "{image_height_cm}", Fmt(ch2->imageHeightCm, 0));
        ReplaceAll(out, "{visual_angle_deg}", Fmt(ch2->visualAngleDeg, 1));
        ReplaceAll(out, "{incident_deg}", Fmt(ch2->incidentAngleDeg, 0));
        ReplaceAll(out, "{aperture_mm}", Fmt(ch2->apertureMm, 1));
    } else if (const auto* op = std::get_if<OpticsState>(&snapshot.domainState)) {
        ReplaceAll(out, "{f_cm}", Fmt(op->fCm, 1));
        ReplaceAll(out, "{u_cm}", Fmt(op->uCm, 1));
        ReplaceAll(out, "{v_cm}", Fmt(op->vCm, 1));
        ReplaceAll(out, "{screen_x_cm}", Fmt(op->screenXCm, 1));
    } else if (const auto* th = std::get_if<ThermalState>(&snapshot.domainState)) {
        ReplaceAll(out, "{temp_c}", Fmt(th->tempC, 1));
        ReplaceAll(out, "{delta_t_c}", Fmt(th->deltaTC, 1));
        ReplaceAll(out, "{pressure_kpa}", Fmt(th->pressureKpa, 1));
    } else if (const auto* kin = std::get_if<KinematicsState>(&snapshot.domainState)) {
        ReplaceAll(out, "{s_m}", Fmt(kin->sM, 1));
        ReplaceAll(out, "{v_ms}", Fmt(kin->vMs, 1));
        ReplaceAll(out, "{t_s}", Fmt(kin->tSec, 1));
    } else if (const auto* ds = std::get_if<DensityState>(&snapshot.domainState)) {
        ReplaceAll(out, "{mass_g}", Fmt(ds->massG, 1));
        ReplaceAll(out, "{vol_cm3}", Fmt(ds->volCm3, 1));
        ReplaceAll(out, "{density_gcm3}", Fmt(ds->densityGCm3, 2));
        ReplaceAll(out, "{weight_n}", Fmt(ds->weightN, 2));
        ReplaceAll(out, "{measured_mass_g}", Fmt(ds->measuredMassG, 1));
        ReplaceAll(out, "{measured_vol_cm3}", Fmt(ds->measuredVolCm3, 1));
        ReplaceAll(out, "{measured_density_gcm3}", Fmt(ds->measuredDensityGCm3, 2));
    } else if (const auto* mc = std::get_if<MechanicsState>(&snapshot.domainState)) {
        ReplaceAll(out, "{slope_deg}", Fmt(mc->slopeDeg, 0));
        ReplaceAll(out, "{mu}", Fmt(mc->mu, 2));
        ReplaceAll(out, "{pull_n}", Fmt(mc->pullN, 1));
        ReplaceAll(out, "{friction_n}", Fmt(mc->frictionN, 1));
        ReplaceAll(out, "{normal_n}", Fmt(mc->normalN, 1));
        ReplaceAll(out, "{v_ms}", Fmt(mc->vMs, 1));
        ReplaceAll(out, "{mass_kg}", Fmt(mc->massKg, 1));
        ReplaceAll(out, "{accel_mag}", Fmt(mc->accelMag, 2));
    } else if (const auto* fb = std::get_if<FluidBuoyancyState>(&snapshot.domainState)) {
        ReplaceAll(out, "{weight_n}", Fmt(fb->weightN, 1));
        ReplaceAll(out, "{press_n}", Fmt(fb->pressN, 1));
        ReplaceAll(out, "{depth_cm}", Fmt(fb->subMode == "buoyancy_depth" ? fb->winchDepthCm : fb->depthCm, 1));
        ReplaceAll(out, "{pressure_pa}", Fmt(fb->pressurePa, 0));
        ReplaceAll(out, "{p_out_kpa}", Fmt(fb->pOutKpa, 1));
        ReplaceAll(out, "{p_in_kpa}", Fmt(fb->pInKpa, 1));
        ReplaceAll(out, "{f_buoy_n}", Fmt(fb->fBuoyN, 2));
        ReplaceAll(out, "{v_disp_l}", Fmt(fb->vDispL, 2));
        ReplaceAll(out, "{boat_vdisp_l}", Fmt(fb->boatVDispL, 2));
        ReplaceAll(out, "{stone_vdisp_l}", Fmt(fb->stoneVDispL, 2));
    } else if (const auto* mu = std::get_if<MicroCosmicState>(&snapshot.domainState)) {
        ReplaceAll(out, "{log_scale}", Fmt(mu->logScale, 0));
        ReplaceAll(out, "{rub_count}", std::to_string(mu->rubCount));
        ReplaceAll(out, "{total_electrons}", std::to_string(mu->totalElectrons));
        ReplaceAll(out, "{rod_dist_cm}", Fmt(mu->rodDistCm, 1));
    }
    return out;
}

std::string CurriculumAssetLoader::SerializeTransferItemJson(const TransferQuestionItem& item) {
    std::string out;
    out.reserve(512u);
    out += "{\"chapter_id\":";
    out += std::to_string(item.chapterId);
    out += ",\"id\":";
    AppendJsonEscaped(out, item.itemId);
    out += ",\"target_tag\":";
    AppendJsonEscaped(out, item.targetTag);
    out += ",\"prompt\":";
    AppendJsonEscaped(out, item.prompt);
    out += ",\"explanation\":";
    AppendJsonEscaped(out, item.explanation);
    out += ",\"options\":[";
    for (std::size_t i = 0u; i < item.options.size(); ++i) {
        if (i > 0u) {
            out.push_back(',');
        }
        out += "{\"key\":";
        AppendJsonEscaped(out, item.options[i].key);
        out += ",\"text\":";
        AppendJsonEscaped(out, item.options[i].text);
        out += ",\"pass\":";
        out += item.options[i].isPass ? "true" : "false";
        out += ",\"math_gap_id\":";
        AppendJsonEscaped(out, item.options[i].mathGapId);
        out.push_back('}');
    }
    out += "]}";
    return out;
}

} // namespace enjoyclass
