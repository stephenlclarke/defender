use std::{
    fs::{self, File},
    path::Path,
};

use anyhow::Context;
use defender::{
    Color, RenderLayer, RenderScene, SceneSprite, SpriteId, SurfaceSize, render_scene_to_rgba,
};

fn main() -> anyhow::Result<()> {
    let mut scene = RenderScene::empty(0, SurfaceSize::new(16, 16));
    scene.clear_color = Color::from_rgba(0, 0, 0, 255);
    scene.sprites.push(SceneSprite {
        sprite: SpriteId::ENEMY_LANDER,
        layer: RenderLayer::Objects,
        position: [3.0, 4.0],
        size: [10.0, 8.0],
        tint: Color::WHITE,
    });

    for (name, size) in [("defender.png", 1024), ("window.png", 256)] {
        let path = Path::new("assets/icons").join(name);
        fs::create_dir_all(path.parent().context("icon output directory")?)?;
        let raster = render_scene_to_rgba(&scene, SurfaceSize::new(size, size))?;
        let mut encoder = png::Encoder::new(File::create(&path)?, size, size);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header()?.write_image_data(raster.pixels())?;
        println!("wrote {}", path.display());
    }
    Ok(())
}
