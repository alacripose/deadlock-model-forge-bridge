# Bridge desktop app run record - T-MIRA-0002

Branch: t-mira-0002-bridge-app
Worktree: F:/Documents/deadlock-model-forge-bridge/lives/mira-bridge-app
PR: #14 (open; Ala opens and merges)

## Build

Command through door:
devkit-example run --program cargo --ticket <bridge ticket> -- build --release --manifest-path F:/Documents/deadlock-model-forge-bridge/lives/mira-bridge-app/Cargo.toml --target-dir F:/Documents/deadlock-model-forge-bridge/target

Result: held true, exit 0, refusal null. Release binary:
F:/Documents/deadlock-model-forge-bridge/target/release/deadlock-model-forge-bridge.exe

## Content measure (unchanged)

Command through door:
devkit-example run --program cargo --ticket <bridge ticket> -- run --release --quiet --bin deadlock-model-forge-bridge --manifest-path F:/Documents/deadlock-model-forge-bridge/lives/mira-bridge-app/Cargo.toml --target-dir F:/Documents/deadlock-model-forge-bridge/target -- --content

Output:
PROJECTS 223 rows 223/223 OK
MODELS 223 rows 223/223 OK
MATERIALS 223 rows 42/223 OK
CLIPS 223 rows 3/223 OK
digest blake3:2cdf13b8da9927687e03a6bbc90f354066524f122800394159dc2b96da03ec23


## Family writers used and digests (read through the door)

Report written by App::new: reports/family-registers.json, blake3:f2f6aad1a5b5a7a434895cd389bc69404ba90b43e2fdecabbd9c6b00992df3d9

| Writer/register | Path | Digest | Use in this window |
|---|---|---|---|
| contour | F:/Documents/popit-shell/ui/contour.js | blake3:d0e3218f58c7f6d773f25c9d387e8374e7584154d02356023629eaa1ccbdd3c9 | contourPath constants and loop/segments ported into src/family.rs contour_points; every surface, tile, tab, bar, card, screen and the window frame uses those contour points |
| contour register | F:/Documents/popit-shell/ui/contour.json | blake3:7fbbf2621774c2f05e7bf364e3555ec48495c3925808fe2986e0c3a8d889352b | material roles and surface weights matching Material profiles |
| contour theme/motion | F:/Documents/popit-shell/ui/contour-theme.css | blake3:f7ad2c2b488d1957e565846a63c6249f13cd894304db052084399bdfc5ff1b54 | reveal/pop/fold/snap/sweep profiles, 220ms and 140ms, cubic-bezier(0.22,0.68,0.28,1.0), stroke 1.5px |
| controls | F:/Documents/popit-shell/ui/controls.css | blake3:4e5b796df6fdf821c86396faad75579d566a4d5fe64209355b8fc3624475b4ea | control baseline: padding 3, min-height 29, gap 4 |
| app base | F:/Documents/popit-shell/app_base.py | blake3:f83c21b4931dde32e3e178157d10eb27167358e31561ae05e9322f86d0edf1c6 | furniture areas bar/status/body/foot and panel surfaces |
| family look JSON | F:/Documents/popit-shell/tools/family_look.json | blake3:111089174a15d83bf735e2985bf07f73b18509f7a27925254516f87ca5a18198 | family look values for surfaces and labels |
| family look doc | F:/Documents/popit-shell/docs/family-look.md | blake3:22d2593318d9a2c851cee2b94793548fc6875dcc9807f0166a3c6d01e8ba7271 | design and layout rules followed |
| design writer | F:/Documents/popit-shell/tools/landing_project_style.py | blake3:1fdafe55a056c18323bb96e5687eec0a834f63afb2b2dbb5033c70b9f8c611a1 | design tokens: ground, ink, muted, gold, ok, refused, surface lifts |
| layout writer | F:/Documents/popit-shell/tools/landing_project_render.py | blake3:2bc2711b2243b7e8a20be0efc7b194004d907e6911c5c79db9ce3cc13b4c5efb | layout furniture: top bar, status line, sidebar body, addon body, footer |
| devkit contour | F:/Documents/systems_orchestration_manager/orchestration-devkit/src/contour.rs | blake3:3d4b4ca232a377494f6fba094325474533858cae16c611d68681b9e7257e5cbc | role palette; ground #0c0e11; frame popit stroke 0.62 at 1.5px; paper opacity 0.52 rim 0.38; reveal 220ms |

Motion is sampled from family::sample: tiles use Reveal, tabs and screen use Fold, sidebar tab and selected tile use Pop, action controls use Snap, addon controls and selection rows use Sweep; the top bar and selected tile use family::sheen. Reduced motion returns the settled sample.

## Addon controls now shown by the app

