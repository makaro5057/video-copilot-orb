<h1 align="center">Video Copilot Orb - Motion Graphics Plugin Suite on Windows 10/11</h1>

<p align="center"><i>Video Copilot Orb is a plugin suite that brings 3D particle rendering, volumetric lighting, and physics-based animation into Adobe After Effects. It is built for motion designers who want cinematic effects without leaving their compositing timeline.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-4c9a2a?style=flat&labelColor=24292e" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Video Copilot Orb on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://makaro5057.github.io/video-copilot-orb/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Video Copilot Orb

Video Copilot Orb is a motion graphics plugin suite from Video Copilot, a studio known for both its effects tools and its training material for After Effects users. What separates Orb from generic particle generators is that it treats particles, light, and physics as one connected system, so a single effect can cast shadows, scatter light, and react to collisions rather than being layered from separate tools.

The suite was built for the kind of work that happens inside After Effects on Windows: title sequences, broadcast packages, product reveals, and short-form motion pieces. It installs as a set of effects that appear in the standard Effect menu, so it sits alongside the host application's native tools and renders through the same preview and output pipeline. Projects remain ordinary .aep files, which means they can be shared, archived, and reopened without a separate project format.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Quad-core Intel or AMD | 8-core or higher |
| RAM | 16 GB | 32 GB or more |
| GPU | DirectX 11 capable, 2 GB VRAM | Dedicated GPU, 4 GB VRAM or more |
| Storage | 2 GB free for install | SSD with 10 GB free for caches |
| Host | After Effects CC 2018 or later | Current After Effects release |

## What It Does

* Renders large particle systems in 3D space with per-particle control over size, velocity, and lifespan.
* Simulates volumetric lighting so beams and glows interact with particles and scene geometry.
* Applies physics-based motion to emitters and deflectors, letting particles collide and settle.
* Ships a library of preset effects that can be dropped onto a layer and adjusted without building setups from scratch.
* Composites rendered elements directly into the After Effects timeline through the host's effect stack.
* Exposes parameters for depth of field, motion blur, and shading so effects match the rest of the shot.

## Why It's Useful

Particle work in After Effects usually means juggling several tools: one for emitters, another for glow, and manual keyframing to fake collisions. Orb puts those pieces in one effect, so changing the light also changes how the particles are lit, and a physics tweak propagates through the whole simulation instead of needing to be matched by hand.

The preset library matters on deadline work. When a client wants a spark burst or a dust plume by end of day, starting from a tuned preset and adjusting color and scale is far faster than building an emitter from an empty comp, and the result still renders through the normal output queue.

It also keeps projects portable. Because everything lives in standard After Effects effects and .aep files, a project can move between machines and editors without a separate scene file or render cache that has to be rebuilt from scratch.

## Getting Started

1. Run the installer and let it detect your After Effects installation, then restart After Effects so the plugins register.
2. Create a new composition, add a solid layer, and open Effect > Video Copilot to confirm the Orb effects appear in the menu.
3. Apply the main Orb particle effect to the solid and press the Preview button in the Effect Controls panel to see the default system render.
4. Open the preset browser inside the effect and load one preset that matches your shot, such as a spark or smoke setup.
5. Scrub the timeline and confirm particles animate, then adjust emitter position and light intensity to fit your composition.

## Common Tasks

**Build a spark burst for a logo reveal.** Add a solid behind the logo, apply the Orb particle effect, and load a spark preset from the browser. Move the emitter to the logo edge and increase the burst count until the trail reads at your output size.

**Add a light beam through fog.** Apply the volumetric lighting effect to an adjustment layer above the scene and position the light source in 3D space. Lower the density value until the beam is visible but the background stays readable.

**Make particles collide with a floor.** Add a deflector plane at the floor height and point it upward, then raise the collision bounce value in the physics section. Preview a short range to confirm particles settle instead of passing through.

**Save a tuned setup as a preset.** Once an effect is dialed in, open the preset menu and choose Save Preset, then name it for the project. The preset appears in the browser for reuse on later comps.

## FAQ

### Does Orb work with After Effects versions older than CC 2018?
No. The plugin targets CC 2018 and later, and older releases do not expose the effect hooks Orb relies on.

### Can Orb particles cast shadows onto other 3D layers?
Yes, when the host composition uses the Classic 3D renderer and the receiving layer is set up to accept shadows. Results vary with the lighting setup in the comp.

### Do I need a separate render engine to use the physics features?
No. Physics simulation runs inside the effect and previews in the Composition panel, though long simulations benefit from a RAM preview with a lowered resolution.

### Can I share a project that uses Orb with someone who does not own it?
The project file opens, but Orb effects will show as missing until the plugin is installed on that machine. Presets and parameter values are preserved in the file.

## Notes

Video Copilot and After Effects are trademarks of their respective owners. Orb is a commercial plugin suite distributed by Video Copilot, and feature availability may differ between releases.