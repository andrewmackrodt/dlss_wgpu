# Unreleased (this fork, on v6.0.1)

* `DlssSdk::new` no longer calls `NVSDK_NGX_UpdateFeature` (an online update check, opt-in by NVIDIA's guide)
* `DlssSuperResolution::new` takes a `DlssPreset`
* Dropping `DlssSdk` or `DlssSuperResolution` after the device was lost no longer panics
* The DLSS library is looked for beside the executable, and in `$DLSS_SDK` only with the feature `sdk_library`
* `DlssSdk::new` says why DLSS is not available (an old driver, a missing library), and shuts NGX down after an error
* Add `super_resolution_instance_extensions_enabled`
* The memory of a dropped `DlssSuperResolution` is freed (NGX's `FreeMemOnReleaseFeature`), not kept until `DlssSdk`'s end
* `build.rs` picks the static or dynamic C runtime by the target, not by the host

# v6.0.1

* Fix `DlssSuperResolution::render_resolution` returning the minimum render resolution instead of the optimal one for the chosen quality mode

# v6.0.0

* Bump DLSS SDK to v310.9.1
* Add support for aarch64 on Linux and Windows
* Add `transparency_overlay`, `color_before_transparency`, `depth_of_field_guide`, `responsivity_mask`, `alpha`, and `dlss_output_alpha` to `DlssRayReconstructionRenderParameters`
* Remove `bias` from `DlssRayReconstructionRenderParameters`
* `DlssRayReconstruction::new` now returns an error if `DlssFeatureFlags::AutoExposure` is set
* Fix dlss_wgpu incorrectly turning errors into Result::Ok(())
* Add DlssError::Unknown

# v5.0.0

* Upgrade to wgpu 30
* Bump DLSS SDK to v310.7.0

# v4.0.0
* Remove glam dependency
* `request_device` now accepts an `Option<Limits>` since wgpu's `open_with_callback` now requires it. The `Option<Limits>` will be used if provided, otherwise the value will fall back to `adapter.limits()`.
* Upgrade to wgpu 29
* Bump DLSS SDK to v310.5.3

# v3.0.0
* Upgrade to wgpu 28
* Bump DLSS SDK to v310.5.0
* DlssSuperResolution::render and DlssRayReconstruction::render now return a CommandBuffer that you must submit to a queue in a specific way. Read the documentation for more info.

# v2.0.0
* Upgrade to wgpu 27

# v1.0.1
* Lookup $DLSS_SDK at runtime, instead of compiling it into the binary for finding DLSS DLL locations
* Fix README instructions to mention that you need both the DLSS and DLSS-RR DLLs to use DLSS-RR
* Bump DLSS SDK to v310.4.0

# v1.0.0
* Initial release
