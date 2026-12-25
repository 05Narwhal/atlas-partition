## Reading a partition map

[`read`](crate::read) takes a [`BlockSource`](atlas_fs_core::io::block::BlockSource) of a whole disk or disk image and reads whichever map it carries. Each [`Partition`](crate::Partition) has its place in bytes, the type as stored, a hint about its content and, for GPT and Apple maps, a name.

```rust,no_run
use std::path::Path;
use std::sync::Arc;

use atlas_fs_core::io::block::BlockSource;
use atlas_fs_core::io::file::FileSource;

# fn main() -> Result<(), atlas_fs_core::error::Error> {
let disk: Arc<dyn BlockSource> = Arc::new(FileSource::open(Path::new("disk.img"))?);
let Some(map) = atlas_partition::read(disk.as_ref())? else {
    println!("no partition map: a bare volume or a blank disk");
    return Ok(());
};
println!("{:?}, {}-byte blocks", map.scheme, map.block_size);
for partition in &map.partitions {
    println!("{} {:?} {:?}", partition.number, partition.hint, partition.name);
    // The partition as a source of its own, ready for a filesystem reader.
    let volume = partition.slice(disk.clone())?;
    println!("  {} bytes", volume.len());
}
for damage in &map.damage {
    println!("damage: {damage}");
}
# Ok(())
# }
```

### The order of the maps

1. **GPT**, at the source's sector size, then at 512 and at 4096 bytes. An image of a 4096-byte-sector disk often reports 512, so this finds it.
2. **Apple Partition Map.**
3. **MBR.**

So on a disk with both a GPT and an MBR (a hybrid disk), the GPT wins. A GPT whose signature is there but that cannot be read is an error: the other maps are not tried instead. A protective MBR (type `0xEE`) with no readable GPT is an error too.

The [`gpt`](crate::gpt), [`mbr`](crate::mbr) and [`apm`](crate::apm) modules read one scheme each when you already know which you want.

### Results and damage

| Result | Meaning |
|---|---|
| `Ok(None)` | No map was found. |
| `Ok(Some(map))` | A map was read. Look at `map.damage` too. |
| `Err` | A map is there but is damaged beyond use, or the source cannot be read. |

Damage the reader could work around is listed in `damage`, and the rest of the map is still returned. A partition that claims to run past the end of the source is cut to the end and marked `truncated`. One that starts past the end is left out and reported.

### Type hints

[`TypeHint`](crate::TypeHint) is what the type code suggests: `Hfs`, `Apfs`, `CoreStorage`, `EfiSystem`, `Microsoft` (FAT, exFAT or NTFS), `Linux`, `NotData` or `Other`. It is only a hint. Look at the content before you mount it. The enum is non-exhaustive.

`Scheme` and [`PartitionType`](crate::PartitionType) keep what the map says: a type [`Guid`](crate::Guid), an MBR system ID or an Apple type string.

## GPT

A GUID Partition Table has a header in the second sector and a copy in the last one.

### What is checked

- The `EFI PART` signature.
- The header size, from 92 bytes to one sector, and the header CRC-32.
- That the header's own address is where it was read.
- An entry size of at least 128 bytes and a multiple of 128.
- An entry array of at most 4 MiB, and its CRC-32.

### The backup

When the first header is missing or fails a check, the reader uses the backup at the end of the source. It records why in `damage`. When both fail, the result is an error. The backup is read only when the first copy fails, so a backup that differs from a good first copy goes unnoticed.

A truncated image has lost its backup. It still opens when the first copy is good.

### What an entry gives

The entry's number (its index plus one), the type GUID, the start and length, and the UTF-16 name. Unused entries (all-zero type) are skipped. Type hints come from the GUIDs on [`Guid`](crate::Guid): HFS+, APFS, Core Storage, EFI System, Microsoft basic data and Linux filesystem data. Every other type is `Other`.

The disk GUID, each partition's own GUID and the attribute bits are not exposed.

## MBR

A Master Boot Record is four entries in the first sector. Addresses are LBA only, counted in the source's sector size. CHS fields are ignored.

### Telling a map from a boot sector

FAT and NTFS boot sectors end in the same `55 AA` as an MBR. So [`mbr::read`](crate::mbr::read) returns `None` when:

- the `55 AA` mark is missing;
- a boot flag is neither `0x00` nor `0x80`;
- a used entry has a length of zero;
- all four entries are empty.

### Extended partitions

Extended partitions (types `0x05`, `0x0F` and `0x85`) are followed through their chain of extended boot records. Logical partitions are numbered from 5 across all of them. The walk visits at most 128 records in total and stops at a loop. A broken link is recorded in `damage`, and what was found before it is kept.

### Type hints

| System ID | Hint |
|---|---|
| `0xAF` | `Hfs` |
| `0x01`, `0x04`, `0x06`, `0x07`, `0x0B`, `0x0C`, `0x0E` | `Microsoft` |
| `0xEF` | `EfiSystem` |
| `0x83` | `Linux` |
| anything else | `Other` |

## Apple Partition Map

The Apple map is big-endian. A driver descriptor (`ER`) sits in block 0, and one map entry (`PM`) per block follows from block 1.

### The block size

Optical disc images often state 2048-byte blocks but lay the entries out every 512 bytes. The reader walks the whole chain of entries for each likely size and takes the size that explains the map. It also reads a map that has no `ER` block.

### What an entry gives

The number, the start and length, the name and the type string. Text that is not ASCII becomes `U+FFFD`. Entries of zero length are skipped. At most 256 entries are read. A larger count, or a chain that breaks off, is recorded in `damage`.

The map lists itself, free space, drivers and patches as partitions. Their hint is `NotData`, so that you can leave them out of a list of volumes.

| Type string | Hint |
|---|---|
| `Apple_HFS`, `Apple_HFSX` | `Hfs` |
| `Apple_APFS` | `Apfs` |
| `Apple_CoreStorage` | `CoreStorage` |
| `Apple_partition_map`, `Apple_Free`, `Apple_Void`, `Apple_Patches`, `Apple_FWDriver`, `Apple_Driver…` | `NotData` |
| `DOS_FAT_…`, `Windows_FAT_…` | `Microsoft` |
| `Linux…` | `Linux` |

A map cannot tell HFS from HFS+. Both are `Hfs`.

## Limits and safety

### What this crate does not do

- **It never writes.** It does not create, resize, delete or repair a partition table.
- **Other schemes** are not read, such as BSD disklabels.
- **Overlapping partitions** are returned as the map stores them. They are not checked against each other.
- **Volume managers** are not opened here. A Core Storage or LVM partition is a partition; its contents need another crate.

### Hostile input

The crate has no `unsafe`. Every length, offset and count is checked before use, and every walk has a limit. Damage is an error or an entry in `damage`, never a panic.

### How it is known

MBR and GPT maps made by `sfdisk` and `sgdisk`, with a FAT volume read through them, agree with this reader. The Apple map is tested with maps built by the crate's own tests and has not been compared with another tool. [`CAPABILITIES`](crate::CAPABILITIES) holds the same as data.

The `test-util` feature shows the test image builders that the tests use, for crates that test against this one. They are not part of the stable API.
