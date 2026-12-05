#ifndef TERMINA_WINDOWS_PATHS_H
#define TERMINA_WINDOWS_PATHS_H

#include <windows.h>

static inline bool wide_path(const char *path, wchar_t *out, int capacity) {
    if (!MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, path, -1, out, capacity)) return false;
    for (wchar_t *ch = out; *ch; ++ch)
        if (*ch == L'/') *ch = L'\\';
    return true;
}

static inline bool utf8_path(const wchar_t *path, char *out, int capacity) {
    if (!WideCharToMultiByte(CP_UTF8, 0, path, -1, out, capacity, NULL, NULL)) return false;
    for (char *ch = out; *ch; ++ch)
        if (*ch == '\\') *ch = '/';
    return true;
}

#endif
