# ESP Cat credential handling

## Deployment risks

- **Unencrypted panel traffic.** The panel checks the API key and source address for requests. Anyone who can observe the HTTP traffic between Home Assistant and the panel can read the state data and the key without prior knowledge of the key. A captured key can be reused from an allowed source.
- **Physical access to the panel.** Someone who obtains the device may recover the Wi-Fi password from flash and use it to join the network.

Keep the network restrictions, HA secret protections and encrypted backups described below. Revisit this decision if network exposure or physical custody changes. If the panel is lost or compromised, rotate both credentials.

## Home Assistant

Use separate random keys for each panel and AI endpoint. In Home Assistant's configuration directory, set two quoted strings in the existing `secrets.yaml` file under the names `esp_cat_panel_office` and `esp_cat_ai_office`. Keep that file private, outside Git, and protect backups with encryption. HA secrets are plaintext and can be read by anyone with filesystem access or code execution inside HA.

1. In ESP Cat's **Reconfigure** form, enter the literal reference `!secret esp_cat_panel_office`. Re-enter it when editing the panel. Reauthentication accepts the same syntax.
2. In **Options → AI**, use `!secret esp_cat_ai_office` if authentication is required. A blank field preserves the existing key only for an unchanged endpoint. Enter `-` to remove it. Select **Save**.
3. Reload the integration after changing secrets. The plugin resolves references locally at setup using HA's YAML loader. A missing or invalid reference blocks setup. Names must start with the matching prefix and have a suffix of 1–96 ASCII letters, digits or underscores.

Only references are saved in the entry when configured this way. Existing literal credentials remain supported and stay in entry data or options until replaced. Migrating does not erase older backups or recordings. Rotate old credentials if exposed. No HA core changes are required.

User calls to `react_ai`, `fetch_debug` and `fetch_logs` require HA administrator privileges. Trusted internal calls without a user context can still run. AI calls may transmit sensor data to the selected provider. Use HTTPS and avoid per-call keys, secrets in text, URLs, automation traces or entity attributes. A different AI endpoint never inherits the saved key. Both HTTP clients reject redirects. Treat log and diagnostic downloads as private.

## Display

Use a unique, high-entropy panel key, preferably 32 random bytes encoded as hex. The build rejects fewer than 16 characters. Supply `PANEL_KEY` and `WIFI_PASSWORD` via a secret manager as environment variables. Avoid shell history, command-line assignments, shell tracing and shared build caches.

The build uses OpenSSL on the host. A private temporary directory holds the SHA-256 verifier and Wi-Fi password until the build exits. The Rust firmware compares fixed-size digests with ctutils. This protects a random panel key against direct extraction from the image. Weak keys remain guessable. The Wi-Fi password is still recoverable from flash and build artifacts. Protect the build directory, old firmware, backups and the physical device. Older builds may also retain both credentials in Cargo metadata.

**Network exposure remains.** HTTP on port 8080 sends the reusable X-Panel-Key and state data in clear text. A network observer can replay requests. Use an isolated IoT network and firewall, allow only HA to reach the panel, and keep it off the public internet. The source-IP check alone provides no encryption. Optional LOG_CLIENT_IP grants an additional peer access to logs and, in debug builds, debug data. Leave it unset unless needed.

For rotation, build and flash with fresh credentials, update the HA secret and reload the integration. Verify delivery and rejection of the old key. Keep production debug disabled. Never flash the offline CI image. Run `make ci` to check authentication, secret handling, dependencies and the production ELF for the dummy panel key.
