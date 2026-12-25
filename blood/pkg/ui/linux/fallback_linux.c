// What ui asks of Fontconfig on Linux. First the faces for the letters a run's own face lacks: the ones
// the app put in the slots from UI_FACE_FALLBACK on, then the fonts of the system. Fontconfig takes
// milliseconds to answer, so a thread asks it, and a letter is drawn blank until then. All the letters
// of a frame are looked for before the windows draw again: the text settles once. Then, at the end of
// the file, the faces of the system and those the app names.
#define _POSIX_C_SOURCE 200809L
#include "line_linux.h"
#if UI_LINUX_HAS_TEXT
#include <pthread.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <fontconfig/fontconfig.h>
#include <fontconfig/fcfreetype.h>
#include FT_MULTIPLE_MASTERS_H

#define SCALARS     0x110000u
#define WEIGHTS     4u
#define ASKED_CAP   256u

typedef struct {
    UiFallbackFace file;
    FcCharSet     *letters;   // NULL once the app took the face away
    uint32_t       weight;
    uint32_t       slot;      // where the app put it, 0 for a font of the system
    uint32_t       answers;   // for which weights Fontconfig gave it, a bit each
    bool           drawn;     // its letters are drawings in colour
} Fallback;

typedef struct { uint32_t cp, weight; } Asked;

static struct {
    pthread_mutex_t mu;
    Fallback        faces[UI_FALLBACK_CAP];
    uint32_t        n;
    // A bit for each letter and weight: Fontconfig was asked for it, and it has none.
    uint8_t        *known[WEIGHTS], *lacking[WEIGHTS];
    Asked           asked[ASKED_CAP];
    uint32_t        asked_n;
    bool            looking;
} g_faces = { .mu = PTHREAD_MUTEX_INITIALIZER };

_Atomic uint64_t ui_fallback_epoch;

static void next_epoch(void) {
    (void)atomic_fetch_add_explicit(&ui_fallback_epoch, 1u, memory_order_release);
}

static uint32_t weight_step(uint32_t weight) {
    return weight < 450u ? 0u : (weight < 550u ? 1u : (weight < 650u ? 2u : 3u));
}

static uint32_t apart(uint32_t a, uint32_t b) {
    return a > b ? a - b : b - a;
}

static bool has_bit(const uint8_t *set, uint32_t cp) {
    return set && (set[cp >> 3] & (1u << (cp & 7u))) != 0u;
}

static bool set_bit(uint8_t **set, uint32_t cp) {
    if (!*set) *set = calloc(SCALARS / 8u, 1);
    if (!*set) return false;
    (*set)[cp >> 3] |= (uint8_t)(1u << (cp & 7u));
    return true;
}

// The nearest in weight of the faces with 'cp', those of the app before those of the system. Among
// the system's, only what Fontconfig gave for this weight, unless 'any'. A drawing is the last resort.
static int32_t best_face(uint32_t cp, uint32_t with, uint32_t weight, bool any) {
    int32_t best = UI_FALLBACK_NONE;
    uint32_t best_cost = UINT32_MAX;
    for (uint32_t i = 0; i < g_faces.n; i++) {
        const Fallback *f = &g_faces.faces[i];
        if (!f->letters || !FcCharSetHasChar(f->letters, cp)) continue;
        if (f->drawn && !any) continue;
        if (f->slot == 0u && !any && (f->answers & (1u << weight_step(weight))) == 0u) continue;
        uint32_t cost = apart(f->weight, weight) + (f->slot == 0u ? 10000u : 0u) + (f->drawn ? 20000u : 0u) + (FcCharSetHasChar(f->letters, with) ? 0u : 1000u);
        if (cost < best_cost) {
            best = (int32_t)i;
            best_cost = cost;
        }
    }
    return best;
}

