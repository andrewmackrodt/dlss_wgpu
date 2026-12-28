use crate::{feature_info::with_feature_info, nvsdk_ngx::*};
use std::{
    ptr,
    sync::{Arc, Mutex},
};
use uuid::Uuid;
use wgpu::{Device, hal::api::Vulkan};

/// Application-wide DLSS object.
pub struct DlssSdk {
    pub(crate) parameters: *mut NVSDK_NGX_Parameter,
    pub(crate) device: Device,
}

impl DlssSdk {
    /// Creates the DLSS SDK.
    ///
    /// This should be done once per device. It never asks NVIDIA's server for updates: `NVSDK_NGX_UpdateFeature` is opt-in
    /// (section 2.4 of the DLSS programming guide), and an application that wants it calls it itself.
    pub fn new(project_id: Uuid, device: Device) -> Result<Arc<Mutex<Self>>, DlssError> {
        let mut parameters = ptr::null_mut();
        unsafe {
            let hal_device = device.as_hal::<Vulkan>().unwrap();
            let shared_instance = hal_device.shared_instance();
            let raw_instance = shared_instance.raw_instance();

            with_feature_info(project_id, Default::default(), |feature_info| {
                check_ngx_result(NVSDK_NGX_VULKAN_Init_with_ProjectID(
                    feature_info.Identifier.v.ProjectDesc.ProjectId,
                    NVSDK_NGX_EngineType_NVSDK_NGX_ENGINE_TYPE_CUSTOM,
                    feature_info.Identifier.v.ProjectDesc.EngineVersion,
                    feature_info.ApplicationDataPath,
                    raw_instance.handle(),
                    hal_device.raw_physical_device(),
                    hal_device.raw_device().handle(),
                    shared_instance.entry().static_fn().get_instance_proc_addr,
                    raw_instance.fp_v1_0().get_device_proc_addr,
                    feature_info.FeatureInfo,
                    NVSDK_NGX_Version_NVSDK_NGX_Version_API,
                ))
            })?;

            // From here on NGX runs on the device: an error shuts it down again.
            let mut available =
                check_ngx_result(NVSDK_NGX_VULKAN_GetCapabilityParameters(&mut parameters));
            if available.is_ok() {
                available = super_sampling_available(parameters);
                if available.is_err() {
                    let _ = check_ngx_result(NVSDK_NGX_VULKAN_DestroyParameters(parameters));
                }
            }
            if let Err(e) = available {
                let _ = check_ngx_result(NVSDK_NGX_VULKAN_Shutdown1(
                    hal_device.raw_device().handle(),
                ));
                return Err(e);
            }
        }

        // A released feature's memory is freed, not cached by NGX until its shutdown (section 3.14 of the programming guide):
        // an application that changes its size or its mode would otherwise keep every one it ever had.
        unsafe {
            NVSDK_NGX_Parameter_SetI(
                parameters,
                NVSDK_NGX_Parameter_FreeMemOnReleaseFeature.as_ptr().cast(),
                1,
            );
        }

        Ok(Arc::new(Mutex::new(Self { parameters, device })))
    }

    /// Returns the number of bytes of VRAM allocated by DLSS.
    pub fn get_vram_allocated_bytes(&mut self) -> Result<u64, DlssError> {
        let mut vram_allocated_bytes = 0;
        check_ngx_result(unsafe {
            NGX_DLSS_GET_STATS(self.parameters, &mut vram_allocated_bytes)
        })?;
        Ok(vram_allocated_bytes)
    }
}

/// Whether NGX offers DLSS Super Resolution, and else why not, as the programming guide reads it: the driver is too old
/// ([`DlssError::OutOfDate`]), or what the feature's own start gave (its library missing, a card without it).
unsafe fn super_sampling_available(parameters: *mut NVSDK_NGX_Parameter) -> Result<(), DlssError> {
    let get = |name: &[u8]| {
        let mut value = 0;
        check_ngx_result(unsafe {
            NVSDK_NGX_Parameter_GetI(parameters, name.as_ptr().cast(), &mut value)
        })
        .map(|()| value)
    };
    if get(NVSDK_NGX_Parameter_SuperSampling_Available)? != 0 {
        return Ok(());
    }
    if get(NVSDK_NGX_Parameter_SuperSampling_NeedsUpdatedDriver).is_ok_and(|needs| needs != 0) {
        return Err(DlssError::OutOfDate);
    }
    let started = get(NVSDK_NGX_Parameter_SuperSampling_FeatureInitResult)?;
    check_ngx_result(started as NVSDK_NGX_Result)?;
    Err(DlssError::FeatureNotSupported)
}

impl Drop for DlssSdk {
    fn drop(&mut self) {
        unsafe {
            let hal_device = self.device.as_hal::<Vulkan>().unwrap();
            // A lost device fails these: there is nothing left to wait for or to free, so the errors are dropped.
            let _ = hal_device.raw_device().device_wait_idle();
            let _ = check_ngx_result(NVSDK_NGX_VULKAN_DestroyParameters(self.parameters));
            let _ = check_ngx_result(NVSDK_NGX_VULKAN_Shutdown1(hal_device.raw_device().handle()));
        }
    }
}

unsafe impl Send for DlssSdk {}
unsafe impl Sync for DlssSdk {}
