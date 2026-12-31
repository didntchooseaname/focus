// HarfBuzz + FreeType + Fontconfig text for ui on Linux (pkg/ui/linux/text_linux.c): TextRuns
// shaped into 32-byte GlyphInst against one R8 2048x2048 atlas in 4 subpixel bins, the same
// instances, clip rects and layout rules metal_mac.m makes with CoreText (single lines centred on
// their rect with an ellipsis when they overflow it, and runs taller than 2.2 lines wrapped at
// 1.0 times the face's line height with no paragraph spacing).
#define _POSIX_C_SOURCE 200809L
#include "ui_linux.h"
#include "../ui_ime.h"
#include "../ui_clips.h"
#include "line_linux.h"
#if UI_LINUX_HAS_TEXT
UI_LINUX_DEP_LIB("harfbuzz");
UI_LINUX_DEP_LIB("fontconfig");
UI_LINUX_DEP_LIB("freetype");
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <fontconfig/fontconfig.h>
#include <ft2build.h>
#include FT_FREETYPE_H
#include FT_TRUETYPE_TABLES_H
#include <hb.h>
#include <hb-ft.h>

#define FONT_CACHE   96u
// The glyph map is open-addressed; GLYPH_BITS sizes it, a power of two.
#define GLYPH_BITS   14u
#define GLYPH_CAP    (1u << GLYPH_BITS)
#define SHAPE_INIT_CAP 4096u
// A window shows two hundred lines and more: with four ways some sets get a fifth one, and shape it
// again every frame.
#define SHAPE_CACHE_SETS       128u
#define SHAPE_CACHE_WAYS       8u
#define SHAPE_CACHE_CAP        (SHAPE_CACHE_SETS * SHAPE_CACHE_WAYS)
#define SHAPE_CACHE_MAX_BYTES  512u
#define SHAPE_CACHE_MAX_GLYPHS 256u
_Static_assert((SHAPE_CACHE_SETS & (SHAPE_CACHE_SETS - 1u)) == 0u, "SHAPE_CACHE_SETS must be power of two");
_Static_assert(SHAPE_CACHE_MAX_GLYPHS <= SHAPE_INIT_CAP, "SHAPE_CACHE_MAX_GLYPHS must fit SHAPE_INIT_CAP");
_Static_assert(UI_FACE_SLOTS + UI_FALLBACK_CAP <= 512u, "a face slot must fit 9 bits of a glyph key");
#define PATH_CAP     1024u
// Largest glyph that fits an empty atlas with its 1 px border under `shelf + dim + 1 < UI_ATLAS_DIM`,
// so an oversized glyph is cached empty instead of triggering an atlas_full reset every frame.
#define GLYPH_MAX_PX        (UI_ATLAS_DIM - 3u)
// Above 128 px, keep one raster per glyph instead of four subpixel bins (matches metal_mac.m).
#define GLYPH_SINGLE_BIN_PX 128u
// The fallback faces take the slots after the last registrable one.
#define FALLBACK_SLOT UI_FACE_SLOTS

// One face at one pixel size. key is (slot << 16) | (pixel size in quarter pixels).
typedef struct {
    uint32_t   key;
    FT_Face    ft;
    hb_font_t *hb;
    float      ascent_px;
    float      descent_px;
    float      line_px;
    float      cap_px;
    // How much smaller than in its file a drawing in colour is, 0 for a face of outlines.
    float      shrink;
    uint32_t   weight;
    uint64_t   last_use;
    bool       used;
} SizedFont;

typedef struct {
    uint64_t key;
    uint16_t x, y, w, h;
    int16_t  bx, by;
    bool     used, drawn;
} GlyphEntry;

// Glyphs on shelves, and the rows that were written and not taken yet.
typedef struct {
    uint8_t *texels;
    uint32_t shelf_x, shelf_y, shelf_h;
    uint32_t dirty_y0, dirty_y1;
} Atlas;

// One cached shaped run: keyed by (font_key, dir, byte_len, bytes[0..byte_len]).
// `buf` holds a single allocation: the `UiGlyph` records of `line` followed by `byte_len` UTF-8 bytes.
typedef struct {
    uint64_t hash;
    uint64_t last_use;
    uint32_t font_key;
    UiLineDir dir;
    uint32_t byte_len;
    UiLine   line;
    void    *buf;
    bool     used;
} ShapeEntry;

static inline const UiGlyph *shape_entry_glyphs(const ShapeEntry *e) {
    return (const UiGlyph *)e->buf;
}

static inline const uint8_t *shape_entry_bytes(const ShapeEntry *e) {
    return (const uint8_t *)e->buf + (size_t)e->line.count * sizeof(UiGlyph);
}

struct UiText {
    FT_Library   ft;
    float        scale;
    // A face of the system is here once it was used.
    UiFontFile   faces[UI_FACE_SLOTS];
    SizedFont    fonts[FONT_CACHE];
    uint64_t     clock;
    GlyphEntry   glyphs[GLYPH_CAP];
    // One byte a texel, and four for the drawings, which are there from the first one on.
    Atlas        letters, drawings;
    // Set when a glyph did not fit: ui_text_begin_frame starts the atlas over.
    bool         atlas_full;
    UiLineFaces  line_faces;
    UiGlyph     *shaped;
    // The glyphs of a line in the order of its bytes, when that is not how they are drawn.
    UiGlyph     *written;
    uint32_t     shaped_cap;
    ShapeEntry   shapes[SHAPE_CACHE_CAP];
    uint64_t     fallback_epoch;
    UiSpacing    spacing[UI_FACE_SLOTS];
};

static float srgb_to_lin(uint8_t c) {
    float s = (float)c / 255.0f;
    return s <= 0.04045f ? s / 12.92f : powf((s + 0.055f) / 1.055f, 2.4f);
}

static uint8_t lin_to_srgb(float l) {
    float s = l <= 0.0031308f ? l * 12.92f : 1.055f * powf(l, 1.0f / 2.4f) - 0.055f;
    return (uint8_t)(fminf(fmaxf(s, 0.0f), 1.0f) * 255.0f + 0.5f);
}

static void wipe(Atlas *a, uint32_t texel) {
    if (!a->texels) return;
    memset(a->texels, 0, (size_t)UI_ATLAS_DIM * UI_ATLAS_DIM * texel);
    *a = (Atlas){ .texels = a->texels, .shelf_x = 1u, .shelf_y = 1u, .dirty_y1 = UI_ATLAS_DIM };
}

static void forget_glyphs(UiText *t) {
    memset(t->glyphs, 0, sizeof(t->glyphs));
    wipe(&t->letters, 1u);
    wipe(&t->drawings, 4u);
    t->atlas_full = false;
}

// Never wipes: glyphs this frame already placed name texels of it.
static bool find_room(Atlas *a, uint32_t w, uint32_t h, uint32_t *x, uint32_t *y) {
    uint32_t left = a->shelf_x, top = a->shelf_y, high = a->shelf_h;
    if (left + w + 1u >= UI_ATLAS_DIM) {
        left = 1u;
        top += high + 1u;
        high = 0u;
    }
    if (top + h + 1u >= UI_ATLAS_DIM) return false;
    *x = left;
    *y = top;
    a->shelf_x = left + w + 1u;
    a->shelf_y = top;
    a->shelf_h = h > high ? h : high;
    if (*y < a->dirty_y0) a->dirty_y0 = *y;
    if (*y + h > a->dirty_y1) a->dirty_y1 = *y + h;
    return true;
}

