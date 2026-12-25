# Paul on the display

Firmware 0.19.0 and integration 2.26.0 add a diagnostic sensor called **Paul activity**. Reports travel with the existing automatic pet needs synchronization. No debug firmware or additional connection is needed. The sensor reports the most recently confirmed action. The compact timeline is exposed in its attributes, with the longer timeline in the integration diagnostics download. Recorder can keep the sensor state according to your normal retention settings. The extra attributes are excluded from Recorder.

## Add a timeline to a dashboard

Add a native Markdown card. Replace the entity ID with the ID from the device page.

```yaml
type: markdown
title: Paul
content: |
  {% set pet = 'sensor.esp_cat_panel_paul_activity' %}
  {% set rows = state_attr(pet, 'timeline') or [] %}
  {% if rows %}
  | Time | Action | Story or trigger | Seconds |
  | --- | --- | --- | ---: |
  {% for row in rows -%}
  | {{ as_local(as_datetime(row.at)).strftime('%H:%M:%S') }} | {{ row.action }} | {{ row.reason if row.story in ['none','classic'] else row.story }} | {{ row.seconds | round(1) }} |
  {% endfor %}
  {% else %}
  Waiting for a confirmed display update.
  {% endif %}
```

## Interpretation

- Intervals start after a completed display write. Durations use the panel clock. Local times are estimated at receipt. An unchanged frame adds no transition. A state reply describes the last completed draw, so it can lag a command by one synchronization cycle.
- The panel retains up to six transitions until delivery and repeats its latest state for reconnects. A missing sequence leaves an explicit gap. Hidden intervals earn no visible time. HA holds up to 512 changes in memory for 20 minutes and exposes the latest 12 on the sensor. An integration reload or detected panel restart resets the in-memory window. A disconnected panel earns no additional time until a new report arrives.
- Visible seconds are ranked by action. Movement counts use action and motion code. Outfit counts use the reported equipment codes. These are variation indicators, not a count of perceptually unique animations. Repetition compares adjacent action names even if clothing changes.
- Interruptions are inferred when an idle, API or touch action gives way to a meeting, camera, notification, sensor or weather scene. Rejected engine requests are counted separately since boot with the latest reason. Neither camera pixels nor notification contents travel in this header.
- Sensor attributes refresh on changes and approximately every 30 seconds during steady scenes. Older firmware continues to function without activity reports.

## Extending Paul

Register story eligibility and ordered beats in `esp-cat-display/src/pet/idle/adventure.rs`. Add room-specific objects to the theme inventory in `src/screen/encounter/objects.rs` and reuse pose anchors. Props are drawn in Paul’s local scene. The dedicated gesture recognizer lives in `src/screen/gestures.rs`. The engine still owns priority and interruption. The standalone browser card does not execute these new firmware stories.
