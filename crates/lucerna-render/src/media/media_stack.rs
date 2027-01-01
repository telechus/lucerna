// SPDX-License-Identifier: GPL-3.0-or-later

use crate::media::homogenous_media::HomogeneousMedium;
use lucerna_math::Spectrum;
use std::ops::Mul;

/// Maximum nesting depth of overlapping dielectric media along a single ray.
/// 8 is ample for most optical assemblies (e.g., lens elements inside water
/// inside atmosphere) while keeping `Ray` Copy and zero-allocation.
pub const MAX_MEDIA_DEPTH: usize = 8;

/// Lightweight handle into `RenderSnapshot::media`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MediumId(pub u32);

/// Sentinel for the default vacuum / air exterior medium.
pub const VACUUM_MEDIUM: MediumId = MediumId(0);

/// Zero-allocation stack tracking the active media along a ray.
///
/// Supports split-waterline rendering by allowing the camera to seed
/// `initial_media` (e.g., `[VACUUM, WATER]`) based on where the ray origin lies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MediumStack {
    entries: [MediumId; MAX_MEDIA_DEPTH],
    len: usize,
}

impl Default for MediumStack {
    fn default() -> Self {
        Self::new_vacuum()
    }
}

impl MediumStack {
    /// Creates a stack containing only the exterior vacuum medium.
    #[inline]
    pub fn new_vacuum() -> Self {
        let mut entries = [VACUUM_MEDIUM; MAX_MEDIA_DEPTH];
        entries[0] = VACUUM_MEDIUM;
        Self { entries, len: 1 }
    }

    /// Initializes the stack from a slice of `initial_media` (e.g., from camera
    /// waterline containment tests). If empty, defaults to vacuum.
    pub fn from_initial(initial: &[MediumId]) -> Self {
        if initial.is_empty() {
            return Self::new_vacuum();
        }
        let mut stack = Self {
            entries: [VACUUM_MEDIUM; MAX_MEDIA_DEPTH],
            len: 0,
        };
        for &id in initial.iter().take(MAX_MEDIA_DEPTH) {
            stack.push(id);
        }
        stack
    }

    /// Returns the currently active (top-of-stack) medium.
    #[inline]
    pub fn current(&self) -> MediumId {
        debug_assert!(self.len > 0);
        self.entries[self.len - 1]
    }

    /// Pushes a medium when entering a closed dielectric volume.
    #[inline]
    pub fn push(&mut self, id: MediumId) {
        if self.len < MAX_MEDIA_DEPTH {
            self.entries[self.len] = id;
            self.len += 1;
        }
    }

    /// Pops the top matching occurrence of `id` when exiting a volume.
    ///
    /// Never pops the root exterior medium so the ray always remains in a valid medium.
    #[inline]
    pub fn pop(&mut self, id: MediumId) {
        if self.len <= 1 {
            return;
        }
        // Search from top to handle slightly overlapping or interleaved exits cleanly.
        if let Some(pos) = self.entries[..self.len].iter().rposition(|&m| m == id) {
            if pos > 0 {
                for i in pos..(self.len - 1) {
                    self.entries[i] = self.entries[i + 1];
                }
                self.len -= 1;
            }
        }
    }

    /// Resolves `(eta_i, eta_t, entering)` for a ray crossing `surface_medium`.
    ///
    /// - `front_face`: `true` if `dot(ray_dir, geometric_normal) < 0.0`.
    pub fn interface_ior<S: Spectrum>(
        &self,
        media_table: &[HomogeneousMedium<S>],
        surface_medium: MediumId,
        front_face: bool,
    ) -> (f64, f64, bool) {
        let current_id = self.current();
        let eta_current = media_table[current_id.0 as usize].ior;

        if front_face {
            let eta_next = media_table[surface_medium.0 as usize].ior;
            (eta_current, eta_next, true)
        } else {
            let mut next_stack = *self;
            next_stack.pop(surface_medium);
            let eta_next = media_table[next_stack.current().0 as usize].ior;
            (eta_current, eta_next, false)
        }
    }

    /// Applies the stack transition after a ray successfully transmits across an interface.
    #[inline]
    pub fn apply_transmission(&mut self, surface_medium: MediumId, entering: bool) {
        if entering {
            self.push(surface_medium);
        } else {
            self.pop(surface_medium);
        }
    }
}

/// Applies Beer-Lambert attenuation for a ray segment traveling through the
/// currently active medium on `media_stack`.
#[inline]
pub fn apply_segment_transmittance<S: Spectrum>(
    radiance: S,
    distance: f64,
    media_stack: &MediumStack,
    media_table: &[HomogeneousMedium<S>],
) -> S {
    let active = &media_table[media_stack.current().0 as usize];
    radiance * (active.transmittance(distance))
}