static bool take_dirty(Atlas *a, uint32_t *y0, uint32_t *y1) {
    if (a->dirty_y1 <= a->dirty_y0) return false;
    *y0 = a->dirty_y0;
    *y1 = a->dirty_y1 > UI_ATLAS_DIM ? UI_ATLAS_DIM : a->dirty_y1;
    a->dirty_y0 = UI_ATLAS_DIM;
    a->dirty_y1 = 0u;
    return true;
}

static void forget_shapes(UiText *t) {
    for (uint32_t i = 0; i < SHAPE_CACHE_CAP; i++) {
        free(t->shapes[i].buf);
    }
    memset(t->shapes, 0, sizeof(t->shapes));
}

static void drop_font(SizedFont *f) {
    if (f->hb) hb_font_destroy(f->hb);
    if (f->ft) FT_Done_Face(f->ft);
    memset(f, 0, sizeof(*f));
}

static bool open_fallback(void *owner, uint32_t number, uint32_t px_q4, UiLineFont *out);

static bool has_face(UiText *t, uint32_t slot) {
    if (slot < UI_FACE_USER && !t->faces[slot].set) {
        const UiFontFile *file = ui_system_face(slot);
        if (file) t->faces[slot] = *file;
    }
    return t->faces[slot].set;
}

// Makes room for 'need' glyphs, or keeps the room there is.
static void reserve_shaped(UiText *t, uint32_t need) {
    uint32_t next = SHAPE_INIT_CAP;
    while (next < need && next <= UINT32_MAX / 2u) next *= 2u;
    if (next < need || (size_t)next > SIZE_MAX / sizeof(UiGlyph)) return;
    UiGlyph *shaped = malloc((size_t)next * sizeof(UiGlyph));
    UiGlyph *written = malloc((size_t)next * sizeof(UiGlyph));
    if (!shaped || !written) {
        free(shaped);
        free(written);
        return;
    }
    free(t->shaped);
    free(t->written);
    t->shaped = shaped;
    t->written = written;
    t->shaped_cap = next;
}

UiText *ui_text_create(float scale) {
    UiText *t = calloc(1, sizeof(UiText));
    if (!t) return NULL;
    t->letters.texels = calloc((size_t)UI_ATLAS_DIM * UI_ATLAS_DIM, 1);
    t->line_faces = (UiLineFaces){ .buf = hb_buffer_create(), .owner = t, .open = open_fallback };
    if (!t->letters.texels || !hb_buffer_allocation_successful(t->line_faces.buf) || FT_Init_FreeType(&t->ft) != 0 || !FcInit()) {
        ui_text_destroy(t);
        return NULL;
    }
    t->scale = (isfinite(scale) && scale >= 0.25f) ? scale : 1.0f;
    if (!has_face(t, 0)) {
        fprintf(stderr, "ui text: Fontconfig found no sans-serif face\n");
        ui_text_destroy(t);
        return NULL;
    }
    reserve_shaped(t, SHAPE_INIT_CAP);
    if (!t->shaped) {
        ui_text_destroy(t);
        return NULL;
    }
    forget_glyphs(t);
    return t;
}

void ui_text_destroy(UiText *t) {
    if (!t) return;
    for (uint32_t i = 0; i < FONT_CACHE; i++) {
        if (t->fonts[i].used) drop_font(&t->fonts[i]);
    }
    if (t->line_faces.buf) hb_buffer_destroy(t->line_faces.buf);
    if (t->ft) FT_Done_FreeType(t->ft);
    free(t->letters.texels);
    free(t->drawings.texels);
    free(t->shaped);
    free(t->written);
    forget_shapes(t);
    free(t);
}

void ui_text_set_scale(UiText *t, float scale) {
    if (!t || !isfinite(scale) || scale < 0.25f || scale == t->scale) return;
    // Faces are sized in pixels, and glyphs rasterized at the old scale would draw at the wrong size.
    t->scale = scale;
    for (uint32_t i = 0; i < FONT_CACHE; i++) {
        if (t->fonts[i].used) drop_font(&t->fonts[i]);
    }
    t->atlas_full = true;
    forget_shapes(t);
}

uint64_t ui_text_epoch(void) { return atomic_load_explicit(&ui_fallback_epoch, memory_order_acquire); }

bool ui_text_begin_frame(UiText *t) {
    if (!t) return false;
    uint64_t epoch = ui_text_epoch();
    if (epoch != t->fallback_epoch) {
        t->fallback_epoch = epoch;
        forget_shapes(t);
    }
    if (!t->atlas_full) return false;
    forget_glyphs(t);
    return true;
}

bool ui_text_register_face(UiText *t, uint32_t face, const uint8_t *spec, uint64_t spec_len, uint32_t weight) {
    if (!t || face < UI_FACE_USER || face >= UI_FACE_SLOTS || !spec || spec_len == 0 || spec_len >= PATH_CAP) return false;
    if (memchr(spec, 0, (size_t)spec_len) != NULL) return false;
    char name[PATH_CAP];
    memcpy(name, spec, (size_t)spec_len);
    name[spec_len] = 0;
    UiFontFile found = { .set = false };
    if (memchr(name, '/', (size_t)spec_len)) {
        // A spec with a slash is a font file; it counts only when FreeType opens a face in it.
        FT_Face probe = NULL;
        if (FT_New_Face(t->ft, name, 0, &probe) == 0) {
            FT_Done_Face(probe);
            snprintf(found.path, sizeof(found.path), "%s", name);
            found.set = true;
        }
    } else {
        (void)ui_find_font(name, weight > 3 ? 3 : weight, &found);
    }
    // Whatever the slot held before, no glyph or sized face made from it is used again.
    for (uint32_t i = 0; i < FONT_CACHE; i++) {
        if (t->fonts[i].used && (t->fonts[i].key >> 16) == face) drop_font(&t->fonts[i]);
    }
    t->atlas_full = true;
    forget_shapes(t);
    t->faces[face] = found;
    if (face >= UI_FACE_FALLBACK) {
        FT_Face probe = NULL;
        if (found.set && FT_New_Face(t->ft, found.path, found.index, &probe) != 0) probe = NULL;
        found.set = ui_fallback_register(face, probe, found.path) && probe != NULL;
        if (probe) FT_Done_Face(probe);
    }
    return found.set;
}

// The file of 'slot' as a FreeType face: a fallback face, or a face of the app or of the system.
static FT_Face open_slot(UiText *t, uint32_t slot) {
    FT_Face face = NULL;
    if (slot >= FALLBACK_SLOT) {
        const UiFallbackFace *from = ui_fallback_face(slot - FALLBACK_SLOT);
        return from && ui_fallback_open(t->ft, from, &face) == 0 ? face : NULL;
    }
    return FT_New_Face(t->ft, t->faces[slot].path, t->faces[slot].index, &face) == 0 ? face : NULL;
}

