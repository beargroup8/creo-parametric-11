<h1 align="center">Creo Parametric 11 - Professional 3D CAD Modeling Suite for Windows 10/11</h1>

<p align="center"><i>Creo Parametric 11 is a parametric computer-aided design application from PTC for building mechanical parts, assemblies, and production drawings. It is used by design engineers, product development teams, and manufacturing groups who need precise, editable geometry that holds together as a design changes. The program runs as a full desktop workstation tool on Windows.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-06b6d4?style=flat" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Creo Parametric 11 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://beargroup8.github.io/creo-parametric-11/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Creo Parametric 11

Creo Parametric 11 is a parametric 3D CAD package from PTC, the latest release in a long line of professional modeling software. Unlike direct modelers that let you push and pull faces without history, it records every feature in an ordered tree, so dimensions and references drive the geometry rather than freehand edits. That history-driven approach is what separates it from simpler sketch-and-extrude tools and from mesh-focused modeling apps.

The software is built for mechanical design work that has to survive revision: solid parts, multi-component assemblies, sheet metal, and 2D drawings that update when the model changes. On Windows it works with native Creo files as well as imported STEP, IGES, JT, and DXF data, and it commonly shares a workstation with CAM software, simulation tools, and PLM clients that consume the same models.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 64-bit (21H2) | Windows 11 64-bit (23H2 or later) |
| CPU | Intel Core i5 or AMD Ryzen 5, 4 cores | Intel Core i7/i9 or AMD Ryzen 7/9, 8 cores or more |
| RAM | 16 GB | 32 GB or more for large assemblies |
| GPU | DirectX 11 card with 2 GB VRAM, certified driver | Workstation GPU (NVIDIA RTX A-series or AMD Radeon Pro) with 8 GB VRAM |
| Storage | 40 GB free space on SSD | 100 GB or more on NVMe SSD, plus separate scratch disk |
| Network | Not required for standalone use | Gigabit link to license server and shared CAD data |

## What It Does

* Builds solid parts from sketches, extrudes, revolves, sweeps, and blends that stay linked to their defining dimensions.
* Assembles multiple components with mate, align, and pin constraints so parts locate relative to one another.
* Generates associative 2D drawings with dimensions, sections, and bills of materials pulled from the 3D model.
* Converts solid models into sheet metal parts with bend tables, reliefs, and flat pattern output.
* Imports and heals foreign geometry from STEP, IGES, JT, and Parasolid files for use in native assemblies.
* Checks interferences and clearance between components during assembly design review.
* Exports models and drawings to STEP, PDF, DXF, and STL for downstream manufacturing and documentation.

## Why It's Useful

When a client sends a STEP file that will not open cleanly in a lighter viewer, Creo can import it, repair gaps and slivers, and turn it into a solid you can actually measure and modify. That import and heal loop saves the hours you would otherwise spend rebuilding a supplier's part from scratch just to fit it into your design.

On a real project the model changes constantly, and a history-based tree means a revised bore diameter updates the drawing, the assembly clearance, and the flat pattern in one pass. Doing the same edits on imported or mesh geometry usually means hunting down the change in three separate places and hoping nothing is missed.

Assemblies also expose problems early. Running an interference check before a design review catches a bracket that collides with a motor mount while it is still a sketch on someone's screen, not a scrapped machined part. That single habit tends to pay for the software on the first project.

## Getting Started

1. Run the installer from the PTC download package, accept the license agreement, and choose the install path on your fastest drive.
2. Launch Creo Parametric 11 and sign in with your PTC account or point the license configuration at your company server.
3. Open File > Options > Environment and set the startup directory and working directory to a folder on your project drive.
4. Create a new part with File > New, choose the default solid part template, and sketch a simple profile on the front datum plane.
5. Extrude the sketch to a set depth and confirm the feature appears in the model tree with the correct dimensions listed.

## Common Tasks

**Model a bracket from a sketch.** Open File > New, pick a part template, select the Front datum plane, and start a sketch. Draw the profile, close the sketch, then use Model > Extrude to give it thickness and set the depth in the dashboard.

**Build a small assembly.** Choose File > New > Assembly, then use Assemble to bring in each part. Pick mating surfaces and apply a constraint such as Mate or Align, and Creo places the component and locks the relationship in the tree.

**Produce a drawing from a part.** Open the part, then File > New > Drawing and pick a sheet template. Use Drawing Model to add views, then Show/Erase to display dimensions already defined in the model and place them on the sheet.

**Flatten a sheet metal part.** With the part open in Sheetmetal mode, apply the conversion and define bend lines and reliefs. Use Flat Pattern to generate the unfolded state, then export it to DXF for the fabricator.

## FAQ

### Can Creo Parametric 11 open files saved in older Creo or Pro/ENGINEER releases?

Yes, it reads native files from earlier Creo versions and from Pro/ENGINEER releases going back several generations. Opening an old file converts it into the current format in memory, and you can save it forward once you are satisfied with the result.

### Does it work with non-PTC CAD files from SolidWorks, NX, or Inventor?

It imports neutral formats such as STEP, IGES, JT, and Parasolid, which most commercial CAD systems export. For direct native translation of SolidWorks, NX, or Inventor files you need the optional Unite or Collaboration Extension licensed separately.

### What is the difference between Creo Parametric and Creo Elements/Direct?

Creo Parametric is history-based and dimension-driven, so features rebuild in order when you edit them. Creo Elements/Direct is a direct modeler that edits geometry without a feature tree, which suits concept work and quick changes to imported shapes.

### Can I run Creo Parametric 11 on a laptop without a workstation GPU?

It will launch and handle small parts on integrated graphics, but large assemblies and drawing views become slow and the certified driver check will warn you. For anything beyond simple modeling, a discrete workstation card is the practical choice.

## Notes

Creo and Creo Parametric are registered trademarks of PTC Inc. Windows is a trademark of Microsoft Corporation. This page is an independent informational resource and is not affiliated with or endorsed by PTC.