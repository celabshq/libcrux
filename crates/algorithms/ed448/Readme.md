# Ed448

Portable Rust implementation of Ed448 and Ed448ph as specified in
[RFC 8032](https://www.rfc-editor.org/rfc/rfc8032), built on the field arithmetic of
`libcrux-curve448` and SHAKE256 from `libcrux-sha3`.

## `no_std` support

This crate supports `no_std` targets, and does not perform any heap allocations.