// Slot 'slot' at 'px_q4' quarter pixels, made on first use and kept in a small LRU.
static SizedFont *sized_font(UiText *t, uint32_t slot, uint32_t px_q4) {
    uint32_t key = (slot << 16) | px_q4;
    uint32_t free_ix = FONT_CACHE, cold = FONT_CACHE;
    for (uint32_t i = 0; i < FONT_CACHE; i++) {
        SizedFont *f = &t->fonts[i];
        if (f->used && f->key == key) {
            f->last_use = ++t->clock;
            return f;
        }
        if (!f->used) {
            if (free_ix == FONT_CACHE) free_ix = i;
        } else if (cold == FONT_CACHE || f->last_use < t->fonts[cold].last_use) {
            cold = i;
        }
    }
    // Evicting a sized face leaves the atlas alone: a raster stays keyed by slot, size and glyph,
    // and the face made again for that key is the same face.
    SizedFont *f = &t->fonts[free_ix < FONT_CACHE ? free_ix : cold];
    if (f->used) drop_font(f);
    FT_Face face = open_slot(t, slot);
    if (!face) return NULL;
    float shrink = 0.0f;
    hb_font_t *hb = ui_line_size(face, px_q4, &shrink);
    if (!hb) {
        FT_Done_Face(face);
        return NULL;
    }
    f->key = key;
    f->ft = face;
    f->hb = hb;
    f->shrink = shrink;
    float unit = (shrink > 0.0f ? shrink : 1.0f) / 64.0f;
    f->ascent_px = (float)face->size->metrics.ascender * unit;
    f->descent_px = -(float)face->size->metrics.descender * unit;
    f->line_px = fmaxf((float)face->size->metrics.height * unit, f->ascent_px + f->descent_px);
    float cap_px = 0.0f;
    const TT_OS2 *os2 = (const TT_OS2 *)FT_Get_Sfnt_Table(face, FT_SFNT_OS2);
    if (os2 && os2->version >= 2u && os2->version != 0xFFFFu && os2->sCapHeight > 0 && face->units_per_EM > 0u) {
        cap_px = (float)FT_MulFix(os2->sCapHeight, face->size->metrics.y_scale) / 64.0f;
    }
    if (!(cap_px > 0.0f) && shrink == 0.0f) {
        FT_UInt h_gid = FT_Get_Char_Index(face, 'H');
        if (h_gid != 0u && FT_Load_Glyph(face, h_gid, FT_LOAD_DEFAULT | FT_LOAD_TARGET_LIGHT) == 0) {
            if (face->glyph->metrics.horiBearingY > 0) {
                cap_px = (float)face->glyph->metrics.horiBearingY / 64.0f;
            } else if (face->glyph->metrics.height > 0) {
                cap_px = (float)face->glyph->metrics.height / 64.0f;
            }
        }
    }
    f->cap_px = cap_px > 0.0f ? cap_px : 0.0f;
    f->weight = ui_line_weight(face);
    f->last_use = ++t->clock;
    f->used = true;
    return f;
}

// Slot 'slot' at 'size_milli'; a slot nobody filled is the regular sans.
static SizedFont *get_font(UiText *t, uint32_t slot, uint16_t size_milli) {
    // A zero size is the invalid/non-positive sentinel: draw nothing, never clamp up to 6 pt.
    if (!t || size_milli == 0u) return NULL;
    if (slot >= UI_FACE_SLOTS || !has_face(t, slot)) slot = 0;
    float pt = (float)size_milli / 64.0f;
    if (pt < 6.0f) pt = 6.0f;
    float q4 = roundf(pt * t->scale * 4.0f);
    return sized_font(t, slot, q4 < 24.0f ? 24u : (q4 > 65535.0f ? 65535u : (uint32_t)q4));
}

void ui_text_space_face(UiText *t, uint32_t face, UiSpacing spacing) {
    if (!t || face >= UI_FACE_SLOTS || !isfinite(spacing.small) || !isfinite(spacing.large)) return;
    t->spacing[face] = spacing;
}

float ui_text_spacing(const UiText *t, uint32_t face, uint32_t px_q4) {
    if (!t || face >= UI_FACE_SLOTS) return 0.0f;
    const UiSpacing *of = &t->spacing[face];
    if (of->small == 0.0f && of->large == 0.0f) return 0.0f;
    float px = (float)px_q4 * 0.25f;
    return px * (px >= of->large_from * t->scale ? of->large : of->small);
}

static bool open_fallback(void *owner, uint32_t number, uint32_t px_q4, UiLineFont *out) {
    const SizedFont *f = sized_font(owner, FALLBACK_SLOT + number, px_q4);
    if (!f) return false;
    *out = (UiLineFont){ .ft = f->ft, .hb = f->hb, .weight = f->weight };
    return true;
}

// The part of [at, at + 1) that is before 'end' and after 'from'.
static float shared(float from, float end, uint32_t at) {
    return fmaxf(fminf(end, (float)at + 1.0f) - fmaxf(from, (float)at), 0.0f);
}

// Draws the glyph 'gid' of a face of drawings in *e, which has its key. Each texel is the mean, in linear
// light, of what it covers in the bitmap of the file. False when the atlas is full.
static bool draw_small(UiText *t, SizedFont *f, uint32_t gid, GlyphEntry *e) {
    if (FT_Load_Glyph(f->ft, gid, FT_LOAD_DEFAULT | FT_LOAD_COLOR) != 0) return true;
    const FT_GlyphSlot slot = f->ft->glyph;
    const FT_Bitmap *bm = &slot->bitmap;
    if (slot->format != FT_GLYPH_FORMAT_BITMAP || bm->pixel_mode != FT_PIXEL_MODE_BGRA || !bm->buffer || bm->width == 0u || bm->rows == 0u ||
        bm->pitch < (int)(bm->width * 4u)) return true;
    uint32_t w = (uint32_t)fmaxf(roundf((float)bm->width * f->shrink), 1.0f), h = (uint32_t)fmaxf(roundf((float)bm->rows * f->shrink), 1.0f);
    if (w > GLYPH_MAX_PX || h > GLYPH_MAX_PX) return true;
    Atlas *a = &t->drawings;
    if (!a->texels) {
        a->texels = calloc((size_t)UI_ATLAS_DIM * UI_ATLAS_DIM, 4u);
        if (!a->texels) return true;
        wipe(a, 4u);
    }
    uint32_t ax, ay;
    if (!find_room(a, w, h, &ax, &ay)) return false;
    float lin[256];
    for (uint32_t i = 0; i < 256u; i++) lin[i] = srgb_to_lin((uint8_t)i);
    float sx = (float)bm->width / (float)w, sy = (float)bm->rows / (float)h;
    for (uint32_t y = 0; y < h; y++) {
        float top = (float)y * sy, bottom = top + sy;
        for (uint32_t x = 0; x < w; x++) {
            float left = (float)x * sx, right = left + sx, sum[4] = { 0.0f };
            for (uint32_t v = (uint32_t)top; v < bm->rows && (float)v < bottom; v++) {
                const uint8_t *row = bm->buffer + (size_t)v * (size_t)bm->pitch;
                float tall = shared(top, bottom, v);
                for (uint32_t u = (uint32_t)left; u < bm->width && (float)u < right; u++) {
                    const uint8_t *px = row + (size_t)u * 4u;
                    if (px[3] == 0u) continue;
                    float part = tall * shared(left, right, u) * (float)px[3] / 255.0f;
                    for (uint32_t c = 0; c < 3u; c++) {
                        uint32_t plain = ((uint32_t)px[2u - c] * 255u + px[3] / 2u) / px[3];
                        sum[c] += lin[plain > 255u ? 255u : plain] * part;
                    }
                    sum[3] += part;
                }
            }
            uint8_t *to = a->texels + ((size_t)(ay + y) * UI_ATLAS_DIM + ax + x) * 4u;
            for (uint32_t c = 0; c < 3u; c++) to[c] = lin_to_srgb(sum[c] / (sx * sy));
            to[3] = (uint8_t)(fminf(sum[3] / (sx * sy), 1.0f) * 255.0f + 0.5f);
        }
    }
    e->x = (uint16_t)ax; e->y = (uint16_t)ay; e->w = (uint16_t)w; e->h = (uint16_t)h;
    e->bx = (int16_t)roundf((float)slot->bitmap_left * f->shrink);
    e->by = (int16_t)roundf((float)slot->bitmap_top * f->shrink);
    e->drawn = true;
    return true;
}