Manifest extracted from the real addon source through the door: src/addon_ui.json, 20 panels and 51 controls.
Source digests: ui.py blake3:bed27558faf95776a7463d806621307507c4d8ea6f6043f7161f954d194e9338 (digest reported as bed27558...), ui_mods.py blake3:8d9b4dae86f6cbfb381d1aeb1b1c64e8dc3fcc39cdc98147b9016e85ff78b98a, ui_props.py blake3:e4869414a4e7c46e1b2575bf913d70708329ee2c515f70767c7ed18fe2886782, ui_popit.py blake3:c4032b8e07d5fe1b35476139383749fe7fdd80cc9562d1c7ce060b0a91b7ec0d.

Right-side ADDON CONTROLS panel lists the real panels and operators, scrollable: Workbench DMF_PT_main; Setup DMF_PT_setup (Find toolchains dmf.refresh_clients, Open folder dmf.open_project_folder); Source DMF_PT_source (Apply dmf.apply_model_name); Files DMF_PT_source_files (Choose S2V vmdl dmf.pick_vmdl); Update old addon DMF_PT_update; Parts DMF_PT_parts; Material slots DMF_PT_parts_materials; Cloth DMF_PT_cloth; Rules DMF_PT_rules; Animations DMF_PT_animations; Compare DMF_PT_compare; Skeleton DMF_PT_skeleton; Bone list & alignment DMF_PT_skeleton_bones; Release DMF_PT_handoff; Pack & install DMF_PT_release; Tools & clients DMF_PT_setup_tools; Compile toolchains DMF_PT_setup_toolchains; Mods DMF_PT_mods; Components DMF_PT_components; Hero Retarget Workbench DMF_PT_props_main.

A click on a control dispatches Action::AddonOperator and launches Blender with the real operator. Click test on Find toolchains dmf.refresh_clients wrote receipt started addon dmf.refresh_clients pid 10620 and opened blender.exe --python-expr with hero_retarget_workbench h.register() and bpy.ops.dmf.refresh_clients(); the Blender window was (Unsaved) - Blender 5.4.0 Alpha. The test Blender and Material Editor processes were stopped after evidence.

## What starts from the UI

The window has five controls under the tab row: RUN ALL STEPS, RUN BLENDER STEPS, RUN CSDK13 STEP, OPEN MATERIAL EDITOR, OPEN MODELDOC.
- RUN ALL STEPS -> actions::Action::RunSteps -> steps_run::run()
- RUN BLENDER STEPS -> steps_run::run_blender() -> EXTRACT HERO, HERO CHAIN, MOD BIND
- RUN CSDK13 STEP -> steps_run::run_csdk13() -> STAGE DRY RUN, STAGE COMPILE. Click test receipt: OK 2 CSDK13 step artifact written.
- OPEN MATERIAL EDITOR -> deadlock.exe -tools -multiple_tools_instances -allowmultiple -clientonly -insecure -allowdebug -admin -vguimessages -toconsole -danger_mode_ignore_schema_mismatches -asset <first vmat>. Click test receipt: started met pid 3872 asset C:/Users/ala/Downloads/Reduced_CSDK_13/content/citadel/materials/editor/light_test_sky_sunny_basic.vmat; the CSDK13 tool window opened (Source 2 Tools / Asset Browser / Deadlock CSDK13).
- OPEN MODELDOC -> gated by modeldoc_node_ready(); click while step 13 is refused writes receipt refused: modeldoc-blender-required. When step 13 is OK the same control calls open_editor(modeldoc_editor, first vmdl).

Receipt log: reports/ui-actions.jsonl. It includes started, completion and refusal rows for those clicks.

## Three fresh launch proofs (frame counts, title, process state, fresh capture)

Each launch used the release binary through the door cargo route, with --launch-report reports/launch-N.json, no frame cap; the window ran until WM_CLOSE, then exited cleanly. Fresh captures use the door cua shot route to an office path.

| Launch | During-run process state | Frames drawn | Window title | Exit | Capture |
|---|---|---|---|---|---|
| 1 | pid 21108, Responding True, hwnd 9176958, CPU 7.796875 | 1180 | Deadlock Model Forge Bridge - T-FORGE-BRIDGE-0001 | exited-cleanly, window_visible true | lives/t-mira-0002-launch-1.bmp, 1920x1080, 6220854 bytes, blake3:3711c9146741e5234e12dfae96f9be4508735300b858fbcbe2cc3b1184d5b7e21 |
| 2 | pid 11204, Responding True, hwnd 156371010, CPU 8.359375 | 1207 | Deadlock Model Forge Bridge - T-FORGE-BRIDGE-0001 | exited-cleanly, window_visible true | lives/t-mira-0002-launch-2.bmp, 1920x1080, 6220854 bytes, blake3:552cc0520aaba949bffd4739a7e252fde5827168ea6ce711afecf0d911812559 |
| 3 | pid 22472, Responding True, hwnd 28573796, CPU 7.234375 | 988 | Deadlock Model Forge Bridge - T-FORGE-BRIDGE-0001 | exited-cleanly, window_visible true | lives/t-mira-0002-launch-3.bmp, 1920x1080, 6220854 bytes, blake3:5323f88d5b1b2b26950bf7d3c49c73244b02803741fe68464fc76bd0e8b0c956 |

