// What the clipboard and a drag carry besides text: a picture, a page in HTML, or files. The window never waits for the
// other program: its loop takes what has come, until the end or until it is late.
#pragma once
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <unistd.h>

#include "../ui_host_abi.h"
#include "../ui_ime.h"

#define UI_CLIP_PICTURE_MAX (64u * 1024u * 1024u)
#define UI_CLIP_TEXT_MAX    (16u * 1024u * 1024u)
// A program makes the PNG when it is asked for it, so the first byte of a large one takes a while.
#define UI_CLIP_SILENCE_NS  3000000000uLL
#define UI_CLIP_WHOLE_NS    10000000000uLL

typedef enum { UI_CLIP_GOING, UI_CLIP_WHOLE, UI_CLIP_LATE, UI_CLIP_OVER } UiClipEnd;

// What another program is giving: one for the clipboard, one for a drop.
typedef struct {
    bool     active;
    int      fd;   // the end of the pipe that a Wayland program writes into, -1 on X11
    uint32_t kind; // UI_CLIPBOARD_PICTURE, _FILES or _PAGE, 0 for the list of types of an X11 program
    uint8_t *data;
    size_t   len, cap;
    uint64_t silent_ns, end_ns; // it is late at the first of the two
} UiClipRead;

// What the window copies: a picture, or a text and the same in other types. `kind` is 0 for a text alone, and
// UI_CLIP_SECRET for one with the mark that has the managers of the clipboard leave it out of their history.
#define UI_CLIP_SECRET 16u
#define UI_CLIP_SECRET_MARK "secret"
#define UI_CLIP_MORE 2u
typedef struct { const uint8_t *data; size_t len; } UiClipBytes;
typedef struct {
    uint32_t kind;
    uint8_t *data; // the picture or the text
    size_t   len;
    uint8_t *more[UI_CLIP_MORE]; // the other types that ui_clip_more_type names, or NULL
    size_t   more_len[UI_CLIP_MORE];
} UiClipCopy;

// The types that a copy has besides its text, the first ones first: a program takes the first that it knows.
static inline const char *ui_clip_more_type(uint32_t kind, uint32_t i) {
    if (kind == UI_CLIPBOARD_PAGE && i == 0u) return "text/html";
    if (kind == UI_CLIP_SECRET && i == 0u) return "x-kde-passwordManagerHint";
    if (kind != UI_CLIPBOARD_FILES) return NULL;
    return i == 0u ? "text/uri-list" : "x-special/gnome-copied-files";
}

static inline void ui_clip_copy_forget(UiClipCopy *c) {
    if (c->kind == UI_CLIP_SECRET) for (volatile uint8_t *p = c->data, *end = p + c->len; p && p < end; p++) *p = 0u;
    free(c->data);
    for (uint32_t i = 0u; i < UI_CLIP_MORE; i++) free(c->more[i]);
    *c = (UiClipCopy){ 0 };
}

// Keeps a copy of its own, and leaves `c` as it was when memory lacks.
static inline bool ui_clip_copy_set(UiClipCopy *c, uint32_t kind, UiClipBytes text, const UiClipBytes more[UI_CLIP_MORE]) {
    UiClipCopy next = { .kind = kind, .data = malloc(text.len), .len = text.len };
    if (!next.data) return false;
    memcpy(next.data, text.data, text.len);
    for (uint32_t i = 0u; more && i < UI_CLIP_MORE && more[i].data; i++) {
        next.more[i] = malloc(more[i].len);
        if (!next.more[i]) { ui_clip_copy_forget(&next); return false; }
        memcpy(next.more[i], more[i].data, more[i].len);
        next.more_len[i] = more[i].len;
    }
    ui_clip_copy_forget(c);
    *c = next;
    return true;
}

static inline size_t ui_clip_most(const UiClipRead *r) {
    return r->kind == UI_CLIPBOARD_PICTURE ? UI_CLIP_PICTURE_MAX : UI_CLIP_TEXT_MAX;
}

static inline void ui_clip_read_stop(UiClipRead *r) {
    if (r->active && r->fd >= 0) close(r->fd);
    free(r->data);
    *r = (UiClipRead){ .fd = -1 };
}

static inline void ui_clip_read_start(UiClipRead *r, uint32_t kind, int fd, uint64_t now, uint64_t end_ns) {
    ui_clip_read_stop(r);
    *r = (UiClipRead){ .active = true, .fd = fd, .kind = kind, .silent_ns = now + UI_CLIP_SILENCE_NS, .end_ns = end_ns };
}

static inline uint64_t ui_clip_read_due(const UiClipRead *r) { return r->silent_ns < r->end_ns ? r->silent_ns : r->end_ns; }

// Makes room for `more` bytes. False when that is over the most that is taken, or when memory lacks.
static inline bool ui_clip_read_room(UiClipRead *r, size_t more) {
    if (more > ui_clip_most(r) - r->len) return false;
    if (more <= r->cap - r->len) return true;
    size_t cap = r->cap > 0u ? r->cap : 65536u;
    while (cap < r->len + more) cap *= 2u;
    uint8_t *data = realloc(r->data, cap);
    if (!data) return false;
    r->data = data;
    r->cap = cap;
    return true;
}

static inline int ui_clip_hex(uint8_t c) {
    if (c >= '0' && c <= '9') return c - '0';
    c |= 0x20u;
    return c >= 'a' && c <= 'f' ? c - 'a' + 10 : -1;
}

// Writes the path of one file URI to `out`, which has room for `len` bytes, and returns its length:
// 0 for what is no file of this machine, is not in UTF-8, or holds a NUL.
static inline size_t ui_clip_uri_path(const uint8_t *uri, size_t len, uint8_t *out) {
    if (len < 6u || strncasecmp((const char *)uri, "file:", 5u) != 0) return 0u;
    size_t at = 5u;
    if (len >= 7u && uri[5] == '/' && uri[6] == '/') {
        size_t host = at = 7u;
        while (at < len && uri[at] != '/') at++;
        size_t n = at - host;
        if (n > 0u && !(n == 9u && strncasecmp((const char *)uri + host, "localhost", 9u) == 0)) return 0u;
    }
    if (at >= len || uri[at] != '/') return 0u;
    size_t n = 0u;
    while (at < len) {
        uint8_t c = uri[at++];
        if (c == '%') {
            int high = at < len ? ui_clip_hex(uri[at]) : -1;
            int low = at + 1u < len ? ui_clip_hex(uri[at + 1u]) : -1;
            if (high < 0 || low < 0) return 0u;
            c = (uint8_t)(high << 4 | low);
            at += 2u;
        }
        if (c == 0u) return 0u;
        out[n++] = c;
    }
    return ui_utf8_clamp(out, n, n) == n ? n : 0u;
}

// Turns a text/uri-list, or the x-special/gnome-copied-files that starts with a line "copy" or "cut",
// into the paths of its files with a NUL between them, in place. Returns their length.
static inline size_t ui_clip_paths(uint8_t *list, size_t len) {
    size_t out = 0u;
    size_t at = 0u;
    while (at < len) {
        size_t end = at;
        while (end < len && list[end] != '\n' && list[end] != '\r' && list[end] != 0u) end++;
        // A path is shorter than its URI by 5 at least, so writing never reaches what is still to read.
        size_t room = out > 0u ? out + 1u : 0u;
        size_t n = ui_clip_uri_path(list + at, end - at, list + room);
        if (n > 0u) {
            if (out > 0u) list[out] = 0u;
            out = room + n;
        }
        at = end + 1u;
    }
    return out;
}