static const GlyphEntry *raster(UiText *t, SizedFont *f, uint32_t gid, uint32_t subbin) {
    // slot and size 25 bits | glyph 24 | subpixel bin 2.
    uint64_t key = ((uint64_t)f->key << 26) | ((uint64_t)(gid & 0xFFFFFFu) << 2) | (uint64_t)(subbin & 3u);
    uint32_t home = (uint32_t)((key * 0x9E3779B97F4A7C15uLL) >> (64u - GLYPH_BITS));
    uint32_t ix = GLYPH_CAP;
    for (uint32_t probe = 0; probe < 64u; probe++) {
        uint32_t i = (home + probe) & (GLYPH_CAP - 1u);
        if (!t->glyphs[i].used) { ix = i; break; }
        if (t->glyphs[i].key == key) return &t->glyphs[i];
    }
    // 64 occupied probes is a saturated map, not a missing glyph: start over.
    if (ix == GLYPH_CAP) { t->atlas_full = true; return NULL; }
    GlyphEntry *e = &t->glyphs[ix];
    if (f->shrink > 0.0f) {
        GlyphEntry drawing = { .key = key, .used = true };
        if (!draw_small(t, f, gid, &drawing)) { t->atlas_full = true; return NULL; }
        *e = drawing;
        return e;
    }

    FT_Vector delta = { (FT_Pos)(subbin * 16u), 0 };
    FT_Set_Transform(f->ft, NULL, &delta);
    FT_Error err = FT_Load_Glyph(f->ft, gid, FT_LOAD_DEFAULT | FT_LOAD_TARGET_LIGHT);
    if (!err) err = FT_Render_Glyph(f->ft->glyph, FT_RENDER_MODE_NORMAL);
    FT_Set_Transform(f->ft, NULL, NULL);
    const FT_Bitmap *bm = &f->ft->glyph->bitmap;
    uint32_t gw = err ? 0u : bm->width;
    uint32_t gh = err ? 0u : bm->rows;
    size_t stride = bm->pitch >= 0 ? (size_t)bm->pitch : (size_t)(-(ptrdiff_t)bm->pitch);
    FT_Int bl = err ? 0 : f->ft->glyph->bitmap_left;
    FT_Int bt = err ? 0 : f->ft->glyph->bitmap_top;
    if (gw == 0 || gh == 0 || gw > GLYPH_MAX_PX || gh > GLYPH_MAX_PX ||
        bl < INT16_MIN || bl > INT16_MAX || bt < INT16_MIN || bt > INT16_MAX ||
        !bm->buffer || stride < gw || bm->pixel_mode != FT_PIXEL_MODE_GRAY) {
        // Nothing to draw (a space, a colour bitmap, or larger than the atlas): remember that, so it is not loaded again.
        *e = (GlyphEntry){ .key = key, .used = true };
        return e;
    }
    uint32_t ax, ay;
    if (!find_room(&t->letters, gw, gh, &ax, &ay)) { t->atlas_full = true; return NULL; }
    for (uint32_t r = 0; r < gh; r++) {
        // A negative pitch is FreeType's bottom-up flow: the buffer holds the last row first, so
        // top row r sits (gh - 1 - r) rows of |pitch| bytes past the buffer, never before it.
        size_t row = (size_t)(bm->pitch >= 0 ? r : gh - 1u - r) * stride;
        memcpy(t->letters.texels + (size_t)(ay + r) * UI_ATLAS_DIM + ax, bm->buffer + row, gw);
    }
    *e = (GlyphEntry){
        .key = key,
        .x = (uint16_t)ax, .y = (uint16_t)ay, .w = (uint16_t)gw, .h = (uint16_t)gh,
        .bx = (int16_t)bl, .by = (int16_t)bt,
        .used = true,
    };
    return e;
}

static uint64_t hash_shape_key(uint32_t font_key, UiLineDir dir, const uint8_t *s, uint32_t len) {
    uint64_t h = 0xcbf29ce484222325uLL;
    uint64_t hdr = ((uint64_t)font_key << 32) | (uint64_t)dir;
    for (uint32_t b = 0; b < 8u; b++) {
        h = (h ^ ((hdr >> (b * 8u)) & 0xFFuLL)) * 0x00000100000001b3uLL;
    }
    for (uint32_t b = 0; b < 4u; b++) {
        h = (h ^ (((uint64_t)len >> (b * 8u)) & 0xFFuLL)) * 0x00000100000001b3uLL;
    }
    for (uint32_t i = 0; i < len; i++) {
        h = (h ^ (uint64_t)s[i]) * 0x00000100000001b3uLL;
    }
    h = (h ^ (h >> 30)) * 0xbf58476d1ce4e5b9uLL;
    h = (h ^ (h >> 27)) * 0x94d049bb133111ebuLL;
    return h ^ (h >> 31);
}

// The line of 'len' bytes read in 'dir', its glyphs from left to right in *out_glyphs: good until
// the next call.
static UiLine shape(UiText *t, SizedFont *f, UiLineDir dir, const uint8_t *s, uint32_t len, const UiGlyph **out_glyphs) {
    *out_glyphs = t->shaped;
    if (!s || len == 0u) return (UiLine){ 0 };
    bool cacheable = len <= SHAPE_CACHE_MAX_BYTES;
    uint64_t key_hash = 0uLL;
    ShapeEntry *victim = NULL;
    if (cacheable) {
        key_hash = hash_shape_key(f->key, dir, s, len);
        ShapeEntry *set = &t->shapes[(key_hash & (SHAPE_CACHE_SETS - 1u)) * SHAPE_CACHE_WAYS];
        for (uint32_t way = 0; way < SHAPE_CACHE_WAYS; way++) {
            if (set[way].used && set[way].hash == key_hash && set[way].font_key == f->key &&
                set[way].dir == dir && set[way].byte_len == len &&
                memcmp(shape_entry_bytes(&set[way]), s, (size_t)len) == 0) {
                set[way].last_use = ++t->clock;
                *out_glyphs = shape_entry_glyphs(&set[way]);
                return set[way].line;
            }
            if (!set[way].used) {
                if (!victim || victim->used) victim = &set[way];
            } else if (!victim || (victim->used && set[way].last_use < victim->last_use)) {
                victim = &set[way];
            }
        }
    }
    UiLineFont own = { .ft = f->ft, .hb = f->hb, .weight = f->weight, .spacing = ui_text_spacing(t, f->key >> 16u, f->key & 0xFFFFu) };
    UiLine line = ui_line_shape(&t->line_faces, &own, f->key & 0xFFFFu, s, len, dir, t->shaped, t->shaped_cap);
    if (line.count > t->shaped_cap) {
        reserve_shaped(t, line.count);
        *out_glyphs = t->shaped;
        line = ui_line_shape(&t->line_faces, &own, f->key & 0xFFFFu, s, len, dir, t->shaped, t->shaped_cap);
    }
    bool whole = line.count <= t->shaped_cap;
    if (!whole) line.count = t->shaped_cap;
    if (cacheable && victim && whole && line.count <= SHAPE_CACHE_MAX_GLYPHS) {
        size_t glyph_bytes = (size_t)line.count * sizeof(UiGlyph);
        void *raw = malloc(glyph_bytes + (size_t)len);
        if (raw) {
            memcpy(raw, t->shaped, glyph_bytes);
            memcpy((uint8_t *)raw + glyph_bytes, s, (size_t)len);
            free(victim->buf);
            *victim = (ShapeEntry){
                .hash = key_hash, .last_use = ++t->clock,
                .font_key = f->key, .dir = dir,
                .byte_len = len, .line = line,
                .buf = raw, .used = true,
            };
            *out_glyphs = shape_entry_glyphs(victim);
        }
    }
    return line;
}

