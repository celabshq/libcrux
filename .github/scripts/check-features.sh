#!/usr/bin/env bash
#
# Checks the feature combinations of every crate with cargo-hack. The
# arguments are passed to every `cargo hack check`, e.g.:
#
#   check-features.sh --no-dev-deps   # libraries, without dev-dependencies
#   check-features.sh --all-targets   # also tests, benches and examples
#
# Without dev-dependencies, features they enable can't hide missing feature
# dependencies of a library. With all targets, code that is only built for
# some features is checked as well. Targets that need a feature declare it in
# `required-features` and are skipped without it.
#
# On aarch64, only the crates with architecture-specific features are checked.

set -u

ARGS=("$@")
failed=()
check() {
  local crate=$1
  shift
  cargo hack check -p "$crate" --keep-going "$@" "${ARGS[@]}" || failed+=("$crate")
}
powerset=(--feature-powerset --depth 2)

# `simd256` only builds on x86_64, `simd128` only on aarch64.
case "$(uname -m)" in
  x86_64) no_simd=simd128 ;;
  aarch64 | arm64) no_simd=simd256 ;;
  *)
    echo "unsupported architecture: $(uname -m)" >&2
    exit 1
    ;;
esac

for crate in libcrux-aes libcrux-intrinsics libcrux-ml-dsa libcrux-sha3; do
  check "$crate" "${powerset[@]}" --exclude-features "$no_simd"
done
# Known issue: `check-secret-independence` doesn't build with any
# parameter set.
check libcrux-ml-kem "${powerset[@]}" --exclude-features "$no_simd" \
  --mutually-exclusive-features check-secret-independence,mlkem512 \
  --mutually-exclusive-features check-secret-independence,mlkem768 \
  --mutually-exclusive-features check-secret-independence,mlkem1024

if [ "$no_simd" = simd128 ]; then
  for crate in \
    hpke-rs-crypto \
    hpke-rs-rust-crypto \
    libcrux-blake2 \
    libcrux-chacha20poly1305 \
    libcrux-curve25519 \
    libcrux-digest \
    libcrux-ecdh \
    libcrux-ecdsa \
    libcrux-ed25519 \
    libcrux-hacl-rs \
    libcrux-hkdf \
    libcrux-hmac \
    libcrux-hmac-drbg \
    libcrux-kem \
    libcrux-kmac \
    libcrux-macros \
    libcrux-nist-kdf \
    libcrux-p256 \
    libcrux-p384 \
    libcrux-platform \
    libcrux-poly1305 \
    libcrux-psq \
    libcrux-rsa \
    libcrux-secrets \
    libcrux-sha2 \
    libcrux-traits
  do
    check "$crate" "${powerset[@]}"
  done

  for crate in hpke-rs hpke-rs-libcrux; do
    check "$crate" "${powerset[@]}" \
      --mutually-exclusive-features draft-connolly-cfrg-hpke-mlkem,draft-ietf-hpke-pq
  done
  # Known issue: `libcrux-aes` does not support `check-secret-independence`.
  check libcrux-aead "${powerset[@]}" \
    --mutually-exclusive-features check-secret-independence,aesgcm128 \
    --mutually-exclusive-features check-secret-independence,aesgcm256
  # Too many features for a powerset; the crate is also not buildable
  # without `std` (staticlib/cdylib crate types).
  check libcrux --each-feature --features std
fi

if [ ${#failed[@]} -ne 0 ]; then
  echo "::error::Feature checks ($*) failed for: ${failed[*]}"
  exit 1
fi
