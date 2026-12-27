# Wall Mounts for SolidCraft

![Wall Mounts overview](images/workshop-card.png)

**One plugin for every common wall system.** Put IKEA SKÅDIS-compatible hooks, 28 mm openGrid snaps, Multiconnect slots, HSW hex plugs, GOEWS cleats, 45° French cleats or pegboard hooks straight onto a flat face of your own part, or make standalone hooks, shelves, rails, tiles and cable channels. Built as exact native geometry in clean-room Rust/WebAssembly (`craft:plugin@0.2.0`) for [SolidCraft](https://solidcraft.io/).

**Requires SolidCraft 0.68.0 or newer.** If the install fails, update SolidCraft first.

## Install

1. **SolidCraft Workshop:** Open **[Wall Mounts on SolidCraft Workshop](https://workshop.solidcraft.io/plugin/hainlein/wall-mounts)** and click **Open in SolidCraft**.
2. **Or Install from URL:** In SolidCraft choose **Preferences › Plugins › Install from URL…** and enter:
   ```text
   Hainlein4711/solidcraft-wall-mounts
   ```

The plugin requests no folder access, no command groups, and no network permissions.

> **Coming from Skadis Mounts, openGrid & Underware Mounts, Hex Wall Mounts or Workshop Wall Mounts?** Wall Mounts holds all 16 of their tools. The SKÅDIS tools have new names (`attach-skadis-hooks`, `attach-skadis-clip-mount`, `skadis-hook`, `skadis-shelf-tray`); every other tool keeps its name.

## Tools

Each wall system has its own drop-down in SolidCraft's **Model** tab.

### SKÅDIS (Skadis Mounts drop-down)

| Tool | In the Skadis Mounts drop-down | Description |
|---|---|---|
| `wall-mounts.attach-skadis-hooks` | **Attach SKÅDIS Hooks** | Joins a 40 mm pitch grid of SKÅDIS hooks (`reinforced` 45° gusset or `classic`) and optional lower anti-tilt stabilizer pegs (`aligned-40`, `staggered-20`, or `none`) directly onto any picked flat face. |
| `wall-mounts.attach-skadis-clip-mount` | **Attach Clip Slots & Flat Clips** | Cuts support-free gravity-locked keyhole clip slots into any picked flat face and generates matching clips lying flat on `Z = 0` so XY perimeters carry the load. |
| `wall-mounts.skadis-hook` | **Flat-Printed SKÅDIS Hook** | Standalone flat-printed SKÅDIS hooks (`j-hook`, `l-hook`, `double-prong`) with optional lower stabilizer peg. |
| `wall-mounts.skadis-shelf-tray` | **SKÅDIS Shelf / Tray** | Parametric pegboard trays and shelves with automatic 40 mm column spacing and either `clip-slots` (+ flat-printed clips) or `direct-hooks`. |

SKÅDIS dimensions: `5.0 mm` slot width, `15.0 mm` slot height, `40.0 mm` pitch with `20.0 mm` staggered rows, `5.0 mm` board (configurable `3.5–8.0 mm`).

### openGrid, Multiconnect & Underware (openGrid Mounts drop-down)

| Tool | In the openGrid Mounts drop-down | Description |
|---|---|---|
| `wall-mounts.attach-snap` | **Attach openGrid Snaps** | Joins a `28 mm` pitch grid of openGrid-compatible snaps (`full` 6.8 mm or `lite` 4.0 mm board profile) onto any picked flat face. |
| `wall-mounts.multiconnect-slot` | **Attach Multiconnect Slots & Snaps** | Cuts support-free Multiconnect-compatible keyhole slots into any picked flat face and generates matching flat-printed snap connectors on `Z = 0`. |
| `wall-mounts.cable-channel` | **Underware Cable Channel** | Underware-style cable channels (`straight`, `elbow-90`, `t-junction`) in `28 mm` grid increments, with a 4.2 mm screw hole in every grid cell of the main run. |
| `wall-mounts.brick-cradle` | **Power-Brick / Hub Cradle** | Under-desk or wall cradles for power bricks and hubs with `28 mm`-pitched mounting flanges. |

### HSW & GOEWS hex walls (Hex Wall Mounts drop-down)

| Tool | In the Hex Wall Mounts drop-down | Description |
|---|---|---|
| `wall-mounts.attach-hsw-plug` | **Attach HSW Hex Plugs** | Joins a grid of HSW-compatible hexagonal plugs (`20 mm` wall-cell or `13 mm` insert plug) onto any picked flat face. |
| `wall-mounts.hsw-insert` | **HSW-Compatible Hex Insert** | Standalone `20 mm` HSW-compatible hex inserts (`hollow` 13 mm socket, `screw` round bore, or `hook` J-arm) on `Z = 0`. |
| `wall-mounts.attach-goews-cleat` | **Attach GOEWS 45° Cleats** | Joins `42 mm` Gridfinity-pitch GOEWS-compatible 45° downward-locking cleats onto any picked flat face. |
| `wall-mounts.goews-tile` | **GOEWS 42 mm Hex Tile** | Standalone `42 mm` Gridfinity-pitch hexagonal wall tiles on `Z = 0` with corner mounting holes. |

### French cleats & pegboards (Workshop Wall drop-down)

| Tool | In the Workshop Wall drop-down | Description |
|---|---|---|
| `wall-mounts.attach-french-cleat` | **Attach 45° French Cleat** | Joins a heavy-duty `45°` downward-beveled French cleat hanger bar and optional lower plumb spacer onto any picked flat face. |
| `wall-mounts.french-cleat-rail` | **French Cleat Wall Rail** | Standalone printable `45°` French cleat wall rails on `Z = 0` with optional countersunk screw holes and matching hanger rail. |
| `wall-mounts.attach-euro-hooks` | **Attach Euro-Pegboard Hooks** | Joins a `38 mm` pitch grid of `10×10 mm` Euro-pegboard hooks and optional lower stabilizer pegs onto any picked flat face. |
| `wall-mounts.attach-pegboard-hooks` | **Attach 1/4" Pegboard Hooks** | Joins a `25.4 mm` (`1"`) pitch grid of `1/4"` (`6.35 mm`) imperial pegboard hooks and optional lower alignment pins onto any picked flat face. |

### Good to know

- The **Attach** tools work on the face you pick when you run them. If you later change the part so that face moves or shrinks, run the tool again: SolidCraft does not re-run plugin tools when earlier features change.
- Clip and snap tools lay their loose parts flat on `Z = 0` next to your part, ready to print without supports.

## In SolidCraft

![Wall Mounts in SolidCraft](images/in-app.png)

## Previews

| SKÅDIS hooks (`attach-skadis-hooks`) | SKÅDIS clip slots + flat clips (`attach-skadis-clip-mount`) |
|---|---|
| ![Direct hooks on face](images/attach-hooks.png) | ![Clip slots and flat clips](images/attach-clip-mount.png) |

| Flat-printed J-hook (`skadis-hook`) | SKÅDIS shelf with clip slots (`skadis-shelf-tray`) |
|---|---|
| ![Flat-printed J-hook](images/hook-j.png) | ![Shelf tray with clip slots](images/shelf-tray-clips.png) |

| openGrid snaps (`attach-snap`) | Multiconnect slots + flat snaps (`multiconnect-slot`) |
|---|---|
| ![Attach openGrid snaps](images/attach-snap.png) | ![Multiconnect slots and flat snaps](images/multiconnect-slot.png) |

| Underware cable channel (`cable-channel`) | Power-brick cradle (`brick-cradle`) |
|---|---|
| ![Underware cable channel](images/cable-channel.png) | ![Power-brick cradle](images/brick-cradle.png) |

| HSW plugs (`attach-hsw-plug`) | HSW-compatible insert (`hsw-insert`) |
|---|---|
| ![Attach HSW hex plugs](images/attach-hsw-plug.png) | ![HSW-compatible hex insert](images/hsw-insert.png) |

| GOEWS cleats (`attach-goews-cleat`) | GOEWS 42 mm hex tile (`goews-tile`) |
|---|---|
| ![Attach GOEWS cleats](images/attach-goews-cleat.png) | ![GOEWS 42 mm hex tile](images/goews-tile.png) |

| 45° French cleat (`attach-french-cleat`) | French cleat wall rail (`french-cleat-rail`) |
|---|---|
| ![Attach 45° French Cleat](images/attach-french-cleat.png) | ![French Cleat wall rail](images/french-cleat-rail.png) |

| Euro-pegboard hooks (`attach-euro-hooks`) | 1/4" pegboard hooks (`attach-pegboard-hooks`) |
|---|---|
| ![Attach Euro-pegboard hooks](images/attach-euro-hooks.png) | ![Attach 1/4" pegboard hooks](images/attach-pegboard-hooks.png) |

## Build & Test

```sh
./build.sh
```

## Works well with

- **[Tool Inserts](https://workshop.solidcraft.io/plugin/hainlein/tool-inserts)** — Combine wall hooks and shelves with custom shadow-board tool pockets.
- **[Brackets](https://workshop.solidcraft.io/plugin/hainlein/brackets)** — Add heavy-duty shelf supports, U-saddles, and desk clamps to your workshop.
- **[Vac Adapter](https://workshop.solidcraft.io/plugin/hainlein/vac-adapter)** — Organize dust-collection hoses and adapters right on your pegboard or French cleat.
- **[FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit)** — Add part labels, heat-set inserts, and check print orientation.
- **[Workshop Jigs](https://workshop.solidcraft.io/plugin/hainlein/workshop-jigs)** — A drilling template for the wall from the holes of your part.

## More plugins by hainlein

All free and open source:

- **Electronics:** [Enclosures](https://workshop.solidcraft.io/plugin/hainlein/enclosures), [Reference Parts](https://workshop.solidcraft.io/plugin/hainlein/reference-parts), [KiCad PCB Importer](https://workshop.solidcraft.io/plugin/hainlein/kicad-import), [OLED Mockup](https://workshop.solidcraft.io/plugin/hainlein/oled-mockup), [Rack Maker](https://workshop.solidcraft.io/plugin/hainlein/rack-maker), [Smart Home Mounts](https://workshop.solidcraft.io/plugin/hainlein/smarthome-mounts), [Fan & Airflow](https://github.com/Hainlein4711/solidcraft-fan-airflow)
- **Workshop:** [Brackets](https://workshop.solidcraft.io/plugin/hainlein/brackets), [Extrusion Kit](https://workshop.solidcraft.io/plugin/hainlein/extrusion-kit), [Tool Inserts](https://workshop.solidcraft.io/plugin/hainlein/tool-inserts), [Workshop Jigs](https://workshop.solidcraft.io/plugin/hainlein/workshop-jigs), [Joinery](https://workshop.solidcraft.io/plugin/hainlein/joinery), [Vac Adapter](https://workshop.solidcraft.io/plugin/hainlein/vac-adapter), [Cable Chain](https://workshop.solidcraft.io/plugin/hainlein/cable-chain)
- **3D printing:** [FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit), [FDM Mounts & Hardware](https://workshop.solidcraft.io/plugin/hainlein/fdm-mounts), [Project Bundle Exporter](https://workshop.solidcraft.io/plugin/hainlein/project-bundle-export), [OpenSCAD Subset Importer](https://workshop.solidcraft.io/plugin/hainlein/openscad-import), [ArcWeave](https://workshop.solidcraft.io/plugin/hainlein/arcweave), [ArcWeave Exporter](https://workshop.solidcraft.io/plugin/hainlein/arcweave-export)
- **Hobby:** [Board Game Inserts](https://workshop.solidcraft.io/plugin/hainlein/boardgame-inserts), [Keyboard Plates](https://workshop.solidcraft.io/plugin/hainlein/keyboard-plates), [KLE Keyboard Plate Importer](https://workshop.solidcraft.io/plugin/hainlein/kle-import), [Camera Rig](https://workshop.solidcraft.io/plugin/hainlein/camera-rig), [Astro Mounts](https://workshop.solidcraft.io/plugin/hainlein/astro-mounts), [FPV Parts](https://workshop.solidcraft.io/plugin/hainlein/fpv-parts), [Model Rocketry](https://workshop.solidcraft.io/plugin/hainlein/rocketry), [Sim Rig](https://workshop.solidcraft.io/plugin/hainlein/sim-rig), [Bike & Vanlife](https://workshop.solidcraft.io/plugin/hainlein/bike-vanlife), [Hydro & Aqua](https://workshop.solidcraft.io/plugin/hainlein/hydro-aqua)

## Feedback

**Tell us what you hang on your wall.** Missing a wall system, a hook shape or a size? Leave a comment on the [SolidCraft Workshop page](https://workshop.solidcraft.io/plugin/hainlein/wall-mounts) or open an issue on [GitHub Issues](https://github.com/Hainlein4711/solidcraft-wall-mounts/issues). Every comment is read and answered.

## Support

[![Ko-fi](https://img.shields.io/badge/Ko--fi-support-FF5E5B.svg?logo=ko-fi&logoColor=white)](https://ko-fi.com/hainlein) [![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-support-FFDD00.svg?logo=buy-me-a-coffee&logoColor=black)](https://www.buymeacoffee.com/spookyger0)

Wall Mounts is free and open-source (`MIT OR Apache-2.0`). If it saves you time, you can optionally support its development on [Ko-fi](https://ko-fi.com/hainlein) or [Buy Me a Coffee](https://www.buymeacoffee.com/spookyger0).

## Licence

Dual-licensed under **MIT OR Apache-2.0** (`LICENSE-MIT`, `LICENSE-APACHE`). `solidcraft-workshop.json` lists `Apache-2.0`. Independent clean-room implementation, compatible with IKEA SKÅDIS, 28 mm openGrid, Multiconnect, Underware, Honeycomb Storage Wall (HSW) and GOEWS dimensions; not affiliated with IKEA, the creators of those systems, or SolidCraft.
