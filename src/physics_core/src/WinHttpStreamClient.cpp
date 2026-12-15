#include "enjoyclass/WinHttpStreamClient.hpp"

#include <algorithm>
#include <utility>

#if defined(_WIN32)
#ifndef WIN32_LEAN_AND_MEAN
#define WIN32_LEAN_AND_MEAN
#endif
#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <windows.h>
#include <winhttp.h>
#endif

namespace enjoyclass {

namespace {

#if defined(_WIN32)
std::wstring Utf8ToWide(std::string_view utf8) {
    if (utf8.empty()) {
        return {};
    }
    const int needed = MultiByteToWideChar(
        CP_UTF8, 0, utf8.data(), static_cast<int>(utf8.size()), nullptr, 0);
    if (needed <= 0) {
        return {};
    }
    std::wstring out(static_cast<std::size_t>(needed), L'\0');
    MultiByteToWideChar(
        CP_UTF8, 0, utf8.data(), static_cast<int>(utf8.size()), out.data(), needed);
    return out;
}

class WinHttpHandleGuard final {
public:
    explicit WinHttpHandleGuard(HINTERNET h = nullptr) noexcept : handle_(h) {}
    ~WinHttpHandleGuard() { Reset(); }

    WinHttpHandleGuard(const WinHttpHandleGuard&) = delete;
    WinHttpHandleGuard& operator=(const WinHttpHandleGuard&) = delete;

    void Reset(HINTERNET h = nullptr) noexcept {
        if (handle_ != nullptr) {
            WinHttpCloseHandle(handle_);
        }
        handle_ = h;
    }