static int by_cluster(const void *a, const void *b) {
    uint32_t x = ((const UiGlyph *)a)->cluster, y = ((const UiGlyph *)b)->cluster;
    return x < y ? -1 : (x > y ? 1 : 0);
}

// The glyphs of 'line' in the order of its bytes, the order in which a line is cut.
static const UiGlyph *as_written(UiText *t, const UiLine *line, const UiGlyph *g) {
    if (!line->bidi) return g;
    memcpy(t->written, g, (size_t)line->count * sizeof(UiGlyph));
    qsort(t->written, line->count, sizeof(UiGlyph), by_cluster);
    return t->written;
}

typedef struct {
    blood_f16x4 color;
    uint32_t    clip_ix;
    GlyphInst  *out;
    uint32_t    n;
    uint32_t    cap;
    // The run's TextRun.shift in pixels and its TextRun.loose: zero for a run at rest.
    float       shift_x, shift_y, loose, zoom, zoom_y;
    // The rows that may be out of the run's box: those of the letters of other faces, and of a line that is set
    // closer than its font asks. Top is under bottom without any.
    float       top, bottom;
    // Per-run baseline-snap range (snap_min_px <= 0 <= snap_max_px) and emitted quad Y bounds (px).
    float       snap_min_px, snap_max_px, glyph_y0_px, glyph_y1_px;
} Emit;

static void emit_glyph(UiText *t, Emit *em, SizedFont *f, uint32_t gid, float gx, float base_px, float dy) {
    if (em->n >= em->cap || !isfinite(gx) || !isfinite(base_px) || !isfinite(dy)) return;
    bool single_bin = f->shrink > 0.0f || (f->key & 0xFFFFu) > GLYPH_SINGLE_BIN_PX * 4u;
    float fl = single_bin && f->shrink <= 0.0f ? roundf(gx) : floorf(gx);
    uint32_t subbin = single_bin ? 0u : ((uint32_t)floorf((gx - fl) * 4.0f) & 3u);
    const GlyphEntry *e = raster(t, f, gid, subbin);
    if (!e || e->w == 0 || e->h == 0) return;
    float inv = 1.0f / (float)UI_ATLAS_DIM;
    GlyphInst *g = &em->out[em->n++];
    // At rest a glyph is the raster of its quarter-pixel bin on a whole pixel, and its baseline is
    // on a whole pixel. A run in motion is that same raster moved by its shift, between pixels
    // (glyph_fs), plus the share of the rest's rounding it has let go of.
    float raw_y = base_px - dy;
    float snap_y = roundf(raw_y);
    g->pos = (blood_f32x2){ fl + (float)e->bx, snap_y - (float)e->by };
    if (em->shift_x != 0.0f || em->shift_y != 0.0f || em->loose != 0.0f) {
        g->pos = (blood_f32x2){
            g->pos[0] + em->shift_x + em->loose * (gx - fl - 0.25f * (float)subbin),
            g->pos[1] + em->shift_y + em->loose * (raw_y - snap_y),
        };
    }
    if (em->zoom != 1.0f || em->zoom_y != 1.0f) {
        g->pos = (blood_f32x2){ g->pos[0] * em->zoom, g->pos[1] * em->zoom_y };
    }
    g->color = em->color;
    g->size = (blood_f16x2){ (_Float16)(e->w * em->zoom), (_Float16)(e->h * em->zoom_y) };
    if (em->loose < 1.0f && isfinite(raw_y) && isfinite(g->pos[1])) {
        float snap_off = (1.0f - em->loose) * (snap_y - raw_y) * em->zoom_y;
        if (snap_off < em->snap_min_px) em->snap_min_px = snap_off;
        if (snap_off > em->snap_max_px) em->snap_max_px = snap_off;
        float gy0 = floorf(g->pos[1]);
        float gy1 = gy0 + (float)g->size[1] + ceilf(g->pos[1] - gy0);
        if (isfinite(gy0) && gy0 < em->glyph_y0_px) em->glyph_y0_px = gy0;
        if (isfinite(gy1) && gy1 > em->glyph_y1_px) em->glyph_y1_px = gy1;
    }
    g->uv_pos = (blood_f16x2){ (_Float16)((float)e->x * inv), (_Float16)((float)e->y * inv) };
    g->uv_size = (blood_f16x2){ (_Float16)((e->drawn ? -(float)e->w : (float)e->w) * inv), (_Float16)((float)e->h * inv) };
    g->clip_ix = em->clip_ix;
}

// Shaped glyphs [i0, i1) from pen x_px on the baseline base_px.
static void emit_range(UiText *t, Emit *em, SizedFont *f, const UiLine *line, const UiGlyph *shaped, uint32_t i0, uint32_t i1, float x_px, float base_px) {
    float pen = x_px;
    if (line->plain) {
        for (uint32_t i = i0; i < i1; i++) {
            emit_glyph(t, em, f, shaped[i].gid, pen + shaped[i].dx, base_px, shaped[i].dy);
            pen += shaped[i].adv;
        }
        return;
    }
    SizedFont *at = f;
    uint32_t font = 0u;
    for (uint32_t i = i0; i < i1; i++) {
        const UiGlyph *g = &shaped[i];
        if (g->font != font) {
            font = g->font;
            at = font == 0u ? f : sized_font(t, FALLBACK_SLOT + font - 1u, f->key & 0xFFFFu);
            if (at && font != 0u) {
                em->top = fminf(em->top, floorf(base_px) - at->ascent_px);
                em->bottom = fmaxf(em->bottom, ceilf(base_px) + at->descent_px);
            }
        }
        if (at && g->gid != UI_GLYPH_BLANK) emit_glyph(t, em, at, g->gid, pen + g->dx, base_px, g->dy);
        pen += g->adv;
    }
}

