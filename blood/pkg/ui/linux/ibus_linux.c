#include "shell_linux.h"

#if UI_LINUX_HAS_IBUS
#ifndef UI_LINUX_SHELL_UNITY
UI_LINUX_DEP_LIB("dbus-1");
#endif
#include <dbus/dbus.h>
#include <stdarg.h>
#include <sys/socket.h>
#include <sys/un.h>

#define UI_IBUS_ANSWER_NS 300000000uLL
#define UI_IBUS_RETRY_NS  5000000000uLL

#define IBUS_SERVICE       "org.freedesktop.IBus"
#define IBUS_CONTEXT_IFACE "org.freedesktop.IBus.InputContext"

#define IBUS_CAP_PREEDIT 1u
#define IBUS_CAP_FOCUS   8u
#define IBUS_RELEASE     (1u << 30)
#define IBUS_PURPOSE_FREE     0u
#define IBUS_PURPOSE_PASSWORD 8u
#define IBUS_HINT_PRIVATE     (1u << 11)

typedef enum { IBUS_KEY_NONE, IBUS_KEY_ASKED, IBUS_KEY_LATE } UiIbusKey;

typedef struct UiIbus {
    DBusConnection *bus;
    DBusWatch      *watches[4];
    uint32_t        hello, made;
    char           *context;
    uint64_t        next_try_ns;
    UiIbusKey             key_state;
    uint32_t              key_call;
    uint64_t              key_deadline;
    xcb_key_press_event_t key;
    bool                  key_repeats;
    UiImeCursor cursor;
    uint32_t    told_active;
    int32_t     told_at[4];
    bool        composed;
} UiIbus;

static dbus_bool_t ibus_watch_add(DBusWatch *watch, void *data) {
    UiIbus *b = data;
    for (size_t i = 0u; i < sizeof b->watches / sizeof b->watches[0]; i++) {
        if (b->watches[i]) continue;
        b->watches[i] = watch;
        return TRUE;
    }
    return FALSE;
}

static void ibus_watch_remove(DBusWatch *watch, void *data) {
    UiIbus *b = data;
    for (size_t i = 0u; i < sizeof b->watches / sizeof b->watches[0]; i++) if (b->watches[i] == watch) b->watches[i] = NULL;
}

static bool ibus_read_line(const char *path, const char *start, char *out, size_t cap) {
    FILE *f = fopen(path, "re");
    if (!f) return false;
    size_t skip = strlen(start);
    char line[1024];
    bool found = false;
    while (!found && fgets(line, sizeof line, f)) {
        if (strncmp(line, start, skip) != 0) continue;
        line[strcspn(line, "\r\n")] = '\0';
        size_t len = strlen(line + skip);
        found = len > 0u && len < cap;
        if (found) memcpy(out, line + skip, len + 1u);
    }
    fclose(f);
    return found;
}

static bool ibus_read_address(const char *display, char *out, size_t cap) {
    char machine[64];
    if (!ibus_read_line("/etc/machine-id", "", machine, sizeof machine)
        && !ibus_read_line("/var/lib/dbus/machine-id", "", machine, sizeof machine)) return false;
    const char *config = getenv("XDG_CONFIG_HOME");
    const char *home = getenv("HOME");
    bool has_config = config && config[0] == '/';
    if (!has_config && (!home || !home[0])) return false;
    char path[1024];
    int n = snprintf(path, sizeof path, "%s%s/ibus/bus/%s-%s", has_config ? config : home, has_config ? "" : "/.config", machine, display);
    return n > 0 && (size_t)n < sizeof path && ibus_read_line(path, "IBUS_ADDRESS=", out, cap);
}

static bool ibus_find_address(char *out, size_t cap) {
    const char *modifiers = getenv("XMODIFIERS");
    if (modifiers && strstr(modifiers, "@im=none")) return false;
    const char *given = getenv("IBUS_ADDRESS");
    if (given && given[0]) {
        int n = snprintf(out, cap, "%s", given);
        return n > 0 && (size_t)n < cap;
    }
    char display[256];
    int host = 0, number = 0;
    const char *x = getenv("DISPLAY");
    const char *colon = x ? strrchr(x, ':') : NULL;
    if (colon) {
        host = (int)(colon - x);
        number = (int)strcspn(colon + 1, ".");
        int n = snprintf(display, sizeof display, "%.*s-%.*s", host > 0 ? host : 4, host > 0 ? x : "unix", number, colon + 1);
        if (n > 0 && (size_t)n < sizeof display && ibus_read_address(display, out, cap)) return true;
    }
    const char *wayland = getenv("WAYLAND_DISPLAY");
    if (!wayland || !wayland[0]) return false;
    int n = snprintf(display, sizeof display, "unix-%s", wayland);
    return n > 0 && (size_t)n < sizeof display && ibus_read_address(display, out, cap);
}

