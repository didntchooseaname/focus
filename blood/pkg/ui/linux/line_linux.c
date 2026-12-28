// A line of text in several directions, scripts and faces, for ui on Linux: the order comes from the
// UAX #9 resolver of ui.tokens, the shapes from HarfBuzz, one call for each stretch of one direction,
// one script and one face. A line of letters its own face has, all read from left to right and no
// drawing among them, is one call and nothing more.
#define _POSIX_C_SOURCE 200809L
#include "line_linux.h"
#include "../ui_ime.h"
#if UI_LINUX_HAS_TEXT
#include <math.h>
#include <stdlib.h>
#include <string.h>
#include FT_TRUETYPE_TABLES_H
#include <hb-ft.h>
#include <hb-ot.h>

// host/line_order.blood. A program that opens no window has neither: there is no text to lay out.
typedef struct { uint32_t start, len, level; } LineRun;
__attribute__((weak)) extern uint64_t blood_ui_line_runs(const uint8_t *text, size_t len, uint32_t dir, uint8_t *levels, size_t levels_cap, LineRun *out, size_t cap, uint32_t *base, size_t base_cap);
__attribute__((weak)) extern uint32_t blood_ui_line_cuts_between(uint32_t before, uint32_t after);

#define RUNS_KEPT  32u
#define PARTS_KEPT 32u
#define LEVELS_KEPT 512u

typedef struct {
    const UiLineFaces *faces;
    const UiLineFont  *own;
    uint32_t           px_q4;
    const uint8_t     *s;
    uint32_t           len;
    UiGlyph           *out;
    uint32_t           cap;
    uint32_t           n;
    double             width;
    bool               plain;
} Shaping;

// Letters of one face and one script. 'face' is a number, UI_FALLBACK_NONE for the face of the run
// or UI_FALLBACK_WAITS.
typedef struct {
    uint32_t    start, len;
    int32_t     face;
    hb_script_t script;
} Part;

static uint32_t scalar(const uint8_t *s, uint32_t len, uint32_t at, uint32_t *step) {
    uint32_t cp = ui_utf8_scalar_at(s, len, at);
    bool bad = cp == 0xFFFDu && !(at + 2u < len && s[at] == 0xEFu);
    *step = bad || cp < 0x80u ? 1u : (cp < 0x800u ? 2u : (cp < 0x10000u ? 3u : 4u));
    return cp;
}

// Whether 's' holds a letter, a number or a mark that is not read from left to right.
static bool has_rtl(const uint8_t *s, uint32_t len) {
    for (uint32_t i = 0; i < len; i++) {
        if (s[i] < 0xD6u) continue;
        uint32_t cp = ui_utf8_scalar_at(s, len, i);
        if ((cp >= 0x0590u && cp <= 0x08FFu) || cp == 0x200Fu || (cp >= 0xFB1Du && cp <= 0xFDFFu) ||
            (cp >= 0xFE70u && cp <= 0xFEFEu) || (cp >= 0x10800u && cp <= 0x10FFFu) || (cp >= 0x1E800u && cp <= 0x1EFFFu)) {
            return true;
        }
    }
    return false;
}

// Characters no face has to have: controls, joiners, direction marks, variation selectors, tags.
static bool is_hidden(uint32_t cp) {
    return cp < 0x20u || (cp >= 0x7Fu && cp <= 0x9Fu) || cp == 0xADu || cp == 0x034Fu || cp == 0x061Cu ||
           (cp >= 0x180Bu && cp <= 0x180Fu) || (cp >= 0x200Bu && cp <= 0x200Fu) || (cp >= 0x2028u && cp <= 0x202Eu) ||
           (cp >= 0x2060u && cp <= 0x206Fu) || (cp >= 0xFE00u && cp <= 0xFE0Fu) || cp == 0xFEFFu ||
           (cp >= 0xE0000u && cp <= 0xE0FFFu);
}

static bool goes_with_last(uint32_t cp) {
    if (cp == 0x200Cu || cp == 0x200Du || (cp >= 0xFE00u && cp <= 0xFE0Fu) || (cp >= 0x1F3FBu && cp <= 0x1F3FFu) ||
        (cp >= 0xE0000u && cp <= 0xE0FFFu)) return true;
    hb_unicode_general_category_t gc = hb_unicode_general_category(hb_unicode_funcs_get_default(), cp);
    return gc == HB_UNICODE_GENERAL_CATEGORY_NON_SPACING_MARK || gc == HB_UNICODE_GENERAL_CATEGORY_ENCLOSING_MARK ||
           gc == HB_UNICODE_GENERAL_CATEGORY_SPACING_MARK;
}

