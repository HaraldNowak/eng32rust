# Agent Architecture & Testing Guide: Low-Memory Rust + `wgpu` (v31+) on Jetson Orin Nano (8GB)

## 1. Environment & Build Constraints (CRITICAL)
You are running on an **NVIDIA Jetson Orin Nano (ARM64 Ubuntu, 8 GB unified CPU/GPU RAM)**.
- **NEVER** run unbounded `cargo build` or `cargo test` commands with default parallelism, as linking (`ld`) will trigger the Linux OOM killer.
- **ALWAYS** use `cargo check --tests` for fast syntax/type/borrow-checker verification before linking binaries.
- When compiling or running tests, **ALWAYS** constrain parallel jobs (`-j 2`) and target specific lightweight test binaries rather than building the entire workspace at once.

### Verified `~/.cargo/config.toml` Setup
The local environment uses `clang` + the low-memory `mold` linker and caps build threads at 2:
```toml
[build]
jobs = 2

[target.aarch64-unknown-linux-gnu]
linker = "clang"
rustflags = ["-C", "link-arg=-fuse-ld=mold"]
```

---

## 2. Workspace Architecture: Mirroring the C++ Render Abstraction
The original C++ engine already separates core engine logic from its rendering abstraction layer. Mirror this boundary cleanly in Rust so 80%+ of unit tests run on the CPU with **zero GPU or windowing overhead**:

1. **`engine-core` (Pure Rust Library)**
   - Ports the C++ core logic: math, ECS, physics, state machines, asset/level loaders, and game loop ticks.
   - **Rule:** Must have **zero** dependencies on `winit`, `wgpu`, X11, or Wayland.
   - Tested via standalone Rust unit tests (`cargo test -p engine-core -j 2`) using deterministic assertions, invariants, and synthetic test scenes (do **not** modify the original C++ engine to generate external parity dumps).

2. **`engine-render` (Rust `wgpu` Implementation of the C++ Render Layer)**
   - Implements the engine's existing abstract render interface using **`wgpu` (v31+)** (which maps natively to **Vulkan** on this Jetson's `NVIDIA Tegra Orin (nvgpu)` hardware and **DirectX 12** on Windows).
   - **Rule:** Never couple the `wgpu` renderer directly to `winit::Window`. Inject a `wgpu::Device`, `wgpu::Queue`, and target `wgpu::TextureView` into the render backend so it works identically for both live desktop windows and headless offscreen tests.

---

## 3. Native Headless Offscreen Rendering (`wgpu` 31+ -> PNG)
Do **not** install or launch Chromium, Xvfb, or desktop window managers to test 3D rendering. Use `wgpu` directly in headless mode (`compatible_surface: None`) to render frames to an offscreen `wgpu::Texture`, copy pixels back to CPU memory, and save a PNG for automated verification.

### Important `wgpu` 31+ API Notes (Do Not Use Outdated `wgpu` 0.19/24 Syntax)
- `wgpu::Instance::new(...)` takes `InstanceDescriptor` **by value** (not `&InstanceDescriptor`).
- `InstanceDescriptor` does **not** implement `Default`; use `wgpu::InstanceDescriptor::new_without_display_handle()` for headless initialization.
- `RequestAdapterOptions` requires `apply_limit_buckets: false`.
- `adapter.request_device(&wgpu::DeviceDescriptor::default())` takes 1 argument (no `trace_path` `None` parameter).
- `device.poll(wgpu::PollType::Wait)` replaces legacy `Maintain::Wait`.

### Required Dependencies (`Cargo.toml`)
```toml
[dependencies]
wgpu = "31.0"
pollster = "0.4"
image = { version = "0.25", default-features = false, features = ["png"] }
bytemuck = { version = "1.16", features = ["derive"] }
```

### Reference Headless Harness (`tests/headless_render.rs`)
Use this pattern to drive the ported render layer offscreen on the Orin Nano GPU:

```rust
pub struct HeadlessRenderer {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub width: u32,
    pub height: u32,
}

impl HeadlessRenderer {
    pub fn new(width: u32, height: u32) -> Self {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::VULKAN,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });

        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: None, // Headless: no window required
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        }))
        .expect("Failed to find Vulkan adapter on Jetson");

        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor::default(),
        ))
        .expect("Failed to create wgpu device");

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Headless Render Target"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

        Self { device, queue, texture, view, width, height }
    }

    pub fn save_png(&self, path: &str) {
        let bytes_per_pixel = 4;
        let unpadded_bytes_per_row = self.width * bytes_per_pixel;
        let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let padded_bytes_per_row = (unpadded_bytes_per_row + align - 1) & !(align - 1);

        let buffer_size = (padded_bytes_per_row * self.height) as wgpu::BufferAddress;
        let output_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Readback Buffer"),
            size: buffer_size,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &output_buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_bytes_per_row),
                    rows_per_image: Some(self.height),
                },
            },
            wgpu::Extent3d {
                width: self.width,
                height: self.height,
                depth_or_array_layers: 1,
            },
        );
        self.queue.submit(Some(encoder.finish()));

        let buffer_slice = output_buffer.slice(..);
        buffer_slice.map_async(wgpu::MapMode::Read, |_| {});
        let _ = self.device.poll(wgpu::PollType::Wait);

        let data = buffer_slice.get_mapped_range();
        let mut raw_pixels = Vec::with_capacity((unpadded_bytes_per_row * self.height) as usize);
        for chunk in data.chunks(padded_bytes_per_row as usize) {
            raw_pixels.extend_from_slice(&chunk[..unpadded_bytes_per_row as usize]);
        }
        drop(data);
        output_buffer.unmap();

        image::save_buffer(
            path,
            &raw_pixels,
            self.width,
            self.height,
            image::ColorType::Rgba8,
        )
        .expect("Failed to write PNG output");
    }
}
```

---

## 4. Agent Verification Workflow (Step-by-Step)
Whenever you port or modify a module, follow this exact verification sequence:

1. **Fast Static Check:**
   Run `cargo check --workspace --tests` to catch compiler, type, and borrow-checker errors without invoking the linker.
2. **Core Logic Unit Tests:**
   Run `cargo test -p engine-core -j 2` using self-contained Rust unit tests (e.g., transform math invariants, physics step stability, asset parser round-trips, and mock render-command assertions).
3. **Shader Validation (`naga`):**
   Verify that all translated WGSL shaders compile cleanly via `wgpu::Device::create_shader_module` in a lightweight test before building full scene pipelines.
4. **Headless Visual Smoke Test:**
   Run targeted offscreen tests at low resolution (e.g., `256x256` or `512x512` for speed and low memory) via:
   `cargo test -p engine-render --test headless_render -j 2`
   - Feed a minimal test scene through the ported render layer into `HeadlessRenderer`.
   - Assert programmatically that `output.png` contains expected non-background pixel coverage (verifying geometry, buffers, and shaders drew properly).
   - Optionally pass `output.png` to a vision-capable LLM for visual sanity checks.