static bool ibus_listens(const char *address) {
    DBusAddressEntry **entries = NULL;
    int count = 0;
    if (!dbus_parse_address(address, &entries, &count, NULL)) return false;
    struct sockaddr_un to = { .sun_family = AF_UNIX };
    size_t len = 0u;
    if (count == 1 && strcmp(dbus_address_entry_get_method(entries[0]), "unix") == 0) {
        const char *path = dbus_address_entry_get_value(entries[0], "path");
        const char *hidden = path ? NULL : dbus_address_entry_get_value(entries[0], "abstract");
        const char *name = path ? path : hidden;
        size_t at = hidden ? 1u : 0u;
        size_t n = name ? strlen(name) : 0u;
        if (n > 0u && at + n < sizeof to.sun_path) {
            memcpy(to.sun_path + at, name, n);
            len = offsetof(struct sockaddr_un, sun_path) + at + n + (hidden ? 0u : 1u);
        }
    }
    dbus_address_entries_free(entries);
    int fd = len > 0u ? socket(AF_UNIX, SOCK_STREAM | SOCK_CLOEXEC | SOCK_NONBLOCK, 0) : -1;
    bool listens = fd >= 0 && connect(fd, (const struct sockaddr *)&to, (socklen_t)len) == 0;
    if (fd >= 0) close(fd);
    return listens;
}

static uint32_t ibus_call(UiIbus *b, const char *path, const char *iface, const char *member, bool wants_answer, int first, ...) {
    bool to_bus = strcmp(iface, DBUS_INTERFACE_DBUS) == 0;
    DBusMessage *call = dbus_message_new_method_call(to_bus ? DBUS_SERVICE_DBUS : IBUS_SERVICE, path, iface, member);
    if (!call) return 0u;
    va_list args;
    va_start(args, first);
    bool is_whole = dbus_message_append_args_valist(call, first, args);
    va_end(args);
    dbus_message_set_no_reply(call, !wants_answer);
    dbus_uint32_t serial = 0u;
    bool sent = is_whole && dbus_connection_send(b->bus, call, &serial);
    dbus_message_unref(call);
    return sent ? serial : 0u;
}

#define ibus_tell(b, member, ...) ((void)ibus_call((b), (b)->context, IBUS_CONTEXT_IFACE, (member), false, __VA_ARGS__))

static void ibus_tell_content(UiIbus *b, bool is_secret) {
    DBusMessage *call = dbus_message_new_method_call(IBUS_SERVICE, b->context, DBUS_INTERFACE_PROPERTIES, "Set");
    if (!call) return;
    const char *iface = IBUS_CONTEXT_IFACE, *name = "ContentType";
    dbus_uint32_t purpose = is_secret ? IBUS_PURPOSE_PASSWORD : IBUS_PURPOSE_FREE, hints = is_secret ? IBUS_HINT_PRIVATE : 0u;
    DBusMessageIter all, value, pair;
    dbus_message_iter_init_append(call, &all);
    bool is_whole = dbus_message_iter_append_basic(&all, DBUS_TYPE_STRING, &iface)
        && dbus_message_iter_append_basic(&all, DBUS_TYPE_STRING, &name)
        && dbus_message_iter_open_container(&all, DBUS_TYPE_VARIANT, "(uu)", &value)
        && dbus_message_iter_open_container(&value, DBUS_TYPE_STRUCT, NULL, &pair)
        && dbus_message_iter_append_basic(&pair, DBUS_TYPE_UINT32, &purpose)
        && dbus_message_iter_append_basic(&pair, DBUS_TYPE_UINT32, &hints)
        && dbus_message_iter_close_container(&value, &pair)
        && dbus_message_iter_close_container(&all, &value);
    dbus_message_set_no_reply(call, TRUE);
    if (is_whole) (void)dbus_connection_send(b->bus, call, NULL);
    dbus_message_unref(call);
}

