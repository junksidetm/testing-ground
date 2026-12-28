// Copyright 2026 Abhijeet Yadav (mrdarksidetm)
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod db;

use app::BookwormApp;
use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Bookworm")
            .with_inner_size([1024.0, 680.0])
            .with_min_inner_size([640.0, 420.0]),
        // Use OpenGL (glow) instead of wgpu/Vulkan for reliable, low-RAM
        // rendering on older GPUs such as Intel Haswell HD Graphics 4400.
        renderer: eframe::Renderer::Glow,
        vsync: true,
        multisampling: 0,
        ..Default::default()
    };

    eframe::run_native(
        "Bookworm",
        options,
        Box::new(|cc| Ok(Box::new(BookwormApp::new(cc)))),
    )
}
