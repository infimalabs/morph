//! CORE.RECIPE.NAVIGATE: the host names the frozen view; Morph decodes the address.
use morph::partition::Partition;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Unit {
    Title,
    Byte,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Snapshot<'a> {
    source: &'a str,
    checksum: u64,
    map: &'a str,
}

impl<'a> Snapshot<'a> {
    pub(super) fn new(source: &'a str, map: &'a str) -> Self {
        // FNV-1a of the exact seat-map bytes is a reproducible short label,
        // not authentication. Equality also compares the original map bytes.
        let checksum = map.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
        Self {
            source,
            checksum,
            map,
        }
    }
}

pub(super) struct Address<'a> {
    snapshot: Snapshot<'a>,
    unit: Unit,
    cell: usize,
    offset: u64,
}

impl<'a> Address<'a> {
    pub(super) fn new(snapshot: Snapshot<'a>, unit: Unit, cell: usize, offset: u64) -> Self {
        Self {
            snapshot,
            unit,
            cell,
            offset,
        }
    }

    pub(super) fn replay(
        &self,
        snapshot: Snapshot<'_>,
        unit: Unit,
        view: Partition<'_>,
    ) -> Option<u64> {
        if self.snapshot != snapshot || self.unit != unit {
            return None;
        }
        view.rank((self.cell, self.offset))
    }
}
