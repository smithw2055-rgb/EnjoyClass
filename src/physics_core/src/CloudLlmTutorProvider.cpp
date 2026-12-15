#include "enjoyclass/CloudLlmTutorProvider.hpp"

#include <cctype>
#include <cstdio>
#include <cstdlib>
#include <memory>

#if defined(_WIN32)
#ifndef WIN32_LEAN_AND_MEAN
#define WIN32_LEAN_AND_MEAN
#endif
#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <windows.h>
#endif

namespace enjoyclass {

namespace {

std::string ReadEnvVar(const char* name) {
#if defined(_WIN32)
    const DWORD needed = GetEnvironmentVariableA(name, nullptr, 0);
    if (needed == 0 || needed > 32768) {
        return {};
    }
    std::string value(static_cast<std::size_t>(needed), '\0');
    const DWORD actual = GetEnvironmentVariableA(name, value.data(), needed);
    if (actual == 0 || actual >= needed) {
        return {};
    }
    value.resize(static_cast<std::size_t>(actual));
    return value;
#else
    const char* raw = std::getenv(name);
    return (raw != nullptr) ? std::string(raw) : std::string{};
#endif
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

std::size_t ExpectedUtf8Len(unsigned char lead) noexcept {
    if ((lead & 0x80u) == 0u) {
        return 1u;
    }
    if ((lead & 0xE0u) == 0xC0u) {
        return 2u;
    }
    if ((lead & 0xF0u) == 0xE0u) {
        return 3u;
    }
    if ((lead & 0xF8u) == 0xF0u) {
        return 4u;
    }
    return 1u;
}

std::string_view StripMarkdownJsonFence(std::string_view raw) noexcept {
    std::size_t start = 0u;
    while (start < raw.size() && std::isspace(static_cast<unsigned char>(raw[start]))) {
        ++start;
    }
    std::size_t end = raw.size();
    while (end > start && std::isspace(static_cast<unsigned char>(raw[end - 1u]))) {
        --end;
    }
    std::string_view trimmed = raw.substr(start, end - start);

    const std::size_t openBrace = trimmed.find('{');
    const std::size_t closeBrace = trimmed.rfind('}');
    if (openBrace != std::string_view::npos && closeBrace != std::string_view::npos && closeBrace > openBrace) {
        return trimmed.substr(openBrace, closeBrace - openBrace + 1u);
    }
    return trimmed;
}

bool SkipWs(std::string_view json, std::size_t& pos) noexcept {
    while (pos < json.size() && std::isspace(static_cast<unsigned char>(json[pos]))) {
        ++pos;
    }
    return pos < json.size();
}

bool ParseJsonString(std::string_view json, std::size_t& pos, std::string& out) {
    if (!SkipWs(json, pos) || json[pos] != '"') {
        return false;
    }
    ++pos;
    out.clear();
    while (pos < json.size()) {
        const char ch = json[pos++];
        if (ch == '"') {
            return true;
        }
        if (ch == '\\') {
            if (pos >= json.size()) {
                return false;
            }
            const char esc = json[pos++];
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
                    if (!ParseHex4(json, pos, cp)) {
                        return false;
                    }
                    pos += 4u;
                    if (cp >= 0xD800u && cp <= 0xDBFFu &&
                        pos + 6u <= json.size() && json[pos] == '\\' && json[pos + 1u] == 'u') {
                        std::uint32_t low = 0u;
                        if (ParseHex4(json, pos + 2u, low) && low >= 0xDC00u && low <= 0xDFFFu) {
                            pos += 6u;
                            cp = 0x10000u + (((cp - 0xD800u) << 10u) | (low - 0xDC00u));
                        }
                    }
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

// String-aware, depth-aware top-level JSON object key scanner.
std::optional<std::size_t> FindFieldValuePos(std::string_view json, std::string_view key) {
    std::size_t pos = 0u;
    if (!SkipWs(json, pos) || json[pos] != '{') {
        return std::nullopt;
    }
    ++pos;

    int depth = 1;
    bool expectKey = true;
    while (pos < json.size()) {
        if (!SkipWs(json, pos)) {
            return std::nullopt;
        }
        const char ch = json[pos];
        if (ch == '"') {
            if (depth == 1 && expectKey) {
                std::string parsedKey;
                if (!ParseJsonString(json, pos, parsedKey)) {
                    return std::nullopt;
                }
                if (!SkipWs(json, pos) || json[pos] != ':') {
                    return std::nullopt;
                }
                ++pos;
                if (!SkipWs(json, pos)) {
                    return std::nullopt;
                }
                if (parsedKey == key) {
                    return pos;
                }
                expectKey = false;
            } else {
                ++pos;
                while (pos < json.size()) {
                    if (json[pos] == '\\') {
                        pos += 2u;
                        continue;
                    }
                    if (json[pos] == '"') {
                        ++pos;
                        break;
                    }
                    ++pos;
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

// Finds the first string value for a named key anywhere inside a nested JSON object (for SSE delta frames).
bool ExtractNestedStringField(std::string_view json, std::string_view key, std::string& out) {
    std::size_t pos = 0u;
    while (pos < json.size()) {
        if (json[pos] != '"') {
            ++pos;
            continue;
        }
        std::string candidate;
        const std::size_t afterQuote = pos;
        if (!ParseJsonString(json, pos, candidate)) {
            return false;
        }
        (void)afterQuote;
        std::size_t cur = pos;
        if (SkipWs(json, cur) && json[cur] == ':') {
            ++cur;
            if (SkipWs(json, cur) && candidate == key && json[cur] == '"') {
                return ParseJsonString(json, cur, out);
            }
        }
    }
    return false;
}

bool ExtractStringField(std::string_view json, std::string_view key, std::string& out) {
    const auto valPos = FindFieldValuePos(json, key);
    if (!valPos.has_value()) {
        return false;
    }
    std::size_t pos = *valPos;
    return ParseJsonString(json, pos, out);
}

bool ExtractIntField(std::string_view json, std::string_view key, int& out) {
    const auto valPos = FindFieldValuePos(json, key);
    if (!valPos.has_value()) {
        return false;
    }
    std::size_t pos = *valPos;
    if (pos >= json.size() || (!std::isdigit(static_cast<unsigned char>(json[pos])) && json[pos] != '-')) {
        return false;
    }
    std::size_t end = pos;
    if (json[end] == '-') {
        ++end;
    }
    while (end < json.size() && std::isdigit(static_cast<unsigned char>(json[end]))) {
        ++end;
    }
    out = std::atoi(std::string(json.substr(pos, end - pos)).c_str());
    return true;
}

bool ExtractBoolField(std::string_view json, std::string_view key, bool& out) {
    const auto valPos = FindFieldValuePos(json, key);
    if (!valPos.has_value()) {
        return false;
    }
    const std::string_view tail = json.substr(*valPos);
    if (tail.size() >= 4u && tail.substr(0u, 4u) == "true") {
        out = true;
        return true;
    }
    if (tail.size() >= 5u && tail.substr(0u, 5u) == "false") {
        out = false;
        return true;
    }
    return false;
}

bool ExtractStringArrayField(std::string_view json, std::string_view key, std::vector<std::string>& out) {
    const auto valPos = FindFieldValuePos(json, key);
    if (!valPos.has_value()) {
        return false;
    }
    std::size_t pos = *valPos;
    if (pos >= json.size() || json[pos] != '[') {
        return false;
    }
    ++pos;
    out.clear();
    while (SkipWs(json, pos)) {
        if (json[pos] == ']') {
            return true;
        }
        std::string item;
        if (!ParseJsonString(json, pos, item)) {
            return false;
        }
        out.push_back(std::move(item));
        if (!SkipWs(json, pos)) {
            return false;
        }
        if (json[pos] == ',') {
            ++pos;
        } else if (json[pos] == ']') {
            return true;
        } else {
            return false;
        }
    }
    return false;
}

std::optional<MisconceptionTag> TagFromCode(std::string_view code) noexcept {
    return MisconceptionEngine::TagFromCode(code);
}

} // namespace

CloudLlmConfig CloudLlmConfig::FromEnvironment() {
    CloudLlmConfig cfg;
    if (const std::string ep = ReadEnvVar("ENJOYCLASS_LLM_ENDPOINT"); !ep.empty()) {
        cfg.endpointUrl = ep;
    }
    if (const std::string key = ReadEnvVar("ENJOYCLASS_LLM_API_KEY"); !key.empty()) {
        cfg.apiKey = key;
    }
    if (const std::string model = ReadEnvVar("ENJOYCLASS_LLM_MODEL"); !model.empty()) {
        cfg.modelName = model;
    }
    if (const std::string timeout = ReadEnvVar("ENJOYCLASS_LLM_TIMEOUT_MS"); !timeout.empty()) {
        const long parsed = std::strtol(timeout.c_str(), nullptr, 10);
        if (parsed >= 500 && parsed <= 30000) {
            cfg.timeoutMs = static_cast<std::uint32_t>(parsed);
        }
    }
    return cfg;
}

bool CloudLlmConfig::IsConfigured() const noexcept {
    if (apiKey.empty() || endpointUrl.empty()) {
        return false;
    }
    return endpointUrl.find("enjoyclass.local") == std::string::npos;
}

void ReplyTextStreamExtractor::Reset() noexcept {
    state_ = State::SeekObject;
    depth_ = 0;
    inEscape_ = false;
    inUnicodeEscape_ = false;
    unicodeHex_.clear();
    pendingHighSurrogate_ = 0u;
    awaitingLowSurrogateSlash_ = false;
    awaitingLowSurrogateU_ = false;
    currentKey_.clear();
    currentKeyIsReplyText_ = false;
    utf8Hold_.clear();
}

void ReplyTextStreamExtractor::EmitPendingUtf8(char byte, std::string& outDelta) {
    const auto ub = static_cast<unsigned char>(byte);
    if (utf8Hold_.empty()) {
        const std::size_t expected = ExpectedUtf8Len(ub);
        if (expected == 1u) {
            outDelta.push_back(byte);
        } else {
            utf8Hold_.push_back(byte);
        }
        return;
    }
    utf8Hold_.push_back(byte);
    const std::size_t expected = ExpectedUtf8Len(static_cast<unsigned char>(utf8Hold_[0]));
    if (utf8Hold_.size() >= expected) {
        outDelta.append(utf8Hold_);
        utf8Hold_.clear();
    }
}

void ReplyTextStreamExtractor::ProcessChar(char ch, std::string& outDelta) {
    if (state_ == State::Done) {
        return;
    }

    switch (state_) {
        case State::SeekObject:
            if (ch == '{') {
                depth_ = 1;
                state_ = State::InObjectExpectKey;
            }
            return;

        case State::InObjectExpectKey:
            if (ch == '"') {
                currentKey_.clear();
                inEscape_ = false;
                state_ = State::InKeyString;
            } else if (ch == '}') {
                state_ = State::Done;
            }
            return;

        case State::InKeyString:
            if (inEscape_) {
                currentKey_.push_back(ch);
                inEscape_ = false;
            } else if (ch == '\\') {
                inEscape_ = true;
            } else if (ch == '"') {
                currentKeyIsReplyText_ = (currentKey_ == "reply_text");
                state_ = State::AfterKeySeekColon;
            } else {
                currentKey_.push_back(ch);
            }
            return;

        case State::AfterKeySeekColon:
            if (ch == ':') {
                state_ = State::AfterColonSeekValue;
            }
            return;

        case State::AfterColonSeekValue:
            if (std::isspace(static_cast<unsigned char>(ch))) {
                return;
            }
            if (ch == '"') {
                inEscape_ = false;
                inUnicodeEscape_ = false;
                unicodeHex_.clear();
                pendingHighSurrogate_ = 0u;
                awaitingLowSurrogateSlash_ = false;
                awaitingLowSurrogateU_ = false;
                state_ = currentKeyIsReplyText_ ? State::InReplyString : State::SkipValueString;
            } else if (ch == '{' || ch == '[') {
                ++depth_;
                state_ = State::SkipValueOther;
            } else {
                state_ = State::SkipValueOther;
            }
            return;

        case State::SkipValueString:
            if (inEscape_) {
                inEscape_ = false;
            } else if (ch == '\\') {
                inEscape_ = true;
            } else if (ch == '"') {
                state_ = (depth_ == 1) ? State::SkipValueOther : State::SkipValueOther;
            }
            return;

        case State::SkipValueOther:
            if (ch == '"') {
                inEscape_ = false;
                state_ = State::SkipValueString;
            } else if (ch == '{' || ch == '[') {
                ++depth_;
            } else if (ch == '}' || ch == ']') {
                --depth_;
                if (depth_ <= 0) {
                    state_ = State::Done;
                }
            } else if (ch == ',' && depth_ == 1) {
                state_ = State::InObjectExpectKey;
            }
            return;

        case State::InReplyString: {
            if (awaitingLowSurrogateSlash_) {
                awaitingLowSurrogateSlash_ = false;
                if (ch == '\\') {
                    awaitingLowSurrogateU_ = true;
                    return;
                }
                AppendUtf8Codepoint(outDelta, pendingHighSurrogate_);
                pendingHighSurrogate_ = 0u;
            }
            if (awaitingLowSurrogateU_) {
                awaitingLowSurrogateU_ = false;
                if (ch == 'u') {
                    inUnicodeEscape_ = true;
                    unicodeHex_.clear();
                    return;
                }
                AppendUtf8Codepoint(outDelta, pendingHighSurrogate_);
                pendingHighSurrogate_ = 0u;
                inEscape_ = true;
            }
            if (inUnicodeEscape_) {
                unicodeHex_.push_back(ch);
                if (unicodeHex_.size() == 4u) {
                    inUnicodeEscape_ = false;
                    std::uint32_t cp = 0u;
                    if (ParseHex4(unicodeHex_, 0u, cp)) {
                        if (pendingHighSurrogate_ != 0u) {
                            if (cp >= 0xDC00u && cp <= 0xDFFFu) {
                                const std::uint32_t combined =
                                    0x10000u + (((pendingHighSurrogate_ - 0xD800u) << 10u) | (cp - 0xDC00u));
                                AppendUtf8Codepoint(outDelta, combined);
                            } else {
                                AppendUtf8Codepoint(outDelta, pendingHighSurrogate_);
                                AppendUtf8Codepoint(outDelta, cp);
                            }
                            pendingHighSurrogate_ = 0u;
                        } else if (cp >= 0xD800u && cp <= 0xDBFFu) {
                            pendingHighSurrogate_ = cp;
                            awaitingLowSurrogateSlash_ = true;
                        } else {
                            AppendUtf8Codepoint(outDelta, cp);
                        }
                    }
                    unicodeHex_.clear();
                }
                return;
            }
            if (inEscape_) {
                inEscape_ = false;
                switch (ch) {
                    case '"': outDelta.push_back('"'); break;
                    case '\\': outDelta.push_back('\\'); break;
                    case '/': outDelta.push_back('/'); break;
                    case 'b': outDelta.push_back('\b'); break;
                    case 'f': outDelta.push_back('\f'); break;
                    case 'n': outDelta.push_back('\n'); break;
                    case 'r': outDelta.push_back('\r'); break;
                    case 't': outDelta.push_back('\t'); break;
                    case 'u':
                        inUnicodeEscape_ = true;
                        unicodeHex_.clear();
                        break;
                    default: outDelta.push_back(ch); break;
                }
                return;
            }
            if (ch == '\\') {
                inEscape_ = true;
                return;
            }
            if (ch == '"') {
                if (pendingHighSurrogate_ != 0u) {
                    AppendUtf8Codepoint(outDelta, pendingHighSurrogate_);
                    pendingHighSurrogate_ = 0u;
                }
                if (!utf8Hold_.empty()) {
                    outDelta.append(utf8Hold_);
                    utf8Hold_.clear();
                }
                state_ = State::Done;
                return;
            }
            EmitPendingUtf8(ch, outDelta);
            return;
        }

        case State::Done:
            return;
    }
}

std::string ReplyTextStreamExtractor::Feed(std::string_view modelTextChunk) {
    std::string delta;
    if (state_ == State::Done || modelTextChunk.empty()) {
        return delta;
    }
    delta.reserve(modelTextChunk.size());
    for (char ch : modelTextChunk) {
        ProcessChar(ch, delta);
        if (state_ == State::Done) {
            break;
        }
    }
    return delta;
}

CloudLlmTutorProvider::CloudLlmTutorProvider(
    IHttpStreamClient& httpClient,
    const MisconceptionEngine& engine,
    CloudLlmConfig config) noexcept
    : httpClient_(httpClient), engine_(engine), config_(std::move(config)) {}

CloudLlmTutorProvider::ActiveContext CloudLlmTutorProvider::ResolveActiveContext(
    const PhysicsSnapshot& snapshot) const noexcept {
    ActiveContext ctx;
    for (const auto& entry : snapshot.misconceptions) {
        if (entry.status != MisconceptionStatus::Unseen &&
            entry.status != MisconceptionStatus::Resolved) {
            ctx.tag = TagFromCode(entry.tagId);
            ctx.tier = (entry.socraticTier >= 1u && entry.socraticTier <= 3u) ? entry.socraticTier : 1u;
            break;
        }
    }
    return ctx;
}

std::string CloudLlmTutorProvider::BuildSystemPrompt(const TutorTurnInput& input) const {
    const ActiveContext ctx = ResolveActiveContext(input.snapshot);
    const auto allowedHighlights = TutorOutputGuardrail::AllowedHighlightIds(input.snapshot.labId);

    std::string out;
    out.reserve(1024u);
    out += "你是 EnjoyClass 的初中物理 AI 实验导师，服务对象是 13-15 岁初中生（苏科版新课标体系）。\n";
    out += "【铁律 1：事实绝对服从快照】以下 <physics_snapshot> 数值由确定性物理引擎算出，严禁心算或编造数字。\n";
    out += "【铁律 2：严禁直给结论与代做题目】严格按当前 <socratic_tier> 启发（1=现象定位，2=方法脚手架，3=反例与迁移）。\n";
    out += "【铁律 3：初中生友好与单点聚焦】回复不超过 100 字，只提 1 个明确小问题。\n";
    out += "【铁律 4：聚焦学习安全边界】无关闲聊或套答案请求须温和拉回当前实验。\n";
    out += "【铁律 5：严格 JSON 输出】仅输出包含 reply_text, next_socratic_tier, quick_chips, highlight_targets, rubric_passed, detected_tags 的 JSON。\n";
    out += "<socratic_tier>";
    out += std::to_string(static_cast<unsigned int>(ctx.tier));
    out += "</socratic_tier>\n";
    out += "<reverse_error_mode>";
    out += input.reverseErrorMode ? "true" : "false";
    out += "</reverse_error_mode>\n";
    out += "<allowed_highlight_ids>[";
    for (std::size_t i = 0u; i < allowedHighlights.size(); ++i) {
        if (i > 0u) {
            out.push_back(',');
        }
        AppendJsonEscaped(out, allowedHighlights[i]);
    }
    out += "]</allowed_highlight_ids>\n";
    out += "<physics_snapshot>";
    out += input.snapshot.ToJson();
    out += "</physics_snapshot>";
    return out;
}

std::string CloudLlmTutorProvider::BuildRequestPayloadJson(const TutorTurnInput& input) const {
    std::string out;
    out.reserve(1536u);
    out += "{\"model\":";
    AppendJsonEscaped(out, config_.modelName);
    out += ",\"stream\":true,\"messages\":[{\"role\":\"system\",\"content\":";
    AppendJsonEscaped(out, BuildSystemPrompt(input));
    out += "}";

    for (const auto& turn : history_) {
        out += ",{\"role\":";
        AppendJsonEscaped(out, turn.role == "tutor" ? "assistant" : "user");
        out += ",\"content\":";
        AppendJsonEscaped(out, turn.text);
        out += "}";
    }

    out += ",{\"role\":\"user\",\"content\":";
    AppendJsonEscaped(
        out,
        input.studentUtterance.empty() ? "请根据当前实验快照发起一步苏格拉底引导。" : input.studentUtterance);
    out += "}]}";
    return out;
}

bool CloudLlmTutorProvider::ExtractSseContentDelta(
    std::string_view sseDataJson,
    std::string& outDelta) {
    outDelta.clear();
    if (sseDataJson.empty() || sseDataJson == "[DONE]") {
        return false;
    }
    // OpenAI Chat Completions SSE: {"choices":[{"delta":{"content":"..."}}]}
    if (sseDataJson.find("\"delta\"") != std::string_view::npos &&
        ExtractNestedStringField(sseDataJson, "content", outDelta)) {
        return !outDelta.empty();
    }
    // Gemini SSE: {"candidates":[{"content":{"parts":[{"text":"..."}]}}]}
    if (sseDataJson.find("\"candidates\"") != std::string_view::npos &&
        ExtractNestedStringField(sseDataJson, "text", outDelta)) {
        return !outDelta.empty();
    }
    // OpenAI non-streaming message fallback: {"choices":[{"message":{"content":"..."}}]}
    if (sseDataJson.find("\"choices\"") != std::string_view::npos &&
        ExtractNestedStringField(sseDataJson, "content", outDelta)) {
        return !outDelta.empty();
    }
    return false;
}

bool CloudLlmTutorProvider::ParseStructuredResponse(
    std::string_view rawResponse,
    TutorTurnOutput& outOutput) {
    // If the entire response is an OpenAI/Gemini non-streaming envelope, unwrap its inner content first.
    std::string unwrapped;
    if (rawResponse.find("\"reply_text\"") == std::string_view::npos &&
        ExtractSseContentDelta(rawResponse, unwrapped)) {
        rawResponse = unwrapped;
    }

    const std::string_view json = StripMarkdownJsonFence(rawResponse);
    if (json.size() < 2u || json.front() != '{' || json.back() != '}') {
        return false;
    }

    std::string replyText;
    if (!ExtractStringField(json, "reply_text", replyText) || replyText.empty()) {
        return false;
    }

    outOutput.routeUsed = TutorRoute::CloudLlmStream;
    outOutput.replyText = std::move(replyText);

    int tier = 1;
    if (ExtractIntField(json, "next_socratic_tier", tier)) {
        if (tier < 1) {
            tier = 1;
        }
        if (tier > 3) {
            tier = 3;
        }
        outOutput.nextSocraticTier = static_cast<std::uint8_t>(tier);
    }

    std::vector<std::string> chips;
    if (ExtractStringArrayField(json, "quick_chips", chips)) {
        outOutput.quickChips = std::move(chips);
    }

    std::vector<std::string> targets;
    if (ExtractStringArrayField(json, "highlight_targets", targets)) {
        outOutput.highlights.clear();
        for (const auto& t : targets) {
            outOutput.highlights.push_back(UiHighlightDirective{t, "pulse_orange", 2500u});
        }
    }

    bool rubricPassed = false;
    if (ExtractBoolField(json, "rubric_passed", rubricPassed)) {
        outOutput.rubricPassed = rubricPassed;
    }

    std::vector<std::string> detected;
    if (ExtractStringArrayField(json, "detected_tags", detected)) {
        outOutput.detectedTags = std::move(detected);
    }

    return true;
}

void CloudLlmTutorProvider::AppendHistory(std::string_view studentUtterance, std::string_view tutorReply) {
    if (!studentUtterance.empty()) {
        history_.push_back(DialogueTurn{"student", std::string(studentUtterance)});
    }
    if (!tutorReply.empty()) {
        history_.push_back(DialogueTurn{"tutor", std::string(tutorReply)});
    }
    const std::size_t maxEntries = config_.maxHistoryTurns * 2u;
    if (maxEntries > 0u && history_.size() > maxEntries) {
        const std::size_t excess = history_.size() - maxEntries;
        history_.erase(history_.begin(), history_.begin() + static_cast<std::ptrdiff_t>(excess));
    }
}

TutorTurnOutput CloudLlmTutorProvider::RespondSync(const TutorTurnInput& input) {
    TutorTurnOutput captured;
    RespondStream(
        input,
        nullptr,
        [&](const TutorTurnOutput& out) { captured = out; });
    return captured;
}

void CloudLlmTutorProvider::RespondStream(
    const TutorTurnInput& input,
    std::function<void(std::string_view tokenChunk)> onToken,
    std::function<void(const TutorTurnOutput& finalOutput)> onComplete) {
    lastTurnFailed_ = false;
    const ActiveContext ctx = ResolveActiveContext(input.snapshot);

    // 1. Pre-check student input safety before consuming network/API quota.
    const InputSafetyResult safety = TutorOutputGuardrail::CheckStudentInputSafety(input.studentUtterance);
    if (safety.decision != InputSafetyDecision::Safe) {
        TutorTurnOutput blocked;
        blocked.routeUsed = TutorRoute::LocalRuleFastTrack;
        blocked.replyText = safety.redirectReply;
        blocked.nextSocraticTier = ctx.tier;
        blocked.guardrailTriggered = true;
        blocked.guardrailReason = safety.reason;
        blocked.quickChips = TutorOutputGuardrail::DefaultFallbackChips(input.snapshot.labId, ctx.tag);
        if (onToken) {
            onToken(blocked.replyText);
        }
        state_ = AiTutorState::Idle;
        if (onComplete) {
            onComplete(blocked);
        }
        return;
    }

    if (!httpClient_.IsOnline()) {
        lastTurnFailed_ = true;
        state_ = AiTutorState::Idle;
        TutorTurnOutput emptyFail;
        emptyFail.routeUsed = TutorRoute::CloudLlmStream;
        emptyFail.guardrailTriggered = true;
        emptyFail.guardrailReason = "network_offline";
        if (onComplete) {
            onComplete(emptyFail);
        }
        return;
    }

    state_ = AiTutorState::Streaming;
    HttpStreamRequest req;
    req.endpointUrl = config_.endpointUrl;
    req.bearerToken = config_.apiKey;
    req.modelName = config_.modelName;
    req.requestBodyJson = BuildRequestPayloadJson(input);
    req.timeoutMs = config_.timeoutMs;

    // Heap-allocate per-stream state so true async transports (WinHTTP / Emscripten fetch)
    // can safely fire callbacks after RespondStream() returns without dangling references.
    struct PendingCloudStream {
        TutorTurnInput inputCopy;
        ActiveContext ctx;
        std::string rawAccumulated;
        std::string sseLineBuffer;
        std::string modelTextAccumulated;
        bool modeDetected = false;
        bool isSseStream = false;
        ReplyTextStreamExtractor replyExtractor;
        std::function<void(std::string_view tokenChunk)> onToken;
        std::function<void(const TutorTurnOutput& finalOutput)> onComplete;

        void ConsumeModelText(std::string_view text) {
            if (text.empty()) {
                return;
            }
            modelTextAccumulated.append(text.data(), text.size());
            const std::string replyDelta = replyExtractor.Feed(text);
            if (!replyDelta.empty() && onToken) {
                onToken(replyDelta);
            }
        }

        void ProcessSseLine(std::string_view line) {
            if (!line.empty() && line.back() == '\r') {
                line.remove_suffix(1u);
            }
            if (line.size() < 5u || line.substr(0u, 5u) != "data:") {
                return;
            }
            std::string_view payload = line.substr(5u);
            while (!payload.empty() && (payload.front() == ' ' || payload.front() == '\t')) {
                payload.remove_prefix(1u);
            }
            std::string delta;
            if (CloudLlmTutorProvider::ExtractSseContentDelta(payload, delta)) {
                ConsumeModelText(delta);
            }
        }

        void FeedHttpChunk(std::string_view chunk) {
            rawAccumulated.append(chunk.data(), chunk.size());
            if (!modeDetected) {
                std::size_t idx = 0u;
                while (idx < rawAccumulated.size() &&
                       std::isspace(static_cast<unsigned char>(rawAccumulated[idx]))) {
                    ++idx;
                }
                if (idx < rawAccumulated.size()) {
                    const std::string_view head = std::string_view(rawAccumulated).substr(idx);
                    if (head.size() >= 5u && head.substr(0u, 5u) == "data:") {
                        modeDetected = true;
                        isSseStream = true;
                    } else if (head.size() >= 6u && head.substr(0u, 6u) == "event:") {
                        modeDetected = true;
                        isSseStream = true;
                    } else if (head.front() == '{' || head.front() == '`') {
                        modeDetected = true;
                        isSseStream = false;
                    } else if (head.size() >= 6u) {
                        modeDetected = true;
                        isSseStream = false;
                    } else {
                        return; // Wait for a few more bytes before deciding SSE vs plain JSON.
                    }
                    if (!isSseStream) {
                        ConsumeModelText(rawAccumulated);
                        return;
                    }
                    sseLineBuffer = rawAccumulated;
                } else {
                    return;
                }
            } else if (!isSseStream) {
                ConsumeModelText(chunk);
                return;
            } else {
                sseLineBuffer.append(chunk.data(), chunk.size());
            }

            // Drain complete lines in SSE mode.
            std::size_t nl = std::string::npos;
            while ((nl = sseLineBuffer.find('\n')) != std::string::npos) {
                const std::string line = sseLineBuffer.substr(0u, nl);
                sseLineBuffer.erase(0u, nl + 1u);
                ProcessSseLine(line);
            }
        }

        void FlushPending() {
            if (isSseStream && !sseLineBuffer.empty()) {
                ProcessSseLine(sseLineBuffer);
                sseLineBuffer.clear();
            } else if (!modeDetected && !rawAccumulated.empty()) {
                ConsumeModelText(rawAccumulated);
            }
        }
    };

    auto pending = std::make_shared<PendingCloudStream>();
    pending->inputCopy = input;
    pending->ctx = ctx;
    pending->onToken = std::move(onToken);
    pending->onComplete = std::move(onComplete);

    activeHttpHandle_ = httpClient_.SendAsync(
        req,
        HttpStreamCallbacks{
            [pending](std::string_view chunk) {
                pending->FeedHttpChunk(chunk);
            },
            [this, pending](HttpStreamError error, int httpStatus, std::string_view fullBody) {
                activeHttpHandle_ = 0u;
                TutorTurnOutput parsed;

                if (error != HttpStreamError::None || (httpStatus != 0 && (httpStatus < 200 || httpStatus >= 300))) {
                    lastTurnFailed_ = true;
                    state_ = AiTutorState::Idle;
                    parsed.routeUsed = TutorRoute::CloudLlmStream;
                    parsed.guardrailTriggered = true;
                    parsed.guardrailReason =
                        (error == HttpStreamError::Timeout) ? "llm_timeout" :
                        (error == HttpStreamError::NetworkOffline) ? "network_offline" :
                        (error == HttpStreamError::Cancelled) ? "cancelled" : "http_error";
                    if (pending->onComplete) {
                        pending->onComplete(parsed);
                    }
                    return;
                }

                if (pending->rawAccumulated.empty() && !fullBody.empty()) {
                    pending->FeedHttpChunk(fullBody);
                }
                pending->FlushPending();

                const std::string_view payload = !pending->modelTextAccumulated.empty()
                    ? std::string_view(pending->modelTextAccumulated)
                    : (fullBody.empty() ? std::string_view(pending->rawAccumulated) : fullBody);

                if (!ParseStructuredResponse(payload, parsed)) {
                    lastTurnFailed_ = true;
                    state_ = AiTutorState::Idle;
                    parsed.routeUsed = TutorRoute::CloudLlmStream;
                    parsed.guardrailTriggered = true;
                    parsed.guardrailReason = "malformed_json";
                    if (pending->onComplete) {
                        pending->onComplete(parsed);
                    }
                    return;
                }

                guardrail_.Sanitize(
                    pending->inputCopy.snapshot,
                    pending->ctx.tag,
                    pending->ctx.tier,
                    &engine_,
                    parsed);
                AppendHistory(pending->inputCopy.studentUtterance, parsed.replyText);
                state_ = AiTutorState::Idle;
                if (pending->onComplete) {
                    pending->onComplete(parsed);
                }
            },
        });
}

void CloudLlmTutorProvider::Cancel(std::uint64_t /*requestId*/) noexcept {
    if (activeHttpHandle_ != 0u) {
        httpClient_.Cancel(activeHttpHandle_);
        activeHttpHandle_ = 0u;
    }
    state_ = AiTutorState::Idle;
}

} // namespace enjoyclass
