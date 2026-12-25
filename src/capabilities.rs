// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (C) 2026 Julian A. Loy.
//! What this crate can do, as data (Y5 A1). The README table is generated from it;
//! `tests/capabilities.rs` fails when the two drift apart.

use atlas_fs_core::capability::{Capabilities, Cell, Feature as F, Kind, Level as L};

const PARTITION_READ: &[Cell] = &[
    Cell::new(F::Browse, L::GeneratedImages).proof("doc:tools/y5/diff-check.sh").note("MBR (sfdisk) and GPT (sgdisk) with a FAT volume read through the map; Apple Partition Map is read, not differentially checked; damage is reported, not hidden"),
    Cell::new(F::Other("Hybrid and protective maps"), L::Implemented),
];

const PARTITION_WRITE: &[Cell] = &[];

/// What this crate reads and writes, per feature, and how each is known.
pub const CAPABILITIES: &[Capabilities] = &[Capabilities::new(
    "partition",
    "GPT, MBR and Apple Partition Map",
    Kind::PartitionMap,
    PARTITION_READ,
    PARTITION_WRITE,
)
.crate_name("atlas-partition")
.limits(&["Writing partition tables is general disk management and is not part of this crate: it is general disk management."])];
