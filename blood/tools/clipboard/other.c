#define _GNU_SOURCE
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>
#include <wayland-client.h>
#include "xdg-activation-v1.h"
#include "xdg-shell.h"

static struct wl_compositor *compositor;
static struct wl_shm *shm;
static struct wl_seat *seat;
static struct xdg_wm_base *base;
static struct wl_data_device_manager *manager;
static struct wl_data_device *device;
static struct wl_surface *surface;
static struct wl_buffer *buffer;
static struct wl_data_source *source;
static struct xdg_activation_v1 *activation;
static char **offers;
static int offers_len;
static bool drags, done;

static void global(void *d, struct wl_registry *r, uint32_t name, const char *i, uint32_t v) {
    (void)d; (void)v;
    if (!strcmp(i, wl_compositor_interface.name)) compositor = wl_registry_bind(r, name, &wl_compositor_interface, 4);
    else if (!strcmp(i, wl_shm_interface.name)) shm = wl_registry_bind(r, name, &wl_shm_interface, 1);
    else if (!strcmp(i, wl_seat_interface.name)) seat = wl_registry_bind(r, name, &wl_seat_interface, 1);
    else if (!strcmp(i, xdg_wm_base_interface.name)) base = wl_registry_bind(r, name, &xdg_wm_base_interface, 1);
    else if (!strcmp(i, wl_data_device_manager_interface.name)) manager = wl_registry_bind(r, name, &wl_data_device_manager_interface, 3);
    else if (!strcmp(i, xdg_activation_v1_interface.name)) activation = wl_registry_bind(r, name, &xdg_activation_v1_interface, 1);
}
static void gone(void *d, struct wl_registry *r, uint32_t name) { (void)d; (void)r; (void)name; }
static const struct wl_registry_listener registry_l = { global, gone };

static void ping(void *d, struct xdg_wm_base *b, uint32_t serial) { (void)d; xdg_wm_base_pong(b, serial); }
static const struct xdg_wm_base_listener base_l = { ping };

static void configured(void *d, struct xdg_surface *x, uint32_t serial) {
    (void)d;
    xdg_surface_ack_configure(x, serial);
    wl_surface_attach(surface, buffer, 0, 0);
    wl_surface_commit(surface);
}
static const struct xdg_surface_listener xdg_l = { configured };
static void sized(void *d, struct xdg_toplevel *t, int32_t w, int32_t h, struct wl_array *s) { (void)d; (void)t; (void)w; (void)h; (void)s; }
static void closed(void *d, struct xdg_toplevel *t) { (void)d; (void)t; done = true; }
static const struct xdg_toplevel_listener top_l = { .configure = sized, .close = closed };

static void target(void *d, struct wl_data_source *s, const char *mime) { (void)d; (void)s; (void)mime; }
static void send(void *d, struct wl_data_source *s, const char *mime, int32_t fd) {
    (void)d; (void)s;
    for (int i = 0; i < offers_len; i += 2) {
        if (!strcmp(mime, offers[i]) && write(fd, offers[i + 1], strlen(offers[i + 1])) < 0) perror("write");
    }
    close(fd);
}
static void cancelled(void *d, struct wl_data_source *s) { (void)d; (void)s; if (!done) puts("cancelled"); done = true; }
static void performed(void *d, struct wl_data_source *s) { (void)d; (void)s; }
static void finished(void *d, struct wl_data_source *s) { (void)d; (void)s; puts("finished"); done = true; }
static void action(void *d, struct wl_data_source *s, uint32_t a) { (void)d; (void)s; (void)a; }
static const struct wl_data_source_listener source_l = { target, send, cancelled, performed, finished, action };

static void token_done(void *d, struct xdg_activation_token_v1 *t, const char *token) { (void)d; (void)t; puts(token); }
static const struct xdg_activation_token_v1_listener token_l = { token_done };

