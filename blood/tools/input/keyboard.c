#define _GNU_SOURCE
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <time.h>
#include <unistd.h>
#include <wayland-client.h>
#include <xkbcommon/xkbcommon.h>
#include "virtual-keyboard.h"

static struct wl_seat *seat;
static struct zwp_virtual_keyboard_manager_v1 *manager;

static void global(void *data, struct wl_registry *registry, uint32_t name, const char *interface, uint32_t version) {
    (void)data; (void)version;
    if (strcmp(interface, wl_seat_interface.name) == 0) seat = wl_registry_bind(registry, name, &wl_seat_interface, 1);
    else if (strcmp(interface, zwp_virtual_keyboard_manager_v1_interface.name) == 0) {
        manager = wl_registry_bind(registry, name, &zwp_virtual_keyboard_manager_v1_interface, 1);
    }
}
static void removed(void *data, struct wl_registry *registry, uint32_t name) { (void)data; (void)registry; (void)name; }

static uint32_t now(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return (uint32_t)(t.tv_sec * 1000 + t.tv_nsec / 1000000);
}

static void turn(struct zwp_virtual_keyboard_v1 *keyboard, struct xkb_state *state, uint32_t key, int is_down) {
    zwp_virtual_keyboard_v1_key(keyboard, now(), key, is_down ? WL_KEYBOARD_KEY_STATE_PRESSED : WL_KEYBOARD_KEY_STATE_RELEASED);
    xkb_state_update_key(state, key + 8u, is_down ? XKB_KEY_DOWN : XKB_KEY_UP);
    zwp_virtual_keyboard_v1_modifiers(keyboard, xkb_state_serialize_mods(state, XKB_STATE_MODS_DEPRESSED),
        xkb_state_serialize_mods(state, XKB_STATE_MODS_LATCHED), xkb_state_serialize_mods(state, XKB_STATE_MODS_LOCKED),
        xkb_state_serialize_layout(state, XKB_STATE_LAYOUT_EFFECTIVE));
}

int main(int argc, char **argv) {
    if (argc < 2) return 2;
    struct wl_display *display = wl_display_connect(NULL);
    if (!display) return 1;
    struct wl_registry_listener listener = { global, removed };
    wl_registry_add_listener(wl_display_get_registry(display), &listener, NULL);
    wl_display_roundtrip(display);
    if (!seat || !manager) return 1;
    struct xkb_rule_names names = { .rules = "evdev", .model = "pc105", .layout = argv[1], .variant = argc > 2 ? argv[2] : "" };
    struct xkb_keymap *keymap = xkb_keymap_new_from_names(xkb_context_new(XKB_CONTEXT_NO_FLAGS), &names, XKB_KEYMAP_COMPILE_NO_FLAGS);
    if (!keymap) return 1;
    char *text = xkb_keymap_get_as_string(keymap, XKB_KEYMAP_FORMAT_TEXT_V1);
    size_t size = strlen(text) + 1u;
    int fd = memfd_create("keymap", 0);
    if (fd < 0 || write(fd, text, size) != (ssize_t)size) return 1;
    struct zwp_virtual_keyboard_v1 *keyboard = zwp_virtual_keyboard_manager_v1_create_virtual_keyboard(manager, seat);
    zwp_virtual_keyboard_v1_keymap(keyboard, WL_KEYBOARD_KEYMAP_FORMAT_XKB_V1, fd, (uint32_t)size);
    wl_display_roundtrip(display);
    struct xkb_state *state = xkb_state_new(keymap);
    char line[128];
    while (fgets(line, sizeof line, stdin)) {
        unsigned ms;
        if (sscanf(line, "wait %u", &ms) == 1) {
            wl_display_roundtrip(display);
            usleep(ms * 1000u);
            continue;
        }
        uint32_t keys[8];
        int count = 0;
        for (char *word = strtok(line, " \n"); word && count < 8; word = strtok(NULL, " \n")) keys[count++] = (uint32_t)atoi(word);
        for (int i = 0; i < count; i++) turn(keyboard, state, keys[i], 1);
        for (int i = count - 1; i >= 0; i--) turn(keyboard, state, keys[i], 0);
        wl_display_roundtrip(display);
        usleep(20000);
    }
    wl_display_roundtrip(display);
    return 0;
}
