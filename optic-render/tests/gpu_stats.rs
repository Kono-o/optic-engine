//! GPU resource accounting against a real headless EGL context.
//! Skips (passes) when no GPU/EGL is available.

use optic_core::{ImgFormat, Size2D};
use optic_render::asset::Mesh3DFile;
use optic_render::{CanvasDesc, GPU, InstanceDesc3D, gpu_stats};

#[test]
fn create_and_delete_balances_out() {
    let mut gpu = match GPU::new_headless() {
        Ok(g) => g,
        Err(e) => {
            eprintln!("skipping: no headless GL context ({e:?})");
            return;
        }
    };
    // Fallback assets load from the workspace `assets/` dir and may be
    // missing when tests run from the crate dir, so only compare deltas.
    let base = gpu.stats();
    let tex = gpu.upload_gradient(&optic_core::Gradient::grayscale(), 16);
    assert_eq!(gpu_stats().textures, base.textures + 1);
    tex.delete();
    assert_eq!(gpu_stats(), base);

    let mesh = gpu.upload_mesh3d(&Mesh3DFile::cube(1.0)).unwrap();
    let after_mesh = gpu_stats();
    assert_eq!(after_mesh.vertex_arrays, base.vertex_arrays + 1, "{after_mesh}");
    assert!(after_mesh.buffers > base.buffers);

    let inst = InstanceDesc3D::from_positions(&[cgmath::Vector3::new(0.0, 0.0, 0.0)]).upload().unwrap();
    assert_eq!(gpu_stats().buffers, after_mesh.buffers + 1);

    let mut cdesc = CanvasDesc::new();
    cdesc.size = Size2D::new(64, 64);
    cdesc.color_formats = vec![ImgFormat::RGBA(8)];
    cdesc.depth = true;
    let canvas = gpu.upload_canvas(&cdesc).unwrap();
    let with_canvas = gpu_stats();
    assert!(with_canvas.framebuffers > base.framebuffers, "{with_canvas}");

    // Explicit delete must not double-free when the value is dropped: with a
    // second canvas alive, a double free would show up as one fbo too few.
    let other = gpu.upload_canvas(&cdesc).unwrap();
    let two = gpu_stats();
    canvas.delete();
    assert_eq!(gpu_stats().framebuffers, two.framebuffers - with_canvas.framebuffers + base.framebuffers);
    other.delete();
    inst.delete();
    mesh.delete();
    assert_eq!(gpu_stats(), base, "everything created here was deleted");
}
