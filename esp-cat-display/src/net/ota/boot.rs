use super::KEYS;
use esp_bootloader_esp_idf::partitions::{
    self, AppPartitionSubType, DataPartitionSubType, FlashStorage, PartitionEntry, PartitionType,
};
use esp_cat::ota::{BLOCK, CAPACITY, Failure};
use esp_hal::{
    rom::crc::crc32_le,
    rtc_cntl::{Rtc, Rwdt, RwdtStage},
};

use partitions::Error::Invalid;

pub(crate) struct Device {
    flash: FlashStorage<'static>,
    inactive: PartitionEntry,
    metadata: PartitionEntry,
    page: u32,
    sequence: u32,
    pub(super) trial: bool,
    wdt: Rwdt,
    pub(super) buffer: &'static mut [u8; BLOCK],
}

impl Device {
    pub(crate) fn new(
        flash: esp_hal::peripherals::FLASH<'static>,
        rtc: esp_hal::peripherals::RTC_TIMER<'static>,
    ) -> Option<Self> {
        KEYS?;
        let wdt = Rtc::new(rtc).rwdt;
        let flash = FlashStorage::new(flash, Default::default()).ok()?;
        let mut result = Self::inspect(flash, wdt).ok()?;
        if result.trial {
            super::progress(Some(esp_cat::ota::Progress::REBOOT));
            result
                .wdt
                .set_timeout(RwdtStage::Stage0, esp_hal::time::Duration::from_secs(120));
            result.wdt.enable();
        }
        Some(result)
    }

    fn inspect(mut flash: FlashStorage<'static>, wdt: Rwdt) -> Result<Self, partitions::Error> {
        static BUFFER: static_cell::ConstStaticCell<[u8; BLOCK]> =
            static_cell::ConstStaticCell::new([0; BLOCK]);
        let buffer = BUFFER.take();
        let pt = partitions::read_partition_table(
            &mut flash,
            &mut buffer[..partitions::PARTITION_TABLE_MAX_LEN],
        )?;
        let get = |kind, offset, len| {
            let p = pt.find_partition(kind)?.ok_or(Invalid)?;
            if p.offset() != offset || p.len() != len {
                return Err(Invalid);
            }
            Ok(p)
        };
        let metadata = get(PartitionType::Data(DataPartitionSubType::Ota), 0xe000, 8192)?;
        let a = get(
            PartitionType::App(AppPartitionSubType::Ota0),
            0x10000,
            CAPACITY as u32,
        )?;
        let b = get(
            PartitionType::App(AppPartitionSubType::Ota1),
            0x710000,
            CAPACITY as u32,
        )?;
        let running = pt.booted_partition()?.ok_or(Invalid)?.offset();
        let mut otadata = metadata.as_flash_region(&mut flash)?;
        let mut entries = [None; 2];
        for (i, item) in entries.iter_mut().enumerate() {
            let mut raw = [0; 32];
            otadata.read(i as u32 * BLOCK as u32, &mut raw)?;
            *item = esp_cat::ota::entry(raw, crc32_le);
        }
        let (running_slot, inactive) = if running == a.offset() {
            (0, b)
        } else if running == b.offset() {
            (1, a)
        } else {
            return Err(Invalid);
        };
        let (index, sequence, trial) =
            esp_cat::ota::active(entries, running_slot).ok_or(Invalid)?;
        Ok(Self {
            flash,
            inactive,
            metadata,
            page: index as u32 * BLOCK as u32,
            sequence,
            trial,
            wdt,
            buffer,
        })
    }

    fn mark(&mut self, offset: u32, sequence: u32, state: u32) -> Result<(), partitions::Error> {
        let mut region = self.metadata.as_flash_region(&mut self.flash)?;
        let mut raw = [0xff; 32];
        raw[..4].copy_from_slice(&sequence.to_le_bytes());
        raw[24..28].copy_from_slice(&state.to_le_bytes());
        raw[28..].copy_from_slice(&crc32_le(u32::MAX, &sequence.to_le_bytes()).to_le_bytes());
        region.erase(offset, offset + BLOCK as u32)?;
        region.write(offset, &raw)?;
        let mut readback = [0; 32];
        region.read(offset, &mut readback)?;
        if readback != raw {
            return Err(partitions::Error::StorageError);
        }
        Ok(())
    }

    pub(super) fn confirm(&mut self) {
        if self.trial {
            if self.mark(self.page, self.sequence, 2).is_err() {
                esp_hal::system::software_reset()
            }
            self.trial = false;
            self.wdt.disable();
            esp_cat::info!("OTA confirmed");
        }
    }

    pub(super) fn activate(&mut self) -> Result<(), Failure> {
        self.mark(BLOCK as u32 - self.page, self.sequence + 1, 0)
            .map_err(|_| Failure::Flash)
    }

    pub(super) fn write(&mut self, offset: u32, n: usize) -> Result<(), Failure> {
        let mut slot = self
            .inactive
            .as_flash_region(&mut self.flash)
            .map_err(|_| Failure::Flash)?;
        slot.erase(offset, offset + BLOCK as u32)
            .and_then(|()| slot.write(offset, &self.buffer[..n]))
            .and_then(|()| slot.read(offset, &mut self.buffer[..n]))
            .map_err(|_| Failure::Flash)
    }
}