// The language whose shapes a Chinese, Japanese or Korean letter takes, and the families that hold
// them: the three share their code points, and a face of one of them covers the two others.
static const char *east_asian(uint32_t cp, const char *const **families) {
    static const char *const simplified[]  = { "Noto Sans CJK SC", "Source Han Sans SC", "Noto Sans SC", "WenQuanYi Micro Hei", NULL };
    static const char *const traditional[] = { "Noto Sans CJK TC", "Source Han Sans TC", "Noto Sans TC", NULL };
    static const char *const japanese[]    = { "Noto Sans CJK JP", "Source Han Sans", "Noto Sans JP", "IPAPGothic", NULL };
    static const char *const korean[]      = { "Noto Sans CJK KR", "Source Han Sans K", "Noto Sans KR", "NanumGothic", NULL };
    bool han = (cp >= 0x2E80u && cp <= 0x303Fu) || (cp >= 0x3400u && cp <= 0x9FFFu) || (cp >= 0xF900u && cp <= 0xFAFFu) ||
               (cp >= 0xFE30u && cp <= 0xFE4Fu) || (cp >= 0xFF00u && cp <= 0xFFEFu) || (cp >= 0x20000u && cp <= 0x3FFFFu);
    bool kana = cp >= 0x3040u && cp <= 0x30FFu;
    bool hangul = (cp >= 0x1100u && cp <= 0x11FFu) || (cp >= 0x3130u && cp <= 0x318Fu) || (cp >= 0xAC00u && cp <= 0xD7AFu);
    if (kana) { *families = japanese; return "ja"; }
    if (hangul) { *families = korean; return "ko"; }
    if (!han) return NULL;
    const char *user = getenv("LC_ALL");
    if (!user || !*user) user = getenv("LC_CTYPE");
    if (!user || !*user) user = getenv("LANG");
    if (user && strncmp(user, "ja", 2) == 0) { *families = japanese; return "ja"; }
    if (user && strncmp(user, "ko", 2) == 0) { *families = korean; return "ko"; }
    if (user && (strncmp(user, "zh_TW", 5) == 0 || strncmp(user, "zh_HK", 5) == 0)) { *families = traditional; return "zh-tw"; }
    *families = simplified;
    return "zh-cn";
}

// The font of the system that Fontconfig gives for 'cp', opened once to see that it holds it.
static bool find_in_system(FT_Library ft, Asked want, Fallback *out) {
    FcPattern *pat = FcPatternCreate();
    FcCharSet *one = FcCharSetCreate();
    if (!pat || !one) {
        if (pat) FcPatternDestroy(pat);
        if (one) FcCharSetDestroy(one);
        return false;
    }
    FcCharSetAddChar(one, want.cp);
    FcPatternAddCharSet(pat, FC_CHARSET, one);
    const char *const *families = NULL;
    const char *lang = east_asian(want.cp, &families);
    for (; families && *families; families++) FcPatternAddString(pat, FC_FAMILY, (const FcChar8 *)*families);
    FcPatternAddString(pat, FC_FAMILY, (const FcChar8 *)"sans-serif");
    if (lang) FcPatternAddString(pat, FC_LANG, (const FcChar8 *)lang);
    FcPatternAddInteger(pat, FC_WEIGHT, FcWeightFromOpenType((int)want.weight));
    FcPatternAddBool(pat, FC_SCALABLE, FcTrue);
    FcPatternAddBool(pat, FC_COLOR, FcFalse);
    FcPatternAddBool(pat, FC_VARIABLE, FcFalse);
    FcConfigSubstitute(NULL, pat, FcMatchPattern);
    FcDefaultSubstitute(pat);
    FcResult res = FcResultNoMatch;
    FcPattern *m = FcFontMatch(NULL, pat, &res);
    bool ok = false;
    FcChar8 *path = NULL;
    FcCharSet *letters = NULL;
    if (m && FcPatternGetString(m, FC_FILE, 0, &path) == FcResultMatch && path &&
        FcPatternGetCharSet(m, FC_CHARSET, 0, &letters) == FcResultMatch && FcCharSetHasChar(letters, want.cp)) {
        int index = 0, weight = FC_WEIGHT_REGULAR;
        FcBool variable = FcFalse;
        (void)FcPatternGetInteger(m, FC_INDEX, 0, &index);
        (void)FcPatternGetInteger(m, FC_WEIGHT, 0, &weight);
        (void)FcPatternGetBool(m, FC_VARIABLE, 0, &variable);
        *out = (Fallback){ .weight = (uint32_t)FcWeightToOpenType(weight), .answers = 1u << weight_step(want.weight) };
        // Fontconfig marks a face that varies in the high half, where FreeType wants an instance.
        out->file.index = variable ? (index & 0xFFFF) : (index & 0x7FFFFFFF);
        out->file.wght = variable ? want.weight : 0u;
        if (variable) out->weight = want.weight;
        int wrote = snprintf(out->file.path, sizeof out->file.path, "%s", (const char *)path);
        FT_Face face = NULL;
        if (wrote > 0 && (size_t)wrote < sizeof out->file.path && ui_fallback_open(ft, &out->file, &face) == 0) {
            ok = FT_IS_SCALABLE(face) && FT_Get_Char_Index(face, want.cp) != 0u;
            FT_Done_Face(face);
        }
        if (ok) out->letters = FcCharSetCopy(letters);
    }
    if (m) FcPatternDestroy(m);
    FcCharSetDestroy(one);
    FcPatternDestroy(pat);
    return ok;
}

