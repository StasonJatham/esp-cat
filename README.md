# ESP Cat

Meet Paul, an orange pixel cat for your desk. When a Home Assistant helper turns on, the cat puts on a headset. Turn it off and the cat goes back to work. Add room temperature, humidity, weather or a door camera when you're ready.

- **[Physical display](#set-up-a-desk-panel)** — A Rust firmware image runs on an ESP32-S3. A Home Assistant integration sends local updates and lets you choose the sensors and seven widget positions. No cloud account, AI key, camera or MQTT broker is required for basic use.
- **[Home Assistant dashboard card](esp-cat-ha-plugin/README.md#standalone-dashboard-card)** — Run the cat in your browser without a physical panel or the integration. [Download esp-cat-card.js](https://github.com/StasonJatham/esp-cat/releases/latest/download/esp-cat-card.js) and install it as a dashboard resource.

![Guard outfit in the dark and light dashboard themes with sample data](docs/previews/guard-dashboard.png)

## Set up a desk panel

### 1. Check your hardware and network

The reference board is the **diymore ESP32-S3 3.5-inch capacitive touch display** with 16 MB flash, 8 MB PSRAM and a 320 × 480 display used in landscape. Compare the pinout before buying or flashing a similar board. The firmware expects these connections.

| Interface | Connection |
| --- | --- |
| LCD | 40 MHz quad SPI, clock GPIO 47, data 0–3 on GPIO 21/48/40/39, chip select 45, backlight 1 |
| Touch | I²C address `0x3b`, SDA 4, SCL 8, interrupt 11 |
| Setup | USB data cable, 2.4 GHz Wi-Fi and a Home Assistant instance on the local network |

Give Home Assistant a stable IPv4 address. The panel accepts state updates only from the source IP compiled into it. If you use containers or NAT, check which source IP reaches the panel. Allow Home Assistant to reach TCP port 8080 on the panel.

**Keep the panel on a trusted network.** Its HTTP traffic includes the panel key in plaintext. The Wi-Fi password can be recovered from firmware. Keep builds private and never expose the panel to the internet. See the [security guide](docs/security.md).

### 2. Build and flash

Clone or download [ESP Cat](https://github.com/StasonJatham/esp-cat) and run commands from the repository root. Install Git, Bash, [rustup](https://rustup.rs/), jq, OpenSSL and the [pinned ESP32-S3 compiler and linker](esp-cat-display/README.md#building-firmware). Install the USB flasher with `cargo install espflash --locked`. The flash script builds the firmware before writing it. Back up any existing firmware you need first.

Generate a unique panel key with `openssl rand -hex 32` and save it in your password manager. In **Bash**, replace the example SSID, Home Assistant address and USB port. The prompts keep both passwords out of your shell history.

```bash
export WIFI_SSID='your-wifi' HA_IP=192.168.1.10 HA_PORT=8123
read -rsp 'Wi-Fi password: ' WIFI_PASSWORD && echo
read -rsp 'Panel key: ' PANEL_KEY && echo
export WIFI_PASSWORD PANEL_KEY
PORT=/dev/ttyACM0 esp-cat-display/scripts/flash.sh
unset WIFI_PASSWORD PANEL_KEY
```

On macOS, look for a port like `/dev/cu.usbmodem…`. Find the new panel IP in your router's DHCP leases and reserve it. Changing the Wi-Fi credentials, Home Assistant source IP or panel key requires another build and flash.

### 3. Connect Home Assistant

1. [Download the integration](https://github.com/StasonJatham/esp-cat/releases/latest/download/esp-cat-ha.zip) and extract it into your Home Assistant configuration directory. Alternatively, copy the [esp_cat directory](esp-cat-ha-plugin/custom_components/esp_cat) into `custom_components/`. The resulting path should be `custom_components/esp_cat/manifest.json`.
2. Add `esp_cat_panel_desk: "YOUR_GENERATED_PANEL_KEY"` to Home Assistant's `secrets.yaml`, replacing the placeholder with the same key used for the flash. Restart Home Assistant.
3. Go to **Settings → Devices & services → Add integration → ESP Cat Panel**. Enter the **panel** IP without a URL scheme, port `8080` and the literal reference `!secret esp_cat_panel_desk` in **Panel key**.
4. If the connection fails, check the panel address, firewall and Wi-Fi first. For an authentication error, check the key and the **Home Assistant** source IP used in step 2.

### 4. Try one helper

1. Go to **Settings → Devices & services → Helpers → Create helper → Toggle**. Name it **ESP Cat Meeting**.
2. Open **ESP Cat Panel → Configure → Entities and sensors → Desk and events**. Select the toggle for **Meeting entity**. Leave the meeting timing fields blank.
3. Submit the form, then choose **Save & close**. Turn the helper on and off. The meeting scene has priority over other animations.

Alternatively, merge [quickstart.yaml](esp-cat-ha-plugin/examples/quickstart.yaml) into `configuration.yaml` before restarting Home Assistant. Merge existing `input_boolean` and `input_number` sections instead of repeating their keys. This creates `input_boolean.esp_cat_meeting`, `input_number.esp_cat_temperature` and `input_number.esp_cat_humidity`. Skip creating the toggle in the UI when using this example. Replace the helpers with real sensors whenever you like.

| In Entities and sensors | Choose a value from your Home Assistant |
| --- | --- |
| Desk and events → Meeting entity | Toggle, calendar or binary sensor that is on during meetings |
| Climate and day/night → Temperature entity | Numeric room temperature in °C |
| Climate and day/night → Humidity entity | Numeric relative humidity in % |

With only a meeting toggle, the integration tracks the session. To show existing statistics instead, select **all four** direct values for elapsed seconds, last start and end timestamps, and total minutes today. Combine conditions such as a calendar and a manual override in a Home Assistant helper.

Leave the layout at its defaults or use **Configure → Panel widgets / layout** to change individual slots. See the [integration guide](esp-cat-ha-plugin/README.md) for additional mappings, actions and troubleshooting.

## Local development

Start with [Contributing](CONTRIBUTING.md) to run host tests and render previews without a board. See the [display guide](esp-cat-display/README.md) for hardware details and the [animation contract](docs/animation-v2-contract.md) for the shared protocol.

## License

[MIT](LICENSE) © 2026 StasonJatham
