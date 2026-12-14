// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/focus/macos.rs
//! The macOS focus probe, which reads the focused field through the AX accessibility API.

use crate::focus::kind::{FocusKind, FocusProbe, FIELD_TEXT_MAX};

#[cfg(target_os = "macos")]
mod imp {
    use super::{FocusKind, FocusProbe, FIELD_TEXT_MAX};
    use core_foundation::base::{CFType, CFTypeRef, TCFType};
    use core_foundation::boolean::CFBoolean;
    use core_foundation::dictionary::CFDictionary;
    use core_foundation::string::CFString;

    // Checked against the SDK's HIServices headers (AXUIElement.h, AXValue.h): AXError is an
    // SInt32 enum, Boolean is an unsigned char, pid_t is an int, AXValueType is a UInt32 enum.
    // The kAX...Attribute names are #define string literals, not symbols, so the code makes them
    // as CFStrings. kAXValueCGPointType is a `static const` in the header and is not exported
    // by the framework, so its value (kAXValueTypeCGPoint = 1) is a Rust constant below.
    // kAXTrustedCheckOptionPrompt is a real exported CFStringRef.
    // SAFETY: these are the system's own AX functions, called only from the probe below.
    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        pub fn AXUIElementCreateSystemWide() -> *mut std::ffi::c_void;
        pub fn AXUIElementCopyAttributeValue(
            element: *mut std::ffi::c_void,
            attribute: core_foundation::string::CFStringRef,
            value: *mut *mut std::ffi::c_void,
        ) -> i32;
        pub fn AXUIElementIsAttributeSettable(
            element: *mut std::ffi::c_void,
            attribute: core_foundation::string::CFStringRef,
            settable: *mut u8,
        ) -> i32;
        pub fn AXUIElementGetPid(element: *mut std::ffi::c_void, pid: *mut i32) -> i32;
        pub fn AXValueGetValue(
            value: *mut std::ffi::c_void,
            value_type: u32,
            out: *mut CGPoint,
        ) -> u8;
        pub fn AXIsProcessTrusted() -> u8;
        pub fn AXIsProcessTrustedWithOptions(options: *const std::ffi::c_void) -> u8;
        pub static kAXTrustedCheckOptionPrompt: core_foundation::string::CFStringRef;
    }

    /// kAXValueTypeCGPoint from AXValue.h.
    const AX_VALUE_CG_POINT: u32 = 1;

    #[repr(C)]
    pub struct CGPoint {
        pub x: f64,
        pub y: f64,
    }

    /// The macOS probe, holding nothing: every query reads the system afresh.
    pub struct MacProbe;

    fn attr_string(name: &str) -> core_foundation::string::CFString {
        // CHOICE: attribute names are made as CFStrings on each query; the cost is small.
        core_foundation::string::CFString::new(name)
    }

    /// Reads one attribute of an element as a CFString, or None when it is not a string.
    fn copy_string(element: *mut std::ffi::c_void, name: &str) -> Option<String> {
        let attr = attr_string(name);
        let mut raw: *mut std::ffi::c_void = std::ptr::null_mut();
        let status = unsafe { AXUIElementCopyAttributeValue(element, attr.as_concrete_TypeRef(), &mut raw) };
        if status != 0 || raw.is_null() {
            return None;
        }
        // SAFETY: AXUIElementCopyAttributeValue follows the create rule (+1), so the wrapper
        // takes ownership and releases it once on drop, whatever type the value has.
        let cf = unsafe { CFType::wrap_under_create_rule(raw as CFTypeRef) };
        if cf.type_of() != CFString::type_id() {
            return None;
        }
        let text = cf.downcast_into::<CFString>()?;
        Some(text.to_string())
    }

    /// Reads the element's position attribute as a point, or None.
    fn copy_position(element: *mut std::ffi::c_void) -> Option<CGPoint> {
        let attr = attr_string("AXPosition");
        let mut raw: *mut std::ffi::c_void = std::ptr::null_mut();
        let status = unsafe { AXUIElementCopyAttributeValue(element, attr.as_concrete_TypeRef(), &mut raw) };
        if status != 0 || raw.is_null() {
            return None;
        }
        let mut point = CGPoint { x: 0.0, y: 0.0 };
        let ok = unsafe { AXValueGetValue(raw, AX_VALUE_CG_POINT, &mut point) };
        unsafe { core_foundation::base::CFRelease(raw as CFTypeRef) };
        if ok == 0 {
            return None;
        }
        Some(point)
    }

    /// Reads the focused element of the system-wide element, or None on any failure.
    fn focused_element() -> Option<*mut std::ffi::c_void> {
        let system_wide = unsafe { AXUIElementCreateSystemWide() };
        if system_wide.is_null() {
            return None;
        }
        let attr = attr_string("AXFocusedUIElement");
        let mut raw: *mut std::ffi::c_void = std::ptr::null_mut();
        let status = unsafe { AXUIElementCopyAttributeValue(system_wide, attr.as_concrete_TypeRef(), &mut raw) };
        unsafe { core_foundation::base::CFRelease(system_wide as *const _) };
        if status != 0 || raw.is_null() {
            return None;
        }
        Some(raw)
    }

    fn is_settable(element: *mut std::ffi::c_void, name: &str) -> bool {
        let attr = attr_string(name);
        let mut settable: u8 = 0;
        let status = unsafe { AXUIElementIsAttributeSettable(element, attr.as_concrete_TypeRef(), &mut settable) };
        status == 0 && settable != 0
    }

    fn kind_of(element: *mut std::ffi::c_void) -> FocusKind {
        let subrole = copy_string(element, "AXSubrole");
        if subrole.as_deref() == Some("AXSecureTextField") {
            return FocusKind::Secure;
        }
        let role = copy_string(element, "AXRole");
        if matches!(
            role.as_deref(),
            Some("AXTextField") | Some("AXTextArea") | Some("AXComboBox")
        ) {
            return FocusKind::Editable;
        }
        if is_settable(element, "AXValue") {
            return FocusKind::Editable;
        }
        FocusKind::Other
    }

    impl FocusProbe for MacProbe {
        fn focus_kind(&self) -> FocusKind {
            match focused_element() {
                // SAFETY: the element came from AXUIElementCopyAttributeValue and is released below.
                Some(element) => {
                    let kind = kind_of(element);
                    unsafe { core_foundation::base::CFRelease(element as *const _) };
                    kind
                }
                None => FocusKind::Unknown,
            }
        }

        fn field_id(&self) -> Option<String> {
            let element = focused_element()?;
            let mut pid: i32 = 0;
            let status = unsafe { AXUIElementGetPid(element, &mut pid) };
            let role = copy_string(element, "AXRole").unwrap_or_else(|| "unknown".to_string());
            let id = match copy_position(element) {
                Some(point) => format!("{}:{}:{:.0},{:.0}", pid, role, point.x, point.y),
                None => format!("{}:{}", pid, role),
            };
            unsafe { core_foundation::base::CFRelease(element as *const _) };
            if status != 0 {
                return None;
            }
            Some(id)
        }

        fn field_text(&self) -> Option<String> {
            let element = focused_element()?;
            let text = copy_string(element, "AXValue");
            unsafe { core_foundation::base::CFRelease(element as *const _) };
            let text = text?;
            // CHOICE: the field text is cut by characters, not bytes, to the limit in kind.rs.
            Some(text.chars().take(FIELD_TEXT_MAX).collect())
        }

        fn permitted(&self) -> bool {
            unsafe { AXIsProcessTrusted() != 0 }
        }

        fn ask_permission(&self) -> bool {
            // The options dictionary is {kAXTrustedCheckOptionPrompt: true}, built with
            // CFDictionary::from_CFType_pairs (core-foundation 0.10.1).
            // SAFETY: the key is an exported constant owned by the framework (get rule).
            let key = unsafe { CFString::wrap_under_get_rule(kAXTrustedCheckOptionPrompt) };
            let value = CFBoolean::true_value();
            let options = CFDictionary::from_CFType_pairs(&[(key, value)]);
            let trusted = unsafe { AXIsProcessTrustedWithOptions(options.as_concrete_TypeRef() as *const _) };
            trusted != 0
        }
    }
}

/// Makes this system's focus probe: the AX probe on macOS, the unknown probe elsewhere.
#[cfg(target_os = "macos")]
pub fn new_probe() -> Box<dyn FocusProbe> {
    Box::new(imp::MacProbe)
}

/// Makes this system's focus probe: the unknown probe, because this file is macOS only.
#[cfg(not(target_os = "macos"))]
pub fn new_probe() -> Box<dyn FocusProbe> {
    Box::new(crate::focus::kind::UnknownProbe)
}
