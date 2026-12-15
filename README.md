# Deadlock Model Forge Bridge

## Ticket T-FORGE-BRIDGE-0001

Guided model porter for Deadlock mod projects.

The forge stays at `C:/Users/ala/Documents/deadlock-model-forge`. Install the forge in the Blender instance. This app is the companion shell.

It runs Blender headless and CSDK13 headless. It uses the family material renderer. It opens the material editor or ModelDoc only when the porter asks for it.

## Pieces

| piece | state |
|---|---|
| shell, tabs, tile grid, 15-step spine | this piece |
| discovery from the forge scan report | this piece |
| speed instrument | this piece |
| bone-map screen | next |
| render paths `render/csdk12`, `render/csdk13` | later |
| local signing service | later |

## Rules this app keeps

| rule | record |
|---|---|
| Discovery is the forge's. | `pipeline_ops.py:136` runs the scan, `pipeline_ops.py:252` calls `forge/oldmods.py:1198 inventory`, and `pipeline_ops.py:265` writes the report. The bridge reads that report and checks every row on disk. It has no second scan rule. |
| Deadlock mod projects only. | No family projects, no hero roster. |
| Tiles are content. | A tile carries a label, a value and `OK` or a refusal code. No sentences. |
| `MAPPED` is the default solve mode. | Influence cap four, read-only. |
| Two render paths. | `render/csdk12` and `render/csdk13` come from the measured 38-name diff (`probes/2026-12-11-vpk-reader-and-pbr-diff.md` in the office). |
| No socket, no remote connection. | Signing is a separate local service. No key lives in this tree or in its build output. |
| No platform restriction. | winit + wgpu. |

## Run

```
cargo run --release
cargo run --release -- --speed   # 120 frames, writes reports/speed.json, then exits
```

Keys: arrows move, left/right or Tab change content tab, Enter activates a tile, Escape quits.

## Reports

- `reports/guide-map.json`: 32 features, feature to step, each with its forge `file:line`.
- `reports/discovery.json`: written at every start from the forge report.
- `reports/speed.json`: the last instrument run, raw frame samples.
