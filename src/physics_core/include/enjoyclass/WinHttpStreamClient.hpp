#pragma once

#include <atomic>
#include <cstdint>
#include <memory>
#include <mutex>
#include <string>
#include <thread>
#include <vector>

#include "enjoyclass/IHttpStreamClient.hpp"

namespace enjoyclass {

// Real non-blocking HTTP/SSE streaming client implementing IHttpStreamClient (zero-RTTI, /GR- safe).
// - On Windows (_WIN32): executes HTTPS/HTTP POST streaming on a background worker thread via WinHTTP
//   so the AeroGUI2 UI thread never blocks and DesktopEventHost::CanSleepIdle() remains at 0% CPU.
// - On non-Windows platforms (Linux/macOS/WASM): cleanly degrades as offline until platform fetch
//   transport (Emscripten Fetch / libcurl) is enabled, ensuring cross-platform builds remain green.
class WinHttpStreamClient final : public IHttpStreamClient {
public:
    explicit WinHttpStreamClient(std::string userAgent = "EnjoyClass-Studio/1.0") noexcept;
    ~WinHttpStreamClient() override;

    WinHttpStreamClient(const WinHttpStreamClient&) = delete;
    WinHttpStreamClient& operator=(const WinHttpStreamClient&) = delete;

    std::uint64_t SendAsync(
        const HttpStreamRequest& request,
        HttpStreamCallbacks callbacks) override;

    void Cancel(std::uint64_t handle) noexcept override;

    [[nodiscard]] bool IsOnline() const noexcept override;

    // Allows tests or offline-classroom mode to force offline state deterministically.
    void SetForceOffline(bool offline) noexcept { forceOffline_.store(offline, std::memory_order_release); }

    // Waits for all in-flight worker threads to finish (called automatically in destructor).
    void JoinAll() noexcept;

private:
    struct ActiveTask {
        std::uint64_t handle = 0u;
        std::atomic<bool> cancelled{false};
        std::atomic<bool> finished{false};
        std::thread worker;
    };

    void ReapFinishedLocked();

    std::string userAgent_;
    std::atomic<bool> forceOffline_{false};
    std::atomic<std::uint64_t> nextHandle_{1u};
    std::mutex tasksMutex_;
    std::vector<std::shared_ptr<ActiveTask>> tasks_;
};

} // namespace enjoyclass