static void ibus_show(LinuxShell *s, const char *text, uint32_t caret) {
    size_t len = ui_utf8_clamp((const uint8_t *)text, strlen(text), UI_IME_BUF_CAP - 1u);
    size_t at = 0u;
    for (; at < len && caret > 0u; caret--) for (at++; at < len && ((uint8_t)text[at] & 0xC0u) == 0x80u; at++) {}
    pthread_mutex_lock(&s->mu);
    if (len > 0u || s->ime_preedit_len > 0u) {
        memcpy(s->ime_preedit, text, len);
        s->ime_preedit[len] = '\0';
        s->ime_preedit_len = (uint32_t)len;
        (void)ui_linux_push_locked(s, (HostEvent){ .kind = UI_EV_PREEDIT, .mods = (uint32_t)len, .a = (int32_t)at, .b = (int32_t)at, .t_ns = mono_ns() });
    }
    pthread_mutex_unlock(&s->mu);
    if (len > 0u) s->ibus->composed = true;
}

static void ibus_write(LinuxShell *s, const char *text) {
    size_t len = strlen(text);
    pthread_mutex_lock(&s->mu);
    for (size_t at = 0u; at < len;) {
        size_t piece = ui_utf8_clamp((const uint8_t *)text + at, len - at, UI_IME_BUF_CAP - 1u);
        if (piece == 0u) break;
        ui_linux_ime_queue_commit_locked(s, (const uint8_t *)text + at, (uint32_t)piece, s->ibus->composed, mono_ns());
        at += piece;
    }
    pthread_mutex_unlock(&s->mu);
    s->ibus->composed = false;
}

static const char *ibus_text(DBusMessageIter *args) {
    if (dbus_message_iter_get_arg_type(args) != DBUS_TYPE_VARIANT) return NULL;
    DBusMessageIter value, fields;
    dbus_message_iter_recurse(args, &value);
    if (dbus_message_iter_get_arg_type(&value) != DBUS_TYPE_STRUCT) return NULL;
    dbus_message_iter_recurse(&value, &fields);
    if (!dbus_message_iter_next(&fields) || !dbus_message_iter_next(&fields)) return NULL;
    if (dbus_message_iter_get_arg_type(&fields) != DBUS_TYPE_STRING) return NULL;
    const char *text = NULL;
    dbus_message_iter_get_basic(&fields, &text);
    return text;
}

static void ibus_keep_composed(LinuxShell *s) {
    if (s->compose_shows || s->ime_preedit_len == 0u) return;
    char shown[UI_IME_BUF_CAP];
    memcpy(shown, s->ime_preedit, s->ime_preedit_len);
    shown[s->ime_preedit_len] = '\0';
    ibus_show(s, "", 0u);
    ibus_write(s, shown);
}

static void ibus_let_go(LinuxShell *s, UiIbusKey next) {
    UiIbus *b = s->ibus;
    bool had = b->key_state == IBUS_KEY_ASKED;
    b->key_state = next;
    if (next == IBUS_KEY_LATE) ibus_keep_composed(s);
    if (had) x11_key_down(s, &b->key, b->key_repeats);
}

static void ibus_drop(LinuxShell *s) {
    UiIbus *b = s->ibus;
    if (!b->bus) return;
    dbus_connection_close(b->bus);
    dbus_connection_unref(b->bus);
    b->bus = NULL;
    free(b->context);
    b->context = NULL;
    b->hello = b->made = 0u;
    b->next_try_ns = mono_ns() + UI_IBUS_RETRY_NS;
    if (b->told_active != 0u) ibus_keep_composed(s);
    b->told_active = 0u;
    b->composed = false;
    ibus_let_go(s, IBUS_KEY_NONE);
}

