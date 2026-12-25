#include "clip_win.h"
#include <initguid.h>
#include <objbase.h>
#include <shellapi.h>
#include <shlobj_core.h>
#include <wincodec.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "../ui_host_abi.h"

static UINT png_format(void) { return RegisterClipboardFormatW(L"PNG"); }
static UINT page_format(void) { return RegisterClipboardFormatW(L"HTML Format"); }

// Another program may hold the clipboard for a moment.
static bool open_clipboard(HWND hwnd) {
    for (int turn = 0; turn < 10; turn++) {
        if (OpenClipboard(hwnd)) return true;
        Sleep(10u);
    }
    return false;
}

static uint8_t *copy_of(const void *from, size_t len) {
    uint8_t *to = len > 0u ? malloc(len) : NULL;
    if (to) memcpy(to, from, len);
    return to;
}

static HGLOBAL global_of(const void *from, size_t len) {
    HGLOBAL mem = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, len);
    void *to = mem ? GlobalLock(mem) : NULL;
    if (!to) {
        if (mem) GlobalFree(mem);
        return NULL;
    }
    memcpy(to, from, len);
    GlobalUnlock(mem);
    return mem;
}

static wchar_t *wide_of(const uint8_t *text, size_t len, size_t *units) {
    if (len == 0u || len > (size_t)INT32_MAX) return NULL;
    int need = MultiByteToWideChar(CP_UTF8, 0u, (const char *)text, (int)len, NULL, 0);
    wchar_t *wide = need > 0 ? calloc((size_t)need + 2u, sizeof(*wide)) : NULL;
    if (!wide) return NULL;
    (void)MultiByteToWideChar(CP_UTF8, 0u, (const char *)text, (int)len, wide, need);
    *units = (size_t)need;
    return wide;
}

// -----------------------------------------------------------------------------
// Files
// -----------------------------------------------------------------------------
uint8_t *ui_win_drop_paths(HANDLE drop, size_t *len) {
    *len = 0u;
    UINT count = drop ? DragQueryFileW((HDROP)drop, 0xFFFFFFFFu, NULL, 0u) : 0u;
    uint8_t *paths = NULL;
    size_t used = 0u;
    for (UINT i = 0u; i < count; i++) {
        UINT units = DragQueryFileW((HDROP)drop, i, NULL, 0u);
        wchar_t *wide = units > 0u ? calloc((size_t)units + 1u, sizeof(*wide)) : NULL;
        if (!wide) continue;
        (void)DragQueryFileW((HDROP)drop, i, wide, units + 1u);
        int need = WideCharToMultiByte(CP_UTF8, 0u, wide, (int)units, NULL, 0, NULL, NULL);
        size_t gap = used > 0u ? 1u : 0u;
        uint8_t *more = need > 0 && used + gap + (size_t)need <= UI_CLIP_TEXT_MAX ? realloc(paths, used + gap + (size_t)need) : NULL;
        if (more) {
            paths = more;
            if (gap > 0u) paths[used] = 0u;
            char *at = (char *)paths + used + gap;
            (void)WideCharToMultiByte(CP_UTF8, 0u, wide, (int)units, at, need, NULL, NULL);
            for (int b = 0; b < need; b++) {
                if (at[b] == '\\') at[b] = '/';
            }
            used += gap + (size_t)need;
        }
        free(wide);
    }
    *len = used;
    return paths;
}

// -----------------------------------------------------------------------------
// A page: a head in ASCII that says where the page and the part that was selected are, in bytes
// -----------------------------------------------------------------------------
static bool page_place(const char *page, size_t len, const char *name, size_t *place) {
    size_t head = len < 512u ? len : 512u, n = strlen(name);
    for (size_t i = 0u; i + n < head; i++) {
        if (memcmp(page + i, name, n) != 0) continue;
        size_t value = 0u, digits = 0u;
        for (size_t d = i + n; d < head && page[d] >= '0' && page[d] <= '9' && digits < 12u; d++, digits++) {
            value = value * 10u + (size_t)(page[d] - '0');
        }
        *place = value;
        return digits > 0u && value <= len;
    }
    return false;
}

static UiWinClip read_page(void) {
    UiWinClip clip = { 0 };
    HANDLE mem = GetClipboardData(page_format());
    const char *page = mem ? (const char *)GlobalLock(mem) : NULL;
    if (!page) return clip;
    size_t len = strnlen(page, (size_t)GlobalSize(mem)), from = 0u, to = 0u;
    bool found = page_place(page, len, "StartFragment:", &from) && page_place(page, len, "EndFragment:", &to);
    if (!found) found = page_place(page, len, "StartHTML:", &from) && page_place(page, len, "EndHTML:", &to);
    if (found && from < to) {
        clip.what = to - from > UI_CLIP_TEXT_MAX ? UI_CLIPBOARD_TOO_LARGE : UI_CLIPBOARD_PAGE;
        if (clip.what == UI_CLIPBOARD_PAGE) clip.data = copy_of(page + from, to - from);
        clip.len = clip.data ? to - from : 0u;
        if (clip.what == UI_CLIPBOARD_PAGE && !clip.data) clip.what = 0u;
    }
    GlobalUnlock(mem);
    return clip;
}

