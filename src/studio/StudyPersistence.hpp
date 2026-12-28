#pragma once
#include "StudioAudioHost.hpp"
#include "aero/app/AeroAppHost.hpp"
#include <filesystem>
#include <fstream>
#include <iostream>
#include <string>
#include <windows.h>

namespace enjoyclass {
class StudyPersistence final {
    static constexpr DWORD MaxBytes = 256u * 1024u;
    aero::AeroAppHost& host_;
    StudioAudioHost audioHost_;
    std::filesystem::path path_;
    std::string loaded_;
    std::filesystem::path pathG8B_;
    std::string loadedG8B_;
    std::filesystem::path pathChemG9A_;
    std::string loadedChemG9A_;
    std::filesystem::path pathChemG9B_;
    std::string loadedChemG9B_;
    std::filesystem::path pathMathG8A_;
    std::string loadedMathG8A_;
    std::filesystem::path pathMathG8B_;
    std::string loadedMathG8B_;

    static std::wstring Env(const wchar_t* name) {
        const DWORD n = GetEnvironmentVariableW(name, nullptr, 0);
        if (n == 0 || n > 32768) return {};
        std::wstring value(n, L'\0');
        const DWORD actual = GetEnvironmentVariableW(name, value.data(), n);
        if (!actual || actual >= n) return {};
        value.resize(actual);
        return value;
    }
    static std::filesystem::path Resolve(bool headless) {
        const auto overridePath = Env(L"ENJOYCLASS_STUDY_FILE");
        if (!overridePath.empty()) {
            const std::filesystem::path path(overridePath);
            return path.is_absolute() ? path : std::filesystem::path{};
        }
        if (headless) return {};
        const std::filesystem::path base(Env(L"LOCALAPPDATA"));
        if (!base.is_absolute()) return {};
        return base / L"EnjoyClass" / L"g8a-study-v1.txt";
    }
    static std::filesystem::path ResolveG8B(bool headless) {
        const auto overridePath = Env(L"ENJOYCLASS_STUDY_FILE_G8B");
        if (!overridePath.empty()) {
            const std::filesystem::path path(overridePath);
            return path.is_absolute() ? path : std::filesystem::path{};
        }
        if (headless) return {};
        const std::filesystem::path base(Env(L"LOCALAPPDATA"));
        if (!base.is_absolute()) return {};
        return base / L"EnjoyClass" / L"g8b-study-v1.txt";
    }
    static std::filesystem::path ResolveChemG9A(bool headless) {
        const auto overridePath = Env(L"ENJOYCLASS_STUDY_FILE_CHEM_G9A");
        if (!overridePath.empty()) {
            const std::filesystem::path path(overridePath);
            return path.is_absolute() ? path : std::filesystem::path{};
        }
        if (headless) return {};
        const std::filesystem::path base(Env(L"LOCALAPPDATA"));
        if (!base.is_absolute()) return {};
        return base / L"EnjoyClass" / L"chem-g9a-study-v1.txt";
    }
    static std::filesystem::path ResolveChemG9B(bool headless) {
        const auto overridePath = Env(L"ENJOYCLASS_STUDY_FILE_CHEM_G9B");
        if (!overridePath.empty()) {
            const std::filesystem::path path(overridePath);
            return path.is_absolute() ? path : std::filesystem::path{};
        }
        if (headless) return {};
        const std::filesystem::path base(Env(L"LOCALAPPDATA"));
        if (!base.is_absolute()) return {};
        return base / L"EnjoyClass" / L"chem-g9b-study-v1.txt";
    }
    static std::filesystem::path ResolveMathG8A(bool headless) {
        const auto overridePath = Env(L"ENJOYCLASS_STUDY_FILE_MATH_G8A");
        if (!overridePath.empty()) {
            const std::filesystem::path path(overridePath);
            return path.is_absolute() ? path : std::filesystem::path{};
        }
        if (headless) return {};
        const std::filesystem::path base(Env(L"LOCALAPPDATA"));
        if (!base.is_absolute()) return {};
        return base / L"EnjoyClass" / L"math-g8a-study-v1.txt";
    }
    static std::filesystem::path ResolveMathG8B(bool headless) {
        const auto overridePath = Env(L"ENJOYCLASS_STUDY_FILE_MATH_G8B");
        if (!overridePath.empty()) {
            const std::filesystem::path path(overridePath);
            return path.is_absolute() ? path : std::filesystem::path{};
        }
        if (headless) return {};
        const std::filesystem::path base(Env(L"LOCALAPPDATA"));
        if (!base.is_absolute()) return {};
        return base / L"EnjoyClass" / L"math-g8b-study-v1.txt";
    }
    std::string ReadPath(const std::filesystem::path& p) const {
        std::ifstream in(p, std::ios::binary | std::ios::ate);
        if (!in) return {};
        const auto size = static_cast<std::streamoff>(in.tellg());
        if (size <= 0 || size > MaxBytes) return {};
        std::string data(static_cast<std::size_t>(size), '\0');
        in.seekg(0);
        if (!in.read(data.data(), static_cast<std::streamsize>(size))) return {};
        return data;
    }
    bool WritePath(const std::filesystem::path& p, const std::string& data) const {
        std::error_code ec;
        std::filesystem::create_directories(p.parent_path(), ec);
        if (ec) return false;
        auto temp = p;
        temp += L"." + std::to_wstring(GetCurrentProcessId()) + L".tmp";
        HANDLE file = CreateFileW(temp.c_str(), GENERIC_WRITE, 0, nullptr, CREATE_ALWAYS,
                                  FILE_ATTRIBUTE_NORMAL, nullptr);
        if (file == INVALID_HANDLE_VALUE) return false;
        const DWORD size = static_cast<DWORD>(data.size());
        DWORD written = 0;
        const bool flushed = WriteFile(file, data.data(), size, &written, nullptr) &&
                             written == size && FlushFileBuffers(file);
        const bool closed = CloseHandle(file) != 0;
        if (flushed && closed && MoveFileExW(temp.c_str(), p.c_str(),
                               MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH)) return true;
        DeleteFileW(temp.c_str());
        return false;
    }
    std::string ExportMethod(const char* name) const {
        aero::UnifiedValue result{};
        if (!host_.InvokeScriptMethod(host_.RootScriptObject(), name, {}, &result)) return {};
        if (const auto* str = std::get_if<aero::rs_rt::StringValue>(&result)) return str->str();
        if (const auto* ref = std::get_if<aero::rs_rt::ObjectRef>(&result);
            ref && ref->valid() && ref->kind == aero::rs_rt::ObjectKind::String) {
            if (const auto str = host_.Domains().stringViewAcrossDomains(*ref)) return std::string(*str);
        }
        return {};
    }
    std::string Read() const {
        std::ifstream in(path_, std::ios::binary | std::ios::ate);
        if (!in) return {};
        const auto size = static_cast<std::streamoff>(in.tellg());
        if (size <= 0 || size > MaxBytes) return {};
        std::string data(static_cast<std::size_t>(size), '\0');
        in.seekg(0);
        if (!in.read(data.data(), static_cast<std::streamsize>(size))) return {};
        return data;
    }
    bool Write(const std::string& data) const {
        std::error_code ec;
        std::filesystem::create_directories(path_.parent_path(), ec);
        if (ec) return false;
        auto temp = path_;
        temp += L"." + std::to_wstring(GetCurrentProcessId()) + L".tmp";
        HANDLE file = CreateFileW(temp.c_str(), GENERIC_WRITE, 0, nullptr, CREATE_ALWAYS,
                                  FILE_ATTRIBUTE_NORMAL, nullptr);
        if (file == INVALID_HANDLE_VALUE) return false;
        const DWORD size = static_cast<DWORD>(data.size());
        DWORD written = 0;
        const bool flushed = WriteFile(file, data.data(), size, &written, nullptr) &&
                             written == size && FlushFileBuffers(file);
        const bool closed = CloseHandle(file) != 0;
        if (flushed && closed && MoveFileExW(temp.c_str(), path_.c_str(),
                               MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH)) return true;
        DeleteFileW(temp.c_str());
        return false;
    }
    std::string Export() const {
        aero::UnifiedValue result{};
        if (!host_.InvokeScriptMethod(host_.RootScriptObject(), "ExportStudyState", {}, &result)) return {};
        if (const auto* str = std::get_if<aero::rs_rt::StringValue>(&result)) return str->str();
        if (const auto* ref = std::get_if<aero::rs_rt::ObjectRef>(&result);
            ref && ref->valid() && ref->kind == aero::rs_rt::ObjectKind::String) {
            if (const auto str = host_.Domains().stringViewAcrossDomains(*ref)) return std::string(*str);
        }
        return {};
    }
public:
    StudyPersistence(aero::AeroAppHost& host, bool headless)
        : host_(host), audioHost_(headless), path_(Resolve(headless)), pathG8B_(ResolveG8B(headless)), pathChemG9A_(ResolveChemG9A(headless)), pathChemG9B_(ResolveChemG9B(headless)), pathMathG8A_(ResolveMathG8A(headless)), pathMathG8B_(ResolveMathG8B(headless)) {
        host_.SetSimTickCallback([this](float dt, aero::AeroAppHost& h) {
            const auto& played = h.PlayedSounds();
            if (!played.empty()) {
                std::vector<std::pair<std::string, float>> cmds;
                cmds.reserve(played.size());
                for (const auto& rec : played) {
                    if (rec.uri.rfind("ec-audio:", 0u) == 0u) {
                        cmds.emplace_back(rec.uri, rec.volume);
                    }
                }
                if (!cmds.empty()) {
                    h.ClearPlayedSounds();
                    for (const auto& kv : cmds) {
                        audioHost_.ProcessCommand(kv.first, kv.second);
                    }
                }
            }
            std::string telemetry;
            if (audioHost_.AdvanceFrame(dt, telemetry)) {
                (void)h.InvokeScriptMethod(
                    h.RootScriptObject(),
                    "OnNativeAudioTelemetry",
                    {aero::UnifiedValue{aero::rs_rt::StringValue{std::string_view(telemetry)}}});
            }
        });
        if (!path_.empty()) {
            std::error_code ec;
            const bool existing = std::filesystem::exists(path_, ec);
            loaded_ = Read();
            if (ec || (existing && loaded_.empty())) {
                std::cerr << "[EnjoyClass] Study progress file is unreadable; original file retained.\n";
                path_.clear();
            } else if (!loaded_.empty() && !host_.InvokeScriptMethod(host_.RootScriptObject(), "ImportStudyState",
                    {aero::UnifiedValue{aero::rs_rt::StringValue{std::string_view(loaded_)}}})) {
                std::cerr << "[EnjoyClass] Could not restore study progress; original file retained.\n";
                path_.clear();
            }
        }
        if (!pathG8B_.empty()) {
            std::error_code ecB;
            const bool existingB = std::filesystem::exists(pathG8B_, ecB);
            loadedG8B_ = ReadPath(pathG8B_);
            if (ecB || (existingB && loadedG8B_.empty())) {
                pathG8B_.clear();
            } else if (!loadedG8B_.empty() && !host_.InvokeScriptMethod(host_.RootScriptObject(), "ImportStudyStateG8B",
                    {aero::UnifiedValue{aero::rs_rt::StringValue{std::string_view(loadedG8B_)}}})) {
                pathG8B_.clear();
            }
        }
        if (!pathChemG9A_.empty()) {
            std::error_code ecC;
            const bool existingC = std::filesystem::exists(pathChemG9A_, ecC);
            loadedChemG9A_ = ReadPath(pathChemG9A_);
            if (ecC || (existingC && loadedChemG9A_.empty())) {
                pathChemG9A_.clear();
            } else if (!loadedChemG9A_.empty() && !host_.InvokeScriptMethod(host_.RootScriptObject(), "ImportStudyStateChemG9A",
                    {aero::UnifiedValue{aero::rs_rt::StringValue{std::string_view(loadedChemG9A_)}}})) {
                pathChemG9A_.clear();
            }
        }
        if (!pathChemG9B_.empty()) {
            std::error_code ecC2;
            const bool existingC2 = std::filesystem::exists(pathChemG9B_, ecC2);
            loadedChemG9B_ = ReadPath(pathChemG9B_);
            if (ecC2 || (existingC2 && loadedChemG9B_.empty())) {
                pathChemG9B_.clear();
            } else if (!loadedChemG9B_.empty() && !host_.InvokeScriptMethod(host_.RootScriptObject(), "ImportStudyStateChemG9B",
                    {aero::UnifiedValue{aero::rs_rt::StringValue{std::string_view(loadedChemG9B_)}}})) {
                pathChemG9B_.clear();
            }
        }
        if (!pathMathG8A_.empty()) {
            std::error_code ecM;
            const bool existingM = std::filesystem::exists(pathMathG8A_, ecM);
            loadedMathG8A_ = ReadPath(pathMathG8A_);
            if (ecM || (existingM && loadedMathG8A_.empty())) {
                pathMathG8A_.clear();
            } else if (!loadedMathG8A_.empty() && !host_.InvokeScriptMethod(host_.RootScriptObject(), "ImportStudyStateMathG8A",
                    {aero::UnifiedValue{aero::rs_rt::StringValue{std::string_view(loadedMathG8A_)}}})) {
                pathMathG8A_.clear();
            }
        }
        if (!pathMathG8B_.empty()) {
            std::error_code ecM2;
            const bool existingM2 = std::filesystem::exists(pathMathG8B_, ecM2);
            loadedMathG8B_ = ReadPath(pathMathG8B_);
            if (ecM2 || (existingM2 && loadedMathG8B_.empty())) {
                pathMathG8B_.clear();
            } else if (!loadedMathG8B_.empty() && !host_.InvokeScriptMethod(host_.RootScriptObject(), "ImportStudyStateMathG8B",
                    {aero::UnifiedValue{aero::rs_rt::StringValue{std::string_view(loadedMathG8B_)}}})) {
                pathMathG8B_.clear();
            }
        }
    }
    ~StudyPersistence() noexcept {
        audioHost_.Shutdown();
        host_.SetSimTickCallback({});
        try {
            if (!path_.empty()) {
                const auto data = Export();
                if (!data.empty() && data != loaded_ && (data.size() > MaxBytes || !Write(data)))
                    std::cerr << "[EnjoyClass] Could not save study progress.\n";
            }
            if (!pathG8B_.empty()) {
                const auto dataB = ExportMethod("ExportStudyStateG8B");
                if (!dataB.empty() && dataB != loadedG8B_ && (dataB.size() > MaxBytes || !WritePath(pathG8B_, dataB)))
                    std::cerr << "[EnjoyClass] Could not save G8B study progress.\n";
            }
            if (!pathChemG9A_.empty()) {
                const auto dataC = ExportMethod("ExportStudyStateChemG9A");
                if (!dataC.empty() && dataC != loadedChemG9A_ && (dataC.size() > MaxBytes || !WritePath(pathChemG9A_, dataC)))
                    std::cerr << "[EnjoyClass] Could not save Chemistry G9A study progress.\n";
            }
            if (!pathChemG9B_.empty()) {
                const auto dataC2 = ExportMethod("ExportStudyStateChemG9B");
                if (!dataC2.empty() && dataC2 != loadedChemG9B_ && (dataC2.size() > MaxBytes || !WritePath(pathChemG9B_, dataC2)))
                    std::cerr << "[EnjoyClass] Could not save Chemistry G9B study progress.\n";
            }
            if (!pathMathG8A_.empty()) {
                const auto dataM = ExportMethod("ExportStudyStateMathG8A");
                if (!dataM.empty() && dataM != loadedMathG8A_ && (dataM.size() > MaxBytes || !WritePath(pathMathG8A_, dataM)))
                    std::cerr << "[EnjoyClass] Could not save Math G8A study progress.\n";
            }
            if (!pathMathG8B_.empty()) {
                const auto dataM2 = ExportMethod("ExportStudyStateMathG8B");
                if (!dataM2.empty() && dataM2 != loadedMathG8B_ && (dataM2.size() > MaxBytes || !WritePath(pathMathG8B_, dataM2)))
                    std::cerr << "[EnjoyClass] Could not save Math G8B study progress.\n";
            }
        } catch (...) {
            std::cerr << "[EnjoyClass] Could not save study progress.\n";
        }
    }
    StudyPersistence(const StudyPersistence&) = delete;
    StudyPersistence& operator=(const StudyPersistence&) = delete;
};
} // namespace enjoyclass
