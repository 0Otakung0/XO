# XO Android host

This crate is the native Android entry point for XO.

## Current implementation

- Rust `cdylib` library target.
- `eframe` / `egui` Android NativeActivity host.
- Reuses the shared `xo-ui` presentation crate.
- Persists track title, artist, release kind, and optional artwork reference metadata through SQLite.
- Supports track add, edit, and confirmed deletion in the local Library screen.
- Android package ID: `com.otakung0.xo`.
- Initial target: `aarch64-linux-android` (ARM64).
- Minimum Android API: 23.

Android-only windowing and logging dependencies are target-scoped so the regular Linux CI can still test the shared Rust workspace.

## Build requirements

A real APK build requires the Android SDK, Android NDK, and the Rust `aarch64-linux-android` target. An ARM64 APK artifact was successfully generated from commit `43fff52` in [GitHub Actions run 50637039131](https://github.com/0Otakung0/XO/actions/runs/50637039131). Later library edit/delete changes still need a fresh build. No physical-device installation test has been performed.

The app manifest metadata is configured for a NativeActivity entry point and the `xo_android` shared library. The repository's Android Actions workflow installs the SDK/NDK, installs `cargo-apk`, and runs:

```sh
cargo apk build --release --package xo-android --target aarch64-linux-android --lib
```

The workflow uses the optimized workspace release profile and uploads a non-debuggable APK as a build artifact when packaging succeeds. CI signs test artifacts with a temporary key that is not stored in the repository. Because that key changes between runs, a later APK cannot update an earlier installation in place; uninstall the previous test build before installing a new one. A persistent signing key should only be introduced through a private secret when update-in-place installs are needed.

## Boundaries

The Android host owns lifecycle and window integration. Domain rules remain in `xo-core`, persistence remains in `xo-data`, and reusable presentation remains in `xo-ui`.
