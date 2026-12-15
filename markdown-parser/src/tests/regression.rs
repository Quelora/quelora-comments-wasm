/*
 * Quelora — quelora-comments-wasm
 * Copyright (C) 2026 Germán Zelaya — https://quelora.org
 * SPDX-License-Identifier: MIT
 *
 * This file is part of Quelora. See the LICENSE file for terms.
 */

//! The flags that existed before `FIDELITY` (task 8.4) keep their output byte
//! for byte. The digests below were recorded from `main` at `003dce5` (the 8.1
//! parser, the binary the widget vendors since 8.2) over the golden rows, the
//! XSS vectors, the size rows and 5,000 random inputs; any change in any
//! output of any of these flag sets changes its digest.

use super::{golden, perf, random_inputs, vectors};
use crate::render_markdown;

/// FNV-1a, 64 bits: stable across builds and platforms.
fn fnv1a(hash: &mut u64, bytes: &[u8]) {
    for &b in bytes {
        *hash ^= u64::from(b);
        *hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
}

/// The corpus: every input the other tests name, and random ones.
fn corpus() -> Vec<String> {
    let mut inputs: Vec<String> = golden::GOLDEN.iter().map(|g| g.input.to_string()).collect();
    inputs.extend(vectors::all_inputs());
    inputs.extend(perf::size_rows().into_iter().map(|(_, s)| s));
    inputs.extend(random_inputs(5_000, 0x0084_f1de_11e7_0003));
    inputs
}

/// Every flag value of 8.1 worth pinning: none, each provider alone, every
/// feature alone and combined, and the reserved bits of 8.1 (`0x00E0`,
/// `0xFC00`…) set on top of all features except bit 10.
const LEGACY_FLAGS: &[(u32, u64)] = &[
    (0x0000, 0x6cd3_9471_8c03_f75d),
    (0x0001, 0x7984_6930_383b_a3dd),
    (0x0002, 0xf655_cd89_5fc6_62f6),
    (0x0004, 0x350e_74fa_abc2_b1c7),
    (0x0008, 0xfa02_e813_9322_6ec0),
    (0x0010, 0x6b92_d11e_13fb_4ec8),
    (0x001F, 0x17f7_ccac_17bb_f65c),
    (0x0100, 0x2621_c878_d296_deec),
    (0x0200, 0x6cd3_9471_8c03_f75d),
    (0x0300, 0x2145_885d_28ba_6770),
    (0x0110, 0x4f7c_4b6f_e8d6_eafd),
    (0x011F, 0xbcad_f126_1830_722d),
    (0x021F, 0x5f8a_e5eb_2920_6c75),
    (0x031F, 0xd904_5eb0_fbc3_fe7a),
    (0x00E0, 0x6cd3_9471_8c03_f75d),
    (0xFFFF_FBFF, 0xd904_5eb0_fbc3_fe7a),
];

#[test]
fn flags_before_fidelity_keep_their_output() {
    let inputs = corpus();
    let mut wrong = Vec::new();
    for &(flags, expected) in LEGACY_FLAGS {
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        for input in &inputs {
            fnv1a(&mut hash, render_markdown(input, flags).as_bytes());
            fnv1a(&mut hash, &[0xff]);
        }
        if hash != expected {
            wrong.push(format!("(0x{flags:08X}, 0x{hash:016x})"));
        }
    }
    assert!(wrong.is_empty(), "{} inputs; digests that changed:\n{}", inputs.len(), wrong.join(",\n"));
}