// -----------------------------------------------------------------------------
// A picture
// -----------------------------------------------------------------------------
static IWICImagingFactory *new_imaging(void) {
    IWICImagingFactory *imaging = NULL;
    HRESULT hr = CoCreateInstance(&CLSID_WICImagingFactory, NULL, CLSCTX_INPROC_SERVER, &IID_IWICImagingFactory, (void **)&imaging);
    return SUCCEEDED(hr) ? imaging : NULL;
}

static bool encode_png(IWICImagingFactory *imaging, IWICBitmapSource *picture, IStream *out) {
    IWICBitmapEncoder *encoder = NULL;
    IWICBitmapFrameEncode *frame = NULL;
    bool ok = SUCCEEDED(IWICImagingFactory_CreateEncoder(imaging, &GUID_ContainerFormatPng, NULL, &encoder))
        && SUCCEEDED(IWICBitmapEncoder_Initialize(encoder, out, WICBitmapEncoderNoCache))
        && SUCCEEDED(IWICBitmapEncoder_CreateNewFrame(encoder, &frame, NULL))
        && SUCCEEDED(IWICBitmapFrameEncode_Initialize(frame, NULL))
        && SUCCEEDED(IWICBitmapFrameEncode_WriteSource(frame, picture, NULL))
        && SUCCEEDED(IWICBitmapFrameEncode_Commit(frame))
        && SUCCEEDED(IWICBitmapEncoder_Commit(encoder));
    if (frame) IWICBitmapFrameEncode_Release(frame);
    if (encoder) IWICBitmapEncoder_Release(encoder);
    return ok;
}

// The clipboard rounds a size up: what follows the last chunk is not the picture's.
static size_t png_length(const uint8_t *png, size_t len) {
    static const uint8_t mark[8] = { 0x89, 'P', 'N', 'G', '\r', '\n', 0x1A, '\n' };
    if (len < 8u || memcmp(png, mark, 8u) != 0) return 0u;
    for (size_t at = 8u; at + 12u <= len;) {
        size_t chunk = (size_t)png[at] << 24 | (size_t)png[at + 1u] << 16 | (size_t)png[at + 2u] << 8 | (size_t)png[at + 3u];
        if (chunk > len - at - 12u) return 0u;
        bool last = memcmp(png + at + 4u, "IEND", 4u) == 0;
        at += chunk + 12u;
        if (last) return at;
    }
    return 0u;
}

static UiWinClip picture_of(const uint8_t *png, size_t len) {
    if (len > UI_CLIP_PICTURE_MAX) return (UiWinClip){ .what = UI_CLIPBOARD_TOO_LARGE };
    uint8_t *data = copy_of(png, len);
    return data ? (UiWinClip){ .what = UI_CLIPBOARD_PICTURE, .data = data, .len = len } : (UiWinClip){ 0 };
}

static UiWinClip read_png(void) {
    UiWinClip clip = { 0 };
    HANDLE mem = GetClipboardData(png_format());
    const uint8_t *png = mem ? (const uint8_t *)GlobalLock(mem) : NULL;
    if (!png) return clip;
    size_t len = png_length(png, (size_t)GlobalSize(mem));
    if (len > 0u) clip = picture_of(png, len);
    GlobalUnlock(mem);
    return clip;
}

static UiWinClip read_bitmap(void) {
    UiWinClip clip = { 0 };
    HBITMAP bitmap = (HBITMAP)GetClipboardData(CF_BITMAP);
    IWICImagingFactory *imaging = bitmap ? new_imaging() : NULL;
    if (!imaging) return clip;
    IWICBitmap *picture = NULL;
    IStream *out = NULL;
    HGLOBAL mem = NULL;
    STATSTG stat = { 0 };
    if (SUCCEEDED(IWICImagingFactory_CreateBitmapFromHBITMAP(imaging, bitmap, NULL, WICBitmapIgnoreAlpha, &picture))
        && SUCCEEDED(CreateStreamOnHGlobal(NULL, TRUE, &out))
        && encode_png(imaging, (IWICBitmapSource *)picture, out)
        && SUCCEEDED(IStream_Stat(out, &stat, STATFLAG_NONAME))
        && SUCCEEDED(GetHGlobalFromStream(out, &mem))) {
        const uint8_t *png = (const uint8_t *)GlobalLock(mem);
        if (png) {
            clip = picture_of(png, (size_t)stat.cbSize.QuadPart);
            GlobalUnlock(mem);
        }
    }
    if (out) IStream_Release(out);
    if (picture) IWICBitmap_Release(picture);
    IWICImagingFactory_Release(imaging);
    return clip;
}

