// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (C) 2026 Julian A. Loy.

//! Fuzzes the partition map readers (GPT, APM, MBR) over a whole-disk image: the map, then the
//! slice of every partition it names.

#![no_main]

use std::sync::Arc;

use atlas_fs_core::io::block::{BlockSource, MemSource};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let source: Arc<dyn BlockSource> = Arc::new(MemSource::new(data));
    let Ok(Some(map)) = atlas_partition::read(&*source) else {
        return;
    };
    for part in map.partitions.iter().take(64) {
        // A range that does not fit the disk is an error, never a panic.
        let _ = part.slice(Arc::clone(&source));
    }
});
