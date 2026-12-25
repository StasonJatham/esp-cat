# Home Assistant and the ESP Cat display

Home Assistant owns the sensor mappings, theme, slideshow, timers and update
preferences. The panel receives the resulting dashboard values. It never needs a
Home Assistant access token to display them.

## When changes arrive

- Saving options or changing a panel timing number reloads the config entry.
  HA negotiates the panel capabilities at `GET /v2/caps`, then sends a complete
  dashboard snapshot. An unsaved options draft has no effect. Sensor selection,
  rules and other HA-only settings stay on the host.
- A watched sensor change queues an immediate update. The coordinator reads the
  latest values after acquiring the transfer lock. Multiple queued changes share
  one snapshot. Identical queued payloads within the same second are skipped
  after success. An explicit refresh always sends. Intermediate values can be
  superseded when the panel is busy.
- The periodic resync defaults to five seconds. The scheduler uses the shorter
  of the selected interval and 20 seconds because the firmware marks the link
  offline after more than 25 seconds without state. Network delays, HA restarts
  and exclusive transfers can still delay a push.
- The panel accepts an authenticated HTTP POST on port 8080 and replies with
  `204` before the renderer draws it. The HA connectivity indicator reports
  request success. A meeting or a camera overlay may cover a widget. The panel
  pulls camera frames separately. Its startup TCP connection to HA is a
  reachability probe without a settings request.

## Recovery

A dashboard request times out after three seconds. On connection or response
failure HA retries after 350 ms and then one second, rebuilding from fresh data
each time. Authentication failure starts reauthentication. Setup failure lets HA
retry the entry. A failed capability probe due to a connection error is eligible
for another attempt after 30 seconds. OTA releases the dashboard lock before
the post-boot resync.

A reaction is a one-shot command. Both legacy and v2 dispatch retry only when
the connection failed before transmission. A lost response leaves playback
uncertain. HA reports the failure and avoids a second POST. A meeting still
preempts a retry. The v2 parser rejects inconsistent playback flags and reasons.

The notification body supports up to 474 UTF-8 bytes including its envelope.
Upgrade firmware before sending maximum-length multibyte messages. If a panel
rejects an individual message with HTTP 400 or 413, HA logs its ID, removes
that message and continues with the next. Transport and decoding errors keep
the queue intact and schedule another poll.

Keep panel traffic on a trusted network. [Transport risks](security.md)
apply to the API key and local sensor data.

## Verifying delivery

Compare a changing sensor's HA `last_changed` timestamp with a matching
post-draw `LCD` serial line while that widget is visible. Check clock offset
first. Ignore duplicate or ambiguous values. A live baseline with display
0.16.4 and integration 2.24.0 yielded six uniquely matched solar power changes,
57–520 ms from HA to the serial log, median 67 ms. The clocks differed by about
3 ms. This small sample does not predict config reload time or performance
during uploads.
