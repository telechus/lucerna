// SPDX-License-Identifier: GPL-3.0-or-later

pub mod homogenous_media;
pub mod media_stack;

pub use homogenous_media::HomogeneousMedium;
pub use media_stack::{MediumId, MediumStack, VACUUM_MEDIUM, apply_segment_transmittance};