// The characters that are drawings when nothing says otherwise: Emoji_Presentation of emoji-data.txt, Unicode 18.
static const uint32_t DRAWINGS[][2] = {
    { 0x231A, 0x231B }, { 0x23E9, 0x23EC }, { 0x23F0, 0x23F0 }, { 0x23F3, 0x23F3 }, { 0x25FD, 0x25FE },
    { 0x2614, 0x2615 }, { 0x2648, 0x2653 }, { 0x267F, 0x267F }, { 0x2693, 0x2693 }, { 0x26A1, 0x26A1 },
    { 0x26AA, 0x26AB }, { 0x26BD, 0x26BE }, { 0x26C4, 0x26C5 }, { 0x26CE, 0x26CE }, { 0x26D4, 0x26D4 },
    { 0x26EA, 0x26EA }, { 0x26F2, 0x26F3 }, { 0x26F5, 0x26F5 }, { 0x26FA, 0x26FA }, { 0x26FD, 0x26FD },
    { 0x2705, 0x2705 }, { 0x270A, 0x270B }, { 0x2728, 0x2728 }, { 0x274C, 0x274C }, { 0x274E, 0x274E },
    { 0x2753, 0x2755 }, { 0x2757, 0x2757 }, { 0x2795, 0x2797 }, { 0x27B0, 0x27B0 }, { 0x27BF, 0x27BF },
    { 0x2B1B, 0x2B1C }, { 0x2B50, 0x2B50 }, { 0x2B55, 0x2B55 }, { 0x1F004, 0x1F004 }, { 0x1F0CF, 0x1F0CF },
    { 0x1F18E, 0x1F18E }, { 0x1F191, 0x1F19A }, { 0x1F1E6, 0x1F1FF }, { 0x1F201, 0x1F201 }, { 0x1F21A, 0x1F21A },
    { 0x1F22F, 0x1F22F }, { 0x1F232, 0x1F236 }, { 0x1F238, 0x1F23A }, { 0x1F250, 0x1F251 }, { 0x1F300, 0x1F320 },
    { 0x1F32D, 0x1F335 }, { 0x1F337, 0x1F37C }, { 0x1F37E, 0x1F393 }, { 0x1F3A0, 0x1F3CA }, { 0x1F3CF, 0x1F3D3 },
    { 0x1F3E0, 0x1F3F0 }, { 0x1F3F4, 0x1F3F4 }, { 0x1F3F8, 0x1F43E }, { 0x1F440, 0x1F440 }, { 0x1F442, 0x1F4FC },
    { 0x1F4FF, 0x1F53D }, { 0x1F54B, 0x1F54E }, { 0x1F550, 0x1F567 }, { 0x1F57A, 0x1F57A }, { 0x1F595, 0x1F596 },
    { 0x1F5A4, 0x1F5A4 }, { 0x1F5FB, 0x1F64F }, { 0x1F680, 0x1F6C5 }, { 0x1F6CC, 0x1F6CC }, { 0x1F6D0, 0x1F6D2 },
    { 0x1F6D5, 0x1F6D9 }, { 0x1F6DC, 0x1F6DF }, { 0x1F6EB, 0x1F6EC }, { 0x1F6F4, 0x1F6FC }, { 0x1F7E0, 0x1F7EB },
    { 0x1F7F0, 0x1F7F0 }, { 0x1F90C, 0x1F93A }, { 0x1F93C, 0x1F945 }, { 0x1F947, 0x1F9FF }, { 0x1FA70, 0x1FA7C },
    { 0x1FA80, 0x1FAC6 }, { 0x1FAC8, 0x1FAC8 }, { 0x1FACC, 0x1FADD }, { 0x1FADF, 0x1FAEB }, { 0x1FAEF, 0x1FAFA },
};

static bool is_drawing(uint32_t cp) {
    uint32_t lo = 0u, hi = (uint32_t)(sizeof DRAWINGS / sizeof DRAWINGS[0]);
    if (cp < DRAWINGS[0][0]) return false;
    while (lo < hi) {
        uint32_t mid = (lo + hi) / 2u;
        if (cp > DRAWINGS[mid][1]) lo = mid + 1u;
        else if (cp < DRAWINGS[mid][0]) hi = mid;
        else return true;
    }
    return false;
}