// The letters of a line that is set closer than its font asks go out of its box.
static void reach_line(Emit *em, float top, float high) {
    em->top = fminf(em->top, floorf(top));
    em->bottom = fmaxf(em->bottom, ceilf(top + high));
}

static void emit_line(UiText *t, Emit *em, SizedFont *f, const uint8_t *s, uint32_t len, const TextRun *tr) {
    float sc = t->scale;
    float box_x = tr->rect[0] * sc, box_w = tr->rect[2] * sc;
    UiLineDir dir = (tr->align & 0x03u) == UI_RUN_READ_RTL ? UI_LINE_RTL : UI_LINE_AUTO;
    const UiGlyph *shaped = NULL;
    UiLine line = shape(t, f, dir, s, len, &shaped);
    float tw = line.width;
    uint32_t ell = 0;
    float ell_adv = 0.0f;
    if (tw > (tr->rect[2] + 1.0f) * sc && tr->rect[2] > 20.0f) {
        // Too wide: as many letters as fit beside an ellipsis, then the ellipsis.
        ell = FT_Get_Char_Index(f->ft, 0x2026u);
        if (ell && FT_Load_Glyph(f->ft, ell, FT_LOAD_DEFAULT | FT_LOAD_TARGET_LIGHT) == 0) ell_adv = (float)f->ft->glyph->advance.x / 64.0f;
        const UiGlyph *written = as_written(t, &line, shaped);
        float w = 0.0f;
        uint32_t keep = 0;
        while (keep < line.count && w + written[keep].adv <= box_w - ell_adv) w += written[keep++].adv;
        if (line.bidi) {
            // What is left is another line: its last letter takes the shape of one that ends a word.
            uint32_t end = keep < line.count ? written[keep].cluster : len;
            line = shape(t, f, line.rtl ? UI_LINE_RTL : UI_LINE_LTR, s, end, &shaped);
            w = line.width;
        } else {
            line.count = keep;
        }
        tw = w + ell_adv;
    }
    float ox = box_x + ui_align_offset(tr->align, box_w, tw);
    // What is read from the right goes out of a box that is too narrow at its left.
    if (line.rtl && tw > box_w) ox += box_w - tw;
    float base = ui_single_line_baseline(tr, sc, f->ascent_px, f->descent_px, f->line_px, f->cap_px);
    bool untrimmed = false;
    ui_run_line_pitch(tr, &untrimmed);
    if (untrimmed && !((tr->align & UI_RUN_TRIM_CAP) != 0u && f->cap_px > 0.0f)) {
        float nat_px = 0.0f, nat_base = 0.0f;
        ui_norm_line_metrics(f->ascent_px, f->descent_px, f->line_px, &nat_px, &nat_base);
        reach_line(em, base - nat_base, nat_px);
    }
    emit_range(t, em, f, &line, shaped, 0, line.count, line.rtl ? ox + ell_adv : ox, base);
    if (ell) emit_glyph(t, em, f, ell, line.rtl ? ox : ox + tw - ell_adv, base, 0.0f);
}

// A run taller than 2.2 lines: each paragraph cut greedily where ui_line_shape says it can be. The
// lines of a paragraph read from right to left start at the right, unless the run is centered.
static void emit_wrapped(UiText *t, Emit *em, SizedFont *f, const uint8_t *s, uint32_t len, const TextRun *tr) {
    float sc = t->scale;
    float box_x = tr->rect[0] * sc, box_w = tr->rect[2] * sc;
    float top = tr->rect[1] * sc;
    float bottom = (tr->rect[1] + tr->rect[3]) * sc;
    double rel_bottom = (double)tr->rect[3] * (double)sc + 0.5;
    bool untrimmed;
    float asked = ui_run_line_pitch(tr, &untrimmed) * sc;
    float pitch = asked > 0.0f ? asked : f->line_px;
    float nat_px, nat_base;
    ui_norm_line_metrics(f->ascent_px, f->descent_px, f->line_px, &nat_px, &nat_base);
    float base0 = asked > 0.0f ? top + nat_base + (untrimmed ? ui_line_inset(pitch, nat_px, nat_base) : 0.0f) : top + pitch - f->descent_px;
    float base = base0;
    uint8_t al = tr->align & 0x03u;
    float share = al == 1u ? 0.5f : (al == 2u ? 1.0f : 0.0f); // of the free width, left of a line
    uint32_t lines = 0;
    uint32_t p0 = 0;
    while (p0 <= len) {
        uint32_t p1 = p0;
        while (p1 < len && s[p1] != '\n' && s[p1] != '\r') p1++;
        const UiGlyph *shaped = NULL;
        UiLine para = shape(t, f, UI_LINE_AUTO, s + p0, p1 - p0, &shaped);
        const UiGlyph *written = as_written(t, &para, shaped);
        uint32_t n = para.count;
        uint32_t start = 0;
        do {
            if (em->n >= em->cap) return;
            if (asked > 0.0f) {
                double end = untrimmed ? ((double)lines + 1.0) * (double)pitch : (double)lines * (double)pitch + (double)nat_px;
                if (!(end <= rel_bottom)) return;
                base = base0 + (float)lines * pitch;
                if (untrimmed) reach_line(em, base - nat_base, nat_px);
            } else if (base + f->descent_px > bottom + 0.5f) {
                return;
            }
            float w = 0.0f;
            uint32_t i = start, cut = start, after = start;
            bool in_space = false;
            while (i < n) {
                float a = written[i].adv;
                bool space = (written[i].flags & UI_GLYPH_SPACE) != 0u;
                if ((written[i].flags & UI_GLYPH_CUT) != 0u && i > start) cut = after = i;
                if (w + a > box_w && i > start) {
                    // HostText.wrap consumes the first space if none in this run fit.
                    if (space && !in_space) { cut = i; after = i + 1u; }
                    break;
                }
                if (space) { cut = i; after = i + 1u; }
                in_space = space;
                w += a;
                i++;
            }
            uint32_t end = i, next = i;
            if (i < n && cut > start) { end = cut; next = after; }
            if (!para.bidi || n == 0u) {
                float ox = box_x;
                if (share > 0.0f) {
                    // The spaces where a line is cut do not count: they are not seen.
                    uint32_t seen = end;
                    while (seen > start && (shaped[seen - 1u].flags & UI_GLYPH_SPACE) != 0u) seen--;
                    float wide = 0.0f;
                    for (uint32_t k = start; k < seen; k++) wide += shaped[k].adv;
                    ox += ui_align_offset(al, box_w, wide);
                }
                emit_range(t, em, f, &para, shaped, start, end, ox, base);
            } else {
                // Glyphs of one letter stay together: a line is a stretch of bytes.
                while (end < n && end > start + 1u && written[end].cluster == written[end - 1u].cluster) end = next = end - 1u;
                uint32_t b0 = written[start].cluster, b1 = end < n ? written[end].cluster : p1 - p0;
                while (b1 > b0 && s[p0 + b1 - 1u] == ' ') b1--;
                const UiGlyph *part = NULL;
                UiLine line = shape(t, f, para.rtl ? UI_LINE_RTL : UI_LINE_LTR, s + p0 + b0, b1 - b0, &part);
                float room = box_w - line.width;
                if (room < 0.0f && !para.rtl) room = 0.0f;
                emit_range(t, em, f, &line, part, 0, line.count, box_x + room * (para.rtl && share == 0.0f ? 1.0f : share), base);
            }
            lines++;
            if (!(asked > 0.0f)) base += pitch;
            start = next;
        } while (start < n);
        if (p1 >= len) break;
        p0 = p1 + ((s[p1] == '\r' && p1 + 1u < len && s[p1 + 1u] == '\n') ? 2u : 1u);
    }
}

