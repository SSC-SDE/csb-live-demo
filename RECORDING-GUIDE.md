# Recording guide · architecture review in four minutes

The base revision is `699f26f7401aac51d7337b3220371a327b7f1e22`. The application is synthetic and uses only the Rust standard library. The rehearsal remains open as a backup; **do not merge it** before recording.

## Architecture

```text
BEFORE:  Order API / entrypoint → Order Service → Storage

AFTER:   Order API / entrypoint → Order Service → Order Queue
                                                       ↓
                    Storage ← Order Worker ←───────────┘
```

Before, submission saves immediately. After, submission enqueues and the worker must process the item before it appears in storage. The FIFO queue and worker run in one process on one thread; neither durable delivery nor a production broker is claimed.

## Live commands

```sh
cd ~/Code/csb-live-demo
git switch demo/live-architecture-change
git show main:src/order_service.rs
git show main:.github/workflows/architecture-review.yml
git diff main -- src
cargo test
cargo run
git push -u origin demo/live-architecture-change
```

After the push, create the PR in the browser at https://github.com/SSC-SDE/csb-live-demo/compare/main...demo/live-architecture-change — base `main`, compare `demo/live-architecture-change`. Select **Create pull request**; then open **Checks → review → Summary** or the workflow run's **Summary**. The Action publishes a job summary, not a comment.

## Tabs

1. Baseline and README: https://github.com/SSC-SDE/csb-live-demo/tree/main
2. Marketplace: https://github.com/marketplace/actions/codeshouldbehave-architecture-review
3. Installed workflow: https://github.com/SSC-SDE/csb-live-demo/blob/main/.github/workflows/architecture-review.yml
4. Live PR creation (after push): https://github.com/SSC-SDE/csb-live-demo/compare/main...demo/live-architecture-change
5. Backup rehearsal: https://github.com/SSC-SDE/csb-live-demo/pull/1
6. Backup rendered summary: https://github.com/SSC-SDE/csb-live-demo/actions/runs/51973533739

## Four-minute narration

- **0:00–0:25 · Baseline:** “Here is a tiny Rust order app. The entrypoint sends an order to the service, and the service writes straight to storage.”
- **0:25–0:45 · Marketplace:** “This is the published CodeShouldBehave Architecture Review Action, not the old listing.”
- **0:45–1:05 · Install:** “The workflow uses an immutable release commit, no token permissions, an Ubuntu runner and a six-minute timeout. It runs when a pull request opens or changes.”
- **1:05–1:35 · Change:** “Now submission goes to an in-memory queue; a worker later takes the order and saves it. This is sequential sample code, not a distributed broker. Storage no longer happens at submission.”
- **1:35–2:00 · Push and PR:** “I'll push this prepared branch and open a pull request against the unchanged main branch.”
- **2:00–2:20 · Run:** “GitHub starts the review automatically. The result is a workflow summary, not a bot comment.”
- **2:20–3:05 · Review:** “The rehearsal saw three components become five, including the queue and worker. It flagged the service-to-storage call as a removed candidate and the service-to-queue call as an added candidate. These edges are static name matches, not verified runtime calls.”
- **3:05–3:35 · Limits:** “It also noticed a branch or loop syntax change, but it did not identify the delayed-storage behaviour. Coverage was incomplete: ten unsupported observations. We still have to reason about ordering and failure ourselves.”
- **3:35–4:00 · Operation:** “No CodeShouldBehave-operated backend or database is involved. The GitHub runner fetches public snapshots and the pinned container image; analysis runs locally without network access. The summary is advisory, not a merge guarantee.”

## Actual rehearsal result

[Successful run](https://github.com/SSC-SDE/csb-live-demo/actions/runs/51973533739) · [PR #1](https://github.com/SSC-SDE/csb-live-demo/pull/1) · [Captured rendered summary](rehearsal-review.png).

- Components: 3 → 5; queue and worker added candidates; main and service modified.
- Relations: 7 added and 1 removed **candidates**, no confirmed added or removed relations. A name-match candidate linking worker to service's `new` is a false association; don't present every candidate as a real call.
- Behaviour: branch or loop syntax changed; the report does **not** identify delayed storage or prove runtime behaviour.
- Coverage: 8 indexed, 10 unsupported, 0 excluded, 0 failed, 0 deferred; enumeration complete within RC5 scope. Samples show at most five items per row.
- Exact event snapshots are compared, not the merge base. Rust static analysis only; incomplete coverage may hide changes. No application code is built or run by the Action.

## If GitHub Actions is slow

Open the [successful rehearsal summary](https://github.com/SSC-SDE/csb-live-demo/actions/runs/51973533739) or the local `rehearsal-review.png` and clearly identify it as the earlier rehearsal, not the live PR result. Return to the live PR when its check finishes. Do not merge the rehearsal or imply its result is the live run.
