<h1 align="center">Hofa Iq Series - Modular Acoustic Treatment Planner for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-1f6feb?style=flat&labelColor=161b22" alt="Version 2026.1"></p>

<p align="center"><i>Hofa Iq Series - acoustic treatment, broadband absorber, diffusion panel, bass trap</i></p>

<p align="center"><img src="./assets/cover.png" alt="Hofa Iq Series on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ Get Started on Windows</h2>

<p align="center">
  <a href="https://bytecool2.github.io/hofa-iq-series/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Hofa Iq Series

Hofa Iq Series is a modular acoustic treatment system from Hofa for planning broadband absorption, diffusion, and bass trapping in home and project studios. It runs as a Windows desktop application for laying out panel positions and coverage across a room.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 1.8 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB |
| GPU | DirectX 11 integrated graphics | Dedicated GPU, 2 GB VRAM |
| Storage | 500 MB free space | 1 GB SSD free space |
| Room model | Single rectangular room | Multi-zone room with ceiling height map |

## Recipes

### Recipe 1: Set up a room model from scratch

Define the room shell before placing any treatment modules.
​
1. Open **File > New Room** and choose units (metric or imperial).
2. Enter length, width, and ceiling height in the **Room Dimensions** panel.
3. Drag wall handles to mark doors and windows on the plan view.
4. Click **Apply** to lock the shell and enable the module palette.

**Gotcha:** Changing dimensions after modules are placed keeps their absolute positions, so re-check panel spacing.

### Recipe 2: Place broadband absorbers on first reflection points

Cover the side wall reflection zones for the listening position.

1. Select the **Absorber** module from the palette and pick a panel size.
2. Enable **Mirror Points** overlay to display first reflection markers.
3. Click each marker to drop an absorber, then rotate it with the **R** key.
4. Set the mounting offset in the **Properties** panel (wall gap in mm).

**Gotcha:** Reflection markers assume a fixed listening position, so move the listener marker first if your desk changes.

### Recipe 3: Add bass traps to the front corners

Treat low-frequency buildup in the vertical corners behind the monitors.

1. Switch to the **Bass Trap** tab in the module palette.
2. Choose a corner model (triangular or soffit) and enter the trap depth.
3. Snap traps into the left and right front corners using the **Corner Snap** toggle.
4. Use **Coverage View** to confirm stacked coverage floor to ceiling.
​
**Gotcha:** Traps shorter than the wall height leave an untreated gap that shows up in the coverage view.

### Recipe 4: Distribute diffusion panels on the rear wall

Add scattering behind the mix position without over-absorbing the room.
​
1. Choose the **Diffuser** module and set the operating frequency band.
2. Draw a rear-wall array using **Array Tool** with the row and column counts.
3. Set the array spacing to match the diffuser's recommended pitch.
4. Toggle **Balance Meter** to compare absorption versus diffusion ratios.

**Gotcha:** Placing diffusers closer than the minimum listening distance smears the image, so respect the spacing hint.

### Recipe 5: Export a panel cut list and room report

Generate build documents for ordering or DIY fabrication.

1. Open **File > Export > Cut List (CSV)** and pick the modules to include.
2. In **Export Room Report**, select PDF and enable the plan and elevation views.
3. Choose the output folder and confirm the sheet size for the PDF.
4. Open the CSV in a spreadsheet to verify quantities and panel dimensions.

**Gotcha:** Modules marked as hidden in the layer panel are excluded from both exports by default.

### Recipe 6: Save and reuse a treatment layout as a template

Create a starting point for rooms with the same geometry.

1. Finish the layout, then go to **File > Save as Template**.
2. Name the template and tick **Include module properties**.
3. In a new project, open **File > New from Template** and pick the saved file.
4. Adjust the room dimensions and let the modules reflow to the new shell.

**Gotcha:** Templates store absolute coordinates, so scaled rooms need a manual pass over corner and wall placements.

## FAQ

### Can I model a room that is not a simple rectangle?
​
Yes. The room editor supports L-shaped and multi-zone plans, plus sloped ceilings entered as height maps in the dimensions panel.

### Does the app calculate reverberation time for my layout?

The **Coverage View** and **Balance Meter** summarize absorption and diffusion per surface. Full RT60 values require entering surface materials on each wall.

### What file formats can I export?

Cut lists export as CSV, room reports as PDF, and plan views as PNG. Templates save in the native Hofa project format.

### Can I compare two treatment variants side by side?

Duplicate the project with **File > Save As**, change the modules in the copy, then switch between windows to compare coverage views.

## Notes

Hofa Iq Series is a product of Hofa. Windows is a trademark of Microsoft Corporation. Module names, dialogs, and export options described here follow the current release and may differ in older builds.

<!-- m:674286f9f9 -->
