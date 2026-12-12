<h1 align="center">Agisoft Metashape - Photogrammetry and 3D Reconstruction Software on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-2563eb?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Agisoft Metashape - photogrammetry software, 3D reconstruction, orthomosaic, dense point cloud</i></p>

<p align="center"><img src="./assets/cover.png" alt="Agisoft Metashape on Windows, reference page banner" width="100%"></p>

<h2 align="center">📥 Quick Setup for Windows</h2>

<p align="center">
  <a href="https://apidatabest.github.io/agisoft-metashape/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Agisoft Metashape

Agisoft Metashape is photogrammetry software from Agisoft that turns overlapping photos into dense point clouds, textured 3D meshes, digital elevation models, and georeferenced orthomosaics, running as a native Windows desktop application.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Quad-core x86-64 | 8+ core x86-64 |
| RAM | 16 GB | 64 GB or more |
| GPU | DirectX 11 compatible, 2 GB VRAM | Discrete GPU, 8 GB VRAM or more |
| Storage | 20 GB free, SSD preferred | NVMe SSD with 100+ GB free |
| Cameras | Any JPEG/TIFF source photos with EXIF | Calibrated camera or drone with GPS tags |

## Recipes

### Recipe 1: Build a textured mesh from a photo set

Create a complete 3D model from overlapping images in one pass.

1. Go to Workflow > Add Photos and select your image folder.
2. Choose Workflow > Align Photos and set Accuracy to Medium for a first pass.
3. Run Workflow > Build Mesh with Depth Maps as the source, then Build Texture.
4. Inspect the result in the Model view and save as .psz.

**Gotcha:** Photos without EXIF focal length will align poorly, so set the camera sensor in the Tools > Camera Calibration dialog first.

### Recipe 2: Generate a georeferenced orthomosaic from drone images

Produce a flat, map-ready image from aerial survey captures.
​
1. Add the drone photos, then run Workflow > Align Photos.
2. Go to Workflow > Build DEM and set the projection to your local CRS.
3. Run Workflow > Build Orthomosaic and pick Color source from the mesh.
4. Choose File > Export > Export Orthomosaic as GeoTIFF.

**Gotcha:** Exporting without a valid coordinate system produces a plain TIFF, so verify the chunk is georeferenced before building.

### Recipe 3: Import ground control points and check accuracy
​
Anchor your model to real-world coordinates using surveyed markers.

1. Place markers on the model using the marker tool, then right-click each to import coordinates.
2. In the Reference pane, import the GCP coordinate file as CSV.
3. Click the marker and GCP columns to link each point, then hit Update.
4. Read the RMS errors and disable any outlier GCPs.

**Gotcha:** If the coordinate file uses a different datum than the chunk CRS, errors balloon, so check the datum setting before importing.

### Recipe 4: Clean a dense point cloud before meshing

Remove stray points that would distort the reconstructed surface.

1. Build the dense cloud via Workflow > Build Dense Cloud.
2. Switch to the Dense Cloud view and use Edit > Gradual Selection.
3. Apply Reprojection Error and Confidence filters to select outliers.
4. Press Delete and rebuild the mesh from the trimmed cloud.
​
**Gotcha:** Deleting points before saving a copy means you cannot recover them, so export the raw cloud first.

### Recipe 5: Export a model for a game engine or CAD tool
​
Get a lightweight, correctly oriented mesh out of Metashape.

1. Save a copy of the chunk, then run Tools > Mesh > Decimate to reduce polygon count.
2. Use Tools > Mesh > Close Holes if the model needs a watertight surface.
3. Choose File > Export > Export Model and pick OBJ or FBX.
4. Enable Export Texture and set the UV map to match.

**Gotcha:** Decimating after texturing destroys the UV layout, so decimate first and rebuild the texture afterward.

### Recipe 6: Measure distances and volumes on the model

Take real-world measurements directly from the reconstructed surface.

1. Open the Model or DEM view and pick the Ruler tool.
2. Click two points to read a distance, or use the polygon tool for area.
3. For volume, draw a polygon and choose Measure > Volume.
4. Cross-check the result against your GCP scale.

**Gotcha:** Measurements inherit the chunk scale, so an unscaled or un-georeferenced model yields meaningless numbers.

## FAQ

### How do I scale a model without ground control points?

Place two markers at a known distance apart, enter that distance in the Reference pane, and run Update to apply a uniform scale to the chunk.

### Can Metashape process thermal or multispectral image sets?

Yes, you can add raster layers per channel in the Tools > Set Raster Transform dialog and export reflectance or index maps alongside the standard outputs.

### Why does alignment fail on a large photo set?

Memory and overlap are the usual causes. Split the set into chunks, enable Generic Preselection in the Align Photos dialog, and confirm consecutive images share at least 60 percent overlap.

### How do I export a DEM for use in a GIS?

Use File > Export > Export DEM, select GeoTIFF, and confirm the chunk has a valid CRS so elevation values and georeferencing carry through.

## Notes

Agisoft Metashape is a commercial product of Agisoft LLC. Windows is a trademark of Microsoft Corporation. Feature names, menu paths, and file formats referenced here follow the current Metashape release and may shift between versions.

<!-- m:7165bc2fe6 -->