// Whether 's' may hold a drawing: the face of the line can have a letter for it, which is not what is asked.
static bool has_drawing(const uint8_t *s, uint32_t len) {
    for (uint32_t i = 0; i < len; i++) {
        if (s[i] < 0xE2u) continue;
        uint32_t cp = ui_utf8_scalar_at(s, len, i);
        if (cp == 0xFE0Fu || is_drawing(cp)) return true;
    }
    return false;
}

static bool owns(const Shaping *sh, uint32_t cp) {
    return FT_Get_Char_Index(sh->own->ft, cp) != 0u;
}

// The face of the letter at 'at' with its marks and what a joiner ties to it, up to '*end': one
// face, because no mark is put on a letter of another. An emoji is of the face of drawings, but when a
// variation selector asks for its text form.
static int32_t letter_face(const Shaping *sh, uint32_t at, uint32_t to, uint32_t *end) {
    uint32_t step;
    uint32_t base = scalar(sh->s, sh->len, at, &step);
    bool own = is_hidden(base) || owns(sh, base);
    bool lacks = !own;
    uint32_t want = base;
    bool tied = false, drawn = is_drawing(base);
    for (at += step; at < to; at += step) {
        uint32_t cp = scalar(sh->s, sh->len, at, &step);
        if (!tied && !goes_with_last(cp)) break;
        if (cp == 0xFE0Eu) drawn = false;
        else if (cp == 0xFE0Fu || (cp >= 0x1F3FBu && cp <= 0x1F3FFu) || (tied && is_drawing(cp))) drawn = true;
        tied = cp == 0x200Du;
        if (!lacks && !is_hidden(cp) && !owns(sh, cp)) { lacks = true; want = cp; }
    }
    *end = at < to ? at : to;
    if (drawn) {
        int32_t drawings = ui_fallback_drawn(base);
        if (drawings >= 0) return drawings;
    }
    if (!lacks) return UI_FALLBACK_NONE;
    int32_t face = ui_fallback_for(want, base, sh->own->weight);
    if (own && (face < 0 || !ui_fallback_has((uint32_t)face, base))) return UI_FALLBACK_NONE;
    return face;
}

static bool is_script(hb_script_t script) {
    return script != HB_SCRIPT_COMMON && script != HB_SCRIPT_INHERITED && script != HB_SCRIPT_UNKNOWN && script != HB_SCRIPT_INVALID;
}

static hb_script_t script_at(const Shaping *sh, uint32_t at) {
    uint32_t step;
    hb_script_t script = hb_unicode_script(hb_unicode_funcs_get_default(), scalar(sh->s, sh->len, at, &step));
    return is_script(script) ? script : HB_SCRIPT_INVALID;
}

static Part next_part(const Shaping *sh, uint32_t from, uint32_t to) {
    uint32_t end;
    Part p = { .start = from, .script = script_at(sh, from) };
    p.face = letter_face(sh, from, to, &end);
    while (end < to) {
        uint32_t next;
        hb_script_t script = script_at(sh, end);
        if (script != HB_SCRIPT_INVALID && p.script != HB_SCRIPT_INVALID && script != p.script) break;
        if (letter_face(sh, end, to, &next) != p.face) break;
        if (p.script == HB_SCRIPT_INVALID) p.script = script;
        end = next;
    }
    p.len = end - from;
    return p;
}

static bool cuts_before(const uint8_t *s, uint32_t len, uint32_t at) {
    if (!blood_ui_line_cuts_between || at == 0u || at >= len || (s[at] < 0x80u && s[at - 1u] < 0x80u)) return false;
    uint32_t before = at - 1u;
    while (before > 0u && (s[before] & 0xC0u) == 0x80u) before--;
    return blood_ui_line_cuts_between(ui_utf8_scalar_at(s, len, before), ui_utf8_scalar_at(s, len, at)) != 0u;
}

