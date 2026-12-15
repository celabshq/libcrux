# CI

## Workflows

| Workflow                  | What                                                                  | Required check |
|---------------------------|-----------------------------------------------------------------------|----------------|
| `ci.yml`                  | All Rust crates: tests, features, MSRV, no_std/cross, sanitizers, valgrind, fuzzing, benchmarks | `ci` |
| `merge-queue.yml`         | The only workflow in the merge queue: fmt and tests on x86_64 Linux   | reports all of them |
| `c.yml`                   | C extractions: re-extract, diff, build and test (`c-extraction.yml`)  | `c`            |
| `*-hax.yml`               | hax extraction and F* lax checking                                    | per workflow   |
| `acvp.yml`                | ACVP validation (nightly)                                             |                |
| `*-bench.yml`             | Performance tracking                                                  |                |
| `docker-*.yml`            | CI images                                                             |                |
| `psq-proverif.yml`        | ProVerif model of PSQ                                                 |                |
| `workspace-changelog.yml` | Changelog entries                                                     |                |

`ci.yml` tests the whole workspace at once instead of each crate on its own:
every crate is compiled once per platform, and a new crate is tested without
touching CI. Per-crate knowledge lives in a few places in `ci.yml`:
`TEST_FEATURES` (features enabled for the tests), `TEST_EXCLUDE` (crates that
are tested by their own job), the feature-check script, and the lists of
crates for the sanitizers, cross builds and fuzzing.

There are no path filters for Rust code: every pull request runs all of
`ci.yml`, which doesn't depend on hand-maintained dependency lists.

Only the `test` jobs cache their build (`Swatinem/rust-cache`, saved on `main`
only). The cache only holds third-party dependencies, so it is worth it only for
long jobs; everywhere else it would mostly take up space in the repository's
10 GB of cache storage.

The hax and ProVerif workflows install hax with `.github/actions/hax`, a copy of
`hacspec/hax-actions` that caches the Nix store as one entry per hax and F*
version, saved on `main` only. The original saves one cache entry per Nix store
path on every ref, which filled the cache storage and evicted everything else.

macOS runners are scarce: GitHub runs at most 5 macOS jobs at a time for the
whole organization, while there are plenty of Linux runners. The only
macOS-specific code is the CPU feature detection in `libcrux-platform`, so
macOS gets one test job (`test (aarch64-macos)`) and one job that builds all C
extractions (`macos` in `c.yml`). Everything that is about aarch64 rather than
macOS (NEON code, sanitizers, benchmarks, fuzzing) runs on `ubuntu-24.04-arm`.

The C extractions are slow, so pull requests skip the ones whose inputs they
don't change. The inputs are derived from the extracted crates with
`cargo metadata` (see `c-extraction.yml`), so they aren't maintained by hand
either. The skipped jobs count as passed, so the `c` check stays requirable.

## Pull requests, merge queue, nightly

A pull request gets the full signal. The merge queue only runs
`merge-queue.yml`, a quick sanity check of the merged result (`cargo fmt` and
the tests on x86_64 Linux) to catch the rare conflicts between pull requests
that were tested on their own. Required status checks also apply to the merge
queue, so `merge-queue.yml` reports each of them (`ci`, `c` and the required
hax checks) with the result of its sanity check. Its list of checks must match
the required status checks of the `main` ruleset, or the queue waits for a
check that never comes.

| Check                                | Pull request | Merge queue | Push to `main` | Nightly |
|--------------------------------------|:------------:|:-----------:|:--------------:|:-------:|
| fmt                                  | ✓            | ✓           | ✓              | ✓       |
| clippy, `cargo check --all-targets`  | ✓            |             | ✓              | ✓       |
| Tests on x86_64 Linux                | ✓            | ✓ (debug)   | ✓              | ✓       |
| Tests on all other platforms         | ✓            |             | ✓              | ✓       |
| Feature combinations, MSRV           | ✓            |             | ✓              | ✓       |
| no_std, wasm, cross, sanitizers, valgrind, benchmarks | ✓ |       | ✓              | ✓       |
| Fuzzing                              | 30 s/target  |             | 30 s/target    | 5 min/target, x86_64 and aarch64 Linux |
| C extraction diff, build and test    | if inputs changed |        | ✓              |         |
| hax extraction and lax               | ✓            |             | ML-KEM, ML-DSA | ✓       |
| Performance benchmarks (`*-bench.yml`) |            |             | ✓              |         |
| ACVP validation                      |              |             |                | ✓       |

Pushes to `main` run the full suite so that the caches pull requests restore
from are up to date. The nightly run catches breakage from new releases of
dependencies, as there is no committed `Cargo.lock`.

## Running locally

The jobs are plain cargo commands; for example the tests are

```sh
cargo nextest run --workspace $TEST_EXCLUDE --features "$TEST_FEATURES"
```

with the variables from the `env` section of `ci.yml`, and the MSRV check is

```sh
CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=fallback cargo generate-lockfile
cargo hack check --rust-version --workspace --ignore-private --no-dev-deps --lib --exclude libcrux
```