static void ibus_connect(LinuxShell *s) {
    UiIbus *b = s->ibus;
    if (b->bus || mono_ns() < b->next_try_ns) return;
    b->next_try_ns = mono_ns() + UI_IBUS_RETRY_NS;
    char address[1024];
    if (!ibus_find_address(address, sizeof address) || !ibus_listens(address)) return;
    b->bus = dbus_connection_open_private(address, NULL);
    if (!b->bus) return;
    dbus_connection_set_exit_on_disconnect(b->bus, FALSE);
    if (dbus_connection_set_watch_functions(b->bus, ibus_watch_add, ibus_watch_remove, NULL, b, NULL)) {
        b->hello = ibus_call(b, DBUS_PATH_DBUS, DBUS_INTERFACE_DBUS, "Hello", true, DBUS_TYPE_INVALID);
    }
    if (b->hello == 0u) ibus_drop(s);
}

static void ibus_tell_caret(LinuxShell *s) {
    UiIbus *b = s->ibus;
    if (!b->context || b->key_state == IBUS_KEY_LATE) return;
    uint32_t active = s->focused ? b->cursor.active : 0u;
    if (active == 0u) {
        if (b->told_active == 0u) return;
        b->told_active = 0u;
        b->composed = false;
        ibus_tell(b, "FocusOut", DBUS_TYPE_INVALID);
        if (!s->compose_shows) ibus_show(s, "", 0u);
        return;
    }
    if (active != b->told_active) {
        ibus_tell_content(b, active == UI_IME_SECRET);
        if (b->told_active == 0u) ibus_tell(b, "FocusIn", DBUS_TYPE_INVALID);
        b->told_active = active;
        memset(b->told_at, 0xFF, sizeof b->told_at);
    }
    float sc = effective_scale(s);
    float x = isfinite(b->cursor.x) ? b->cursor.x * sc : 0.0f, y = isfinite(b->cursor.y) ? b->cursor.y * sc : 0.0f;
    float w = isfinite(b->cursor.w) && b->cursor.w > 0.0f ? b->cursor.w * sc : 1.0f;
    float h = isfinite(b->cursor.h) && b->cursor.h > 0.0f ? b->cursor.h * sc : 16.0f * sc;
    xcb_translate_coordinates_reply_t *root = xcb_translate_coordinates_reply(s->xcb, xcb_translate_coordinates(s->xcb, s->xwin, s->xroot, 0, 0), NULL);
    int32_t at[4] = {
        (root ? root->dst_x : 0) + (int32_t)lroundf(fminf(fmaxf(x, -32000.0f), 32000.0f)),
        (root ? root->dst_y : 0) + (int32_t)lroundf(fminf(fmaxf(y, -32000.0f), 32000.0f)),
        (int32_t)lroundf(fminf(fmaxf(w, 1.0f), 32000.0f)), (int32_t)lroundf(fminf(fmaxf(h, 1.0f), 32000.0f)),
    };
    free(root);
    if (memcmp(at, b->told_at, sizeof at) == 0) return;
    memcpy(b->told_at, at, sizeof at);
    ibus_tell(b, "SetCursorLocation", DBUS_TYPE_INT32, &at[0], DBUS_TYPE_INT32, &at[1], DBUS_TYPE_INT32, &at[2], DBUS_TYPE_INT32, &at[3], DBUS_TYPE_INVALID);
}

static void ibus_answered(LinuxShell *s, DBusMessage *m, bool is_error) {
    UiIbus *b = s->ibus;
    uint32_t call = dbus_message_get_reply_serial(m);
    if (call == b->hello && b->hello != 0u) {
        b->hello = 0u;
        const char *client = s->title[0] ? s->title : "blood-ui";
        const char *rule = "type='signal',interface='" IBUS_CONTEXT_IFACE "'";
        if (!is_error) (void)ibus_call(b, DBUS_PATH_DBUS, DBUS_INTERFACE_DBUS, "AddMatch", false, DBUS_TYPE_STRING, &rule, DBUS_TYPE_INVALID);
        if (!is_error) b->made = ibus_call(b, "/org/freedesktop/IBus", IBUS_SERVICE, "CreateInputContext", true, DBUS_TYPE_STRING, &client, DBUS_TYPE_INVALID);
        if (b->made == 0u) ibus_drop(s);
    } else if (call == b->made && b->made != 0u) {
        b->made = 0u;
        const char *path = NULL;
        if (!is_error && dbus_message_get_args(m, NULL, DBUS_TYPE_OBJECT_PATH, &path, DBUS_TYPE_INVALID)) b->context = strdup(path);
        if (!b->context) { ibus_drop(s); return; }
        dbus_uint32_t caps = IBUS_CAP_PREEDIT | IBUS_CAP_FOCUS;
        ibus_tell(b, "SetCapabilities", DBUS_TYPE_UINT32, &caps, DBUS_TYPE_INVALID);
        ibus_tell_caret(s);
    } else if (call == b->key_call && b->key_state != IBUS_KEY_NONE) {
        dbus_bool_t took = FALSE;
        if (is_error || !dbus_message_get_args(m, NULL, DBUS_TYPE_BOOLEAN, &took, DBUS_TYPE_INVALID)) took = FALSE;
        if (b->key_state == IBUS_KEY_LATE) {
            ibus_tell(b, "Reset", DBUS_TYPE_INVALID);
            b->key_state = IBUS_KEY_NONE;
            ibus_tell_caret(s);
        } else if (took) b->key_state = IBUS_KEY_NONE;
        else ibus_let_go(s, IBUS_KEY_NONE);
    }
}