// Fixed-width fonts such as Nimbus Mono PS fold "fi" into a single-cell glyph under liga/clig.
// Disable both for fixed-width faces while keeping rlig, calt, and proportional faces intact.
static void shape_buffer(const UiLineFont *font, hb_buffer_t *buf) {
    static const hb_feature_t APART[2] = {
        { HB_TAG('l', 'i', 'g', 'a'), 0u, HB_FEATURE_GLOBAL_START, HB_FEATURE_GLOBAL_END },
        { HB_TAG('c', 'l', 'i', 'g'), 0u, HB_FEATURE_GLOBAL_START, HB_FEATURE_GLOBAL_END },
    };
    bool fixed = FT_IS_FIXED_WIDTH(font->ft);
    hb_shape(font->hb, buf, fixed ? APART : NULL, fixed ? 2u : 0u);
}

// A tab is as wide as a space, and the end of a line takes no room: no face has a letter for either.
static float blank_width(const Shaping *sh, uint8_t c) {
    hb_codepoint_t space = 0u;
    if (c != '\t' || !hb_font_get_nominal_glyph(sh->own->hb, ' ', &space)) return 0.0f;
    return (float)hb_font_get_glyph_h_advance(sh->own->hb, space) / 64.0f;
}

static void put(Shaping *sh, UiGlyph g) {
    if (sh->n < sh->cap) sh->out[sh->n] = g;
    if (g.font != 0u || g.gid == UI_GLYPH_BLANK) sh->plain = false;
    sh->n++;
    sh->width += (double)g.adv;
}

// Adds what HarfBuzz made of the buffer. Answers whether the face has every letter.
static bool put_shaped(Shaping *sh, uint8_t font, uint8_t level) {
    unsigned int count = 0;
    const hb_glyph_info_t *info = hb_buffer_get_glyph_infos(sh->faces->buf, &count);
    const hb_glyph_position_t *pos = hb_buffer_get_glyph_positions(sh->faces->buf, &count);
    bool whole = true;
    uint32_t last = UINT32_MAX;
    // Letters that are read from the right are joined, and those of a fallback are not of this face.
    float spacing = font == 0u && (level & 1u) == 0u ? sh->own->spacing : 0.0f;
    for (unsigned int i = 0; i < count; i++) {
        uint32_t at = info[i].cluster;
        UiGlyph g = {
            .gid = info[i].codepoint, .cluster = at,
            .adv = (float)pos[i].x_advance / 64.0f,
            .dx = (float)pos[i].x_offset / 64.0f, .dy = (float)pos[i].y_offset / 64.0f,
            .font = font, .level = level,
        };
        uint8_t c = sh->s[at];
        if (c == '\t' || c == '\r' || c == '\n') {
            // The marks on it are of its cluster: they have no letter to be on.
            g = (UiGlyph){ .gid = UI_GLYPH_BLANK, .cluster = at, .adv = at != last ? blank_width(sh, c) : 0.0f, .font = font, .level = level };
        } else if (g.gid == 0u) {
            if (c < 0x20u) g.gid = UI_GLYPH_BLANK;
            else whole = false;
        }
        if (sh->s[at] == ' ') g.flags = UI_GLYPH_SPACE;
        else if (at != last && cuts_before(sh->s, sh->len, at)) g.flags = UI_GLYPH_CUT;
        last = at;
        if (spacing != 0.0f && (i + 1u == count || info[i + 1u].cluster != at)) g.adv += spacing;
        put(sh, g);
    }
    return whole;
}

// Room for letters whose face is not here yet: as much as they are likely to take, so that little
// moves when it comes.
static void put_blanks(Shaping *sh, Part p, uint8_t level) {
    float em = (float)sh->px_q4 * 0.25f;
    uint32_t first = sh->n, end = p.start + p.len, next;
    for (uint32_t at = p.start; at < end; at = next) {
        uint32_t step;
        uint32_t cp = scalar(sh->s, sh->len, at, &step);
        (void)letter_face(sh, at, end, &next);
        put(sh, (UiGlyph){
            .gid = UI_GLYPH_BLANK, .cluster = at, .adv = cp >= 0x2E80u ? em : em * 0.5f, .level = level,
            .flags = cuts_before(sh->s, sh->len, at) ? UI_GLYPH_CUT : 0u,
        });
    }
    if ((level & 1u) == 0u || sh->n > sh->cap) return;
    for (uint32_t a = first, b = sh->n; a + 1u < b; a++) {
        UiGlyph g = sh->out[a];
        sh->out[a] = sh->out[--b];
        sh->out[b] = g;
    }
}

