// SPDX-License-Identifier: GPL-3.0-or-later

use crate::Framebuffer;

pub trait OutputSink {
    type Error;
    fn write(&self, fb: &Framebuffer) -> Result<(), Self::Error>;
}
