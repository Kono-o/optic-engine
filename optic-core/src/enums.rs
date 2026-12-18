//! Rendering enums controlling rasterization, texture, and vertex formats.
//!
//! These enums are used throughout the Optic pipeline to configure:
//!
//! - How polygons are drawn ([`PolygonMode`], [`DrawMode`])
//! - Which faces are culled ([`CullFace`])
//! - Texture formats and filtering ([`ImgFormat`], [`ImgFilter`], [`ImgWrap`])
//! - Vertex attribute types ([`ATTRType`])

/// Polygon rasterization mode.
///
/// Controls how triangles (or other primitives) are rasterized on screen.
/// Switching to `Points` or `WireFrame` is useful during debugging to
/// inspect geometry, while `Filled` is the standard mode for production
/// rendering.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum PolygonMode {
    /// Render each vertex as a point. Useful for particle systems or
    /// debug visualizations.
    Points,
    /// Render polygon edges only, producing a wireframe look. Handy for
    /// level-design overlays and debug views.
    WireFrame,
    /// Render solid filled polygons with interpolated shading. This is
    /// the standard rendering mode.
    Filled,
}

/// Face culling direction.
///
/// Determines which side of a triangle is considered "back-facing" and
/// therefore hidden. Back-face culling improves performance by skipping
/// triangles the viewer cannot see. A developer sets this to match the
/// winding order convention used by their 3D models — the wrong setting
/// will cause faces to disappear from the wrong side.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum CullFace {
    /// Cull faces with clockwise winding order.
    Clock,
    /// Cull faces with counter-clockwise winding order.
    AntiClock,
}

/// Primitive topology for draw calls.
///
/// Defines how vertex data is interpreted when issuing a draw call. The
/// most common choice is `Triangles`; `Strip` reduces vertex redundancy
/// for connected geometry, while `Lines` and `Points` are used for debug
/// visualizations or particle effects.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum DrawMode {
    /// Individual, unconnected vertices.
    Points,
    /// Pairs of vertices forming discrete line segments.
    Lines,
    /// Independent triangles — every three vertices define a triangle.
    /// This is the most common mode.
    #[default]
    Triangles,
    /// A triangle strip where each new vertex forms a triangle with the
    /// two preceding vertices, reducing vertex redundancy.
    Strip,
}

/// Texture image format, encoding channel count and bit depth.
///
/// Describes the pixel layout of a texture or framebuffer attachment.
/// Choose the appropriate variant when loading image assets or creating
/// render targets — using fewer channels saves memory when alpha or color
/// is not needed (e.g. a greyscale heightmap only needs `R`).
///
/// Each variant carries the per-channel bit depth (e.g. `RGBA(8)` = 4×8-bit).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ImgFormat {
    /// Single-channel (grayscale) image.
    R(u8),
    /// Two-channel image (e.g. grayscale + alpha or XY normal map).
    RG(u8),
    /// Three-channel image without alpha (e.g. RGB color or RGB normal map).
    RGB(u8),
    /// Four-channel image with alpha (e.g. RGBA diffuse texture).
    RGBA(u8),
}

impl ImgFormat {
    /// Number of color channels (1–4).
    pub fn channels(&self) -> u8 {
        match self {
            ImgFormat::R(_) => 1,
            ImgFormat::RG(_) => 2,
            ImgFormat::RGB(_) => 3,
            ImgFormat::RGBA(_) => 4,
        }
    }
    /// Bits per channel.
    pub fn bit_depth(&self) -> u8 {
        *match self {
            ImgFormat::R(bd) => bd,
            ImgFormat::RG(bd) => bd,
            ImgFormat::RGB(bd) => bd,
            ImgFormat::RGBA(bd) => bd,
        }
    }
    /// Total bytes per pixel (channels × bit_depth / 8).
    pub fn pixel_size(&self) -> u32 {
        self.channels() as u32 * self.bit_depth() as u32 / 8
    }
    /// Construct from channel count and bit depth.
    ///
    /// # Panics
    ///
    /// Panics if `channels` is not 1, 2, 3, or 4.
    pub fn new(channels: u8, bit_depth: u8) -> ImgFormat {
        match channels {
            1 => ImgFormat::R(bit_depth),
            2 => ImgFormat::RG(bit_depth),
            3 => ImgFormat::RGB(bit_depth),
            4 => ImgFormat::RGBA(bit_depth),
            _ => panic!("ImgFormat::new: channels must be 1-4, got {channels}"),
        }
    }
}

/// Texture filter (minification/magnification) mode.
///
/// Determines how texels are sampled when a texel does not map 1:1 to a
/// pixel. Choose `Closest` for pixel-art or retro aesthetics where you
/// want sharp edges, or `Linear` for smooth, photographic textures. This
/// is set per-texture when configuring material properties.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImgFilter {
    /// Nearest-neighbor filtering — picks the closest texel. Produces
    /// sharp, pixelated results. Ideal for pixel art and retro aesthetics.
    Closest,
    /// Bilinear (linear) interpolation — blends the four nearest texels.
    /// Produces smooth results. Standard for photographic textures.
    Linear,
}

/// Texture wrap (addressing) mode.
///
/// Controls what happens when texture coordinates fall outside the
/// normalised [0, 1] range. `Repeat` is the default for tiled surfaces
/// like floors and walls, `Extend` for HUD elements and skyboxes, and
/// `Clip` for decals that should fade to transparent at their edges.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImgWrap {
    /// Tile the texture by repeating it at integer boundaries. The default
    /// for most tiling textures (floors, walls, …).
    Repeat,
    /// Clamp to the edge texel. Pixels beyond the texture edge are filled
    /// with the nearest border texel. Useful for skyboxes and HUD elements.
    Extend,
    /// Clamp to edge but make out-of-range coordinates transparent (zero
    /// alpha). Useful for decals and overlays where the border should be
    /// invisible.
    Clip,
}

/// Vertex attribute data type.
///
/// Specifies the component type for vertex buffer data (positions, normals,
/// UVs, etc.). The GPU reads attributes according to this type when
/// interpreting raw vertex buffer bytes. A developer selects the appropriate
/// variant when defining vertex layouts — e.g. `F32` for positions, `U8`
/// for bone weights, or `U16` for compressed indices.
#[derive(Clone, Debug, PartialEq)]
pub enum ATTRType {
    /// Unsigned 8-bit integer (0–255).
    U8,
    /// Signed 8-bit integer (−128–127).
    I8,
    /// Unsigned 16-bit integer (0–65535).
    U16,
    /// Signed 16-bit integer (−32768–32767).
    I16,
    /// Unsigned 32-bit integer.
    U32,
    /// Signed 32-bit integer.
    I32,
    /// 32-bit IEEE 754 floating point.
    F32,
    /// 64-bit IEEE 754 floating point.
    F64,
}