static void enter(void *d, struct wl_pointer *p, uint32_t n, struct wl_surface *s, wl_fixed_t x, wl_fixed_t y) { (void)d; (void)p; (void)n; (void)s; (void)x; (void)y; }
static void leave(void *d, struct wl_pointer *p, uint32_t n, struct wl_surface *s) { (void)d; (void)p; (void)n; (void)s; }
static void motion(void *d, struct wl_pointer *p, uint32_t t, wl_fixed_t x, wl_fixed_t y) { (void)d; (void)p; (void)t; (void)x; (void)y; }
static void button(void *d, struct wl_pointer *p, uint32_t serial, uint32_t t, uint32_t b, uint32_t state) {
    (void)d; (void)p; (void)t; (void)b;
    if (state != WL_POINTER_BUTTON_STATE_PRESSED || source) return;
    if (!offers) {
        struct xdg_activation_token_v1 *t = xdg_activation_v1_get_activation_token(activation);
        xdg_activation_token_v1_add_listener(t, &token_l, NULL);
        xdg_activation_token_v1_set_serial(t, serial, seat);
        xdg_activation_token_v1_set_surface(t, surface);
        xdg_activation_token_v1_commit(t);
        return;
    }
    source = wl_data_device_manager_create_data_source(manager);
    wl_data_source_add_listener(source, &source_l, NULL);
    for (int i = 0; i < offers_len; i += 2) wl_data_source_offer(source, offers[i]);
    if (!drags) { wl_data_device_set_selection(device, source, serial); return; }
    wl_data_source_set_actions(source, WL_DATA_DEVICE_MANAGER_DND_ACTION_COPY | WL_DATA_DEVICE_MANAGER_DND_ACTION_MOVE);
    wl_data_device_start_drag(device, source, surface, NULL, serial);
}
static void axis(void *d, struct wl_pointer *p, uint32_t t, uint32_t a, wl_fixed_t v) { (void)d; (void)p; (void)t; (void)a; (void)v; }
static const struct wl_pointer_listener pointer_l = { .enter = enter, .leave = leave, .motion = motion, .button = button, .axis = axis };

static void capable(void *d, struct wl_seat *s, uint32_t what) {
    static struct wl_pointer *pointer;
    (void)d;
    if ((what & WL_SEAT_CAPABILITY_POINTER) && !pointer) wl_pointer_add_listener(pointer = wl_seat_get_pointer(s), &pointer_l, NULL);
    if (!(what & WL_SEAT_CAPABILITY_POINTER) && pointer) { wl_pointer_destroy(pointer); pointer = NULL; }
}
static const struct wl_seat_listener seat_l = { .capabilities = capable };

int main(int argc, char **argv) {
    drags = argc == 4 && !strcmp(argv[1], "drag");
    if (drags || (argc >= 4 && argc % 2 == 0 && !strcmp(argv[1], "copy"))) {
        offers = argv + 2;
        offers_len = argc - 2;
    } else if (argc != 2 || strcmp(argv[1], "token")) {
        return 2;
    }
    setvbuf(stdout, NULL, _IOLBF, 0);
    struct wl_display *display = wl_display_connect(NULL);
    if (!display) return 1;
    wl_registry_add_listener(wl_display_get_registry(display), &registry_l, NULL);
    wl_display_roundtrip(display);
    if (!compositor || !shm || !seat || !base || !manager || !activation) return 1;
    xdg_wm_base_add_listener(base, &base_l, NULL);
    device = wl_data_device_manager_get_data_device(manager, seat);
    wl_seat_add_listener(seat, &seat_l, NULL);
    int fd = memfd_create("other", 0);
    if (fd < 0 || ftruncate(fd, 400 * 600 * 4) != 0) return 1;
    buffer = wl_shm_pool_create_buffer(wl_shm_create_pool(shm, fd, 400 * 600 * 4), 0, 400, 600, 400 * 4, WL_SHM_FORMAT_XRGB8888);
    surface = wl_compositor_create_surface(compositor);
    struct xdg_surface *xdg = xdg_wm_base_get_xdg_surface(base, surface);
    xdg_surface_add_listener(xdg, &xdg_l, NULL);
    struct xdg_toplevel *top = xdg_surface_get_toplevel(xdg);
    xdg_toplevel_add_listener(top, &top_l, NULL);
    xdg_toplevel_set_app_id(top, "other");
    wl_surface_commit(surface);
    while (!done && wl_display_dispatch(display) >= 0) {}
    return done ? 0 : 1;
}