static void keep_found(const Fallback *found) {
    for (uint32_t i = 0; i < g_faces.n; i++) {
        Fallback *f = &g_faces.faces[i];
        if (f->letters && f->slot == 0u && f->file.index == found->file.index && f->file.wght == found->file.wght &&
            strcmp(f->file.path, found->file.path) == 0) {
            f->answers |= found->answers;
            FcCharSetDestroy(found->letters);
            return;
        }
    }
    if (g_faces.n < UI_FALLBACK_CAP) g_faces.faces[g_faces.n++] = *found;
    else FcCharSetDestroy(found->letters);
}

static void *look(void *unused) {
    (void)unused;
    FT_Library ft = NULL;
    if (FT_Init_FreeType(&ft) != 0) ft = NULL;
    pthread_mutex_lock(&g_faces.mu);
    while (g_faces.asked_n > 0u) {
        Asked want = g_faces.asked[--g_faces.asked_n];
        if (best_face(want.cp, want.cp, want.weight, false) >= 0) continue;
        pthread_mutex_unlock(&g_faces.mu);
        Fallback found;
        bool ok = ft && find_in_system(ft, want, &found);
        pthread_mutex_lock(&g_faces.mu);
        if (ok) keep_found(&found);
        else (void)set_bit(&g_faces.lacking[weight_step(want.weight)], want.cp);
    }
    g_faces.looking = false;
    next_epoch();
    pthread_mutex_unlock(&g_faces.mu);
    if (ft) FT_Done_FreeType(ft);
    ui_linux_fonts_changed();
    return NULL;
}

static bool start_looking(void) {
    if (g_faces.looking) return true;
    pthread_attr_t attr;
    if (pthread_attr_init(&attr) != 0) return false;
    pthread_t thread;
    sigset_t all, before;
    sigfillset(&all);
    // No signal of the app is to land on this thread.
    pthread_sigmask(SIG_SETMASK, &all, &before);
    g_faces.looking = pthread_attr_setdetachstate(&attr, PTHREAD_CREATE_DETACHED) == 0 && pthread_create(&thread, &attr, look, NULL) == 0;
    pthread_sigmask(SIG_SETMASK, &before, NULL);
    pthread_attr_destroy(&attr);
    return g_faces.looking;
}

