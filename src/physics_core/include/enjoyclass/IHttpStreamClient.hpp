#pragma once

#include <cstdint>
#include <functional>
#include <string>
#include <string_view>

namespace enjoyclass {

enum class HttpStreamError : std::uint8_t {
    None = 0,
    NetworkOffline = 1,
    Timeout = 2,
    HttpStatusError = 3,
    Cancelled = 4,
};

struct HttpStreamRequest {
    std::string endpointUrl;
    std::string bearerToken;
    std::string modelName;
    std::string requestBodyJson;
    std::uint32_t timeoutMs = 3500u;
};

struct HttpStreamCallbacks {
    // Invoked incrementally as response chunks arrive (non-blocking).
    std::function<void(std::string_view chunk)> onChunk;
    // Invoked exactly once when the request completes, times out, fails, or is cancelled.
    std::function<void(HttpStreamError error, int httpStatus, std::string_view fullBody)> onFinish;
};

// Platform-agnostic non-blocking HTTP/SSE transport interface (zero-RTTI, /GR- safe).
// Keeps AeroGUI2 DesktopEventHost::CanSleepIdle() at 0% CPU when idle and enables deterministic CI mocks.
class IHttpStreamClient {
public:
    virtual ~IHttpStreamClient() = default;

    virtual std::uint64_t SendAsync(
        const HttpStreamRequest& request,
        HttpStreamCallbacks callbacks) = 0;

    virtual void Cancel(std::uint64_t handle) noexcept = 0;

    [[nodiscard]] virtual bool IsOnline() const noexcept = 0;
};

} // namespace enjoyclass