// -----------------------------------------------------------------------------
// Reading
// -----------------------------------------------------------------------------
static UiWinClip read_files(void) {
    UiWinClip clip = { 0 };
    clip.data = ui_win_drop_paths(GetClipboardData(CF_HDROP), &clip.len);
    if (clip.data) clip.what = UI_CLIPBOARD_FILES;
    return clip;
}

UiWinClip ui_win_clip_read(HWND hwnd, uint32_t want) {
    UiWinClip clip = { 0 };
    if (!open_clipboard(hwnd)) return (UiWinClip){ .what = UI_CLIPBOARD_SILENT };
    bool has_text = IsClipboardFormatAvailable(CF_UNICODETEXT) != 0;
    if ((want & UI_CLIPBOARD_FILES) && IsClipboardFormatAvailable(CF_HDROP)) clip = read_files();
    if (!clip.what && (want & UI_CLIPBOARD_PAGE) && has_text) clip = read_page();
    if (!clip.what && (want & UI_CLIPBOARD_PICTURE)) clip = read_png();
    if (!clip.what && (want & UI_CLIPBOARD_PICTURE) && IsClipboardFormatAvailable(CF_BITMAP)) clip = read_bitmap();
    if (!clip.what && (want & UI_CLIPBOARD_PAGE) && !has_text) clip = read_page();
    if (!clip.what && has_text) {
        static const char plain[] = "text/plain";
        clip.data = copy_of(plain, sizeof(plain) - 1u);
        clip.len = clip.data ? sizeof(plain) - 1u : 0u;
    }
    CloseClipboard();
    if (!clip.what) clip.what = UI_CLIPBOARD_OTHER;
    return clip;
}

// -----------------------------------------------------------------------------
// Writing: Windows owns what it takes, and the rest is freed here
// -----------------------------------------------------------------------------
typedef struct {
    UINT    format;
    HGLOBAL mem;
} Offer;

static bool offer_all(HWND hwnd, Offer *offers, size_t count) {
    bool ok = true;
    for (size_t i = 0u; i < count; i++) ok = ok && offers[i].format != 0u && offers[i].mem != NULL;
    bool opened = ok && open_clipboard(hwnd);
    ok = opened && EmptyClipboard();
    for (size_t i = 0u; i < count; i++) {
        if (ok && SetClipboardData(offers[i].format, offers[i].mem) != NULL) offers[i].mem = NULL;
        else ok = false;
        if (offers[i].mem) GlobalFree(offers[i].mem);
    }
    if (opened) CloseClipboard();
    return ok;
}

// The picture as Windows itself draws it, for the programs that do not read a PNG.
static HGLOBAL bitmap_of(const uint8_t *png, size_t len) {
    IWICImagingFactory *imaging = len <= UI_CLIP_PICTURE_MAX ? new_imaging() : NULL;
    if (!imaging) return NULL;
    IWICStream *in = NULL;
    IWICBitmapDecoder *decoder = NULL;
    IWICBitmapFrameDecode *frame = NULL;
    IWICBitmapSource *picture = NULL;
    HGLOBAL mem = NULL;
    UINT w = 0u, h = 0u;
    if (SUCCEEDED(IWICImagingFactory_CreateStream(imaging, &in))
        && SUCCEEDED(IWICStream_InitializeFromMemory(in, (BYTE *)png, (DWORD)len))
        && SUCCEEDED(IWICImagingFactory_CreateDecoderFromStream(imaging, (IStream *)in, NULL, WICDecodeMetadataCacheOnDemand, &decoder))
        && SUCCEEDED(IWICBitmapDecoder_GetFrame(decoder, 0u, &frame))
        && SUCCEEDED(WICConvertBitmapSource(&GUID_WICPixelFormat32bppBGRA, (IWICBitmapSource *)frame, &picture))
        && SUCCEEDED(IWICBitmapSource_GetSize(picture, &w, &h))
        && w > 0u && h > 0u && w <= 32768u && h <= 32768u && (uint64_t)w * h <= (uint64_t)(256u * 1024u * 1024u) / 4u) {
        size_t row = (size_t)w * 4u, size = row * h;
        mem = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, sizeof(BITMAPV5HEADER) + size);
        BITMAPV5HEADER *head = mem ? (BITMAPV5HEADER *)GlobalLock(mem) : NULL;
        bool ok = head != NULL;
        if (head) {
            *head = (BITMAPV5HEADER){ .bV5Size = sizeof(*head), .bV5Width = (LONG)w, .bV5Height = (LONG)h, .bV5Planes = 1u, .bV5BitCount = 32u,
                                      .bV5Compression = BI_BITFIELDS, .bV5SizeImage = (DWORD)size, .bV5RedMask = 0x00FF0000u, .bV5GreenMask = 0x0000FF00u,
                                      .bV5BlueMask = 0x000000FFu, .bV5AlphaMask = 0xFF000000u, .bV5CSType = LCS_sRGB, .bV5Intent = LCS_GM_IMAGES };
            uint8_t *rows = (uint8_t *)(head + 1);
            for (UINT y = 0u; ok && y < h; y++) {
                WICRect line = { 0, (INT)y, (INT)w, 1 };
                ok = SUCCEEDED(IWICBitmapSource_CopyPixels(picture, &line, (UINT)row, (UINT)row, rows + (size_t)(h - 1u - y) * row));
            }
            GlobalUnlock(mem);
        }
        if (mem && !ok) {
            GlobalFree(mem);
            mem = NULL;
        }
    }
    if (picture) IWICBitmapSource_Release(picture);
    if (frame) IWICBitmapFrameDecode_Release(frame);
    if (decoder) IWICBitmapDecoder_Release(decoder);
    if (in) IWICStream_Release(in);
    IWICImagingFactory_Release(imaging);
    return mem;
}

