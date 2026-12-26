# Presenting information with Paul

Use the administrator action `esp_cat.present` or send an authenticated POST to
`/api/services/esp_cat/present?return_response` on Home Assistant. Include
`entry_id` for installations with multiple panels. The authenticated OpenAPI
document is at `/api/esp_cat/v3/openapi.json`. V2 actions remain available.

```json
{
  "preview": true,
  "document": {
    "version": 3,
    "widget": {"type":"rich_text","content":"# Werkstatt\n**Fertig**","accent":"success"},
    "speech": {"text":"Geschafft! 😺"},
    "notification": {"content":"Der Druck ist abgekühlt. Bitte das Druckbett reinigen.","require_ack":true,"duration_ms":60000}
  }
}
```

For AI, replace document with input. To use a live contact, supply its ID in
both input.entity_id and the explicit entities allowlist. HA uses the actual
contact status and label for single structured opening events. Unstructured
news cannot identify an unspecified location. Include room and device details
at the source. Only send data you intend to share with the configured provider.

```json
{"preview":true,"input":{"entity_id":"binary_sensor.office_window"},"entities":["binary_sensor.office_window"]}
```

Preview validates and returns the presentation, page counts and diagnostics.
Set preview to false for delivery. AI can retry twice. HA templates belong in
trusted automations. Model output never runs as a template. Sensor numbers are
checked against the supplied context. This does not prove factual correctness
of arbitrary generated prose.

City and Mountains support rich_text, metric, key_value, progress, sparkline,
headline and countdown. Use whole lines for # headings, **emphasis**, *secondary*
and --- rules. Pagination supports automatic, reading_speed_wpm (60–600),
show_indicator and touch_navigation. The default is automatic pagination for
widget and speech. Explicit scroll is for single lines. Summarization requires
an explicit request. Unknown glyphs and impossible durations return validation
errors. See [transport measurements](presentation-transport.md).

When combined with a widget or speech, an acknowledgement-required notification
starts behind the badge. Tap the badge to open, then navigate, defer or mark
read. HA stores progress. The panel only needs current pages. Meeting takes
precedence. Temporary content does not change the slideshow configuration.

## Reading and navigation

Set reading_speed_wpm in Home Assistant or override it in channel pagination.
All channels use the same word-based estimate with a 3–20 second range per
page. A manually paged acknowledgement can time out back to the badge, with
its last page preserved. Automatic pages must fit within the requested time.
For a long article, send the original as notification.content with require_ack
and the excerpt as widget.content. To ask the configured model for the excerpt,
use overflow **summarize** on the widget only. This sends that field to the
provider even in preview. An invalid summary can be corrected twice. Check
the diagnostics repairs field. Unsupported characters or invented numeric
tokens in the summary trigger correction.

Tap the left or right half to go back or forward. The widget and speech use
the dashboard response for navigation. During interactive pages HA requests
feedback at 180 ms intervals plus network time. Open paged notices use a
separate 90 ms timer, the badge uses 450 ms. These are polling intervals,
not guarantees of touch-to-display latency. Notification scrolling is
unsupported. Use pagination for a notification and scroll for a single
widget or speech line.

HA serializes panel HTTP calls per client within their existing timeout,
including time spent waiting for the socket. Page polling yields to active
camera playback and open notices. Separate direct HTTP clients do not share
this queue and can still encounter a busy panel.

## Local notification page turns

With notice_cache_v1 the display accepts a pair of disposable adjacent
notification pages. Each authenticated +id prefetch carries one already
formatted page. A tap swaps a matching page into view immediately, without
waiting for a network response. The displayed one-based page number travels
back in the existing status poll. HA persists it, replenishes the window
and remains authoritative for the inbox. Hiding or replacing a message
invalidates both slots. A miss uses the original next/prev path. Until HA
receives the update, a power loss can lose the latest local page turn.

Widget and speech turns still use dashboard feedback. Cached notifications
poll at 200 ms to reduce traffic. Devices without the capability retain the
90 ms interval. With glyphs_v2 the [supported repertoire](presentation-glyphs.txt)
includes accented Latin letters, typography and compact icons. NFC and
nonbreaking spaces are normalized in HA. Several equivalent emoji use the
same monochrome sprite. Unsupported characters are rejected before dispatch.