// Where the letters of a run may be: in its rect, where it is drawn, and 'above' and 'below' points out of it, for
// those of another face, which can be taller than a line of the run's own; cut by its clip when it has one. A run
// that fades at its top and its bottom does it at those of its clip. False when nothing is left.
static bool clip_of_run(const TextRun *tr, float shift_x, float shift_y, const ClipRect *ref, bool fades, float above, float below, ClipRect *out) {
    float cx = tr->rect[0] + shift_x, cy = tr->rect[1] + shift_y - above, cw = tr->rect[2], ch = tr->rect[3] + above + below;
    if (ref) {
        float x0 = fmaxf(cx, ref->rect[0]), y0 = fmaxf(cy, ref->rect[1]);
        float x1 = fminf(cx + cw, ref->rect[0] + ref->rect[2]), y1 = fminf(cy + ch, ref->rect[1] + ref->rect[3]);
        cx = x0; cy = y0; cw = fmaxf(0.0f, x1 - x0); ch = fmaxf(0.0f, y1 - y0);
    }
    if (!isfinite(cx) || !isfinite(cy) || !(cw > 0.5f) || !(ch > 0.5f)) return false;
    if (fades) { cy = ref->rect[1]; ch = ref->rect[3]; }
    if (ref) *out = ui_clip_intersect_aabb(*ref, cx, cy, cw, ch);
    else *out = (ClipRect){ .rect = { cx, cy, cw, ch }, .radii = { 0.0f, 0.0f, 0.0f, 0.0f } };
    return true;
}

uint32_t ui_text_shape(
    UiText *t,
    const TextRun *runs, uint32_t run_count,
    const uint8_t *text_bytes, uint64_t text_len,
    bool overlay,
    GlyphInst *out, uint32_t start, uint32_t cap,
    ClipRect *clips, uint32_t *clip_count, uint32_t clip_cap, uint32_t frame_clips
) {
    return ui_text_shape_band(t, runs, run_count, text_bytes, text_len, overlay,
        out, start, cap, clips, clip_count, clip_cap, frame_clips, -1);
}

uint32_t ui_text_shape_band(
    UiText *t,
    const TextRun *runs, uint32_t run_count,
    const uint8_t *text_bytes, uint64_t text_len,
    bool overlay,
    GlyphInst *out, uint32_t start, uint32_t cap,
    ClipRect *clips, uint32_t *clip_count, uint32_t clip_cap, uint32_t frame_clips,
    int32_t want_band
) {
    if (!t || !runs || !text_bytes || !out || want_band > (int32_t)UI_MAX_DRAW_BAND) return 0;
    Emit em = { .out = out, .n = start, .cap = cap };
    for (uint32_t i = 0; i < run_count; i++) {
        const TextRun *tr = &runs[i];
        if (((tr->align & UI_RUN_OVERLAY) != 0) != overlay) continue;
        if (want_band >= 0 && ui_run_band(tr) != (uint32_t)want_band) continue;
        // size_milli == 0 encodes a non-positive/NaN/Inf point size: draw zero pixels.
        if (tr->size_milli == 0u) continue;
        if (tr->byte_len == 0 || (uint64_t)tr->byte_off + (uint64_t)tr->byte_len > text_len) continue;
        if (!isfinite(tr->rect[0]) || !isfinite(tr->rect[1]) || !isfinite(tr->rect[2]) || !isfinite(tr->rect[3])) continue;
        if (!(tr->rect[2] > 1.0f) || !(tr->rect[3] > 1.0f) || tr->rgba[3] == 0) continue;

        // A run in motion is drawn TextRun.shift points from its rect.
        float shift_x = isfinite(tr->shift[0]) ? tr->shift[0] : 0.0f;
        float shift_y = isfinite(tr->shift[1]) ? tr->shift[1] : 0.0f;
        em.shift_x = shift_x * t->scale;
        em.shift_y = shift_y * t->scale;
        em.loose = isfinite(tr->loose) ? fminf(fmaxf(tr->loose, 0.0f), 1.0f) : 0.0f;

        bool clip_indexed = (tr->align & UI_RUN_CLIP_INDEX) != 0u;
        bool banded = (tr->align & (UI_RUN_BANDED | UI_RUN_CLIP_INDEX)) == (UI_RUN_BANDED | UI_RUN_CLIP_INDEX);
        ClipRect ref_clip = { { 0.0f, 0.0f, 0.0f, 0.0f }, { 0.0f, 0.0f, 0.0f, 0.0f } };
        bool has_ref = false;
        if (clip_indexed) {
            uint32_t ref_ix = 0u;
            memcpy(&ref_ix, &tr->clip, sizeof(ref_ix));
            if (!(banded && ref_ix == UI_NO_CLIP)) {
                if (!clips || ref_ix >= frame_clips || ref_ix >= clip_cap) continue;
                ref_clip = clips[ref_ix];
                has_ref = true;
            }
        } else {
            memcpy(&ref_clip.rect, &tr->clip, sizeof(ref_clip.rect));
            has_ref = true;
        }
        if (has_ref) {
            if (!isfinite(ref_clip.rect[0]) || !isfinite(ref_clip.rect[1]) ||
                !isfinite(ref_clip.rect[2]) || !isfinite(ref_clip.rect[3])) continue;
            has_ref = ref_clip.rect[0] != 0.0f || ref_clip.rect[1] != 0.0f || ref_clip.rect[2] != 0.0f || ref_clip.rect[3] != 0.0f;
        }
        bool fades = isfinite(tr->fade_y) && tr->fade_y > 0.0f && has_ref && ref_clip.rect[2] > 0.0f && ref_clip.rect[3] > 0.0f;
        // How far the letters reach out is known once they are placed: until then it is the size of the font.
        ClipRect reach;
        float size_pt = (float)tr->size_milli / 64.0f;
        em.zoom = ui_run_scale(tr);
        em.zoom_y = ui_run_scale_y(tr, em.zoom);
        if (!clip_of_run(tr, shift_x, shift_y, has_ref ? &ref_clip : NULL, fades, size_pt * em.zoom_y, size_pt * em.zoom_y, &reach)) continue;
        // Every text run requires a clip slot; fail closed (drop) when the clip table is full.
        if (!clips || !clip_count || *clip_count >= clip_cap) continue;
        SizedFont *f = get_font(t, tr->face, tr->size_milli);
        if (!f) continue;
        uint32_t slot = (*clip_count)++;
        uint32_t clip_ix = slot;
        if (fades) clip_ix |= ((uint32_t)lrintf(fminf(255.0f, tr->fade_y) * 64.0f) & 0x3FFFu) << 16;
        uint32_t pol = (tr->align & UI_RUN_ON_LIGHT) ? 1u : ((tr->align & UI_RUN_ON_DARK) ? 2u : 0u);
        em.clip_ix = clip_ix | (pol << 30);
        float a = (float)tr->rgba[3] / 255.0f;
        em.color = (blood_f16x4){
            (_Float16)(srgb_to_lin(tr->rgba[0]) * a), (_Float16)(srgb_to_lin(tr->rgba[1]) * a),
            (_Float16)(srgb_to_lin(tr->rgba[2]) * a), (_Float16)a,
        };
        const uint8_t *s = text_bytes + tr->byte_off;
        TextRun natural;
        if (em.zoom != 1.0f || em.zoom_y != 1.0f) {
            natural = ui_natural_run_xy(tr, em.zoom, em.zoom_y);
            tr = &natural;
            em.loose = 1.0f;
            em.shift_x /= em.zoom;
            em.shift_y /= em.zoom_y;
        }
        em.top = INFINITY;
        em.bottom = -INFINITY;
        em.snap_min_px = 0.0f;
        em.snap_max_px = 0.0f;
        em.glyph_y0_px = INFINITY;
        em.glyph_y1_px = -INFINITY;
        uint32_t first = em.n;
        if ((tr->align & UI_RUN_TRIM_CAP) == 0u && tr->rect[3] > size_pt * 2.2f) emit_wrapped(t, &em, f, s, tr->byte_len, tr);
        else emit_line(t, &em, f, s, tr->byte_len, tr);
        // From the pixels of the natural run to the points of the one that is drawn.
        float pt = em.zoom_y / t->scale;
        float above = fmaxf(0.0f, runs[i].rect[1] - em.top * pt), below = fmaxf(0.0f, em.bottom * pt - runs[i].rect[1] - runs[i].rect[3]);
        // A baseline goes to a whole pixel, and a letter at the edge of the box with it.
        float edge = (runs[i].rect[1] + shift_y) * t->scale;
        above = fmaxf(above, fminf(-em.snap_min_px, edge - em.glyph_y0_px) / t->scale);
        below = fmaxf(below, fminf(em.snap_max_px, em.glyph_y1_px - edge - runs[i].rect[3] * t->scale) / t->scale);
        if (!clip_of_run(&runs[i], shift_x, shift_y, has_ref ? &ref_clip : NULL, fades, above, below, &clips[slot])) {
            em.n = first;
            (*clip_count)--;
        }
    }
    return em.n - start;
}

