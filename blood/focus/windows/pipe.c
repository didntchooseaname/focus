#include <windows.h>
#include <aclapi.h>
#include <sddl.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <wchar.h>

enum { DONE = 0, MISSING = -1, REFUSED = -3, SILENT = -4, HUNG_UP = -5, NOT_PRIVATE = -6, TOO_LONG = -7, TAKEN = -8 };
enum { HEARING_MS = 5000, ANSWER_MS = 15000, PARTING_MS = 1000, REST_MS = 100, AT_ONCE = 65536, LONGEST_NAME = 64 };

typedef struct {
    uint8_t *bytes;
    uint64_t length;
    uint64_t room;
} Line;

typedef struct {
    HANDLE pipe;
    HANDLE quit;
    HANDLE answered;
    HANDLE rung;
    HANDLE thread;
    SRWLOCK lock;
    Line asked;
    Line answer;
    uint64_t number;
    uint64_t longest;
    bool is_open;
} Door;

static void drop(Line *line) {
    free(line->bytes);
    *line = (Line){0};
}

static bool push(Line *line, const uint8_t *bytes, uint64_t length) {
    if (length > line->room - line->length) {
        uint64_t room = (line->length + length) * 2u;
        uint8_t *more = realloc(line->bytes, (size_t)room);
        if (!more) return false;
        line->bytes = more;
        line->room = room;
    }
    memcpy(line->bytes + line->length, bytes, (size_t)length);
    line->length += length;
    return true;
}

static TOKEN_USER *current_user(void) {
    HANDLE token = NULL;
    if (!OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &token)) return NULL;
    DWORD room = 0u;
    GetTokenInformation(token, TokenUser, NULL, 0u, &room);
    TOKEN_USER *user = room ? malloc(room) : NULL;
    if (user && !GetTokenInformation(token, TokenUser, user, room, &room)) {
        free(user);
        user = NULL;
    }
    CloseHandle(token);
    return user;
}

static bool place_of(const uint8_t *name, uint64_t length, PSID user, wchar_t out[256]) {
    if (length == 0u || length > LONGEST_NAME) return false;
    wchar_t plain[LONGEST_NAME + 1] = {0};
    for (uint64_t i = 0u; i < length; i++) {
        bool is_plain = (name[i] >= 'a' && name[i] <= 'z') || (name[i] >= '0' && name[i] <= '9') || name[i] == '-';
        if (!is_plain) return false;
        plain[i] = (wchar_t)name[i];
    }
    wchar_t *who = NULL;
    if (!ConvertSidToStringSidW(user, &who)) return false;
    int written = swprintf(out, 256u, L"\\\\.\\pipe\\focus-%ls-%ls", who, plain);
    LocalFree(who);
    return written > 0;
}

static bool finish(HANDLE pipe, HANDLE quit, OVERLAPPED *turn, BOOL started, DWORD patience, DWORD *count) {
    *count = 0u;
    if (!started && GetLastError() != ERROR_IO_PENDING) return false;
    HANDLE both[2] = {turn->hEvent, quit};
    DWORD woke = WaitForMultipleObjects(quit ? 2u : 1u, both, FALSE, patience);
    if (woke != WAIT_OBJECT_0) {
        CancelIoEx(pipe, turn);
        GetOverlappedResult(pipe, turn, count, TRUE);
        SetLastError(WAIT_TIMEOUT);
        return false;
    }
    return GetOverlappedResult(pipe, turn, count, FALSE);
}

static int32_t hear(HANDLE pipe, HANDLE quit, OVERLAPPED *turn, uint64_t longest, DWORD patience, Line *line) {
    ULONGLONG until = GetTickCount64() + patience;
    uint8_t *part = malloc(AT_ONCE);
    int32_t answer = REFUSED;
    while (part) {
        ULONGLONG now = GetTickCount64();
        if (now >= until) { answer = SILENT; break; }
        DWORD count = 0u;
        BOOL started = ReadFile(pipe, part, AT_ONCE, NULL, turn);
        if (!finish(pipe, quit, turn, started, (DWORD)(until - now), &count)) {
            answer = GetLastError() == WAIT_TIMEOUT ? SILENT : HUNG_UP;
            break;
        }
        if (count == 0u) continue;
        const uint8_t *end = memchr(part, '\n', count);
        uint64_t kept = end ? (uint64_t)(end - part) : count;
        if (line->length + kept > longest) { answer = TOO_LONG; break; }
        if (!push(line, part, kept)) break;
        if (end) { answer = DONE; break; }
    }
    free(part);
    return answer;
}

static bool say(HANDLE pipe, HANDLE quit, OVERLAPPED *turn, const uint8_t *text, uint64_t length, DWORD patience) {
    Line line = {0};
    bool is_said = push(&line, text, length) && push(&line, (const uint8_t *)"\n", 1u);
    uint64_t sent = 0u;
    while (is_said && sent < line.length) {
        DWORD count = 0u;
        DWORD part = line.length - sent > AT_ONCE ? AT_ONCE : (DWORD)(line.length - sent);
        BOOL started = WriteFile(pipe, line.bytes + sent, part, NULL, turn);
        is_said = finish(pipe, quit, turn, started, patience, &count);
        sent += count;
    }
    drop(&line);
    return is_said;
}

