pub use cgmath;
pub use cgmath::{InnerSpace, Matrix4, Point3, Rad, Vector2, Vector3, vec3};

pub use optic_core::{
    ansi, consts,
    CamProj, ClipDist, Coord2D, CoordOffset, CullFace, ATTRType,
    DrawMode, HSV, ImgFilter, ImgFormat, ImgWrap,
    OpticError, OpticErrorKind, OpticResult,
    PolygonMode, RGBA, RGB, Size2D, Size3D,
    RED, GREEN, BLUE, WHITE, BLACK, YELLOW, CYAN, MAGENTA, ORANGE, PURPLE, GRAY,
    CRIMSON, PINK, BLUSH, CORAL, AMBER, GOLD, LIME, SPRING, SEA, FOREST, TEAL,
    AQUA, SKY, MIDNIGHT, INDIGO, PLUM, DUSK, FERN, SALMON, BROWN, SILVER, OBSIDIAN,
    MAROON, BURGUNDY, SCARLET, PEACH, APRICOT, TANGERINE, MANGO, MUSTARD, OLIVE,
    CELADON, MINT, TURQUOISE, COBALT, NAVY, LAPIS, LAVENDER, VIOLET, WISTERIA,
    MULBERRY, ROSEWOOD, MAHOGANY, KHAKI, BEIGE, SAND, COPPER, BRONZE, SLATE,
    CHARCOAL, IVORY, ALABASTER, SNOW,
};

pub use optic_core::{log_color, log_event, log_fatal, log_info, log_warn};
pub use optic_core::{end, end_error, end_success, ERROR, SUCCESS};

pub use optic_loop::{FpsLimit, Game, GameBuilder, Runtime, Time};

pub use optic_render::asset::attr::{
    ATTRInfo, ATTRName, ColorATTR, CustomATTR, DataType, Dirty,
    IndicesATTR, NormalATTR, Pos2DATTR, Pos3DATTR, UVMapATTR,
};
pub use optic_render::asset::{
    BitmapFontLayout, BakedFont, Center, FontFamilyFile, GlyphMetrics,
    Mesh2DFile, Mesh3DFile, ShaderFile, ShaderType, TextureFile,
};

pub use optic_render::{
    Camera, Canvas, CanvasDesc, FontFamily, FontStyle, GL, GPU, GpuStats, gpu_stats,
    InstanceBuffer, InstanceDesc2D, InstanceDesc3D, Mesh2D, Mesh3D, MeshHandle,
    RenderContext, RenderTarget, Shader, Slot, StorageBuffer, Text2D, Text3D,
    Texture2D, Transform2D, Transform3D, WindowSurface, Workers,
};

pub use optic_window::{Events, Is, KeyCode, Mouse, Window};
