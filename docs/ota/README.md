# Wi-Fi firmware updates for the ESP32-S3

Home Assistant sends a locally built release to one paired panel. It polls the
private release directory hourly. Manual installation is the
default. Enable automatic installation in the integration options only if
unattended reboots are acceptable. A meeting blocks installation. HA records
each automatic attempt before upload so a failed bundle requires a manual
retry. Keep the USB port accessible for recovery.

## Pair once over USB

This procedure targets the 16 MiB ESP32-S3. Verify the chip, flash size,
power and USB recovery path first. Back up the existing flash securely.
Repartitioning replaces the existing boot layout. Never interrupt this step.
Do not use the stock espflash bootloader for this layout. A rollback-capable
second-stage bootloader is required.

1. Set up the normal Rust and HA build environments. Use an isolated ESP-IDF
   v6.1.1 toolchain for the vendor bootloader only. Copy the IDF hello_world
   example to a clean build directory, copy this directory's sdkconfig.defaults
   into it and run `idf.py set-target esp32s3` then `idf.py bootloader`.
   Confirm CONFIG_BOOTLOADER_APP_ROLLBACK_ENABLE=y in sdkconfig and the
   corresponding define in build/bootloader/config/sdkconfig.h. Keep
   build/bootloader/bootloader.bin as BOOT. Generate the partition binary with
   `python "$IDF_PATH/components/partition_table/gen_esp32part.py" --flash-size 16MB docs/ota/partitions.csv partitions.bin`.
2. From the project root, generate fresh keys once per panel. Back up the
   directory offline with encryption. Only verify.pub goes to HA. The signing
   key stays on the build host. Keep all raw images, ELF files and build caches
   private because they contain device credentials.

```sh
umask 077
export KEYS="$PWD/.tools/panel-keys"
export PY="$PWD/esp-cat-ha-plugin/.venv/bin/python"
"$PY" esp-cat-ha-plugin/tools/ota.py init "$KEYS"
```

3. Use these same key paths on every build, alongside the normal panel
   environment and private build credentials. Increment the numeric firmware
   version for each new release. Use espflash 4.7.0 without --merge.

```sh
export ESP_CAT_OTA_KEY_FILE="$KEYS/device.key"
export ESP_CAT_OTA_PUB_FILE="$KEYS/verify.pub"
make fw-build
espflash save-image --chip esp32s3 --flash-size 16mb \
  "${CARGO_TARGET_DIR:-esp-cat-display/target}/xtensa-esp32s3-none-elf/release/esp-cat" app.bin
"$PY" esp-cat-ha-plugin/tools/ota.py pack "$KEYS" app.bin release.ota
```

4. **Initial USB provisioning only.** Set PORT and BOOT to the verified device
   port and bootloader path. With esptool 5 use the following command.
   This installs the known-good initial app in slot A and initializes the
   selection records. Repeating this resets the device's slot history.

```sh
esptool --chip esp32s3 --port "$PORT" write-flash --flash-size 16MB \
  0x0 "$BOOT" 0x8000 partitions.bin 0xe000 "$KEYS/initial.bin" 0x10000 app.bin
```

5. Copy verify.pub to `/config/esp_cat/firmware/<entry_id>.pub` under the
   integration config entry ID. Use a private directory accessible to HA.
   Check the installed version on the panel's firmware update entity.

## Publish later builds

Repeat step 3 with a new output file. Copy the encrypted bundle to a temporary
file in the same HA directory, then rename it to `<entry_id>.ota`. Never serve
this directory from www. The HA update entity checks the signature and the
paired key ID. Use the update entity's Install button or enable automatic
installation. A build on a disconnected machine cannot trigger installation
until the bundle is delivered to HA. A GitHub release is not a trusted input.
After the atomic rename, a publisher can call `homeassistant.update_entity`
once for the panel firmware entity to check immediately. This respects the
installation mode and meeting guard. Otherwise the next hourly check picks it up.

The authenticated POST to /ota carries a 64-byte ESPCAT01 header, a 64-byte
Ed25519 signature and ChaCha20-Poly1305 encrypted blocks. The header includes
the version, image length, nonce prefix and SHA-256 digest. The panel verifies
each 4096-byte block before writing the inactive slot. It hashes flash readback
before selecting that slot. Only a strictly newer version is eligible.
Acceptance of the upload is provisional. HA waits for the expected version,
paired key and confirmation after reboot.

During an update the upper-right badge shows the percentage written to the
inactive slot. After two seconds, the estimated transfer time uses a smoothed
rate of bytes received, written and read back. It excludes restart time.
The badge reaches 100% after validation and activation and clears after boot
confirmation or a rejected upload. The previously installed firmware must already support
the badge to show transfer progress.

The first boot must receive and display an HA snapshot before confirmation.
A reset before confirmation rolls back on the next boot. The trial watchdog
limits the wait for HA. If HA is offline, restore connectivity before retrying.
A bad image that cannot reach the watchdog may require a power cycle. A broken
bootloader, damaged flash or lost provisioning keys can require USB recovery.
Never burn eFuses as part of this procedure.

This protects the firmware bundle, not other HTTP traffic. A network observer
can still see HTTP credentials and attempt disruption. Isolate the LAN and
protect HA storage. No hardware secure boot or flash encryption is enabled
here. Rotate compromised pairing material by USB reprovisioning.
