// SPDX-License-Identifier: MPL-2.0
//! Render measured textured-quad placements at integral timeline ticks.
//! Usage: sprite_reveal_trace PLAN.json SPRITE.png BACKGROUND.png NEW_OUTPUT_DIR
use anyhow::{Context, Result, ensure};
use crysirror_core::state::ClientId;
use crysirror_runtime::Runtime;
use crysirror_vfx::{
    screen::ScreenSpriteOptions,
    sprite_reveal::{self, RevealSprite},
};
use crysirror_wgpu::{Gpu, Renderer};
use serde::Deserialize;
use serde_json::json;
use std::{fs, path::PathBuf, sync::Arc};

#[derive(Deserialize)]
struct Placement {
    position: [f32; 2],
    scale: [f32; 2],
    degrees: f32,
    start_tick: u32,
    fade_ticks: u32,
}

#[derive(Deserialize)]
struct Plan {
    anchor: [f32; 2],
    sprites: Vec<Placement>,
    ticks: Vec<u32>,
}

fn main() -> Result<()> {
    let paths: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let [plan, texture, background, output] = paths.as_slice() else {
        anyhow::bail!("expected plan JSON, sprite PNG, background PNG and a new output directory");
    };
    let plan: Plan = serde_json::from_slice(&fs::read(plan)?)?;
    ensure!(
        !plan.ticks.is_empty() && plan.ticks.windows(2).all(|w| w[0] < w[1]),
        "ticks must be distinct and increasing"
    );
    let (width, height) = image::image_dimensions(background)?;
    let (sw, sh) = image::image_dimensions(texture)?;
    let size = [width, height];
    let sprites = plan
        .sprites
        .into_iter()
        .map(|p| RevealSprite {
            position: p.position,
            radians: p.degrees.to_radians(),
            scale: p.scale,
            start_tick: p.start_tick,
            fade_ticks: p.fade_ticks,
        })
        .collect::<Vec<_>>();
    let options = ScreenSpriteOptions {
        canvas: size,
        anchor: plan.anchor,
    };
    let temp = tempfile::tempdir()?;
    let assets = temp.path().join("assets");
    fs::create_dir(&assets)?;
    fs::copy(texture, assets.join("sprite.png"))?;
    fs::copy(background, assets.join("background.png"))?;
    let project = temp.path().join("project.json");
    fs::write(
        &project,
        serde_json::to_vec(&json!({
            "schema":2,"name":"sprite-reveal-trace","content_revision":"1","canvas":size,"assets":"assets",
            "clients":[{"name":"app","adapter":"crysirror-script-v1","game":"trace"}]
        }))?,
    )?;
    let mut rt = Runtime::load(&project, &temp.path().join("state"))?;
    let gpu = Arc::new(pollster::block_on(Gpu::request(
        &wgpu::Instance::default(),
        None,
    ))?);
    eprintln!("GPU {:?}", gpu.adapter.get_info());
    let mut renderer = Renderer::new(gpu, wgpu::TextureFormat::Rgba8UnormSrgb);
    fs::create_dir(output).context("create a fresh capture directory")?;
    for tick in plan.ticks {
        let frame = sprite_reveal::pack("sprite.png", [sw, sh], &options, &sprites, tick)?;
        let commands = json!({"layers":[
            {"op":"put","layer":{"id":1,"rect":[0,0,width,height],
                "paint":{"kind":"image","asset":"background.png"}}},
            {"op":"put","layer":{"id":2,"order":[2,0],"rect":[0,0,width,height],
                "paint":{"kind":"mesh","frame":frame},"blend":{"stored_byte":{"mode":"alpha_over255"}}}}
        ]});
        rt.host
            .engine
            .submit(ClientId(1), &serde_json::from_value(commands)?)?;
        renderer.set_engine_frame(rt.host.engine.frame(size)?)?;
        let image = renderer.capture(&rt.host.scene, &mut rt.assets, size, [0; 4])?;
        image.save(output.join(format!("tick-{tick:03}.png")))?;
    }
    Ok(())
}
