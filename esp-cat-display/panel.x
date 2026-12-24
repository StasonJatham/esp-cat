INCLUDE "esp_hal_config.x"
INCLUDE "memory.x"
INCLUDE "alias.x"
INCLUDE "exception.x"

SECTIONS {
  .rotext_dummy (READONLY) : {
    . = ALIGN(ALIGNOF(.rodata));
    . = ALIGN(ALIGNOF(.rodata.wifi));
    . += SIZEOF(.flash.appdesc) + SIZEOF(.rodata) + SIZEOF(.rodata.wifi);
    . = ALIGN(0x10000) + 0x20;
    _rotext_reserved_start = .;
  } > ROTEXT
}
INSERT BEFORE .text;
SECTIONS {
  .rwdata_dummy (NOLOAD) : ALIGN(4) {
    . += SIZEOF(.vectors) + _rwtext_len;
  } > RWDATA
}
INSERT BEFORE .data;

SECTIONS {
  INCLUDE "rwtext.x"
  INCLUDE "rwdata.x"
}
INCLUDE "rodata.x"
INCLUDE "text.x"
INCLUDE "rtc_fast.x"
INCLUDE "rtc_slow.x"
INCLUDE "stack.x"
INCLUDE "dram2.x"
INCLUDE "dcache_reclaimed.x"
INCLUDE "metadata.x"
INCLUDE "eh_frame.x"
INCLUDE "hal-defaults.x"
INCLUDE "esp_idf_boot.x"