int32_t ui_fallback_for(uint32_t cp, uint32_t with, uint32_t weight) {
    if (cp >= SCALARS || with >= SCALARS) return UI_FALLBACK_NONE;
    uint32_t step = weight_step(weight);
    pthread_mutex_lock(&g_faces.mu);
    int32_t face = best_face(cp, with, weight, false);
    if (face < 0 && !has_bit(g_faces.lacking[step], cp)) {
        if (!has_bit(g_faces.known[step], cp) && g_faces.asked_n < ASKED_CAP && set_bit(&g_faces.known[step], cp)) {
            g_faces.asked[g_faces.asked_n++] = (Asked){ .cp = cp, .weight = (step + 4u) * 100u };
            if (!start_looking()) g_faces.asked_n = 0u;
        }
        if (g_faces.looking) face = UI_FALLBACK_WAITS;
    }
    if (face == UI_FALLBACK_NONE) face = best_face(cp, with, weight, true);
    pthread_mutex_unlock(&g_faces.mu);
    return face;
}

int32_t ui_fallback_drawn(uint32_t cp) {
    int32_t face = UI_FALLBACK_NONE;
    pthread_mutex_lock(&g_faces.mu);
    for (uint32_t i = 0; i < g_faces.n && face < 0; i++) {
        const Fallback *f = &g_faces.faces[i];
        if (f->drawn && f->letters && FcCharSetHasChar(f->letters, cp)) face = (int32_t)i;
    }
    pthread_mutex_unlock(&g_faces.mu);
    return face;
}

bool ui_fallback_has(uint32_t number, uint32_t cp) {
    pthread_mutex_lock(&g_faces.mu);
    bool has = number < g_faces.n && g_faces.faces[number].letters && FcCharSetHasChar(g_faces.faces[number].letters, cp);
    pthread_mutex_unlock(&g_faces.mu);
    return has;
}

const UiFallbackFace *ui_fallback_face(uint32_t number) {
    pthread_mutex_lock(&g_faces.mu);
    const UiFallbackFace *face = number < g_faces.n ? &g_faces.faces[number].file : NULL;
    pthread_mutex_unlock(&g_faces.mu);
    return face;
}

FT_Error ui_fallback_open(FT_Library ft, const UiFallbackFace *from, FT_Face *out) {
    FT_Error err = FT_New_Face(ft, from->path, from->index, out);
    if (err != 0 || from->wght == 0u) return err;
    FT_MM_Var *var = NULL;
    if (FT_Get_MM_Var(*out, &var) != 0) return 0;
    FT_Fixed at[16];
    FT_UInt axes = var->num_axis < 16u ? var->num_axis : 16u;
    for (FT_UInt i = 0; i < axes; i++) {
        const FT_Var_Axis *axis = &var->axis[i];
        FT_Fixed want = axis->tag == FT_MAKE_TAG('w', 'g', 'h', 't') ? (FT_Fixed)from->wght * 65536 : axis->def;
        at[i] = want < axis->minimum ? axis->minimum : (want > axis->maximum ? axis->maximum : want);
    }
    (void)FT_Set_Var_Design_Coordinates(*out, axes, at);
    FT_Done_MM_Var(ft, var);
    return 0;
}

