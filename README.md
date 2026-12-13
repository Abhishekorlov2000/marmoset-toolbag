<h1 align="center">Marmoset Toolbag - Real-Time Render and Texture Baking Suite for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-ff8c00?style=flat&labelColor=24292e" alt="Release v1.0"></p>

<p align="center"><i>Marmoset Toolbag - PBR baking, material authoring, real-time renderer</i></p>

<p align="center"><img src="./assets/cover.png" alt="Marmoset Toolbag on Windows, reference page banner" width="100%"></p>

<h2 align="center">▶️ Setup Button</h2>

<p align="center">
  <a href="https://abhishekorlov2000.github.io/marmoset-toolbag/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Marmoset Toolbag

Marmoset Toolbag is a real-time rendering, PBR material authoring, and texture baking toolkit from Marmoset LLC. It runs natively on Windows and is used by 3D artists and game studios to preview scenes and bake maps such as normal and ambient occlusion.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Quad-core Intel or AMD | 8-core Intel or AMD, 3.0 GHz+ |
| RAM | 8 GB | 16 GB or more |
| GPU | DirectX 11 capable, 2 GB VRAM | DirectX 12 capable, 8 GB VRAM |
| Storage | 2 GB for install | SSD with 10 GB+ for scene and bake caches |
| Output | 1080p display | Color-calibrated display for texture review |

## Recipes

### Recipe 1: Bake a normal map from a high-poly to a low-poly mesh

Transfer surface detail from a sculpt onto a game-ready mesh.

1. Open the Bake project and load the high-poly and low-poly meshes into the Bake Project object list.
2. Assign the low-poly as the bake target and the high-poly as the source under each baker's settings.
3. Set the output resolution and padding in the Output panel, then pick Normal as the bake type.
4. Click Bake and review the result in the preview to check for cage misses.

**Gotcha:** A cage that is too tight causes ray misses around hard edges; expand the cage offset before re-baking.

### Recipe 2: Author a PBR material with layered maps

Build a metal-and-paint material and preview it in real time.
​
1. Create a new material in the Materials panel and open the Material Editor.
2. Load albedo, roughness, metallic, and normal maps into their respective slots.
3. Add a paint layer and adjust its fill color, roughness, and metalness values.
4. Save the material to the project library for reuse across scenes.

**Gotcha:** Normal maps imported without the correct tangent space setting render inverted detail; match the tangent basis to your source app.

### Recipe 3: Set up an HDRI sky and camera for a presentation render

Produce a turntable-ready scene with studio lighting.

1. Add a Sky object from the Objects menu and load an HDR file into its sky slot.
2. Set the sky brightness and rotation until the model reads cleanly.
3. Create a camera, frame the subject, and enable depth of field if needed.
4. Render a still from the Render menu and save it as PNG or EXR.

**Gotcha:** Very bright HDRIs clip highlights with default exposure; lower the sky intensity or adjust the camera's exposure before rendering.
​
### Recipe 4: Import an FBX with multiple materials intact

Bring in a production mesh without losing shader assignments.

1. Use File > Import and select the FBX file.
2. In the import dialog, keep the material and texture copy options enabled.
3. Confirm the axis and scale settings match your DCC export.
4. Check the Materials panel to verify each slot assigned correctly.

**Gotcha:** FBX files exported with relative texture paths fail to find maps; use absolute or copied paths in the export settings.

### Recipe 5: Export baked maps at a target resolution

Write out textures sized for your game engine's specs.

1. Open the Output panel within the Bake project.
2. Set the resolution, bit depth, and file format for each map.
3. Choose the output folder and confirm per-map naming.
4. Run the bake again to write the configured outputs.

**Gotcha:** Maps bake at the Output panel resolution, not the viewport size; changing resolution after baking requires a re-bake.

### Recipe 6: Set up a turntable animation render

Export a rotating presentation clip of the finished model.

1. Create a camera and place a turntable pivot at the model's center.
2. Keyframe the turntable rotation over the desired frame range.
3. Open the Render settings and choose the animation output format.
4. Render the sequence to a folder and assemble it in your video tool.

**Gotcha:** Long turntables with motion blur and high samples can exceed VRAM; reduce samples or split the render into frame ranges.

## FAQ

### How does Toolbag handle texture baking for multiple maps at once?
The Bake project can run several bakers in one pass, including normal, ambient occlusion, curvature, and position maps. Each baker has its own settings and output slot, and all run against the same mesh pair.

### Can I use custom shaders inside Toolbag?
Toolbag supports its own shader system in the Material Editor, and you can import custom shader definitions where supported. Most artists work with the built-in PBR shader and layered material nodes.

### Where does Toolbag save bake projects and scenes?
Projects save as .tbscene files, and bake setups save as .tbbake. Keep them on local storage; network paths can slow bake output and cause write failures on some setups.

### Does Toolbag support scripting or batch baking?
A command-line interface allows headless baking and rendering, which studios use in build pipelines. You can point it at a saved bake file and output folder to run without opening the UI.

## Notes

Marmoset Toolbag and the Marmoset name are trademarks of Marmoset LLC. Windows is a trademark of Microsoft Corporation. Feature names, file formats, and interface locations referenced here reflect recent Toolbag releases and may differ across versions.

<!-- m:c0cd8be97e -->

