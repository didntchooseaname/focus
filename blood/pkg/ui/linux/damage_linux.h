// What of a frame differs from the picture that is there, by squares of the target (pkg/ui/linux/wgpu_linux.c).
// Whatever draws in a square goes into the square's sum, in the order of drawing: two frames with the same sum
// have the same pixels there, wherever the instances are in their buffers.
#ifndef UI_DAMAGE_LINUX_H
#define UI_DAMAGE_LINUX_H

#include <math.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

// Pixels on a side of a square.
#define UI_SQUARE 32u
// Rectangles to draw at most: more of them cost more than the pixels that they save.
#define UI_DAMAGE_MAX 6u
// A frame that adds more to each square than this, in the mean, is drawn whole: a graph that moves changes them
// all anyway.
#define UI_DAMAGE_STEPS 64u

// Squares x0..x1 by y0..y1, the ends left out. Empty when x0 >= x1.
typedef struct { uint16_t x0, y0, x1, y1; } UiSquares;

typedef struct {
    uint32_t cols, rows;
    // The sums of this frame, of the last one, and of the picture that is kept.
    uint64_t *now, *last, *kept;
    uint8_t *marks;
    uint32_t steps;
} UiDamage;

static inline void ui_damage_free(UiDamage *d) {
    free(d->now); free(d->last); free(d->kept); free(d->marks);
    memset(d, 0, sizeof(*d));
}

// Starts a frame of w by h pixels. False without memory, and then nothing may be added.
static inline bool ui_damage_begin(UiDamage *d, uint32_t w, uint32_t h) {
    uint32_t cols = (w + UI_SQUARE - 1u) / UI_SQUARE, rows = (h + UI_SQUARE - 1u) / UI_SQUARE;
    size_t count = (size_t)cols * rows;
    if (cols != d->cols || rows != d->rows) {
        ui_damage_free(d);
        d->now = calloc(count, sizeof(uint64_t));
        d->last = calloc(count, sizeof(uint64_t));
        d->kept = calloc(count, sizeof(uint64_t));
        d->marks = calloc(count, 1u);
        if (!d->now || !d->last || !d->kept || !d->marks) { ui_damage_free(d); return false; }
        d->cols = cols;
        d->rows = rows;
    }
    memset(d->now, 0, count * sizeof(uint64_t));
    d->steps = 0u;
    return true;
}

static inline bool ui_damage_is_too_much(const UiDamage *d) { return d->steps / UI_DAMAGE_STEPS > d->cols * d->rows; }

static inline uint64_t ui_sum_step(uint64_t sum, uint64_t v) {
    sum = (sum ^ v) * 0x9E3779B97F4A7C15uLL;
    return sum ^ (sum >> 32);
}

// The sum of the bytes of an instance, whose size is a multiple of 8.
static inline uint64_t ui_sum_of(uint64_t seed, const void *item, size_t size) {
    const uint8_t *p = item;
    for (size_t i = 0; i < size; i += 8u) {
        uint64_t v;
        memcpy(&v, p + i, 8u);
        seed = ui_sum_step(seed, v);
    }
    return seed;
}

static inline uint16_t ui_square_at(float px, uint32_t count) {
    if (!(px > 0.0f)) return 0u;
    float at = px / (float)UI_SQUARE;
    return at >= (float)count ? (uint16_t)count : (uint16_t)at;
}

// The squares that the pixels x0..x1 by y0..y1 touch.
static inline UiSquares ui_squares_of(const UiDamage *d, float x0, float y0, float x1, float y1) {
    UiSquares s = { 0 };
    if (!(x1 > x0) || !(y1 > y0)) return s;
    s.x0 = ui_square_at(x0, d->cols);
    s.y0 = ui_square_at(y0, d->rows);
    s.x1 = ui_square_at(ceilf(x1) + (float)UI_SQUARE - 1.0f, d->cols);
    s.y1 = ui_square_at(ceilf(y1) + (float)UI_SQUARE - 1.0f, d->rows);
    if (s.x0 >= s.x1 || s.y0 >= s.y1) memset(&s, 0, sizeof(s));
    return s;
}

static inline void ui_damage_add(UiDamage *d, UiSquares s, uint64_t item) {
    if (ui_damage_is_too_much(d)) return;
    d->steps += (uint32_t)(s.x1 - s.x0) * (uint32_t)(s.y1 - s.y0);
    for (uint32_t y = s.y0; y < s.y1; y++) {
        uint64_t *row = d->now + (size_t)y * d->cols;
        for (uint32_t x = s.x0; x < s.x1; x++) row[x] = ui_sum_step(row[x], item);
    }
}

// How many squares differ from those of `before`.
static inline uint32_t ui_damage_count(const UiDamage *d, const uint64_t *before) {
    uint32_t n = 0u;
    for (size_t i = 0; i < (size_t)d->cols * d->rows; i++) n += d->now[i] != before[i];
    return n;
}

static inline uint32_t ui_squares_area(UiSquares s) { return (uint32_t)(s.x1 - s.x0) * (uint32_t)(s.y1 - s.y0); }

static inline UiSquares ui_squares_join(UiSquares a, UiSquares b) {
    UiSquares s = { a.x0 < b.x0 ? a.x0 : b.x0, a.y0 < b.y0 ? a.y0 : b.y0, a.x1 > b.x1 ? a.x1 : b.x1, a.y1 > b.y1 ? a.y1 : b.y1 };
    return s;
}

static inline bool ui_squares_meet(UiSquares a, UiSquares b) { return a.x0 < b.x1 && b.x0 < a.x1 && a.y0 < b.y1 && b.y0 < a.y1; }

// Covers the squares that differ from the picture that is kept with rectangles that do not meet, and returns
// how many there are.
static inline uint32_t ui_damage_rects(UiDamage *d, UiSquares out[UI_DAMAGE_MAX]) {
    size_t count = (size_t)d->cols * d->rows;
    for (size_t i = 0; i < count; i++) d->marks[i] = d->now[i] != d->kept[i];
    uint32_t n = 0u;
    for (uint32_t y = 0u; y < d->rows; y++) {
        for (uint32_t x = 0u; x < d->cols; x++) {
            if (!d->marks[(size_t)y * d->cols + x]) continue;
            // As far right as the marks go, then as far down as whole rows of them do.
            uint32_t x1 = x + 1u, y1 = y + 1u;
            while (x1 < d->cols && d->marks[(size_t)y * d->cols + x1]) x1++;
            while (y1 < d->rows && !memchr(d->marks + (size_t)y1 * d->cols + x, 0, x1 - x)) y1++;
            for (uint32_t r = y; r < y1; r++) memset(d->marks + (size_t)r * d->cols + x, 0, x1 - x);
            UiSquares next = { (uint16_t)x, (uint16_t)y, (uint16_t)x1, (uint16_t)y1 };
            // Joined with the ones that it meets, or with the nearest when there is no room left.
            for (;;) {
                uint32_t best = n, least = UINT32_MAX;
                for (uint32_t i = 0u; i < n; i++) {
                    uint32_t more = ui_squares_area(ui_squares_join(out[i], next)) - ui_squares_area(out[i]);
                    if (ui_squares_meet(out[i], next)) more = 0u;
                    if (more < least) { least = more; best = i; }
                }
                bool must = best < n && ui_squares_meet(out[best], next);
                if (best == n || (!must && n < UI_DAMAGE_MAX && least > ui_squares_area(next) + 8u)) break;
                next = ui_squares_join(out[best], next);
                out[best] = out[--n];
            }
            out[n++] = next;
        }
    }
    return n;
}

#endif