    [[nodiscard]] HINTERNET Get() const noexcept { return handle_; }
    [[nodiscard]] explicit operator bool() const noexcept { return handle_ != nullptr; }

private:
    HINTERNET handle_ = nullptr;
};

HttpStreamError ClassifyWinHttpError(DWORD err) noexcept {
    if (err == ERROR_WINHTTP_TIMEOUT) {
        return HttpStreamError::Timeout;
    }
    if (err == ERROR_WINHTTP_NAME_NOT_RESOLVED ||
        err == ERROR_WINHTTP_CANNOT_CONNECT ||
        err == ERROR_WINHTTP_CONNECTION_ERROR) {
        return HttpStreamError::NetworkOffline;
    }
    if (err == ERROR_WINHTTP_OPERATION_CANCELLED) {
        return HttpStreamError::Cancelled;
    }
    return HttpStreamError::HttpStatusError;
}
#endif

} // namespace

WinHttpStreamClient::WinHttpStreamClient(std::string userAgent) noexcept
    : userAgent_(userAgent.empty() ? "EnjoyClass-Studio/1.0" : std::move(userAgent)) {}

WinHttpStreamClient::~WinHttpStreamClient() {
    {
        std::lock_guard<std::mutex> lock(tasksMutex_);
        for (const auto& task : tasks_) {
            task->cancelled.store(true, std::memory_order_release);
        }
    }
    JoinAll();
}

void WinHttpStreamClient::ReapFinishedLocked() {
    auto it = tasks_.begin();
    while (it != tasks_.end()) {
        if ((*it)->finished.load(std::memory_order_acquire)) {
            if ((*it)->worker.joinable()) {
                (*it)->worker.join();
            }
            it = tasks_.erase(it);
        } else {
            ++it;
        }
    }
}

void WinHttpStreamClient::JoinAll() noexcept {
    std::vector<std::shared_ptr<ActiveTask>> pending;
    {
        std::lock_guard<std::mutex> lock(tasksMutex_);
        pending.swap(tasks_);
    }
    for (auto& task : pending) {
        if (task && task->worker.joinable()) {
            task->worker.join();
        }
    }
}

bool WinHttpStreamClient::IsOnline() const noexcept {
    if (forceOffline_.load(std::memory_order_acquire)) {
        return false;
    }
#if defined(_WIN32)
    return true;
#else
    return false;
#endif
}

void WinHttpStreamClient::Cancel(std::uint64_t handle) noexcept {
    std::lock_guard<std::mutex> lock(tasksMutex_);
    for (const auto& task : tasks_) {
        if (task && task->handle == handle) {
            task->cancelled.store(true, std::memory_order_release);
            break;
        }
    }
}

std::uint64_t WinHttpStreamClient::SendAsync(
    const HttpStreamRequest& request,
    HttpStreamCallbacks callbacks) {
    const std::uint64_t handle = nextHandle_.fetch_add(1u, std::memory_order_relaxed);

    if (!IsOnline() || request.endpointUrl.empty()) {
        if (callbacks.onFinish) {
            callbacks.onFinish(HttpStreamError::NetworkOffline, 0, "");
        }
        return handle;
    }

#if defined(_WIN32)
    auto task = std::make_shared<ActiveTask>();
    task->handle = handle;

    HttpStreamRequest reqCopy = request;
    std::string uaCopy = userAgent_;

    task->worker = std::thread([task, req = std::move(reqCopy), ua = std::move(uaCopy), cb = std::move(callbacks)]() mutable {
        auto finishWith = [&](HttpStreamError err, int status, std::string_view body) {
            if (cb.onFinish) {
                cb.onFinish(err, status, body);
            }
            task->finished.store(true, std::memory_order_release);
        };

        if (task->cancelled.load(std::memory_order_acquire)) {
            finishWith(HttpStreamError::Cancelled, 0, "");
            return;
        }

        const std::wstring wideUrl = Utf8ToWide(req.endpointUrl);
        URL_COMPONENTS urlComp{};
        urlComp.dwStructSize = sizeof(urlComp);
        urlComp.dwSchemeLength = static_cast<DWORD>(-1);
        urlComp.dwHostNameLength = static_cast<DWORD>(-1);
        urlComp.dwUrlPathLength = static_cast<DWORD>(-1);
        urlComp.dwExtraInfoLength = static_cast<DWORD>(-1);

        if (!WinHttpCrackUrl(wideUrl.c_str(), static_cast<DWORD>(wideUrl.size()), 0, &urlComp) ||
            urlComp.lpszHostName == nullptr || urlComp.dwHostNameLength == 0) {
            finishWith(HttpStreamError::HttpStatusError, 0, "");
            return;
        }

        const std::wstring host(urlComp.lpszHostName, urlComp.dwHostNameLength);
        std::wstring path = (urlComp.lpszUrlPath != nullptr && urlComp.dwUrlPathLength > 0)
            ? std::wstring(urlComp.lpszUrlPath, urlComp.dwUrlPathLength)
            : std::wstring(L"/");
        if (urlComp.lpszExtraInfo != nullptr && urlComp.dwExtraInfoLength > 0) {
            path.append(urlComp.lpszExtraInfo, urlComp.dwExtraInfoLength);
        }
        const bool useHttps = (urlComp.nScheme == INTERNET_SCHEME_HTTPS);

        WinHttpHandleGuard session(WinHttpOpen(
            Utf8ToWide(ua).c_str(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            WINHTTP_NO_PROXY_NAME,
            WINHTTP_NO_PROXY_BYPASS,
            0));
        if (!session) {
            finishWith(ClassifyWinHttpError(GetLastError()), 0, "");
            return;
        }

        const int timeoutMs = static_cast<int>(std::max<std::uint32_t>(500u, req.timeoutMs));
        WinHttpSetTimeouts(session.Get(), timeoutMs, timeoutMs, timeoutMs, timeoutMs);

        WinHttpHandleGuard connect(WinHttpConnect(session.Get(), host.c_str(), urlComp.nPort, 0));
        if (!connect) {
            finishWith(ClassifyWinHttpError(GetLastError()), 0, "");
            return;
        }

        WinHttpHandleGuard requestHandle(WinHttpOpenRequest(
            connect.Get(),
            L"POST",
            path.c_str(),
            nullptr,
            WINHTTP_NO_REFERER,
            WINHTTP_DEFAULT_ACCEPT_TYPES,
            useHttps ? WINHTTP_FLAG_SECURE : 0));
        if (!requestHandle) {
            finishWith(ClassifyWinHttpError(GetLastError()), 0, "");
            return;
        }

        std::wstring headers = L"Content-Type: application/json\r\nAccept: text/event-stream, application/json\r\n";
        if (!req.bearerToken.empty()) {
            headers += L"Authorization: Bearer ";
            headers += Utf8ToWide(req.bearerToken);
            headers += L"\r\n";
        }
        WinHttpAddRequestHeaders(
            requestHandle.Get(),
            headers.c_str(),
            static_cast<DWORD>(headers.size()),
            WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE);

        const BOOL sent = WinHttpSendRequest(
            requestHandle.Get(),
            WINHTTP_NO_ADDITIONAL_HEADERS,
            0,
            req.requestBodyJson.empty() ? WINHTTP_NO_REQUEST_DATA : const_cast<char*>(req.requestBodyJson.data()),
            static_cast<DWORD>(req.requestBodyJson.size()),
            static_cast<DWORD>(req.requestBodyJson.size()),
            0);
        if (!sent || !WinHttpReceiveResponse(requestHandle.Get(), nullptr)) {
            finishWith(
                task->cancelled.load(std::memory_order_acquire)
                    ? HttpStreamError::Cancelled
                    : ClassifyWinHttpError(GetLastError()),
                0,
                "");
            return;
        }

        DWORD statusCode = 0;
        DWORD statusSize = sizeof(statusCode);
        WinHttpQueryHeaders(
            requestHandle.Get(),
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            WINHTTP_HEADER_NAME_BY_INDEX,
            &statusCode,
            &statusSize,
            WINHTTP_NO_HEADER_INDEX);

        std::string fullBody;
        char buffer[4096];
        for (;;) {
            if (task->cancelled.load(std::memory_order_acquire)) {
                finishWith(HttpStreamError::Cancelled, static_cast<int>(statusCode), fullBody);
                return;
            }
            DWORD available = 0;
            if (!WinHttpQueryDataAvailable(requestHandle.Get(), &available)) {
                finishWith(ClassifyWinHttpError(GetLastError()), static_cast<int>(statusCode), fullBody);
                return;
            }
            if (available == 0) {
                break;
            }
            const DWORD toRead = std::min<DWORD>(available, static_cast<DWORD>(sizeof(buffer)));
            DWORD bytesRead = 0;
            if (!WinHttpReadData(requestHandle.Get(), buffer, toRead, &bytesRead)) {
                finishWith(ClassifyWinHttpError(GetLastError()), static_cast<int>(statusCode), fullBody);
                return;
            }
            if (bytesRead == 0) {
                break;
            }
            const std::string_view chunk(buffer, bytesRead);
            fullBody.append(chunk.data(), chunk.size());
            if (statusCode >= 200 && statusCode < 300 && cb.onChunk) {
                cb.onChunk(chunk);
            }
        }

        const HttpStreamError finalErr =
            (statusCode >= 200 && statusCode < 300) ? HttpStreamError::None : HttpStreamError::HttpStatusError;
        finishWith(finalErr, static_cast<int>(statusCode), fullBody);
    });

    {
        std::lock_guard<std::mutex> lock(tasksMutex_);
        ReapFinishedLocked();
        tasks_.push_back(std::move(task));
    }
    return handle;
#else
    if (callbacks.onFinish) {
        callbacks.onFinish(HttpStreamError::NetworkOffline, 0, "");
    }
    return handle;
#endif
}

} // namespace enjoyclass
