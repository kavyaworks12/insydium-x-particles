<h1 align="center">Insydium X Particles - Particle Simulation Plugin for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-2563eb?style=flat&labelColor=1f2328" alt="Version v1.0"></p>

<p align="center"><i>Insydium X Particles - particle simulation, fluid dynamics, GPU caching, Cinema 4D plugin</i></p>

<p align="center"><img src="./assets/cover.png" alt="Insydium X Particles on Windows, reference page banner" width="100%"></p>

<h2 align="center">💾 Install Guide for Windows 10/11</h2>

<p align="center">
  <a href="https://kavyaworks12.github.io/insydium-x-particles/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## About Insydium X Particles
​
Insydium X Particles is a particle simulation plugin for Cinema 4D on Windows, developed by Insydium. It covers emitter-based particle systems, fluid dynamics, and GPU-accelerated caching for motion graphics and VFX work inside the Cinema 4D viewport and render pipeline.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Quad-core Intel or AMD | 8-core or higher |
| RAM | 16 GB | 32 GB or more |
| GPU | OpenGL 4.1 capable, 4 GB VRAM | CUDA-capable NVIDIA, 8 GB VRAM or more |
| Storage | 20 GB free for cache and assets | SSD with 100 GB free |
| Host app | Cinema 4D R21 or newer | Cinema 4D 2024 or newer |

## Recipes

### Recipe 1: Emit particles from a polygon selection

Set up a basic emitter driven by a face selection on a mesh.

1. Select the mesh and choose the faces to emit from in Polygon mode.
2. Add an X-Particles Emitter and set Emission Type to Object.
3. Drag the mesh into the Object field and enable Use Selection.
4. Set Birthrate and Speed in the Emitter's Emission tab, then play the timeline.
​
**Gotcha:** The selection is stored by index, so editing topology after assigning the emitter can shift which faces emit.

### Recipe 2: Cache a simulation to disk before rendering
​
Bake a particle sim so frames render identically on every pass.

1. Open the X-Particles Cache menu and choose Add Cache.
2. Set the frame range and cache folder on a fast local drive.
3. Click Build Cache and wait for the progress bar to finish.
4. Switch the Cache mode to Playback and scrub the timeline to verify.

**Gotcha:** Cache files are tied to the scene's frame rate, so changing FPS after baking invalidates the cache.

### Recipe 3: Run a fluid simulation with the FLIP solver

Create a fluid setup that pours and settles under gravity.

1. Add an X-Particles Fluid emitter and place it above a Collider object.
2. In the Fluid settings, choose the FLIP solver and set Resolution.
3. Add a Gravity modifier and increase Substeps for stability.
4. Bake the cache, then render a still to check splash detail.

**Gotcha:** Low substeps plus high velocity causes volume loss, so raise substeps before raising resolution.

### Recipe 4: Enable GPU caching for a heavy scene

Move simulation caching to the GPU to shorten bake times.

1. Open Preferences, then the X-Particles GPU tab.
2. Enable GPU Caching and confirm the detected CUDA device.
3. Rebuild the scene cache from the Cache menu.
4. Compare bake duration against the previous CPU run.

**Gotcha:** GPU caching needs a CUDA-capable NVIDIA card, so AMD and integrated GPUs fall back to CPU silently.

### Recipe 5: Control particle color with a Data Mapping modifier

Drive particle color from speed or age for a gradient look.

1. Add a Data Mapping modifier under the emitter and choose Color mode.
2. Set the Source to Speed and define low and high color stops.
3. Enable Color in the emitter's Display settings to preview.
4. Assign a material or use the Color channel in the render output.

**Gotcha:** Color data only appears in renders if the renderer reads particle color, so check the shader setup first.

### Recipe 6: Export particles as an Alembic file

Hand off a baked sim to another DCC or renderer.

1. Right-click the emitter in the Object Manager and choose X-Particles Tags, then Alembic Export.
2. Select the frame range and the cache you want to export.
3. Choose the output path and set the Alembic file name.
4. Click Export and verify the file loads in the target application.

**Gotcha:** Alembic export flattens modifiers, so export only after the cache is final.

## FAQ

### Can X-Particles run without a CUDA GPU?

Yes. Simulation and caching work on the CPU; GPU caching is optional and requires a CUDA-capable NVIDIA card.

### Which Cinema 4D versions support X-Particles?

Current builds target Cinema 4D R21 and newer on Windows, with the latest features tuned for recent releases.

### Does X-Particles cache work across machines?

Cache folders can be copied to another Windows machine running the same Cinema 4D and plugin version.

### Can I render X-Particles with third-party renderers?

Yes, cached simulations render through supported engines such as Redshift, Octane, and Arnold when particle export is enabled.

## Notes

Insydium X Particles is a commercial plugin by Insydium Ltd. Cinema 4D is a trademark of Maxon. NVIDIA and CUDA are trademarks of NVIDIA Corporation. Feature availability and performance depend on your Cinema 4D release, plugin build, and hardware configuration.

<!-- m:6bc77be5db -->