static bool let_in(Door *door, OVERLAPPED *turn) {
    DWORD count = 0u;
    if (ConnectNamedPipe(door->pipe, turn)) return true;
    if (GetLastError() == ERROR_PIPE_CONNECTED) return true;
    return finish(door->pipe, door->quit, turn, FALSE, INFINITE, &count);
}

static void put(Door *door, Line *line) {
    AcquireSRWLockExclusive(&door->lock);
    drop(&door->asked);
    drop(&door->answer);
    door->asked = *line;
    door->number++;
    door->is_open = true;
    ResetEvent(door->answered);
    ReleaseSRWLockExclusive(&door->lock);
    *line = (Line){0};
    SetEvent(door->rung);
}

static Line taken_answer(Door *door) {
    AcquireSRWLockExclusive(&door->lock);
    Line answer = door->answer;
    door->answer = (Line){0};
    drop(&door->asked);
    door->is_open = false;
    ReleaseSRWLockExclusive(&door->lock);
    return answer;
}

static DWORD WINAPI serve(void *given) {
    Door *door = given;
    OVERLAPPED turn = {.hEvent = CreateEventW(NULL, TRUE, FALSE, NULL)};
    while (turn.hEvent && WaitForSingleObject(door->quit, 0u) != WAIT_OBJECT_0) {
        if (!let_in(door, &turn)) {
            DisconnectNamedPipe(door->pipe);
            WaitForSingleObject(door->quit, REST_MS);
            continue;
        }
        Line line = {0};
        if (hear(door->pipe, door->quit, &turn, door->longest, HEARING_MS, &line) == DONE && line.length > 0u) {
            put(door, &line);
            HANDLE both[2] = {door->answered, door->quit};
            WaitForMultipleObjects(2u, both, FALSE, ANSWER_MS);
            Line answer = taken_answer(door);
            if (answer.length > 0u && say(door->pipe, door->quit, &turn, answer.bytes, answer.length, HEARING_MS)) {
                Line rest = {0};
                hear(door->pipe, door->quit, &turn, AT_ONCE, PARTING_MS, &rest);
                drop(&rest);
            }
            drop(&answer);
        }
        drop(&line);
        DisconnectNamedPipe(door->pipe);
    }
    if (turn.hEvent) CloseHandle(turn.hEvent);
    return 0u;
}

static void release(Door *door) {
    if (door->thread) {
        SetEvent(door->quit);
        WaitForSingleObject(door->thread, INFINITE);
        CloseHandle(door->thread);
    }
    if (door->pipe && door->pipe != INVALID_HANDLE_VALUE) CloseHandle(door->pipe);
    if (door->quit) CloseHandle(door->quit);
    if (door->answered) CloseHandle(door->answered);
    drop(&door->asked);
    drop(&door->answer);
    free(door);
}

int32_t focus_windows_door_open(const uint8_t *name, uint64_t name_length, int32_t rung, uint64_t longest, uint64_t *out) {
    *out = 0u;
    TOKEN_USER *user = current_user();
    wchar_t place[256];
    wchar_t *who = NULL;
    if (!user || !place_of(name, name_length, user->User.Sid, place) || !ConvertSidToStringSidW(user->User.Sid, &who)) {
        free(user);
        return REFUSED;
    }
    wchar_t rule[512];
    int written = swprintf(rule, 512u, L"O:%lsD:P(A;;GA;;;%ls)", who, who);
    LocalFree(who);
    free(user);
    SECURITY_ATTRIBUTES guard = {.nLength = sizeof(guard)};
    if (written <= 0 || !ConvertStringSecurityDescriptorToSecurityDescriptorW(rule, SDDL_REVISION_1, &guard.lpSecurityDescriptor, NULL)) return REFUSED;
    Door *door = calloc(1u, sizeof(*door));
    if (!door) {
        LocalFree(guard.lpSecurityDescriptor);
        return REFUSED;
    }
    InitializeSRWLock(&door->lock);
    door->rung = (HANDLE)(intptr_t)rung;
    door->longest = longest;
    door->pipe = CreateNamedPipeW(place, PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED | FILE_FLAG_FIRST_PIPE_INSTANCE,
                                  PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS, 1u, AT_ONCE, AT_ONCE, 0u, &guard);
    DWORD why = GetLastError();
    LocalFree(guard.lpSecurityDescriptor);
    if (door->pipe == INVALID_HANDLE_VALUE) {
        release(door);
        return why == ERROR_ACCESS_DENIED || why == ERROR_PIPE_BUSY ? TAKEN : REFUSED;
    }
    door->quit = CreateEventW(NULL, TRUE, FALSE, NULL);
    door->answered = CreateEventW(NULL, TRUE, FALSE, NULL);
    door->thread = door->quit && door->answered ? CreateThread(NULL, 0u, serve, door, 0u, NULL) : NULL;
    if (!door->thread) {
        release(door);
        return REFUSED;
    }
    *out = (uint64_t)(uintptr_t)door;
    return DONE;
}

