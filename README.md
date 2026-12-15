<h1 align="center">Quixel Megascans - 3D Scan Asset Library on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-2ea44f?style=flat&labelColor=161b22" alt="Version 2026"></p>

<p align="center"><i>Quixel Megascans - photogrammetry assets, PBR surface scans, 3D plant models, film and game props</i></p>

<p align="center"><img src="./assets/cover.png" alt="Quixel Megascans on Windows, reference page banner" width="100%"></p>

<h2 align="center">💾 Open the Setup Guide</h2>

<p align="center">
  <a href="https://dineshmoore.github.io/quixel-megascans/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added 4K and 8K texture download presets for Unreal Engine, Blender, and Maya export targets in the asset detail panel.
* Fixed a bug where Bridge would lose the active project selection after switching between Surface and Foliage tabs.
* Improved local cache indexing so libraries above 200 GB scan in roughly half the time on cold start.
* Removed the legacy 2K-only download toggle; resolution selection now lives in the Export Settings dialog.
* Updated the bundled Bridge launcher to 1.9.4, which adds resumable downloads for interrupted asset transfers.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-18 | 4K/8K export presets, cache indexing speedup, resumable downloads |
| 2026.1 | 2026-01-14 | Foliage tab fixes, new plant scan batch, Bridge 1.9.2 |
| 2025.4 | 2025-11-06 | Surface decal library, faster thumbnails, plugin stability fixes |
| 2025.3 | 2025-09-22 | UE 5.5 plugin support, path fixes, duplicate asset handling |
| 2025.2 | 2025-08-05 | Library sync overhaul, cache cleanup tool, minor UI changes |

## Core features

* Browse scanned surfaces, plants, and props by category, biome, or material type inside Bridge.
* Download meshes and textures at 2K, 4K, or 8K resolution with automatic LOD generation.
* Export directly to Unreal Engine, Blender, Maya, 3ds Max, and Houdini with per-target presets.
* Apply scanned surfaces as PBR materials with albedo, normal, roughness, and displacement maps.
* Keep a local library cache that syncs with cloud assets and flags missing or outdated files.
* Batch import selected assets into an open project without leaving the library view.
* Preview assets with real-time lighting and tiling before committing to a download.

## Migration from previous versions
​
Version 2026.2 changes where downloaded assets live by default and drops the legacy 2K-only download toggle. Existing projects that reference assets by absolute path will still resolve, but new downloads will go to the updated library folder unless you change it in Preferences. The old Settings panel has been merged into a single Preferences window under Edit.

Before upgrading, open Bridge, go to Preferences, and export your asset and project settings to a backup JSON file. After installing 2026.2, use Import Settings in the new Preferences window to restore that file, then run Library Check from the Tools menu to relink any assets whose paths changed. Keep the previous version's library folder until the check completes.

## FAQ

### Does Bridge need to stay open to download assets?

No. Downloads continue in the background after the window is closed, and Bridge resumes interrupted transfers the next time it starts.

### Can I use Megascans assets in commercial projects?

Yes. Assets downloaded under an active subscription or an Epic account entitlement may be used in commercial work under the Quixel license terms.
​
### How do I switch between 2K, 4K, and 8K for a single asset?

Open the asset detail panel, choose the resolution in Export Settings, and re-download. Only the selected resolution is stored in the local cache.

### Why do some plants appear without LODs after export?

Foliage assets generate LODs only when the Foliage preset is selected. Pick that preset in the export dialog and re-import.

## Notes

Quixel Megascans and Bridge are trademarks of Epic Games. Asset licensing and availability are governed by Epic's terms. Windows is a trademark of Microsoft Corporation. Version numbers and dates listed here describe the Bridge desktop release cycle.

<!-- m:3d90e949dc -->
