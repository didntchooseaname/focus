#include <linux/input-event-codes.h>
#include <stdio.h>
#include <string.h>
#include <time.h>
#include <unistd.h>
#include <wayland-client.h>
#include "wlr-virtual-pointer.h"

static struct wl_seat *seat;
static struct zwlr_virtual_pointer_manager_v1 *manager;

static void global(void *data, struct wl_registry *registry, uint32_t name, const char *interface, uint32_t version) {
    (void)data; (void)version;
    if (strcmp(interface, wl_seat_interface.name) == 0) seat = wl_registry_bind(registry, name, &wl_seat_interface, 1);
    else if (strcmp(interface, zwlr_virtual_pointer_manager_v1_interface.name) == 0) {
        manager = wl_registry_bind(registry, name, &zwlr_virtual_pointer_manager_v1_interface, 1);
    }
}
static void removed(void *data, struct wl_registry *registry, uint32_t name) { (void)data; (void)registry; (void)name; }

static uint32_t now(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return (uint32_t)(t.tv_sec * 1000 + t.tv_nsec / 1000000);
}

int main(void) {
    struct wl_display *display = wl_display_connect(NULL);
    if (!display) return 1;
    struct wl_registry_listener listener = { global, removed };
    wl_registry_add_listener(wl_display_get_registry(display), &listener, NULL);
    wl_display_roundtrip(display);
    if (!seat || !manager) return 1;
    struct zwlr_virtual_pointer_v1 *mouse = zwlr_virtual_pointer_manager_v1_create_virtual_pointer(manager, seat);
    char line[128], word[32];
    double x, y;
    unsigned ms;
    while (fgets(line, sizeof line, stdin)) {
        if (sscanf(line, "move %lf %lf", &x, &y) == 2) {
            zwlr_virtual_pointer_v1_motion_absolute(mouse, now(), (uint32_t)x, (uint32_t)y, 800, 600);
        } else if (sscanf(line, "click %31s", word) == 1) {
            uint32_t button = strcmp(word, "right") == 0 ? BTN_RIGHT : strcmp(word, "middle") == 0 ? BTN_MIDDLE : BTN_LEFT;
            zwlr_virtual_pointer_v1_button(mouse, now(), button, WL_POINTER_BUTTON_STATE_PRESSED);
            zwlr_virtual_pointer_v1_frame(mouse);
            zwlr_virtual_pointer_v1_button(mouse, now(), button, WL_POINTER_BUTTON_STATE_RELEASED);
        } else if (strncmp(line, "press", 5) == 0) {
            zwlr_virtual_pointer_v1_button(mouse, now(), BTN_LEFT, WL_POINTER_BUTTON_STATE_PRESSED);
        } else if (strncmp(line, "release", 7) == 0) {
            zwlr_virtual_pointer_v1_button(mouse, now(), BTN_LEFT, WL_POINTER_BUTTON_STATE_RELEASED);
        } else if (sscanf(line, "wheel %lf %lf", &x, &y) == 2) {
            zwlr_virtual_pointer_v1_axis_source(mouse, WL_POINTER_AXIS_SOURCE_WHEEL);
            if (x != 0) zwlr_virtual_pointer_v1_axis_discrete(mouse, now(), WL_POINTER_AXIS_HORIZONTAL_SCROLL, wl_fixed_from_double(x * 15), (int32_t)x);
            if (y != 0) zwlr_virtual_pointer_v1_axis_discrete(mouse, now(), WL_POINTER_AXIS_VERTICAL_SCROLL, wl_fixed_from_double(y * 15), (int32_t)y);
        } else if (sscanf(line, "fingers %lf %lf", &x, &y) == 2) {
            zwlr_virtual_pointer_v1_axis_source(mouse, WL_POINTER_AXIS_SOURCE_FINGER);
            if (x != 0) zwlr_virtual_pointer_v1_axis(mouse, now(), WL_POINTER_AXIS_HORIZONTAL_SCROLL, wl_fixed_from_double(x));
            if (y != 0) zwlr_virtual_pointer_v1_axis(mouse, now(), WL_POINTER_AXIS_VERTICAL_SCROLL, wl_fixed_from_double(y));
        } else if (strncmp(line, "lift", 4) == 0) {
            zwlr_virtual_pointer_v1_axis_source(mouse, WL_POINTER_AXIS_SOURCE_FINGER);
            zwlr_virtual_pointer_v1_axis_stop(mouse, now(), WL_POINTER_AXIS_VERTICAL_SCROLL);
            zwlr_virtual_pointer_v1_axis_stop(mouse, now(), WL_POINTER_AXIS_HORIZONTAL_SCROLL);
        } else if (sscanf(line, "wait %u", &ms) == 1) {
            usleep(ms * 1000);
        }
        zwlr_virtual_pointer_v1_frame(mouse);
        wl_display_roundtrip(display);
        usleep(30000);
    }
    return 0;
}
