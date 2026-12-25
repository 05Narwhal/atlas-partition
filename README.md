# atlas-partition

[![crates.io](https://img.shields.io/crates/v/atlas-partition.svg)](https://crates.io/crates/atlas-partition) [![docs](https://img.shields.io/badge/docs-disk--atlas.julianloy.com-blue)](https://disk-atlas.julianloy.com/docs) [![CI](https://github.com/05Narwhal/atlas-partition/actions/workflows/ci.yml/badge.svg)](https://github.com/05Narwhal/atlas-partition/actions/workflows/ci.yml) ![License](https://img.shields.io/crates/l/atlas-partition.svg)

**Read GPT, MBR and Apple Partition Map partition tables, and learn what is damaged instead of guessing.**

A disk can describe its partitions in three common ways. `atlas-partition` reads all of them behind one call, `read(source)`, and returns each partition as a bounded slice of the disk's `BlockSource` together with a type hint, ready to hand to a filesystem reader.

## Features

- **GPT**, with a fallback to the backup header when the primary is damaged.
- **MBR**, including extended partitions and protective-MBR detection.
- **Apple Partition Map (APM)**.
- **Damage is reported, not hidden.** Anything the reader could work around is listed in `PartitionMap::damage` (for example a bad primary GPT header with a good backup, or an entry that points past the end of the disk), and the rest of the map is still returned.
- Partitions are `Slice`s of the underlying source, so a filesystem reader can mount one without copying anything.
- `Scheme`, `PartitionType`, `TypeHint` and `Guid` describe what was found.

## Quick start

```rust,no_run
use std::path::Path;

use atlas_fs_core::io::file::FileSource;

let source = FileSource::open(Path::new("disk.img"))?;
if let Some(map) = atlas_partition::read(&source)? {
    for partition in &map.partitions {
        println!("{} at {} for {} bytes", partition.number, partition.start, partition.len);
    }
}
```

## Result semantics

Every reader has the same shape, `read(source) -> Result<Option<PartitionMap>>`:

| Result | Meaning |
|---|---|
| `Ok(None)` | The map's signature is not there. |
| `Ok(Some(map))` | A map was read; check `map.damage` for anything that was worked around. |
| `Err(_)` | The signature is there but the map is damaged beyond use. |

The `gpt`, `mbr` and `apm` modules expose each reader separately when you already know the scheme.

## Safety and robustness

- **No `unsafe`.** The crate is `#![forbid(unsafe_code)]`.
- **On-disk bytes are hostile.** Every length, offset and count read from a disk is validated before use. Damage is returned as an error, never a panic, an unchecked index or an unbounded loop.
- **Lints enforce it.** Clippy's `indexing_slicing`, `arithmetic_side_effects`, `unwrap_used`, `expect_used` and `panic` lints are on for the library code.
- **Read-only.** Nothing in this crate writes to a disk or image.

## Feature flags

- `test-util`: exposes the synthetic test image builders this crate's own tests use, for tests of crates built on it. It is not part of the stable API.

## Install

```toml
[dependencies]
atlas-partition = "26.2.0-a"
```

Versions follow `26.MAJOR.MINOR-STAGE`: the year, the major and minor version, and a stage letter (`a` alpha, `b` beta, `s` stable). Cargo treats a stage suffix as a pre-release, so name the version exactly as above.

Minimum supported Rust version: 1.88 (edition 2024).

## Documentation

Guides and reference live at [disk-atlas.julianloy.com/docs](https://disk-atlas.julianloy.com/docs).

## Licence

Licensed under either of Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE)) or MIT license
([LICENSE-MIT](LICENSE-MIT)) at your option.

<!-- atlas-family -->
## The atlas family

`atlas-partition` is one of the `atlas-*` crates: read-only, safe-Rust readers for disk formats, built for [Disk Atlas](https://github.com/05Narwhal/DiskAtlas), a fast cross-platform file explorer that reads disks the host OS cannot. They share the traits in [`atlas-fs-core`](https://github.com/05Narwhal/atlas-fs-core).

| Crate | What it reads |
|---|---|
| [`atlas-fs-core`](https://github.com/05Narwhal/atlas-fs-core) | Core traits and types for reading filesystems and disk images: BlockSource, FileSystem, DirStream and one error type |
| [`atlas-partition`](https://github.com/05Narwhal/atlas-partition) | Read GPT, MBR and Apple Partition Map partition tables, with damage reported instead of hidden |
| [`atlas-fat`](https://github.com/05Narwhal/atlas-fat) | Read FAT12, FAT16 and FAT32 volumes: boot sector, cluster chains, 8.3 and long names |
| [`atlas-exfat`](https://github.com/05Narwhal/atlas-exfat) | Read exFAT volumes: boot sector, allocation bitmap, entry sets, contiguous and chained files |
| [`atlas-ntfs`](https://github.com/05Narwhal/atlas-ntfs) | Read NTFS volumes: MFT records, attribute lists, $I30 indexes, LZNT1 compression, alternate data streams and reparse points |
| [`atlas-hfsplus`](https://github.com/05Narwhal/atlas-hfsplus) | Read HFS+ and HFSX volumes: catalog and extents B-trees, hard links, decmpfs compression, extended attributes and journal replay |
| [`atlas-hfs`](https://github.com/05Narwhal/atlas-hfs) | Read classic HFS (Mac OS Standard) volumes: master directory block, catalog and extents B-trees, forks, Mac text encodings |
| [`atlas-apfs`](https://github.com/05Narwhal/atlas-apfs) | Read APFS containers: checkpoints, object maps, volumes, snapshots, sealed volumes, extended attributes and decmpfs compression |
| [`atlas-btrfs`](https://github.com/05Narwhal/atlas-btrfs) | Read Btrfs volumes: chunk map, subvolumes, inline, regular and sparse extents, zlib, LZO and zstd compression, crc32c checksums |
| [`atlas-xfs`](https://github.com/05Narwhal/atlas-xfs) | Read XFS volumes, versions 4 and 5: shortform, block, leaf and node directories, extent and B-tree data forks |
| [`atlas-iso9660`](https://github.com/05Narwhal/atlas-iso9660) | Read ISO 9660 (ECMA-119) discs with Joliet and Rock Ridge extensions |
| [`atlas-udf`](https://github.com/05Narwhal/atlas-udf) | Read UDF (ECMA-167, OSTA UDF 1.02 to 2.60) discs and images: metadata partitions, extended entries, sparse files |
| [`atlas-dmg`](https://github.com/05Narwhal/atlas-dmg) | Read Apple disk images (UDIF .dmg): zlib, bzip2, LZFSE, LZMA and ADC chunks, plus a bounded property list parser |
| [`atlas-sparsebundle`](https://github.com/05Narwhal/atlas-sparsebundle) | Read Apple sparse bundle and sparse image disk images |
| [`atlas-dc42`](https://github.com/05Narwhal/atlas-dc42) | Read DiskCopy 4.2 floppy disk images |
| [`atlas-vhd`](https://github.com/05Narwhal/atlas-vhd) | Read Microsoft VHD and VHDX virtual disks: fixed, dynamic and differencing images |
| [`atlas-vmdk`](https://github.com/05Narwhal/atlas-vmdk) | Read VMware VMDK virtual disks: monolithic sparse, stream-optimized and descriptor-based images |
| [`atlas-vdi`](https://github.com/05Narwhal/atlas-vdi) | Read VirtualBox VDI virtual disks: dynamic and fixed images |
| [`atlas-luks`](https://github.com/05Narwhal/atlas-luks) | Read LUKS1 and LUKS2 encrypted volumes: keyslot unlock with PBKDF2 or Argon2, AES-XTS and AES-CBC sector decryption |
| [`atlas-bitlocker`](https://github.com/05Narwhal/atlas-bitlocker) | Read BitLocker encrypted volumes: FVE metadata, password and recovery-password unlock, AES-XTS and AES-CBC sector decryption |

Made by Julian A. Loy · [julianloy.com](https://julianloy.com) · [Documentation](https://disk-atlas.julianloy.com/docs)
## Capabilities

<!-- capabilities:partition -->
**GPT, MBR and Apple Partition Map** (partition map)

| Feature | Read | Write |
|---|---|---|
| Browse | generated images (`doc:tools/y5/diff-check.sh`): MBR (sfdisk) and GPT (sgdisk) with a FAT volume read through the map; Apple Partition Map is read, not differentially checked; damage is reported, not hidden | - |
| Hybrid and protective maps | implemented | - |

Limits and unsupported features:

- Writing partition tables is general disk management and is not part of this crate: it is general disk management.
<!-- /capabilities:partition -->
