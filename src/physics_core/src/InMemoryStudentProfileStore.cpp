#include "enjoyclass/InMemoryStudentProfileStore.hpp"

#include <algorithm>
#include <cstdio>
#include <cstdlib>

#include "enjoyclass/CurriculumGraph.hpp"

namespace enjoyclass {

namespace {

int BookPriorityRank(MisconceptionStatus status) noexcept {
    switch (status) {
        case MisconceptionStatus::Relapsed: return 0;
        case MisconceptionStatus::Active: return 1;
        case MisconceptionStatus::Verifying: return 2;
        case MisconceptionStatus::Resolved: return 3;
        case MisconceptionStatus::Unseen: return 4;
    }
    return 4;
}

std::string_view RecommendedLabForTag(MisconceptionTag tag) noexcept {
    switch (tag) {
        case MisconceptionTag::M_SOUND_PITCH_LOUDNESS:
            return "ch01_oscilloscope";
        case MisconceptionTag::M_SOUND_SPEED_LOUDNESS:
        case MisconceptionTag::M_SOUND_STOP_VIBRATION:
            return "ch01_echo_vacuum";
        case MisconceptionTag::M_OPT_MIRROR_SIZE:
            return "ch02_plane_mirror";
        case MisconceptionTag::M_OPT_REFLECT_ANGLE:
            return "ch02_reflection_protractor";
        case MisconceptionTag::M_OPT_SHADOW_IMAGE:
            return "ch02_pinhole_shadow";
        case MisconceptionTag::M_OPT_COLOR_DISPERSION:
            return "ch02_dispersion_color";
        case MisconceptionTag::M_LENS_HALF_BLOCK:
        case MisconceptionTag::M_LENS_VIRTUAL_UNSEEN:
        case MisconceptionTag::M_OPT_REFRACT_ALWAYS_NORMAL:
            return "ch03_convex_lens";
        case MisconceptionTag::M_PHASE_WHITE_GAS:
            return "ch04_white_gas";
        case MisconceptionTag::M_PHASE_TEMP_RISE:
            return "ch04_crystal_melt";
        case MisconceptionTag::M_PHASE_BOIL_AT_100:
            return "ch04_double_cup";
        case MisconceptionTag::M_MOTION_AVG_SPEED:
            return "ch05_avg_speed_race";
        case MisconceptionTag::M_MOTION_GRAPH_CONFUSE:
            return "ch05_dual_graph";
        case MisconceptionTag::M_PROP_MASS_INVARIANT:
            return "ch06_balance_measure";
        case MisconceptionTag::M_PROP_DENSITY_FORMULA:
            return "ch06_density_cut";
        case MisconceptionTag::M_PROP_DENSITY_ERROR:
            return "ch06_density_error";
        case MisconceptionTag::M_FORCE_GRAVITY_PERP:
            return "ch07_gravity_slope";
        case MisconceptionTag::M_FORCE_FRIC_RESIST:
        case MisconceptionTag::M_FORCE_FRIC_SPEED:
            return "ch07_friction_bench";
        case MisconceptionTag::M_FORCE_BALANCE_PAIR:
            return "ch08_balance_pair";
        case MisconceptionTag::M_MOTION_FORCE_KEEP:
            return "ch08_galileo_track";
        case MisconceptionTag::M_MOTION_INERTIA_FORCE:
            return "ch08_inertia_brake";
        case MisconceptionTag::M_PRES_FORCE_EQUALS_G:
            return "ch09_solid_pressure";
        case MisconceptionTag::M_PRES_SHAPE_WEIGHT:
            return "ch09_liquid_vessels";
        case MisconceptionTag::M_PRES_ATMOS_SUCK:
            return "ch09_atmos_pressure";
        case MisconceptionTag::M_BUOY_DEPTH_INCREASE:
            return "ch09_buoyancy_depth";
        case MisconceptionTag::M_BUOY_FLOAT_BIGGER:
        case MisconceptionTag::M_BUOY_STONE_BOAT:
            return "ch09_float_boat";
        case MisconceptionTag::M_ATOM_DUST_MOLECULE:
            return "ch10_molecule_zoom";
        case MisconceptionTag::M_ATOM_FRIC_CREATE:
        case MisconceptionTag::M_ATOM_ATTRACT_OPPOSITE:
            return "ch10_electrostatic";
        default:
            return "ch05_dual_graph";
    }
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

std::vector<std::string_view> SplitTabs(std::string_view line) {
    std::vector<std::string_view> cols;
    std::size_t start = 0u;
    for (std::size_t i = 0u; i <= line.size(); ++i) {
        if (i == line.size() || line[i] == '\t') {
            cols.push_back(line.substr(start, i - start));
            start = i + 1u;
        }
    }
    return cols;
}

std::string UnescapeLegacyField(std::string_view raw) {
    std::string out;
    out.reserve(raw.size());
    for (std::size_t i = 0u; i < raw.size(); ++i) {
        if (raw[i] == '%' && i + 1u < raw.size()) {
            const char next = raw[i + 1u];
            if (next == 'n') {
                out.push_back('\n');
                ++i;
                continue;
            }
            if (next == 't') {
                out.push_back('\t');
                ++i;
                continue;
            }
            if (next == '%') {
                out.push_back('%');
                ++i;
                continue;
            }
        }
        out.push_back(raw[i]);
    }
    return out;
}

int ParseIntSafe(std::string_view s) noexcept {
    if (s.empty()) {
        return 0;
    }
    return std::atoi(std::string(s).c_str());
}

} // namespace

MisconceptionBookSummary AssembleMisconceptionBook(
    std::string_view studentId,
    const std::vector<PersistedMisconceptionRecord>& misconceptions,
    const std::vector<TransferAttemptRecord>& attempts) {
    MisconceptionBookSummary book;
    book.studentId = std::string(studentId);

    for (const auto& rec : misconceptions) {
        if (rec.status == MisconceptionStatus::Unseen) {
            continue;
        }
        switch (rec.status) {
            case MisconceptionStatus::Relapsed: ++book.relapsedCount; break;
            case MisconceptionStatus::Active: ++book.activeCount; break;
            case MisconceptionStatus::Verifying: ++book.verifyingCount; break;
            case MisconceptionStatus::Resolved: ++book.resolvedCount; break;
            case MisconceptionStatus::Unseen: break;
        }

        MisconceptionBookItem item;
        item.tagCode = rec.tagCode;
        item.status = rec.status;
        item.lastTriggerSource = rec.lastTriggerSource;
        item.triggerCount = rec.triggerCount;
        item.relapseCount = rec.relapseCount;

        if (const auto parsed = MisconceptionEngine::TagFromCode(rec.tagCode); parsed.has_value()) {
            const auto& link = CurriculumGraph::ForTag(*parsed);
            item.chapter = link.chapter;
            item.mathLinkId = std::string(link.mathLinkId);
            item.mathProbeCue = std::string(link.mathProbeCue);
            item.recommendedLabId = std::string(RecommendedLabForTag(*parsed));
        }
        book.items.push_back(std::move(item));
    }

    std::stable_sort(
        book.items.begin(),
        book.items.end(),
        [](const MisconceptionBookItem& a, const MisconceptionBookItem& b) {
            const int ra = BookPriorityRank(a.status);
            const int rb = BookPriorityRank(b.status);
            if (ra != rb) {
                return ra < rb;
            }
            if (a.relapseCount != b.relapseCount) {
                return a.relapseCount > b.relapseCount;
            }
            return a.chapter < b.chapter;
        });

    for (const auto& att : attempts) {
        if (att.passed || att.mathGapId.empty()) {
            continue;
        }
        bool updated = false;
        for (auto& gap : book.mathGaps) {
            if (gap.mathGapId == att.mathGapId) {
                gap.missCount += 1u;
                updated = true;
                break;
            }
        }
        if (!updated) {
            book.mathGaps.push_back(MathGapSummary{att.mathGapId, 1u});
        }
    }

    std::stable_sort(
        book.mathGaps.begin(),
        book.mathGaps.end(),
        [](const MathGapSummary& a, const MathGapSummary& b) {
            return a.missCount > b.missCount;
        });

    return book;
}

std::string SerializeMisconceptionBookJson(const MisconceptionBookSummary& book) {
    std::string out;
    out.reserve(512u);
    out += "{\"student_id\":";
    AppendJsonEscaped(out, book.studentId);
    out += ",\"counts\":{\"relapsed\":";
    out += std::to_string(book.relapsedCount);
    out += ",\"active\":";
    out += std::to_string(book.activeCount);
    out += ",\"verifying\":";
    out += std::to_string(book.verifyingCount);
    out += ",\"resolved\":";
    out += std::to_string(book.resolvedCount);
    out += "},\"items\":[";

    for (std::size_t i = 0u; i < book.items.size(); ++i) {
        if (i > 0u) {
            out.push_back(',');
        }
        const auto& it = book.items[i];
        out += "{\"tag_id\":";
        AppendJsonEscaped(out, it.tagCode);
        out += ",\"chapter\":";
        out += std::to_string(static_cast<unsigned int>(it.chapter));
        out += ",\"state\":";
        AppendJsonEscaped(out, StatusCode(it.status));
        out += ",\"last_trigger\":";
        AppendJsonEscaped(out, TriggerSourceCode(it.lastTriggerSource));
        out += ",\"trigger_count\":";
        out += std::to_string(it.triggerCount);
        out += ",\"relapse_count\":";
        out += std::to_string(it.relapseCount);
        out += ",\"math_link_id\":";
        AppendJsonEscaped(out, it.mathLinkId);
        out += ",\"math_probe_cue\":";
        AppendJsonEscaped(out, it.mathProbeCue);
        out += ",\"recommended_lab_id\":";
        AppendJsonEscaped(out, it.recommendedLabId);
        out.push_back('}');
    }

    out += "],\"math_gaps\":[";
    for (std::size_t i = 0u; i < book.mathGaps.size(); ++i) {
        if (i > 0u) {
            out.push_back(',');
        }
        out += "{\"math_gap_id\":";
        AppendJsonEscaped(out, book.mathGaps[i].mathGapId);
        out += ",\"miss_count\":";
        out += std::to_string(book.mathGaps[i].missCount);
        out.push_back('}');
    }
    out += "]}";
    return out;
}

std::size_t ImportLegacyStudyText(
    IStudentProfileStore& store,
    std::string_view studentId,
    std::string_view legacyText,
    std::uint64_t timestampMs) {
    if (studentId.empty() || legacyText.empty()) {
        return 0u;
    }
    std::vector<std::string_view> lines;
    std::size_t start = 0u;
    for (std::size_t i = 0u; i <= legacyText.size(); ++i) {
        if (i == legacyText.size() || legacyText[i] == '\n') {
            std::string_view line = legacyText.substr(start, i - start);
            if (!line.empty() && line.back() == '\r') {
                line.remove_suffix(1u);
            }
            lines.push_back(line);
            start = i + 1u;
        }
    }
    // Legacy format: row 0 = header, rows 1..22 = 22 sync lessons, rows 23..31 = 9 capstones.
    if (lines.size() < 23u) {
        return 0u;
    }

    std::size_t imported = 0u;
    const std::size_t lessonRows = std::min<std::size_t>(22u, lines.size() - 1u);
    for (std::size_t i = 0u; i < lessonRows; ++i) {
        const auto cols = SplitTabs(lines[1u + i]);
        if (cols.empty()) {
            continue;
        }
        SyncLessonRecord rec;
        rec.studentId = std::string(studentId);
        rec.sectionIndex = static_cast<int>(i);
        rec.phase = ParseIntSafe(cols[0]);
        if (cols.size() > 1u) { rec.observedMask = ParseIntSafe(cols[1]); }
        if (cols.size() > 2u) { rec.misses = ParseIntSafe(cols[2]); }
        if (cols.size() > 3u) { rec.prediction = ParseIntSafe(cols[3]); }
        if (cols.size() > 4u) { rec.recordA = UnescapeLegacyField(cols[4]); }
        if (cols.size() > 5u) { rec.recordB = UnescapeLegacyField(cols[5]); }
        if (cols.size() > 6u) { rec.reason = UnescapeLegacyField(cols[6]); }
        rec.updatedAtMs = timestampMs;

        const bool hasAnyData = (rec.phase != 0 || rec.observedMask != 0 || rec.misses != 0 ||
                                 rec.prediction != 0 || !rec.recordA.empty() ||
                                 !rec.recordB.empty() || !rec.reason.empty());
        if (hasAnyData && store.SaveSyncLesson(rec)) {
            ++imported;
        }
    }

    for (std::size_t c = 0u; c < 9u && (23u + c) < lines.size(); ++c) {
        const std::string evidence = UnescapeLegacyField(lines[23u + c]);
        if (!evidence.empty()) {
            CapstoneRecord cap;
            cap.studentId = std::string(studentId);
            cap.capstoneIndex = static_cast<int>(c);
            cap.evidenceText = evidence;
            cap.updatedAtMs = timestampMs;
            if (store.SaveCapstone(cap)) {
                ++imported;
            }
        }
    }

    return imported;
}

bool InMemoryStudentProfileStore::SaveProgress(const StudentProgressRecord& record) {
    if (record.studentId.empty() || record.labId.empty()) {
        return false;
    }
    for (auto& existing : progress_) {
        if (existing.studentId == record.studentId && existing.labId == record.labId) {
            existing = record;
            return true;
        }
    }
    progress_.push_back(record);
    return true;
}

std::vector<StudentProgressRecord> InMemoryStudentProfileStore::LoadAllProgress(
    std::string_view studentId) const {
    std::vector<StudentProgressRecord> out;
    for (const auto& rec : progress_) {
        if (rec.studentId == studentId) {
            out.push_back(rec);
        }
    }
    return out;
}

bool InMemoryStudentProfileStore::SaveMisconception(const PersistedMisconceptionRecord& record) {
    if (record.studentId.empty() || record.tagCode.empty()) {
        return false;
    }
    for (auto& existing : misconceptions_) {
        if (existing.studentId == record.studentId && existing.tagCode == record.tagCode) {
            existing = record;
            return true;
        }
    }
    misconceptions_.push_back(record);
    return true;
}

std::vector<PersistedMisconceptionRecord> InMemoryStudentProfileStore::LoadAllMisconceptions(
    std::string_view studentId) const {
    std::vector<PersistedMisconceptionRecord> out;
    for (const auto& rec : misconceptions_) {
        if (rec.studentId == studentId) {
            out.push_back(rec);
        }
    }
    return out;
}

bool InMemoryStudentProfileStore::AppendLabSnapshot(const LabSnapshotRecord& record) {
    if (record.studentId.empty() || record.labId.empty()) {
        return false;
    }
    snapshots_.push_back(record);
    return true;
}

std::vector<LabSnapshotRecord> InMemoryStudentProfileStore::LoadRecentSnapshots(
    std::string_view studentId,
    std::size_t maxCount) const {
    std::vector<LabSnapshotRecord> filtered;
    for (const auto& rec : snapshots_) {
        if (rec.studentId == studentId) {
            filtered.push_back(rec);
        }
    }
    if (filtered.size() > maxCount) {
        filtered.erase(
            filtered.begin(),
            filtered.begin() + static_cast<std::ptrdiff_t>(filtered.size() - maxCount));
    }
    return filtered;
}

bool InMemoryStudentProfileStore::RecordTransferAttempt(const TransferAttemptRecord& record) {
    if (record.studentId.empty() || record.itemId.empty()) {
        return false;
    }
    attempts_.push_back(record);
    return true;
}

std::vector<TransferAttemptRecord> InMemoryStudentProfileStore::LoadTransferAttempts(
    std::string_view studentId) const {
    std::vector<TransferAttemptRecord> out;
    for (const auto& rec : attempts_) {
        if (rec.studentId == studentId) {
            out.push_back(rec);
        }
    }
    return out;
}

bool InMemoryStudentProfileStore::SaveSyncLesson(const SyncLessonRecord& record) {
    if (record.studentId.empty() || record.sectionIndex < 0) {
        return false;
    }
    for (auto& existing : syncLessons_) {
        if (existing.studentId == record.studentId && existing.sectionIndex == record.sectionIndex) {
            existing = record;
            return true;
        }
    }
    syncLessons_.push_back(record);
    return true;
}

std::vector<SyncLessonRecord> InMemoryStudentProfileStore::LoadAllSyncLessons(
    std::string_view studentId) const {
    std::vector<SyncLessonRecord> out;
    for (const auto& rec : syncLessons_) {
        if (rec.studentId == studentId) {
            out.push_back(rec);
        }
    }
    std::sort(out.begin(), out.end(), [](const SyncLessonRecord& a, const SyncLessonRecord& b) {
        return a.sectionIndex < b.sectionIndex;
    });
    return out;
}

bool InMemoryStudentProfileStore::SaveCapstone(const CapstoneRecord& record) {
    if (record.studentId.empty() || record.capstoneIndex < 0) {
        return false;
    }
    for (auto& existing : capstones_) {
        if (existing.studentId == record.studentId && existing.capstoneIndex == record.capstoneIndex) {
            existing = record;
            return true;
        }
    }
    capstones_.push_back(record);
    return true;
}

std::vector<CapstoneRecord> InMemoryStudentProfileStore::LoadAllCapstones(
    std::string_view studentId) const {
    std::vector<CapstoneRecord> out;
    for (const auto& rec : capstones_) {
        if (rec.studentId == studentId) {
            out.push_back(rec);
        }
    }
    std::sort(out.begin(), out.end(), [](const CapstoneRecord& a, const CapstoneRecord& b) {
        return a.capstoneIndex < b.capstoneIndex;
    });
    return out;
}

MisconceptionBookSummary InMemoryStudentProfileStore::BuildMisconceptionBook(
    std::string_view studentId) const {
    return AssembleMisconceptionBook(
        studentId,
        LoadAllMisconceptions(studentId),
        LoadTransferAttempts(studentId));
}

void InMemoryStudentProfileStore::ClearStudentData(std::string_view studentId) {
    auto removeByStudent = [&](auto& vec) {
        vec.erase(
            std::remove_if(
                vec.begin(),
                vec.end(),
                [&](const auto& item) { return item.studentId == studentId; }),
            vec.end());
    };
    removeByStudent(progress_);
    removeByStudent(misconceptions_);
    removeByStudent(snapshots_);
    removeByStudent(attempts_);
    removeByStudent(syncLessons_);
    removeByStudent(capstones_);
}

} // namespace enjoyclass