bool ui_win_clip_write_png(HWND hwnd, const uint8_t *png, size_t len) {
    Offer offers[2] = { { png_format(), global_of(png, len) }, { CF_DIBV5, bitmap_of(png, len) } };
    return offer_all(hwnd, offers, offers[1].mem ? 2u : 1u);
}

static HGLOBAL text_of(const uint8_t *text, size_t len) {
    size_t units = 0u;
    wchar_t *wide = wide_of(text, len, &units);
    HGLOBAL mem = wide ? global_of(wide, (units + 1u) * sizeof(*wide)) : NULL;
    free(wide);
    return mem;
}

bool ui_win_clip_write_page(HWND hwnd, const uint8_t *text, size_t text_len, const uint8_t *html, size_t html_len) {
    static const char head[] = "Version:0.9\r\nStartHTML:%010zu\r\nEndHTML:%010zu\r\nStartFragment:%010zu\r\nEndFragment:%010zu\r\n";
    static const char before[] = "<html><body><!--StartFragment-->", after[] = "<!--EndFragment--></body></html>";
    char filled[160];
    size_t start = (size_t)snprintf(NULL, 0u, head, (size_t)0u, (size_t)0u, (size_t)0u, (size_t)0u);
    size_t from = start + sizeof(before) - 1u, to = from + html_len, end = to + sizeof(after) - 1u;
    if (start >= sizeof(filled)) return false;
    (void)snprintf(filled, sizeof(filled), head, start, end, from, to);
    uint8_t *page = malloc(end + 1u);
    if (!page) return false;
    memcpy(page, filled, start);
    memcpy(page + start, before, from - start);
    memcpy(page + from, html, html_len);
    memcpy(page + to, after, sizeof(after));
    Offer offers[2] = { { CF_UNICODETEXT, text_of(text, text_len) }, { page_format(), global_of(page, end + 1u) } };
    free(page);
    return offer_all(hwnd, offers, 2u);
}

bool ui_win_clip_write_files(HWND hwnd, const uint8_t *paths, size_t len) {
    size_t units = 0u;
    wchar_t *wide = wide_of(paths, len, &units);
    if (!wide) return false;
    for (size_t i = 0u; i < units; i++) {
        if (wide[i] == L'/') wide[i] = L'\\';
    }
    HGLOBAL text = global_of(wide, (units + 1u) * sizeof(*wide));
    for (size_t i = 0u; i < units; i++) {
        if (wide[i] == L'\n') wide[i] = L'\0';
    }
    size_t size = sizeof(DROPFILES) + (units + 2u) * sizeof(*wide);
    uint8_t *list = calloc(1u, size);
    if (list) {
        *(DROPFILES *)list = (DROPFILES){ .pFiles = sizeof(DROPFILES), .fWide = TRUE };
        memcpy(list + sizeof(DROPFILES), wide, units * sizeof(*wide));
    }
    DWORD copy = DROPEFFECT_COPY;
    Offer offers[3] = { { CF_HDROP, list ? global_of(list, size) : NULL }, { CF_UNICODETEXT, text },
                        { RegisterClipboardFormatW(CFSTR_PREFERREDDROPEFFECT), global_of(&copy, sizeof(copy)) } };
    free(list);
    free(wide);
    return offer_all(hwnd, offers, 3u);
}
