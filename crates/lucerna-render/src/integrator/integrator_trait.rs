// SPDX-License-Identifier: GPL-3.0-or-later

use lucerna_math::Spectrum;

use crate::framebuffer::Framebuffer;
use crate::render_snapshot::RenderSnapshot;

pub trait Integrator<S: Spectrum>: Send + Sync {
    fn render(&self, snapshot: &RenderSnapshot<S>, fb: &mut Framebuffer);
}
