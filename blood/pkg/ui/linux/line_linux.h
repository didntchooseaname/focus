// One line of text as glyphs (line_linux.c), and the faces that give the letters its own face lacks
// (fallback_linux.c). What draws a line (text_linux.c) and what measures it (wgpu_linux.c) share
// both, so a caret, a selection and a width are those of what is on the screen.
#ifndef UI_LINE_LINUX_H
#define UI_LINE_LINUX_H

#include <stdatomic.h>
#include "ui_linux.h"

#if UI_LINUX_HAS_TEXT
#include <ft2build.h>
#include FT_FREETYPE_H
#include <hb.h>

// The glyph of a letter whose face is still being looked for: it takes room and draws nothing.
#define UI_GLYPH_BLANK 0xFFFFFFFFu
// A line can be cut at this space, which is then not drawn.
#define UI_GLYPH_SPACE 1u
// A line can be cut before this glyph.
#define UI_GLYPH_CUT   2u

typedef struct {
    uint32_t gid;
    uint32_t cluster;    // the byte where its letters start
    float    adv, dx, dy; // pixels
    uint8_t  font;       // 0 is the face of the run, else a fallback face: its number plus one
    uint8_t  level;      // the embedding level: odd is right to left
    uint8_t  flags;
} UiGlyph;

// A face at one size, borrowed from the cache of whoever asks for a line.
typedef struct {
    FT_Face    ft;
    hb_font_t *hb;
    uint32_t   weight;   // 100 to 900
    float      spacing;  // pixels to add after each letter
} UiLineFont;

typedef struct {
    hb_buffer_t *buf;
    void        *owner;
    // The fallback face 'number' at the size of the line; false when it does not open.
    bool       (*open)(void *owner, uint32_t number, uint32_t px_q4, UiLineFont *out);
} UiLineFaces;

// Which way a line is read: as its first letter says, or as its paragraph does. The values are
// those of ui.engine.LINE_* in host/line_order.blood.
typedef enum { UI_LINE_AUTO = 0, UI_LINE_LTR = 1, UI_LINE_RTL = 2 } UiLineDir;

typedef struct {
    uint32_t count;      // how many glyphs the line has, which may be more than were written
    float    width;      // pixels
    bool     rtl;        // the line is read from right to left
    bool     bidi;       // its glyphs are not in the order of its bytes
    bool     plain;      // every glyph is of the face of the run
} UiLine;

// The glyphs of 's' from left to right in 'out', as many as 'cap'.
UiLine   ui_line_shape(const UiLineFaces *faces, const UiLineFont *own, uint32_t px_q4,
                       const uint8_t *s, uint32_t len, UiLineDir dir, UiGlyph *out, uint32_t cap);
// Where the caret stands, in pixels from the left, before each of the 'count' rising bytes 'stops'
// of the line of 'len' bytes that 'g' holds whole. False when there is no memory for it.
bool     ui_line_offsets(const UiGlyph *g, const UiLine *line, uint32_t len,
                         const uint64_t *stops, uint64_t count, float *out);
uint32_t ui_line_weight(FT_Face face);
// Gives 'face' a size of 'px_q4' quarter pixels, and its letters to HarfBuzz at that size. A face of
// drawings has them at a few sizes only: it takes the nearest one above, and '*shrink' says how much
// smaller they are to be. It is 0 for a face of outlines. NULL when the face has no such size.
hb_font_t *ui_line_size(FT_Face face, uint32_t px_q4, float *shrink);

// The face slots from this one on are not for runs: they give the letters that other faces lack.
#define UI_FACE_FALLBACK   240u
#define UI_FALLBACK_CAP    64u
#define UI_FALLBACK_NONE   (-1)
#define UI_FALLBACK_WAITS  (-2)

typedef struct {
    char     path[1024];
    int      index;      // the face in the file, and its named instance in the high half
    uint32_t wght;       // the weight to give a variable face, 0 for none
} UiFallbackFace;

// The number of the face to draw 'cp' in beside letters of 'weight', one that also has 'with' if it
// can. UI_FALLBACK_WAITS while a thread asks Fontconfig: the windows draw again when it is done.
int32_t               ui_fallback_for(uint32_t cp, uint32_t with, uint32_t weight);
bool                  ui_fallback_has(uint32_t number, uint32_t cp);
// The number of the face of the app that has a drawing in colour for 'cp'.
int32_t               ui_fallback_drawn(uint32_t cp);
// Never moves nor changes once it has been given out.
const UiFallbackFace *ui_fallback_face(uint32_t number);
FT_Error              ui_fallback_open(FT_Library ft, const UiFallbackFace *from, FT_Face *out);
// Puts a font of the app in a slot from UI_FACE_FALLBACK on; NULL takes away what it holds.
bool                  ui_fallback_register(uint32_t slot, FT_Face face, const char *path);

// A font file, and the face inside it.
typedef struct {
    char path[1024];
    int  index;
    bool set;
} UiFontFile;

// The file Fontconfig gives for a face of the system, a slot below UI_FACE_USER, and NULL when it has
// none. Each answer takes milliseconds, so a face is asked for when it is first used, and once for
// all windows. Never moves nor changes once it has been given out.
const UiFontFile *ui_system_face(uint32_t face);
// The file Fontconfig gives for the family 'name', or for the PostScript name when no family is called
// so, at system weight 'weight': 0 regular, 1 medium, 2 semibold, 3 bold or UI_FACE_LIGHT. With 'exact',
// only a face whose own name is 'name' counts: Fontconfig always answers something, so a substitute
// would otherwise pass for the family asked.
bool              ui_find_font(const char *name, uint32_t weight, bool exact, UiFontFile *out);

// Changes when the same text may be drawn in other faces than before.
extern _Atomic uint64_t ui_fallback_epoch;
#endif

#endif