bool ui_text_take_dirty(UiText *t, uint32_t *y0, uint32_t *y1) {
    return t && take_dirty(&t->letters, y0, y1);
}

const uint8_t *ui_text_atlas(const UiText *t) {
    return t ? t->letters.texels : NULL;
}

bool ui_text_take_drawn(UiText *t, uint32_t *y0, uint32_t *y1) {
    return t && t->drawings.texels && take_dirty(&t->drawings, y0, y1);
}

const uint8_t *ui_text_drawings(const UiText *t) {
    return t ? t->drawings.texels : NULL;
}

// Matches ui.engine.size_pt_to_milli in pkg/ui/gpu/abi.blood for finite sizes; invalid/non-finite sizes return 0.
static uint16_t ft_size_milli(float size_pt) {
    if (!(size_pt > 0.0f) || !isfinite(size_pt)) return 0u;
    if (size_pt >= 1023.984375f) return 65535u;
    long long sm = llround((double)size_pt * 64.0);
    if (sm < 1) sm = 1;
    return (uint16_t)sm;
}

bool ui_text_font_metrics(UiText *t, float size_pt, uint32_t face, float out[4]) {
    if (!t || !out) return false;
    uint16_t sm = ft_size_milli(size_pt);
    if (sm == 0u) return false;
    // Clamp out-of-range face slots to 0 so none selects a fallback face.
    uint32_t slot = face < UI_FACE_SLOTS ? face : 0u;
    SizedFont *f = get_font(t, slot, sm);
    if (!f) return false;
    float sc = (isfinite(t->scale) && t->scale > 0.0f) ? t->scale : 1.0f;
    float asc = f->ascent_px / sc;
    float desc = fmaxf(f->descent_px / sc, 0.0f);
    float line = fmaxf(f->line_px / sc, asc + desc);
    float lead = fmaxf(line - asc - desc, 0.0f);
    float cap = fmaxf(f->cap_px / sc, 0.0f);
    if (!isfinite(asc) || !(asc > 0.0f) || !isfinite(desc) || !isfinite(lead) || !isfinite(cap)) {
        return false;
    }
    out[0] = asc;
    out[1] = desc;
    out[2] = lead;
    out[3] = cap;
    return true;
}

#else
#include <errno.h>

UiText *ui_text_create(float scale) {
    (void)scale;
    errno = ENOSYS;
    return NULL;
}

void ui_text_destroy(UiText *t) {
    (void)t;
}

void ui_text_set_scale(UiText *t, float scale) {
    (void)t; (void)scale;
}

uint64_t ui_text_epoch(void) { return 0uLL; }

bool ui_text_begin_frame(UiText *t) {
    (void)t;
    return false;
}

bool ui_text_register_face(UiText *t, uint32_t face, const uint8_t *spec, uint64_t spec_len, uint32_t weight) {
    (void)t; (void)face; (void)spec; (void)spec_len; (void)weight;
    errno = ENOSYS;
    return false;
}

uint32_t ui_text_shape(
    UiText *t,
    const TextRun *runs, uint32_t run_count,
    const uint8_t *text_bytes, uint64_t text_len,
    bool overlay,
    GlyphInst *out, uint32_t start, uint32_t cap,
    ClipRect *clips, uint32_t *clip_count, uint32_t clip_cap, uint32_t frame_clips
) {
    return ui_text_shape_band(t, runs, run_count, text_bytes, text_len, overlay,
        out, start, cap, clips, clip_count, clip_cap, frame_clips, -1);
}

uint32_t ui_text_shape_band(
    UiText *t,
    const TextRun *runs, uint32_t run_count,
    const uint8_t *text_bytes, uint64_t text_len,
    bool overlay,
    GlyphInst *out, uint32_t start, uint32_t cap,
    ClipRect *clips, uint32_t *clip_count, uint32_t clip_cap, uint32_t frame_clips,
    int32_t want_band
) {
    (void)t; (void)runs; (void)run_count; (void)text_bytes; (void)text_len;
    (void)overlay; (void)out; (void)start; (void)cap;
    (void)clips; (void)clip_count; (void)clip_cap; (void)frame_clips; (void)want_band;
    errno = ENOSYS;
    return 0;
}

bool ui_text_take_dirty(UiText *t, uint32_t *y0, uint32_t *y1) {
    (void)t; (void)y0; (void)y1;
    errno = ENOSYS;
    return false;
}

const uint8_t *ui_text_atlas(const UiText *t) {
    (void)t;
    errno = ENOSYS;
    return NULL;
}

bool ui_text_take_drawn(UiText *t, uint32_t *y0, uint32_t *y1) { (void)t; (void)y0; (void)y1; return false; }
const uint8_t *ui_text_drawings(const UiText *t) { (void)t; return NULL; }

void ui_text_space_face(UiText *t, uint32_t face, UiSpacing spacing) { (void)t; (void)face; (void)spacing; }
bool ui_text_font_metrics(UiText *t, float size_pt, uint32_t face, float out[4]) {
    (void)t; (void)size_pt; (void)face; (void)out;
    errno = ENOSYS;
    return false;
}
#endif
