#pragma once

#include "aero/app/AeroAppHost.hpp"
#include "aero/render/FontAtlas.hpp"
#include <filesystem>
#include <windows.h>

namespace enjoyclass {
// SimHei lacks chemical indices, scientific exponents and several math operators.
// FontAtlas uses Segoe UI Symbol in its global fallback chain once registered.
inline void LoadScienceSymbols(aero::AeroAppHost& host) {
    wchar_t windows[MAX_PATH]{};
    const auto length = GetWindowsDirectoryW(windows, MAX_PATH);
    const auto store = host.ResourceStore();
    if (!store || length == 0 || length >= MAX_PATH) return;
    auto& fonts = store->Fonts();
    if (!fonts.HasFontFamily("Segoe UI Symbol")) {
        const auto path = std::filesystem::path(windows) / L"Fonts" / L"seguisym.ttf";
        (void)fonts.LoadTrueTypeFontFromFile(path.generic_string(), "Segoe UI Symbol");
    }
}
} // namespace enjoyclass
