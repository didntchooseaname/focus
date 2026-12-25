// What the clipboard of Windows and a drop hold beside a text: files, a page and a picture. Called by
// shell_win.c on the thread of the window.
#pragma once
#include <windows.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#define UI_CLIP_PICTURE_MAX (64u * 1024u * 1024u)
#define UI_CLIP_TEXT_MAX    (16u * 1024u * 1024u)

typedef struct {
    uint32_t what; // UI_CLIPBOARD_*
    uint8_t *data; // NULL when len is 0; freed by the caller
    size_t   len;
} UiWinClip;

UiWinClip ui_win_clip_read(HWND hwnd, uint32_t want);
bool ui_win_clip_write_png(HWND hwnd, const uint8_t *png, size_t len);
bool ui_win_clip_write_page(HWND hwnd, const uint8_t *text, size_t text_len, const uint8_t *html, size_t html_len);
// `paths` has a line feed between them.
bool ui_win_clip_write_files(HWND hwnd, const uint8_t *paths, size_t len);
// The paths of `drop`, an HDROP, in UTF-8 with `/` in them and a NUL between them. NULL when there is none.
uint8_t *ui_win_drop_paths(HANDLE drop, size_t *len);
