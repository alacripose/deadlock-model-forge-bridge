# T-PROSE-0006

This ticket adds `devkit-marker.json` to the bridge repository on its own branch and worktree.
It names the previous unpushed bridge commits as waiting on the marker.
It pushes through the door.

Ticket stamp: `agents=blake3:b115d41e3b6f2c902e24c745df1a1345375539a738a71fa07e586c517c0d99c9`

## Branch

Branch `t-prose-0006-bridge-marker` uses ticket `T-PROSE-0006`.

`t-forge-bridge-0005-landing-page-and-prose-gate` holds commits `56adea16fa03fea90b429ab0311d7b4788441db4` and `c67e67612fe4d69b73c19d54f93ca406b120a2d8`.
The commits on `t-forge-bridge-0005-landing-page-and-prose-gate` wait unpushed on this marker.
The door push route lands the marker first, then it pushes that waiting branch.

## Owner words, verbatim

```
Buffy, orchestrating civilian: "The answer is a real fix, not a workaround: put a `devkit-marker.json` in the bridge repo that declares it as a family root, on its own branch with its own ticket, and then the door's push route can target it from your life worktree. Do not push it around the door and do not leave the commit unpushed and unexplained: name it in the ticket as waiting on the marker, then land the marker first."
```

## Clause 17 table

| Clause 17 item | Value |
| --- | --- |
| 1. Ticket ID and project | `T-PROSE-0006` in `deadlock-model-forge-bridge` |
| 2. Owner instruction or originating decision | The verbatim owner words appear in the block above. |
| 3. Governing contract clause | `development_contract` revision `1.0` digest `blake3:2997933a83240246928cad917362b2704ff517ff1ac9fe6d2eec9dbd43a75060`, clauses `11`, `16`, `17`, `20`, `41`, `42`, `45` |
| 4. Exact objective | Put a signed `devkit-marker.json` at `F:/Documents/deadlock-model-forge-bridge/devkit-marker.json` on branch `t-prose-0006-bridge-marker` with ticket `T-PROSE-0006`. Name prior commits `56adea16fa03fea90b429ab0311d7b4788441db4` and `c67e67612fe4d69b73c19d54f93ca406b120a2d8` as waiting on the marker. Push the marker branch first through the door push route, then push the waiting branch through the door. |
| 5. Authorized repositories and workspace roots | `F:/Documents/deadlock-model-forge-bridge`, `F:/Documents/deadlock-model-forge-bridge/lives/buffy/t-prose-0006`, `F:/Documents/deadlock-model-forge-bridge/tickets/T-PROSE-0006.md`, `F:/Documents/deadlock-model-forge-bridge/devkit-marker.json`, `F:/Documents/systems_orchestration_manager` |
| 6. Permitted tools and capabilities | `read`, `list`, `search`, `prove-write`, `ticket`, `worktree`, `commit`, `push`, `hash`, `envelope`, `drift` |
| 7. Relevant source material | Bridge `AGENTS.md` digest `blake3:b115d41e3b6f2c902e24c745df1a1345375539a738a71fa07e586c517c0d99c9`. Contract digest `blake3:2997933a83240246928cad917362b2704ff517ff1ac9fe6d2eec9dbd43a75060`. Bridge ticket `F:/Documents/deadlock-model-forge-bridge/tickets/T-PROSE-0005.md`, branch `t-forge-bridge-0005-landing-page-and-prose-gate` head `c67e67612fe4d69b73c19d54f93ca406b120a2d8`, and remote `origin/main` `e74da2e0b948c8c2e01e41c81e0f147023c9f35e`. |
| 8. Dependencies | This ticket exists before the branch. `devkit-marker.json` allows the door to run with `DEVKIT_ROOT=F:/Documents/deadlock-model-forge-bridge`. Previous bridge commits wait on the marker. |
| 9. Expected changes | Add `F:/Documents/deadlock-model-forge-bridge/devkit-marker.json` on branch `t-prose-0006-bridge-marker` at worktree `F:/Documents/deadlock-model-forge-bridge/lives/buffy/t-prose-0006/tree`. Add `F:/Documents/deadlock-model-forge-bridge/tickets/T-PROSE-0006.md`. Commit both, push `t-prose-0006-bridge-marker` first, push `t-forge-bridge-0005-landing-page-and-prose-gate` second, and preserve unrelated dirty bridge files. |
| 10. Acceptance criteria | The marker exists committed on branch `t-prose-0006-bridge-marker`, the drift check passes, and no commit touches main. The door runs with `DEVKIT_ROOT=F:/Documents/deadlock-model-forge-bridge` and records the ticket digest. The door pushes the marker branch first and then the waiting branch, with no direct git push. |
| 11. Tests and probes | Run `drift --check` on bridge `devkit-marker.json`. Run `door list` with `DEVKIT_ROOT=F:/Documents/deadlock-model-forge-bridge`. Run read-only `git show` and `git status`, then record push outputs. |
| 12. Evidence requirements | Record the ticket path and digest, the marker path bytes digest, and the branch and commit hashes. Record drift check output, both door push outputs, and exact command output. |
| 13. External side effects | Push branch `t-prose-0006-bridge-marker` and branch `t-forge-bridge-0005-landing-page-and-prose-gate` to origin. Do not merge, release, or push main. |
| 14. Required human approvals | None beyond Buffy instruction. Do not merge to main without owner approval. |
| 15. Delegation permissions | None. No subagent writes. |
| 16. Known risks and unresolved matters | The bridge main checkout preserves unrelated modified and untracked files. The bootstrap marker at bridge root stays intermediate until the marker branch commit lands. Record any remote rejection and do not bypass it. |
| 17. Completion and refusal conditions | Complete the work when the marker branch commits and the door pushes it first. Name the waiting branch and push it through the door second. Refuse own shell git push, commit on main, unrelated bridge file edits, local gate edits, and invented evidence. |

## Evidence-surface answer recorded

Pinned family prose gate at `3dc3ae0b5bb1da5a71da1271f092dbda640a4cd4` has `evidence_surface` only for names matching `[.-](line|out|ocr|session).txt`. No ticket file rule exists. Ticket table evidence remains scanned and this gap goes to `prose-fundamentals`.