static void put_part(Shaping *sh, Part p, uint8_t level) {
    if (p.face == UI_FALLBACK_WAITS) {
        put_blanks(sh, p, level);
        return;
    }
    UiLineFont other;
    const UiLineFont *of = sh->own;
    uint8_t font = 0u;
    if (p.face >= 0 && sh->faces->open(sh->faces->owner, (uint32_t)p.face, sh->px_q4, &other)) {
        of = &other;
        font = (uint8_t)(p.face + 1);
    }
    hb_buffer_t *buf = sh->faces->buf;
    hb_buffer_clear_contents(buf);
    // The whole line goes with the part: a letter joins the one beside it whatever its face.
    hb_buffer_add_utf8(buf, (const char *)sh->s, (int)sh->len, p.start, (int)p.len);
    hb_buffer_set_direction(buf, (level & 1u) != 0u ? HB_DIRECTION_RTL : HB_DIRECTION_LTR);
    if (p.script != HB_SCRIPT_INVALID) hb_buffer_set_script(buf, p.script);
    hb_buffer_guess_segment_properties(buf);
    shape_buffer(of, buf);
    (void)put_shaped(sh, font, level);
}

static void put_run(Shaping *sh, LineRun run) {
    Part few[PARTS_KEPT];
    Part *parts = few;
    uint32_t n = 0, cap = PARTS_KEPT, end = run.start + run.len;
    for (uint32_t at = run.start; at < end; at += parts[n - 1u].len) {
        if (n == cap) {
            Part *more = realloc(parts == few ? NULL : parts, (size_t)cap * 2u * sizeof(Part));
            if (!more) break;
            if (parts == few) memcpy(more, few, sizeof few);
            parts = more;
            cap *= 2u;
        }
        parts[n++] = next_part(sh, at, end);
    }
    for (uint32_t k = 0; k < n; k++) put_part(sh, parts[(run.level & 1u) != 0u ? n - 1u - k : k], (uint8_t)run.level);
    if (parts != few) free(parts);
}

UiLine ui_line_shape(const UiLineFaces *faces, const UiLineFont *own, uint32_t px_q4,
                     const uint8_t *s, uint32_t len, UiLineDir dir, UiGlyph *out, uint32_t cap) {
    UiLine line = { .rtl = dir == UI_LINE_RTL };
    if (!s || len == 0u) return line;
    // HarfBuzz's UTF-8 entry points take int lengths; a run longer than int can hold is cut there.
    if (len > 0x7FFFFFFFu) len = 0x7FFFFFFFu;
    Shaping sh = { .faces = faces, .own = own, .px_q4 = px_q4, .s = s, .len = len, .out = out, .cap = cap, .plain = true };
    line.bidi = blood_ui_line_runs && (dir == UI_LINE_RTL || has_rtl(s, len));
    if (!line.bidi && has_drawing(s, len)) {
        put_run(&sh, (LineRun){ .len = len });
    } else if (!line.bidi) {
        hb_buffer_clear_contents(faces->buf);
        hb_buffer_add_utf8(faces->buf, (const char *)s, (int)len, 0, (int)len);
        hb_buffer_guess_segment_properties(faces->buf);
        shape_buffer(own, faces->buf);
        if (!put_shaped(&sh, 0u, 0u)) {
            sh.n = 0u;
            sh.width = 0.0;
            sh.plain = true;
            put_run(&sh, (LineRun){ .len = len });
        }
    } else {
        LineRun few[RUNS_KEPT];
        LineRun *runs = few;
        uint8_t few_levels[LEVELS_KEPT];
        uint8_t *levels = len <= LEVELS_KEPT ? few_levels : malloc(len);
        uint32_t base = 0u;
        uint64_t n = levels ? blood_ui_line_runs(s, len, (uint32_t)dir, levels, len, few, RUNS_KEPT, &base, 1u) : UINT64_MAX;
        if (n > RUNS_KEPT) {
            runs = levels ? malloc((size_t)n * sizeof(LineRun)) : NULL;
            if (runs) (void)blood_ui_line_runs(s, len, (uint32_t)dir, levels, len, runs, (size_t)n, &base, 1u);
            else { runs = few; n = 1u; few[0] = (LineRun){ .len = len, .level = base }; }
        }
        line.rtl = base != 0u;
        for (uint64_t i = 0; i < n; i++) put_run(&sh, runs[i]);
        if (runs != few) free(runs);
        if (levels != few_levels) free(levels);
    }
    line.count = sh.n;
    line.plain = sh.plain;
    line.width = (float)sh.width;
    return line;
}