uint64_t focus_windows_door_waiting(uint64_t at) {
    Door *door = (Door *)(uintptr_t)at;
    AcquireSRWLockShared(&door->lock);
    uint64_t length = door->asked.length;
    ReleaseSRWLockShared(&door->lock);
    return length;
}

int32_t focus_windows_door_take(uint64_t at, uint8_t *out, uint64_t room, uint64_t *number) {
    Door *door = (Door *)(uintptr_t)at;
    int32_t answer = MISSING;
    AcquireSRWLockExclusive(&door->lock);
    if (door->asked.length > 0u && door->asked.length == room) {
        memcpy(out, door->asked.bytes, (size_t)room);
        *number = door->number;
        drop(&door->asked);
        answer = DONE;
    }
    ReleaseSRWLockExclusive(&door->lock);
    return answer;
}

int32_t focus_windows_door_answer(uint64_t at, uint64_t number, const uint8_t *text, uint64_t length) {
    Door *door = (Door *)(uintptr_t)at;
    int32_t answer = HUNG_UP;
    AcquireSRWLockExclusive(&door->lock);
    if (door->is_open && door->number == number && door->answer.length == 0u && push(&door->answer, text, length)) {
        SetEvent(door->answered);
        answer = DONE;
    }
    ReleaseSRWLockExclusive(&door->lock);
    return answer;
}

void focus_windows_door_close(uint64_t at) {
    if (at) release((Door *)(uintptr_t)at);
}

static bool is_of(HANDLE pipe, PSID user) {
    PSID owner = NULL;
    PSECURITY_DESCRIPTOR held = NULL;
    if (GetSecurityInfo(pipe, SE_KERNEL_OBJECT, OWNER_SECURITY_INFORMATION, &owner, NULL, NULL, NULL, &held) != ERROR_SUCCESS) return false;
    bool is_same = owner && EqualSid(owner, user);
    LocalFree(held);
    return is_same;
}

int32_t focus_windows_ask(const uint8_t *name, uint64_t name_length, const uint8_t *text, uint64_t text_length, uint32_t patience, uint8_t *out,
                          uint64_t room, uint64_t *length) {
    *length = 0u;
    TOKEN_USER *user = current_user();
    wchar_t place[256];
    if (!user || !place_of(name, name_length, user->User.Sid, place)) {
        free(user);
        return REFUSED;
    }
    ULONGLONG until = GetTickCount64() + patience;
    HANDLE pipe = INVALID_HANDLE_VALUE;
    int32_t answer = DONE;
    while (answer == DONE && pipe == INVALID_HANDLE_VALUE) {
        pipe = CreateFileW(place, GENERIC_READ | GENERIC_WRITE, 0u, NULL, OPEN_EXISTING, FILE_FLAG_OVERLAPPED | SECURITY_SQOS_PRESENT | SECURITY_ANONYMOUS, NULL);
        if (pipe != INVALID_HANDLE_VALUE) break;
        DWORD why = GetLastError();
        ULONGLONG now = GetTickCount64();
        if (why == ERROR_FILE_NOT_FOUND) answer = MISSING;
        else if (why != ERROR_PIPE_BUSY) answer = why == ERROR_ACCESS_DENIED ? NOT_PRIVATE : REFUSED;
        else if (now >= until) answer = SILENT;
        else if (!WaitNamedPipeW(place, (DWORD)(until - now)) && GetLastError() == ERROR_FILE_NOT_FOUND) answer = MISSING;
    }
    if (answer == DONE && !is_of(pipe, user->User.Sid)) answer = NOT_PRIVATE;
    free(user);
    OVERLAPPED turn = {.hEvent = CreateEventW(NULL, TRUE, FALSE, NULL)};
    if (answer == DONE && !turn.hEvent) answer = REFUSED;
    if (answer == DONE) {
        ULONG server = 0u;
        if (GetNamedPipeServerProcessId(pipe, &server)) AllowSetForegroundWindow(server);
        ULONGLONG now = GetTickCount64();
        Line line = {0};
        if (!say(pipe, NULL, &turn, text, text_length, now < until ? (DWORD)(until - now) : 0u)) answer = HUNG_UP;
        now = GetTickCount64();
        if (answer == DONE) answer = hear(pipe, NULL, &turn, room, now < until ? (DWORD)(until - now) : 0u, &line);
        if (answer == DONE) {
            memcpy(out, line.bytes, (size_t)line.length);
            *length = line.length;
        }
        drop(&line);
    }
    if (turn.hEvent) CloseHandle(turn.hEvent);
    if (pipe != INVALID_HANDLE_VALUE) CloseHandle(pipe);
    return answer;
}
