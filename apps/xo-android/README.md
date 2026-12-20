# XO Android host

This crate is the native Android entry point for XO.

## Current implementation

- Rust `cdylib` library target.
- `eframe` / `egui` Android NativeActivity host.
- Reuses the shared `xo-ui` presentation crate.
- Android package ID: `com.otakung0.xo`.
- Initial target: `aarch64-linux-android` (ARM64).
- Minimum Android API: 23.

Android-only windowing and logging dependencies are target-scoped so the regular Linux CI can still test the shared Rust workspace.

## Build requirements

A real APK build requires the Android SDK, Android NDK, and the Rust `aarch64-linux-android` target. The project has not yet produced or device-tested an APK.

The app manifest metadata is configured for a NativeActivity entry point and the `xo_android` shared library. The repository's Android Actions workflow installs the SDK/NDK, installs `cargo-apk`, and runs:

```sh
cargo apk build --package xo-android --target aarch64-linux-android --lib
```

The workflow uploads the APK as a build artifact when packaging succeeds.

## Boundaries

The Android host owns lifecycle and window integration. Domain rules remain in `xo-core`, persistence remains in `xo-data`, and reusable presentation remains in `xo-ui`.
