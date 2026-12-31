# T-FORGE-BRIDGE-0006

This ticket lands the working landing page and the usable bridge app in one piece.
It runs on its own branch from bridge main.

## Owner words, verbatim

```
deadlock model forge bridge has never had its landing page actually work nor did the application itself ever become usable
```

Ala spoke those words to Buffy, she/her.

## Clause 17 table

| Clause 17 item | Value |
| --- | --- |
| 1. Ticket ID and project | `T-FORGE-BRIDGE-0006` in `deadlock-model-forge-bridge`, branch `t-forge-bridge-0006-writer-pages-and-app` from main `bd42b3f` |
| 2. Owner instruction or originating decision | The verbatim owner words appear in the block above. |
| 3. Governing contract clause | `development_contract` revision `1.2` digest `blake3:ac4a8497980eeeb4cd2729784f65b8a3853363dd39731a3986c92a2a97ec6c81`, clauses `11`, `17`, `20`, `41`, `42`, `45` |
| 4. Exact objective | Emit the landing page with the pinned writer from the registers. Build the bridge app and walk its flows. Fix faults that block a normal user. |
| 5. Authorized repositories and workspace roots | `F:/Documents/deadlock-model-forge-bridge`, worktree `F:/Documents/deadlock-model-forge-bridge/lives/buffy/t-forge-bridge-0006`, `F:/Documents/deadlock-model-forge`, `F:/Documents/prose-fundamentals`, `F:/Documents/orchestration-devkit` |
| 6. Permitted tools and capabilities | `read`, `list`, `search`, `ticket`, `worktree`, `commit`, `push`, `pr`, `hash`, `prose-gate`, `page-writer`, `cargo`, `browser` |
| 7. Relevant source material | Bridge `AGENTS.md` and contract digest above. `AGENT-language.md` and pinned writer and gate commits. Bridge registers under `site/` and `reports/`. |
| 8. Dependencies | Pull request `20` merged into bridge main at `bd42b3f`. This branch carries the app work from pull request `14`. This pull request supersedes pull requests `14` and `17`. |
| 9. Expected changes | Page pins and copy register come from `tools/page_content.py`. The pinned writer emits the page through `tools/build_pages.py`. CI pages workflow, small Rust release profile and guided app fixes. |
| 10. Acceptance criteria | The pinned writer emits the page and holds check and audit. The prose gate reports zero findings. CI runs the gates, the deploy, the app build and its walked flows. |
| 11. Tests and probes | Run `tools/fetch_page_writer.py --build`, `tools/build_pages.py --check --audit` and `site/gate-check.mjs`. Run the family prose gate and `cargo build --release`. Run app probes, GUI launch and a browser view of the live page. |
| 12. Evidence requirements | Record the page digest, gate results, CI run identifiers and app outputs. Keep step artifacts and browser screenshots in the local evidence folder. |
| 13. External side effects | Push the branch and open a pull request. Merge to main when CI passes and deploy Pages. Open external fault rows and post commons rows as Buffy, she/her. |
| 14. Required human approvals | None beyond the owner brief. |
| 15. Delegation permissions | None. No subagent writes. |
| 16. Known risks and unresolved matters | The signer is unreachable outside this repo. Step 12 stage compile refused a changed model file inside `deadlock-model-forge`. The tower lost its CSDK13 and Source 2 Viewer from Downloads. |
| 17. Completion and refusal conditions | Complete when the live page works in a browser and the app flows have walked results. Refuse hand-written HTML, a bare skeleton, bypassed gates, and unverified claims. |
