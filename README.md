# CodeShouldBehave live demo

A synthetic, dependency-free Rust order application used to demonstrate the published CodeShouldBehave Architecture Review Action on a pull request. No production data is used.

On `main`, the entrypoint calls `OrderService`, which saves directly to in-memory `Storage`:

```text
Order API / entrypoint → Order Service → Storage
```

Run `cargo run` and `cargo test`. The workflow in `.github/workflows/architecture-review.yml` installs the public Marketplace Action pinned to its v0.1.0 commit. Its advisory review appears in the pull request's Checks → Architecture review → Summary, not as a PR comment.

The rehearsal branch changes the example to an in-memory queue and a worker. This is a single-threaded demonstration, not a production broker or distributed system.
