# Bridge desktop app run record - T-MIRA-0002

Branch: t-mira-0002-bridge-app
Worktree: F:/Documents/deadlock-model-forge-bridge/lives/mira-bridge-app

## Build

Command through door:
devkit-example run --program cargo --ticket <bridge ticket> -- build --release --manifest-path F:/Documents/deadlock-model-forge-bridge/lives/mira-bridge-app/Cargo.toml --target-dir F:/Documents/deadlock-model-forge-bridge/target

Result: exit 0, release profile finished in 7.25s.
Executable: F:/Documents/deadlock-model-forge-bridge/target/release/deadlock-model-forge-bridge.exe

## Content measure

Command through door:
devkit-example run --program cargo --ticket <bridge ticket> -- run --release --quiet --bin deadlock-model-forge-bridge --manifest-path F:/Documents/deadlock-model-forge-bridge/lives/mira-bridge-app/Cargo.toml --target-dir F:/Documents/deadlock-model-forge-bridge/target -- --content

Output:
PROJECTS 223 rows 223/223 OK
MODELS 223 rows 223/223 OK
MATERIALS 223 rows 42/223 OK
CLIPS 223 rows 3/223 OK
digest blake3:2cdf13b8da9927687e03a6bbc90f354066524f122800394159dc2b96da03ec23

## Screenshots (same paint path as the window)

still-app.png: 1280x800, 17121 quads. Content grid, PROJECTS active, GUIDE/RULES sidebar tabs, influence cap 4, ModelDoc node gated text.
Command: --still F:/Documents/deadlock-model-forge-bridge/lives/mira-bridge-app/reports/still-app.png

sidebar-rules.png: 1280x800, 44164 quads. RULES sidebar tab active, solve summary and decision rows, same floor.
Command: --rules-still F:/Documents/deadlock-model-forge-bridge/lives/mira-bridge-app/reports/sidebar-rules.png

## Window launch

Command through door:
devkit-example run --program cargo --ticket <bridge ticket> -- run --release --quiet --bin deadlock-model-forge-bridge --manifest-path F:/Documents/deadlock-model-forge-bridge/lives/mira-bridge-app/Cargo.toml --target-dir F:/Documents/deadlock-model-forge-bridge/target -- --frames 120

Windows process check during launch: process deadlock-model-forge-bridge, Responding True, MainWindowTitle "Deadlock Model Forge Bridge - T-FORGE-BRIDGE-0001".
Desktop capture through door: F:/Documents/systems_orchestration_manager/lives/mira-bridge-app/window-app.bmp, 1920x1080, 6220854 bytes, blake3:ef7426eb163285511458856a4243ea51ab9c71b2d8c7682c87f007a752a685f6.
The test process was closed after the capture.

## Open gaps

- The window opens and responds; the xfvb/agent launch did not produce RedrawRequested frames, so the --frames exit did not fire in this shell and the process was closed after proof. Offscreen stills use the same App::paint path as the window.
- Step 13 (MODELDOC NODE) is refused:modeldoc-blender-required in reports/guide-map.json, so the UI caps influence at 4 and refuses 8 with cap-8-needs-modeldoc-node.
- Steps 12, 14 and 15 remain refused:compile-not-wired, package-not-wired and signer-unreachable in reports/guide-map.json.
- The UI does not start steps_run.rs; headless Blender and CSDK13 execution is the --steps CLI route.
- The material editor and ModelDoc are not launched by the UI; the Materials anchor and sidebar footer show the CSDK13 dropped pbr count (38) and ModelDoc node readiness.
