//! This crate provides Wayland object definitions for experimental protocol extensions.
//! 
//! This crate provides bindings for protocols that are officially evaluated,
//! but not recommended for use outside of testing.
//!
//! These bindings are built on top of the crates wayland-client and wayland-server.
//!
//! Each protocol module contains a `client` and a `server` submodules, for each side of the
//! protocol. The creation of these modules (and the dependency on the associated crate) is
//! controlled by the two cargo features `client` and `server`.

#![warn(missing_docs)]
#![forbid(improper_ctypes, unsafe_op_in_unsafe_fn)]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(rustfmt, rustfmt_skip)]

#[macro_use]
mod protocol_macro;

pub mod session_management {
    //! The xx_session_manager protocol declares interfaces necessary to
    //! allow clients to restore toplevel state from previous executions.

    #[allow(missing_docs)]
    pub mod v1 {
        wayland_protocol!(
            "./protocols/xx-session-management/xx-session-management-v1.xml",
            [wayland_protocols::xdg::shell]
        );
    }
}

pub mod input_method {
    //! This protocol allows applications to act as input methods for compositors.
    #[allow(missing_docs)]
    pub mod v1 {
        wayland_protocol!(
            "./protocols/xx-input-method/xx-input-method-v2.xml",
            [crate::text_input::v3]
        );
    }
}

pub mod keyboard_filter {
    //! This protocol allows applications to intercept and filter keyboard events.
    #[allow(missing_docs)]
    pub mod v3 {
        wayland_protocol!(
            "./protocols/xx-keyboard-filter/xx-keyboard-filter-v1.xml",
            [crate::input_method::v1]
        );
    }
}

pub mod text_input {
    //! This protocol allows applications to receive text composition events.
    #[allow(missing_docs)]
    pub mod v3 {
        wayland_protocol!(
            "./protocols/xx-text-input/xx-text-input-v3.xml",
            []
        );
    }
}

pub mod cutouts {
    //! This protocol describes the areas of a toplevel that are cut out.
    #[allow(missing_docs)]
    pub mod v1 {
        wayland_protocol!(
            "./protocols/xx-cutouts/xx-cutouts-v1.xml",
            []
        );
    }
}

pub mod fractional_scale {
    //! This protocol allows compositors and clients to communicate the
    //! coordinate space their surfaces act in.
    #[allow(missing_docs)]
    pub mod v2 {
        wayland_protocol!(
            "./protocols/xx-fractional-scale/xx-fractional-scale-v2.xml",
            []
        );
    }
}

pub mod hotkey {
    //! This protocol lets a client bind, and freely reconfigure, its own global hotkeys.
    #[allow(missing_docs)]
    pub mod v1 {
        wayland_protocol!(
            "./protocols/xx-hotkey/xx-hotkey-v1.xml",
            []
        );
    }
}

pub mod image_capture_color_management {
    //! This protocol provides extensions to the ext-image-copy-capture protocols for different
    //! color spaces.
    #[allow(missing_docs)]
    pub mod v1 {
        wayland_protocol!(
            "./protocols/xx-image-capture-color-management/xx-image-capture-color-management-v1.xml",
            [
                wayland_protocols::wp::color_management::v1,
                wayland_protocols::ext::image_copy_capture::v1,
                wayland_protocols::ext::image_capture_source::v1
            ]
        );
    }
}

pub mod zones {
    //! This protocol provides a way for clients to create and add toplevel windows to "zones".
    #[allow(missing_docs)]
    pub mod v1 {
        wayland_protocol!(
            "./protocols/xx-zones/xx-zones-v1.xml",
            [wayland_protocols::xdg::shell]
        );
    }
}
