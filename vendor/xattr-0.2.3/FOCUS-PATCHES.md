# Focus patches to xattr 0.2.3

Vendored on 2026-12-05 from the crates.io package (MIT OR Apache-2.0). Focus does not call it: it comes through `zed-async-tar` 0.5.0-zed, which `gpui_http_client` 0.2.2 depends on and which has no release without xattr 0.2.

- `src/sys/mod.rs`: on Linux and Android, `ENOATTR` is `libc::ENODATA`. libc 0.2.190 removed `libc::ENOATTR` on those systems, where it had been a deprecated alias of `ENODATA` with the same value, and the crate no longer compiled with a current libc.
