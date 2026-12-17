# CI

| Workflow                  | What                                                                  | Required check |
|---------------------------|-----------------------------------------------------------------------|----------------|
| `ci.yml`                  | All Rust crates, the SHA-3 spec in `specs/`, and `actions.lock`       | `ci`           |
| `merge-queue.yml`         | The only workflow in the merge queue: fmt and tests on x86_64 Linux   | reports all    |
| `c.yml`                   | C extractions (`c-extraction.yml`), on `main` only                    |                |
| `*-hax.yml`               | hax extraction and F* lax checking                                    | per workflow   |
| `acvp.yml`                | ACVP validation (nightly)                                             |                |
| `*-bench.yml`             | Performance tracking                                                  |                |
| `docker-*.yml`            | CI images                                                             |                |
| `psq-proverif.yml`        | ProVerif model of PSQ                                                 |                |
| `workspace-changelog.yml` | Changelog entries                                                     |                |

- `ci.yml` tests the whole workspace at once, and every pull request runs all
  of it. A new workspace member is tested automatically. Per-crate settings
  are `TEST_FEATURES`, `TEST_EXCLUDE`, `.github/scripts/check-features.sh`,
  and the crate lists of the sanitizer, cross and fuzz jobs. Tests, benches
  and examples that need a feature declare it in `required-features`, so the
  feature checks skip them without it.
- Only the `test` jobs use `rust-cache`, saved on `main` only, to stay within
  the 10 GB of cache storage. `.github/actions/hax` is a copy of
  `hacspec/hax-actions` that caches the Nix store in one entry per version.
- macOS runners are scarce, so macOS only runs `test (aarch64-macos)` and the
  `macos` job of `c.yml`. Other aarch64 jobs run on `ubuntu-24.04-arm`.
- Every action is pinned to a commit in `actions.lock`. After adding a
  workflow or changing a `uses:`, run `gh actions-lock`
  ([gh-actions-lock](https://github.com/github/gh-actions-lock)); the
  `actions-lock` job in `ci.yml` verifies the lockfile.
- Pull requests may break the C extractions; they are fixed afterwards.
  Changes to `.docker/c/` are checked by `docker-c-build-test.yml`.

## Pull requests, merge queue, nightly

| Check                                  | Pull request | Merge queue | Push to `main` | Nightly |
|----------------------------------------|:------------:|:-----------:|:--------------:|:-------:|
| fmt                                    | ✓            | ✓           | ✓              | ✓       |
| clippy, `cargo check --all-targets`    | ✓            |             | ✓              | ✓       |
| Tests on x86_64 Linux                  | ✓            | ✓ (debug)   | ✓              | ✓       |
| Tests on other platforms, features, MSRV, no_std, wasm, cross, sanitizers, valgrind, benchmarks | ✓ | | ✓ | ✓ |
| Fuzzing                                | 30 s/target  |             | 30 s/target    | 5 min/target |
| C extractions                          |              |             | ✓              |         |
| hax extraction and lax                 | ✓            |             | ML-KEM, ML-DSA | ✓       |
| Performance benchmarks                 |              |             | ✓              |         |
| ACVP validation                        |              |             |                | ✓       |

The merge queue only catches conflicts between pull requests. Required checks
apply there too, so `merge-queue.yml` reports each of them with the result of
its sanity check. **Its list must match the `main` ruleset**, or the queue
waits forever. Its copy of `TEST_EXCLUDE`/`TEST_FEATURES` is checked against
`ci.yml` by the `lint` job.

The nightly run catches breakage from new dependency releases (there is no
committed `Cargo.lock`).

## Running locally

With the variables from the `env` section of `ci.yml`:

```sh
cargo nextest run --workspace $TEST_EXCLUDE --features "$TEST_FEATURES"
# MSRV
CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=fallback cargo generate-lockfile
cargo hack check --rust-version --workspace --ignore-private --no-dev-deps --lib --exclude libcrux
```
