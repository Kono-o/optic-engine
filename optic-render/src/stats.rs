//! Live GPU resource counters.
//!
//! Every OpenGL object the engine creates or deletes is counted here, so
//! leaks show up as numbers that only go up. Read them with
//! [`GPU::stats`](crate::GPU::stats) or [`gpu_stats`].
//!
//! Counts are of GL object names (one mesh is a VAO plus one or two
//! buffers; one canvas is one or two framebuffers plus its textures and
//! renderbuffers). Counters saturate at zero, so a stray double delete
//! cannot wrap them around.

use std::fmt;
use std::sync::atomic::{AtomicU32, Ordering};

/// Kinds of GL objects that are tracked.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum GlObject {
   Texture,
   Buffer,
   VertexArray,
   Program,
   Framebuffer,
   Renderbuffer,
}

const KINDS: usize = 6;
static LIVE: [AtomicU32; KINDS] = [const { AtomicU32::new(0) }; KINDS];

/// Record that one object of `kind` was created.
pub(crate) fn created(kind: GlObject) {
   LIVE[kind as usize].fetch_add(1, Ordering::Relaxed);
}

/// Record that one object of `kind` was deleted. Never goes below zero.
pub(crate) fn deleted(kind: GlObject) {
   let _ = LIVE[kind as usize].fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1));
}

/// Snapshot of live GL objects created by the engine.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct GpuStats {
   /// Textures (images, font atlases, canvas color/depth attachments).
   pub textures: u32,
   /// Buffers (vertex, index, instance and storage buffers).
   pub buffers: u32,
   /// Vertex array objects (one per mesh).
   pub vertex_arrays: u32,
   /// Linked shader programs (graphics and compute).
   pub programs: u32,
   /// Framebuffers (canvases; MSAA canvases use two).
   pub framebuffers: u32,
   /// Renderbuffers (canvas MSAA color and depth/stencil storage).
   pub renderbuffers: u32,
}

impl GpuStats {
   /// Total number of live GL objects.
   pub fn total(&self) -> u32 {
      self.textures
         + self.buffers
         + self.vertex_arrays
         + self.programs
         + self.framebuffers
         + self.renderbuffers
   }
}

impl fmt::Display for GpuStats {
   fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
      write!(
         f,
         "textures {} | buffers {} | vaos {} | programs {} | fbos {} | rbos {}",
         self.textures,
         self.buffers,
         self.vertex_arrays,
         self.programs,
         self.framebuffers,
         self.renderbuffers
      )
   }
}

/// Read the current counters.
pub fn gpu_stats() -> GpuStats {
   let get = |k: GlObject| LIVE[k as usize].load(Ordering::Relaxed);
   GpuStats {
      textures: get(GlObject::Texture),
      buffers: get(GlObject::Buffer),
      vertex_arrays: get(GlObject::VertexArray),
      programs: get(GlObject::Program),
      framebuffers: get(GlObject::Framebuffer),
      renderbuffers: get(GlObject::Renderbuffer),
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn counts_and_saturates() {
      // Counters are global; only this test touches renderbuffers.
      let before = gpu_stats().renderbuffers;
      created(GlObject::Renderbuffer);
      created(GlObject::Renderbuffer);
      assert_eq!(gpu_stats().renderbuffers, before + 2);
      for _ in 0..(before + 5) {
         deleted(GlObject::Renderbuffer);
      }
      assert_eq!(gpu_stats().renderbuffers, 0);
      assert!(gpu_stats().to_string().contains("rbos 0"));
   }
}
