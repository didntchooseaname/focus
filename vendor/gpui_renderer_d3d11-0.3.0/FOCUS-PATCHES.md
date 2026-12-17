# Focus patches to gpui_renderer_d3d11 0.3.0

Vendored from the crates.io package (Apache-2.0). The patches were made on gpui-pre-d3d11 0.3.16 and carried over by a three-way merge.

- `build.rs`, `src/directx_renderer.rs`, `Cargo.toml`: a Windows build made on another system (cargo-xwin on Linux) has no `fxc.exe`. Without `GPUI_SHADERS_DIR`, `build.rs` now sets `gpui_shaders_at_launch` instead of writing empty placeholder shaders (debug) or refusing to build (release), and `shader_bytes` compiles each shader once at launch from `src/shaders.hlsl` with `D3DCompile` (d3dcompiler_47.dll of Windows, optimization level 3 in release; feature `Win32_Graphics_Direct3D_Fxc`). A build on Windows is unchanged. Not run on Windows yet: the time the shaders take at launch is not measured.