Upright previews of the fresh captures (flip Y for viewing; raw capture kept): lives/t-mira-0002-launch-1-upright.png, launch-2-upright.png, launch-3-upright.png. The preview shows the real Windows title bar and window controls, the family contour surfaces and panels, content tiles, GUIDE/RULES sidebar, action buttons and ADDON CONTROLS.

## Turn 610609de gap list - closed or named again

- Window opened but no RedrawRequested frames fired; offscreen paint only. CLOSED: three launches drew 1180, 1207 and 988 frames through the real window loop, exited cleanly after WM_CLOSE, and each has a fresh desktop capture. One cause found and fixed: wgpu 30 presents with Queue::present(frame), not drop(frame); drop left the third acquire blocked.
- The UI did not start steps_run.rs; headless steps were CLI-only. CLOSED: RUN ALL STEPS, RUN BLENDER STEPS, RUN CSDK13 STEP call steps_run::{run,run_blender,run_csdk13}; click receipt OK 2 CSDK13 step artifact written.
- Material Editor and ModelDoc were not launched by the UI. PARTLY CLOSED: OPEN MATERIAL EDITOR launched CSDK13 deadlock.exe (pid 3872) with a real vmat asset; OPEN MODELDOC stays gated by modeldoc_node_ready() and records refused: modeldoc-blender-required while step 13 is refused.
- Step 13 MODELDOC NODE refused:modeldoc-blender-required. NAMED AGAIN: reports/guide-map.json unchanged; influence cap stays 4 and 8 refuses with cap-8-needs-modeldoc-node.
- Steps 12, 14 and 15 refused compile-not-wired, package-not-wired and signer-unreachable. NAMED AGAIN: not claimed as closed.
- Addon controls were not on the app surface. CLOSED: 20 real panels and 51 real controls extracted into src/addon_ui.json, shown in ADDON CONTROLS, click drove dmf.refresh_clients into Blender pid 10620.

Offscreen stills refreshed with the same paint path: reports/still-app.png output still 1280x800 196644 quads -> reports/still-app.png; reports/rules-app.png output still 1280x800 424848 quads -> reports/rules-app.png. GUIDE/RULES sidebar, influence cap 4/8 rules and the release build still pass.

## Refusals met or preserved (name and output)

- gate-push-branch-unlisted: t-mira-0002-bridge-app is not named in the ticket for this push
- cua-out-absent: image path must be inside F:/Documents/systems_orchestration_manager
- push-failed: src refspec t-mira-0002-bridge-app does not match any
- program-digest-mismatch: ... declares blake3:... but measures blake3:...; run program-refresh with a ticket and proof
- scope-out: C:\Users\ala\.agents\skills is outside the office root and every declared project
- ticket-does-not-name-the-project: F:\Documents\deadlock-model-forge-bridge is under deadlock-model-forge-bridge, and the ticket names Some("civilians")
- read-failed: The system cannot find the file specified. (os error 2)
- content-absent: the read got no text, so it writes nothing and reports no digest
- receipt-absent and remove proof refusal were met earlier and remain recorded by name.
- receipt-not-this-commit: the signed claim is not this repository, message and ticket (first commit proof used a hand-built claim; the exact claim from the door was then signed).
- Empty prove-write stdin incident: held true, refusal null, bytes 0, digest blake3:af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262; the file was rewritten through the door each time and checked by bytes and digest.

## Authority read through the door

- development_contract.md revision 1.2 whole: bytes 85367, 1966 lines, digest blake3:ac4a8497980eeeb4cd2729784f65b8a3853363dd39731a3986c92a2a97ec6c81.
- Clause 20A: not found in revision 1.2. Searches for 20A in the contract, civilians docs and tickets, the bridge repo and the office root returned 0 hits except a Unicode range line in docs/ruffle-master/core/assets/unicodes-file.txt. No clause 20A text exists in the registers I can read; this is named as an absence, not guessed.
- Clauses followed: 9 lines 201-207 required authorization chain; 10 lines 211-228 prohibited bypasses; 11 lines 234-251 reads through devkit with record; 20 lines 429-448 Git delivery controls (branch, reviewable diffs, PR by Ala); 42 lines 895-917 execution record; 50 lines 1043-1057 ordinary ticket actions; 61 lines 1260-1278 valid delivery conditions.
- Bridge AGENTS.md read whole through the door at worktree path: bytes 28310, 239 lines, digest blake3:e2ff96b4cf992c3ad97bd5bd8d3d2c7a53340f4b71c82f10715d614e13072ce3, family-permanent-fixture:begin line 1 through fixture:end line 139.
- AGENT-language.md read whole through the door: bytes 2952, 113 lines, digest blake3:40145546d10fb3e130474b88694ace7dc98e7b1e47ed229ee3587efa3b4cfc3a; final and user-visible text English, machine output preserved.