bool ui_fallback_register(uint32_t slot, FT_Face face, const char *path) {
    if (slot < UI_FACE_FALLBACK || slot >= UI_FACE_SLOTS) return false;
    FcCharSet *letters = face ? FcFreeTypeCharSet(face, NULL) : NULL;
    bool kept = false;
    pthread_mutex_lock(&g_faces.mu);
    Fallback *old = NULL;
    for (uint32_t i = 0; i < g_faces.n; i++) {
        if (g_faces.faces[i].letters && g_faces.faces[i].slot == slot) old = &g_faces.faces[i];
    }
    if (old && letters && strcmp(old->file.path, path) == 0) {
        kept = true;
        FcCharSetDestroy(letters);
    } else {
        if (old) {
            FcCharSetDestroy(old->letters);
            old->letters = NULL;
            next_epoch();
        }
        size_t size = letters ? strlen(path) + 1u : 0u;
        if (letters && g_faces.n < UI_FALLBACK_CAP && size <= sizeof g_faces.faces[0].file.path) {
            Fallback *f = &g_faces.faces[g_faces.n++];
            *f = (Fallback){ .letters = letters, .weight = ui_line_weight(face), .slot = slot, .drawn = FT_HAS_COLOR(face) && !FT_IS_SCALABLE(face) };
            memcpy(f->file.path, path, size);
            next_epoch();
            kept = true;
        } else if (letters) {
            FcCharSetDestroy(letters);
        }
    }
    pthread_mutex_unlock(&g_faces.mu);
    return kept;
}

static bool is_named(FcPattern *m, const char *object, const char *want) {
    FcChar8 *got = NULL;
    for (int i = 0; FcPatternGetString(m, object, i, &got) == FcResultMatch; i++) {
        if (got && strcasecmp((const char *)got, want) == 0) return true;
    }
    return false;
}

static int fc_weight(uint32_t weight) {
    if (weight == UI_FACE_LIGHT) return FC_WEIGHT_LIGHT;
    return weight == 0u ? FC_WEIGHT_REGULAR : (weight == 1u ? FC_WEIGHT_MEDIUM : (weight == 2u ? FC_WEIGHT_SEMIBOLD : FC_WEIGHT_BOLD));
}

static bool find_by(const char *object, const char *name, uint32_t weight, bool exact, UiFontFile *out) {
    FcPattern *pat = FcPatternCreate();
    if (!pat) return false;
    FcPatternAddString(pat, object, (const FcChar8 *)name);
    FcPatternAddInteger(pat, FC_WEIGHT, fc_weight(weight));
    FcConfigSubstitute(NULL, pat, FcMatchPattern);
    FcDefaultSubstitute(pat);
    FcResult res = FcResultNoMatch;
    FcPattern *m = FcFontMatch(NULL, pat, &res);
    FcChar8 *file = NULL;
    bool ok = m && FcPatternGetString(m, FC_FILE, 0, &file) == FcResultMatch && file && strlen((const char *)file) < sizeof out->path &&
              (!exact || is_named(m, object, name));
    if (ok) {
        *out = (UiFontFile){ .set = true };
        memcpy(out->path, file, strlen((const char *)file) + 1u);
        if (FcPatternGetInteger(m, FC_INDEX, 0, &out->index) != FcResultMatch) out->index = 0;
    }
    if (m) FcPatternDestroy(m);
    FcPatternDestroy(pat);
    return ok;
}

bool ui_find_font(const char *name, uint32_t weight, bool exact, UiFontFile *out) {
    return find_by(FC_FAMILY, name, weight, true, out) || find_by(FC_POSTSCRIPT_NAME, name, weight, true, out) ||
           (!exact && find_by(FC_FAMILY, name, weight, false, out));
}

const UiFontFile *ui_system_face(uint32_t face) {
    static pthread_mutex_t mu = PTHREAD_MUTEX_INITIALIZER;
    static UiFontFile      faces[UI_FACE_TABULAR_MONO];
    static bool            asked[UI_FACE_TABULAR_MONO];
    if (face == UI_FACE_TABULAR_MONO) face = UI_FACE_MONO;
    if (face > UI_FACE_LIGHT) return NULL;
    pthread_mutex_lock(&mu);
    if (!asked[face]) {
        asked[face] = true;
        bool mono = face == UI_FACE_MONO;
        (void)find_by(FC_FAMILY, mono ? "monospace" : "sans-serif", mono ? 0u : face, false, &faces[face]);
    }
    pthread_mutex_unlock(&mu);
    return faces[face].set ? &faces[face] : NULL;
}
#endif
