#include <dbus/dbus.h>
#include <poll.h>
#include <stdbool.h>
#include <stdio.h>
#include <string.h>
#include <time.h>

#define CONTEXT "/org/freedesktop/IBus/InputContext_1"
#define IFACE   "org.freedesktop.IBus.InputContext"
#define SPACE     0x20u
#define BACKSPACE 0xFF08u
#define CONTROL   4u
#define RELEASE   (1u << 30)

static DBusConnection *window;
static char waiting[64];

static void wait_ms(int ms) { (void)poll(NULL, 0, ms); }

static void send_away(DBusMessage *m) {
    dbus_connection_send(window, m, NULL);
    dbus_message_unref(m);
}

static DBusMessage *signal_named(const char *name) { return dbus_message_new_signal(CONTEXT, IFACE, name); }

static void append_text(DBusMessageIter *args, const char *text) {
    const char *kind = "IBusText", *looks = "IBusAttrList";
    DBusMessageIter value, fields, none, list, all;
    dbus_message_iter_open_container(args, DBUS_TYPE_VARIANT, "(sa{sv}sv)", &value);
    dbus_message_iter_open_container(&value, DBUS_TYPE_STRUCT, NULL, &fields);
    dbus_message_iter_append_basic(&fields, DBUS_TYPE_STRING, &kind);
    dbus_message_iter_open_container(&fields, DBUS_TYPE_ARRAY, "{sv}", &none);
    dbus_message_iter_close_container(&fields, &none);
    dbus_message_iter_append_basic(&fields, DBUS_TYPE_STRING, &text);
    dbus_message_iter_open_container(&fields, DBUS_TYPE_VARIANT, "(sa{sv}av)", &list);
    dbus_message_iter_open_container(&list, DBUS_TYPE_STRUCT, NULL, &all);
    dbus_message_iter_append_basic(&all, DBUS_TYPE_STRING, &looks);
    dbus_message_iter_open_container(&all, DBUS_TYPE_ARRAY, "{sv}", &none);
    dbus_message_iter_close_container(&all, &none);
    dbus_message_iter_open_container(&all, DBUS_TYPE_ARRAY, "v", &none);
    dbus_message_iter_close_container(&all, &none);
    dbus_message_iter_close_container(&list, &all);
    dbus_message_iter_close_container(&fields, &list);
    dbus_message_iter_close_container(&value, &fields);
    dbus_message_iter_close_container(args, &value);
}

static void commit(const char *text) {
    DBusMessage *m = signal_named("CommitText");
    DBusMessageIter args;
    dbus_message_iter_init_append(m, &args);
    append_text(&args, text);
    send_away(m);
}

static void show(void) {
    DBusMessage *m = signal_named("UpdatePreeditText");
    DBusMessageIter args;
    dbus_message_iter_init_append(m, &args);
    append_text(&args, waiting);
    dbus_uint32_t caret = (dbus_uint32_t)strlen(waiting);
    dbus_bool_t shows = caret > 0u;
    dbus_message_iter_append_basic(&args, DBUS_TYPE_UINT32, &caret);
    dbus_message_iter_append_basic(&args, DBUS_TYPE_BOOLEAN, &shows);
    send_away(m);
}

static void forward(dbus_uint32_t sym) {
    DBusMessage *m = signal_named("ForwardKeyEvent");
    dbus_uint32_t code = 0u, state = 0u;
    dbus_message_append_args(m, DBUS_TYPE_UINT32, &sym, DBUS_TYPE_UINT32, &code, DBUS_TYPE_UINT32, &state, DBUS_TYPE_INVALID);
    send_away(m);
}

static void end_waiting(const char *text) {
    if (waiting[0] == '\0') return;
    char typed[sizeof waiting];
    memcpy(typed, waiting, sizeof typed);
    waiting[0] = '\0';
    show();
    commit(text ? text : typed);
}

static bool take_key(dbus_uint32_t sym, dbus_uint32_t state) {
    size_t len = strlen(waiting);
    if ((state & RELEASE) != 0u) return false;
    if (sym == '1') { wait_ms(800); commit("late"); return true; }
    if (sym == '2') { wait_ms(100); return false; }
    if (sym == '3') { forward('z'); return true; }
    if (sym >= 'a' && sym <= 'z' && (state & CONTROL) == 0u && len + 1u < sizeof waiting) {
        waiting[len] = (char)sym;
        waiting[len + 1u] = '\0';
        show();
        return true;
    }
    if (len == 0u || sym >= 0xFFE1u) return false;
    if (sym == BACKSPACE) { waiting[len - 1u] = '\0'; show(); return true; }
    if (sym == SPACE) { end_waiting("你好"); return true; }
    end_waiting(NULL);
    return false;
}