static void ibus_signalled(LinuxShell *s, DBusMessage *m) {
    UiIbus *b = s->ibus;
    if (!b->context || b->told_active == 0u || b->key_state == IBUS_KEY_LATE || !dbus_message_has_path(m, b->context)) return;
    const char *member = dbus_message_get_member(m);
    DBusMessageIter args;
    bool has_args = dbus_message_iter_init(m, &args);
    if (strcmp(member, "HidePreeditText") == 0) {
        ibus_show(s, "", 0u);
    } else if (has_args && strcmp(member, "CommitText") == 0) {
        const char *text = ibus_text(&args);
        if (text) ibus_write(s, text);
    } else if (has_args && strcmp(member, "UpdatePreeditText") == 0) {
        const char *text = ibus_text(&args);
        dbus_uint32_t caret = 0u;
        dbus_bool_t shows = FALSE;
        if (dbus_message_iter_next(&args) && dbus_message_iter_get_arg_type(&args) == DBUS_TYPE_UINT32) dbus_message_iter_get_basic(&args, &caret);
        if (dbus_message_iter_next(&args) && dbus_message_iter_get_arg_type(&args) == DBUS_TYPE_BOOLEAN) dbus_message_iter_get_basic(&args, &shows);
        ibus_show(s, text && shows ? text : "", caret);
    } else if (strcmp(member, "ForwardKeyEvent") == 0) {
        dbus_uint32_t sym = 0u, code = 0u, state = 0u;
        if (dbus_message_get_args(m, NULL, DBUS_TYPE_UINT32, &sym, DBUS_TYPE_UINT32, &code, DBUS_TYPE_UINT32, &state, DBUS_TYPE_INVALID)
            && (state & IBUS_RELEASE) == 0u) x11_key_forwarded(s, sym, (uint16_t)(state & 0xFFu));
    }
}

UI_LINUX_INTERNAL void ui_ibus_step(LinuxShell *s) {
    UiIbus *b = s->ibus;
    if (!b || !b->bus) return;
    (void)dbus_connection_read_write(b->bus, 0);
    DBusMessage *m;
    while (b->bus && (m = dbus_connection_pop_message(b->bus)) != NULL) {
        int type = dbus_message_get_type(m);
        if (type == DBUS_MESSAGE_TYPE_METHOD_RETURN || type == DBUS_MESSAGE_TYPE_ERROR) ibus_answered(s, m, type == DBUS_MESSAGE_TYPE_ERROR);
        else if (dbus_message_is_signal(m, DBUS_INTERFACE_LOCAL, "Disconnected")) ibus_drop(s);
        else if (type == DBUS_MESSAGE_TYPE_SIGNAL && dbus_message_has_interface(m, IBUS_CONTEXT_IFACE)) ibus_signalled(s, m);
        dbus_message_unref(m);
    }
    if (b->key_state == IBUS_KEY_ASKED && mono_ns() >= b->key_deadline) ibus_let_go(s, IBUS_KEY_LATE);
    if (b->bus) (void)dbus_connection_read_write(b->bus, 0);
}

UI_LINUX_INTERNAL bool ui_ibus_holds(const LinuxShell *s) { return s->ibus && s->ibus->key_state == IBUS_KEY_ASKED; }