// What the letters of one cluster take: 'lead' is the side they are read from.
typedef struct {
    uint32_t start;
    uint8_t  level;
    float    lead, trail;
} Cell;

static int by_start(const void *a, const void *b) {
    uint32_t x = ((const Cell *)a)->start, y = ((const Cell *)b)->start;
    return x < y ? -1 : (x > y ? 1 : 0);
}

bool ui_line_offsets(const UiGlyph *g, const UiLine *line, uint32_t len,
                     const uint64_t *stops, uint64_t count, float *out) {
    Cell *cells = malloc(((size_t)line->count + 1u) * sizeof(Cell));
    if (!cells) return false;
    uint32_t n = 0;
    float pen = 0.0f;
    for (uint32_t i = 0; i < line->count; i++) {
        float from = pen;
        pen += g[i].adv;
        bool rtl = (g[i].level & 1u) != 0u;
        if (n > 0u && cells[n - 1u].start == g[i].cluster) {
            if (rtl) cells[n - 1u].lead = pen;
            else cells[n - 1u].trail = pen;
            continue;
        }
        cells[n++] = (Cell){ .start = g[i].cluster, .level = g[i].level, .lead = rtl ? pen : from, .trail = rtl ? from : pen };
    }
    qsort(cells, n, sizeof(Cell), by_start);
    uint32_t c = 0;
    for (uint64_t k = 0; k < count;) {
        uint64_t at = stops[k];
        while (c + 1u < n && cells[c + 1u].start <= at) c++;
        if (at == 0u || at >= len || n == 0u) {
            out[k++] = (at == 0u) == line->rtl ? pen : 0.0f;
            continue;
        }
        if (at == cells[c].start) {
            // Between two directions the caret is where the line's own direction would put it.
            out[k++] = c > 0u && cells[c - 1u].level < cells[c].level ? cells[c - 1u].trail : cells[c].lead;
            continue;
        }
        // The letters of a ligature share its width.
        uint64_t end = c + 1u < n ? cells[c + 1u].start : len, last = k;
        while (last < count && stops[last] < end) last++;
        float part = (cells[c].trail - cells[c].lead) / (float)(last - k + 1u);
        for (uint64_t i = 1; k < last; i++) out[k++] = cells[c].lead + part * (float)i;
    }
    free(cells);
    return true;
}

hb_font_t *ui_line_size(FT_Face face, uint32_t px_q4, float *shrink) {
    *shrink = 0.0f;
    if (FT_Set_Char_Size(face, 0, (FT_F26Dot6)(px_q4 * 16u), 72, 72) == 0) return hb_ft_font_create_referenced(face);
    if (face->num_fixed_sizes <= 0 || !face->available_sizes) return NULL;
    FT_Int best = 0;
    for (FT_Int i = 1; i < face->num_fixed_sizes; i++) {
        FT_Pos had = face->available_sizes[best].y_ppem, has = face->available_sizes[i].y_ppem, want = (FT_Pos)px_q4 * 16;
        if (had < want ? has > had : (has >= want && has < had)) best = i;
    }
    if (face->available_sizes[best].y_ppem <= 0 || FT_Select_Size(face, best) != 0) return NULL;
    hb_face_t *file = hb_ft_face_create_referenced(face);
    hb_font_t *font = hb_font_create(file);
    hb_face_destroy(file);
    hb_ot_font_set_funcs(font);
    hb_font_set_scale(font, (int)(px_q4 * 16u), (int)(px_q4 * 16u));
    *shrink = (float)px_q4 * 16.0f / (float)face->available_sizes[best].y_ppem;
    return font;
}

uint32_t ui_line_weight(FT_Face face) {
    const TT_OS2 *os2 = (const TT_OS2 *)FT_Get_Sfnt_Table(face, FT_SFNT_OS2);
    if (os2 && os2->version != 0xFFFFu && os2->usWeightClass >= 100u && os2->usWeightClass <= 900u) return os2->usWeightClass;
    return (face->style_flags & FT_STYLE_FLAG_BOLD) != 0 ? 700u : 400u;
}
#endif