static void answer(DBusMessage *call, int type, const void *value) {
    if (dbus_message_get_no_reply(call)) return;
    DBusMessage *m = dbus_message_new_method_return(call);
    if (type != DBUS_TYPE_INVALID) dbus_message_append_args(m, type, value, DBUS_TYPE_INVALID);
    send_away(m);
}

static void print_content(DBusMessage *call) {
    DBusMessageIter args, value, pair;
    dbus_uint32_t purpose = 0u, hints = 0u;
    dbus_message_iter_init(call, &args);
    dbus_message_iter_next(&args);
    dbus_message_iter_next(&args);
    dbus_message_iter_recurse(&args, &value);
    dbus_message_iter_recurse(&value, &pair);
    dbus_message_iter_get_basic(&pair, &purpose);
    dbus_message_iter_next(&pair);
    dbus_message_iter_get_basic(&pair, &hints);
    printf("content %u %u\n", purpose, hints);
}

static void hear(DBusMessage *call) {
    const char *name = dbus_message_get_member(call);
    if (strcmp(name, "Hello") == 0) {
        const char *unique = ":1.1";
        answer(call, DBUS_TYPE_STRING, &unique);
    } else if (strcmp(name, "CreateInputContext") == 0) {
        const char *path = CONTEXT;
        answer(call, DBUS_TYPE_OBJECT_PATH, &path);
        printf("context\n");
    } else if (strcmp(name, "ProcessKeyEvent") == 0) {
        dbus_uint32_t sym = 0u, code = 0u, state = 0u;
        dbus_message_get_args(call, NULL, DBUS_TYPE_UINT32, &sym, DBUS_TYPE_UINT32, &code, DBUS_TYPE_UINT32, &state, DBUS_TYPE_INVALID);
        if ((state & RELEASE) == 0u) printf("key %#x\n", sym);
        dbus_bool_t took = take_key(sym, state);
        answer(call, DBUS_TYPE_BOOLEAN, &took);
    } else if (strcmp(name, "SetCursorLocation") == 0) {
        dbus_int32_t x = 0, y = 0, w = 0, h = 0;
        dbus_message_get_args(call, NULL, DBUS_TYPE_INT32, &x, DBUS_TYPE_INT32, &y, DBUS_TYPE_INT32, &w, DBUS_TYPE_INT32, &h, DBUS_TYPE_INVALID);
        printf("caret %d %d %d %d\n", x, y, w, h);
    } else if (strcmp(name, "SetCapabilities") == 0) {
        dbus_uint32_t caps = 0u;
        dbus_message_get_args(call, NULL, DBUS_TYPE_UINT32, &caps, DBUS_TYPE_INVALID);
        printf("capabilities %u\n", caps);
    } else if (strcmp(name, "Set") == 0) {
        print_content(call);
    } else if (strcmp(name, "FocusOut") == 0 || strcmp(name, "Reset") == 0) {
        waiting[0] = '\0';
        printf("%s\n", name);
    } else if (strcmp(name, "FocusIn") == 0) {
        printf("%s\n", name);
    }
    fflush(stdout);
}

static void meet(DBusServer *server, DBusConnection *came, void *data) {
    (void)server; (void)data;
    if (window) return;
    window = dbus_connection_ref(came);
}

static DBusWatch *listening;
static dbus_bool_t keep_watch(DBusWatch *watch, void *data) { (void)data; listening = watch; return TRUE; }
static void forget_watch(DBusWatch *watch, void *data) { (void)data; if (listening == watch) listening = NULL; }

int main(int argc, char **argv) {
    if (argc != 2) return 2;
    char address[256];
    snprintf(address, sizeof address, "unix:path=%s", argv[1]);
    DBusServer *server = dbus_server_listen(address, NULL);
    if (!server) return 1;
    dbus_server_set_new_connection_function(server, meet, NULL, NULL);
    dbus_server_set_watch_functions(server, keep_watch, forget_watch, NULL, NULL, NULL);
    for (;;) {
        while (!window) {
            struct pollfd p = { .fd = dbus_watch_get_unix_fd(listening), .events = POLLIN };
            if (poll(&p, 1, -1) > 0) dbus_watch_handle(listening, DBUS_WATCH_READABLE);
        }
        while (dbus_connection_read_write(window, -1)) {
            DBusMessage *m;
            while ((m = dbus_connection_pop_message(window)) != NULL) {
                if (dbus_message_get_type(m) == DBUS_MESSAGE_TYPE_METHOD_CALL) hear(m);
                dbus_message_unref(m);
            }
            dbus_connection_flush(window);
        }
        dbus_connection_close(window);
        dbus_connection_unref(window);
        window = NULL;
        waiting[0] = '\0';
        printf("gone\n");
        fflush(stdout);
    }
}