UI_LINUX_INTERNAL bool ui_ibus_ask(LinuxShell *s, const xcb_key_press_event_t *key, uint32_t sym, bool is_repeat) {
    UiIbus *b = s->ibus;
    if (!b || !b->context || b->told_active == 0u || b->key_state != IBUS_KEY_NONE || s->compose_shows || key->detail < 8u) return false;
    dbus_uint32_t code = (dbus_uint32_t)key->detail - 8u, state = key->state & 0xFFu;
    b->key_call = ibus_call(b, b->context, IBUS_CONTEXT_IFACE, "ProcessKeyEvent", true, DBUS_TYPE_UINT32, &sym, DBUS_TYPE_UINT32, &code, DBUS_TYPE_UINT32, &state, DBUS_TYPE_INVALID);
    if (b->key_call == 0u) return false;
    b->key = *key;
    b->key_repeats = is_repeat;
    b->key_deadline = mono_ns() + UI_IBUS_ANSWER_NS;
    b->key_state = IBUS_KEY_ASKED;
    (void)dbus_connection_read_write(b->bus, 0);
    return true;
}

UI_LINUX_INTERNAL void ui_ibus_tell_release(LinuxShell *s, const xcb_key_release_event_t *key, uint32_t sym) {
    UiIbus *b = s->ibus;
    if (!b || !b->context || b->told_active == 0u || b->key_state != IBUS_KEY_NONE || key->detail < 8u) return;
    dbus_uint32_t code = (dbus_uint32_t)key->detail - 8u, state = (key->state & 0xFFu) | IBUS_RELEASE;
    ibus_tell(b, "ProcessKeyEvent", DBUS_TYPE_UINT32, &sym, DBUS_TYPE_UINT32, &code, DBUS_TYPE_UINT32, &state, DBUS_TYPE_INVALID);
}

UI_LINUX_INTERNAL uint64_t ui_ibus_set_caret(LinuxShell *s, UiImeCursor cursor) {
    if (s->no_key) return 0u;
    if (!s->ibus && cursor.active != 0u) s->ibus = calloc(1, sizeof *s->ibus);
    if (!s->ibus) return 0u;
    s->ibus->cursor = cursor;
    ui_ibus_look(s);
    return 1u;
}

UI_LINUX_INTERNAL void ui_ibus_look(LinuxShell *s) {
    if (!s->ibus) return;
    if (s->focused && s->ibus->cursor.active != 0u) ibus_connect(s);
    ibus_tell_caret(s);
    if (s->ibus->bus) (void)dbus_connection_read_write(s->ibus->bus, 0);
}

UI_LINUX_INTERNAL struct pollfd ui_ibus_pollfd(const LinuxShell *s) {
    struct pollfd p = { .fd = -1 };
    if (!s->ibus || !s->ibus->bus) return p;
    for (size_t i = 0u; i < sizeof s->ibus->watches / sizeof s->ibus->watches[0]; i++) {
        DBusWatch *w = s->ibus->watches[i];
        if (!w || !dbus_watch_get_enabled(w)) continue;
        unsigned int flags = dbus_watch_get_flags(w);
        p.fd = dbus_watch_get_unix_fd(w);
        p.events |= (short)(((flags & DBUS_WATCH_READABLE) ? POLLIN : 0) | ((flags & DBUS_WATCH_WRITABLE) ? POLLOUT : 0));
    }
    return p;
}

UI_LINUX_INTERNAL int ui_ibus_wait_ms(const LinuxShell *s, uint64_t now, int timeout) {
    if (!ui_ibus_holds(s)) return timeout;
    uint64_t deadline = s->ibus->key_deadline;
    int left = deadline <= now ? 0 : (int)((deadline - now + 999999uLL) / 1000000uLL);
    return left < timeout ? left : timeout;
}

UI_LINUX_INTERNAL void ui_ibus_close(LinuxShell *s) {
    if (!s->ibus) return;
    s->ibus->key_state = IBUS_KEY_NONE;
    if (s->ibus->bus) {
        dbus_connection_close(s->ibus->bus);
        dbus_connection_unref(s->ibus->bus);
    }
    free(s->ibus->context);
    free(s->ibus);
    s->ibus = NULL;
}
#endif
