#include <windows.h>
#include <fcntl.h>
#include <io.h>
#include <objbase.h>
#include <shellapi.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <wincred.h>

enum { DONE = 0, MISSING = -1, NO_PROGRAM = -2, REFUSED = -3 };
enum { DARK = 1, LIGHT = 2, LESS_MOTION = 4 };

static wchar_t *wide(const uint8_t *text, uint64_t length) {
    if (!text || length == 0u || length > 32000u || memchr(text, 0, (size_t)length)) return NULL;
    int room = MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, (const char *)text, (int)length, NULL, 0);
    if (room <= 0) return NULL;
    wchar_t *out = calloc((size_t)room + 1u, sizeof(wchar_t));
    if (!out) return NULL;
    if (MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, (const char *)text, (int)length, out, room) != room) {
        free(out);
        return NULL;
    }
    return out;
}

int32_t focus_windows_open(const uint8_t *item, uint64_t length) {
    wchar_t *target = wide(item, length);
    if (!target) return REFUSED;
    bool is_path = length > 2u && target[1] == L':' && (target[2] == L'/' || target[2] == L'\\');
    for (wchar_t *at = target; is_path && *at; at++) {
        if (*at == L'/') *at = L'\\';
    }
    HRESULT entered = CoInitializeEx(NULL, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
    SHELLEXECUTEINFOW ask = {
        .cbSize = sizeof(ask),
        .fMask = SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        .lpVerb = L"open",
        .lpFile = target,
        .nShow = SW_SHOWNORMAL,
    };
    int32_t answer = DONE;
    if (!ShellExecuteExW(&ask)) {
        DWORD why = GetLastError();
        answer = why == ERROR_FILE_NOT_FOUND || why == ERROR_PATH_NOT_FOUND ? MISSING
               : why == ERROR_NO_ASSOCIATION ? NO_PROGRAM
               : REFUSED;
    }
    if (SUCCEEDED(entered)) CoUninitialize();
    free(target);
    return answer;
}

static const wchar_t LOOKS[] = L"Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize";

uint32_t focus_windows_look(void) {
    DWORD light = 1u;
    DWORD room = sizeof(light);
    uint32_t look = 0u;
    if (RegGetValueW(HKEY_CURRENT_USER, LOOKS, L"AppsUseLightTheme", RRF_RT_REG_DWORD, NULL, &light, &room) == ERROR_SUCCESS) {
        look |= light ? LIGHT : DARK;
    }
    BOOL moves = TRUE;
    if (SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0u, &moves, 0u) && !moves) look |= LESS_MOTION;
    return look;
}

int32_t focus_windows_follow_look(int32_t event) {
    static HKEY looks;
    if (!looks && RegOpenKeyExW(HKEY_CURRENT_USER, LOOKS, 0u, KEY_NOTIFY, &looks) != ERROR_SUCCESS) return REFUSED;
    LSTATUS asked = RegNotifyChangeKeyValue(
        looks, FALSE, REG_NOTIFY_CHANGE_LAST_SET | REG_NOTIFY_THREAD_AGNOSTIC, (HANDLE)(intptr_t)event, TRUE
    );
    return asked == ERROR_SUCCESS ? DONE : REFUSED;
}

int32_t focus_windows_find_secret(const uint8_t *name, uint64_t name_length, uint8_t *out, uint64_t room, uint64_t *length) {
    if (!out || !length) return REFUSED;
    *length = 0u;
    wchar_t *target = wide(name, name_length);
    if (!target) return REFUSED;
    PCREDENTIALW held = NULL;
    BOOL found = CredReadW(target, CRED_TYPE_GENERIC, 0u, &held);
    DWORD why = found ? 0u : GetLastError();
    free(target);
    if (!found) return why == ERROR_NOT_FOUND ? MISSING : REFUSED;
    int32_t answer = REFUSED;
    if (held->CredentialBlobSize <= room) {
        memcpy(out, held->CredentialBlob, held->CredentialBlobSize);
        *length = held->CredentialBlobSize;
        answer = DONE;
    }
    if (held->CredentialBlobSize) SecureZeroMemory(held->CredentialBlob, held->CredentialBlobSize);
    CredFree(held);
    return answer;
}

int32_t focus_windows_keep_secret(
    const uint8_t *name, uint64_t name_length, const uint8_t *label, uint64_t label_length, const uint8_t *secret, uint64_t length
) {
    if (!secret || length == 0u || length > CRED_MAX_CREDENTIAL_BLOB_SIZE) return REFUSED;
    wchar_t *target = wide(name, name_length);
    if (!target) return REFUSED;
    wchar_t *shown = wide(label, label_length);
    CREDENTIALW held = {
        .Type = CRED_TYPE_GENERIC,
        .TargetName = target,
        .Comment = shown && wcslen(shown) < CRED_MAX_STRING_LENGTH ? shown : NULL,
        .CredentialBlobSize = (DWORD)length,
        .CredentialBlob = (LPBYTE)(uintptr_t)secret,
        .Persist = CRED_PERSIST_LOCAL_MACHINE,
        .UserName = L"focus",
    };
    BOOL kept = CredWriteW(&held, 0u);
    free(shown);
    free(target);
    return kept ? DONE : REFUSED;
}

int32_t focus_windows_remove_secret(const uint8_t *name, uint64_t name_length) {
    wchar_t *target = wide(name, name_length);
    if (!target) return REFUSED;
    BOOL gone = CredDeleteW(target, CRED_TYPE_GENERIC, 0u);
    DWORD why = gone ? 0u : GetLastError();
    free(target);
    return gone || why == ERROR_NOT_FOUND ? DONE : REFUSED;
}

static bool send_errors(HANDLE file) {
    int end = _open_osfhandle((intptr_t)file, _O_APPEND | _O_BINARY);
    if (end < 0) {
        CloseHandle(file);
        return false;
    }
    FILE *errors = NULL;
    bool is_sent = freopen_s(&errors, "NUL", "w", stderr) == 0 && errors && _dup2(end, _fileno(errors)) == 0;
    if (is_sent) {
        setvbuf(errors, NULL, _IONBF, 0);
        if (_fileno(errors) != 2) _dup2(end, 2);
        SetStdHandle(STD_ERROR_HANDLE, (HANDLE)_get_osfhandle(_fileno(errors)));
    }
    _close(end);
    return is_sent;
}

int32_t focus_windows_send_errors(const uint8_t *path, uint64_t path_length, const uint8_t *head, uint64_t head_length) {
    wchar_t *target = wide(path, path_length);
    if (!target) return REFUSED;
    HANDLE file = CreateFileW(target, FILE_APPEND_DATA | SYNCHRONIZE, FILE_SHARE_READ, NULL, CREATE_NEW, FILE_ATTRIBUTE_NORMAL, NULL);
    free(target);
    if (file == INVALID_HANDLE_VALUE) return REFUSED;
    DWORD written = 0u;
    WriteFile(file, head, (DWORD)head_length, &written, NULL);
    return send_errors(file) ? DONE : REFUSED;
}

int32_t focus_windows_stop_errors(void) {
    HANDLE nowhere = CreateFileW(L"NUL", GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_EXISTING, 0u, NULL);
    return nowhere != INVALID_HANDLE_VALUE && send_errors(nowhere) ? DONE : REFUSED;
}
