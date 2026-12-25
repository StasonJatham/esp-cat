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
- The panel retains up to six transitions until delivery and repeats its latest state for reconnects. A missing sequence leaves an explicit gap. Hidden intervals earn no visible time. HA maintains rolling movement counters and aggregates consecutive actions into episodes over 20 minutes. To expire events precisely it retains up to 4,096 changes in memory. If the safety limit shortens the window, history_truncated stays true until the dropped intervals have aged out. Diagnostics list the latest 512 changes and the sensor shows the latest 12. An integration reload or detected panel restart resets the in-memory window. A disconnected panel earns no additional time until a new report arrives.
- `visible_seconds` ranks actions by visible time. `action_share_pct` uses that total as the denominator. `episodes` counts uninterrupted runs of the same action and `longest_episode_seconds` gives the longest run per action. Hidden intervals and sequence gaps separate runs and exclude the pair across the gap from both repetition rates.
- `action_repeat_pct` (also available as `repeat_pct`) compares adjacent action names. `movement_repeat_pct` compares the action and motion code together. For eight consecutive Guard steps with motion codes 1 through 8, HA reports one episode, eight distinct movements, 100% action repetition and 0% movement repetition. An outfit change alone still repeats the same movement. Codes approximate visual variation.
- Interruptions are inferred when an idle, API or touch action gives way to a meeting, camera, notification, sensor or weather scene. Rejected engine requests are counted separately since boot with the latest reason. Neither camera pixels nor notification contents travel in this header.
- Sensor attributes refresh on changes and approximately every 30 seconds during steady scenes. Older firmware continues to function without activity reports.

## Optional habits

In the integration options, open the entity settings, expand **Info panel · City and Mountains**, enable **Learn Paul's habits**, then save. Learning starts off for each panel. Meeting priority stays unchanged.

HA counts successful petting from the panel counters and explicit manual reactions with a direct HA user context and a v2 playback confirmation. It uses the local time of confirmation. Touches reported together share one time slot. Previews, transport receipts, accepted requests awaiting playback, automated reactions, AI suggestions and Paul's own choices add nothing to this profile.

HA stores up to 20 scores and a week number in the existing personality store. The four local time slots begin at midnight, 06:00, noon and 18:00. Each has scores for play, rest, food, affection and curiosity. Each confirmation adds one point up to six. Every Monday each score loses one point, including weeks away. While enabled, general preferences stay fixed. Only the current slot adds to the corresponding idle needs before rounding and the existing panel encoding. A small change can round to the same value. No habit history goes into the AI prompt.

Download integration diagnostics and inspect `personality.habits` to export the scores. Treat the download as private because diagnostics also include recent activity. To forget habits while continuing to learn, open **Developer Tools → Actions**, select `esp_cat.personality`, choose the panel and enable **Forget habits**. The full personality reset also clears them. Turning learning off and saving clears the profile on reload. Removing the integration entry deletes its personality store. Existing diagnostics downloads and backups remain separate.

## Extending Paul

Register story eligibility and ordered beats in `esp-cat-display/src/pet/idle/adventure.rs`. Add room-specific objects to the theme inventory in `src/screen/encounter/objects.rs` and reuse pose anchors. Props are drawn in Paul’s local scene. The dedicated gesture recognizer lives in `src/screen/gestures.rs`. The engine still owns priority and interruption. The standalone browser card does not execute these new firmware stories.

## Night work

From 21:00 until 06:00 local time, confirmed office presence selects `NightWork` with the `office` reason. Paul uncurls and yawns once when waking from sleep. He types slowly, nods off briefly and occasionally looks up. While presence continues, returning from a meeting resumes the laptop directly. Without confirmed presence the usual night schedule applies. Meetings, guard and other higher-priority states still take precedence.

## Night patrol

From 21:00 through 05:59 an active guard signal without confirmed office presence keeps Paul in uniform. During uninterrupted patrol the display chooses a random 75–165 second nap and spends four times as long on duty first. Paul finishes his current motion before nodding off, so the exact times can vary slightly. The activity timeline identifies these seated naps as `GuardNap` with reason `guard`. The cap stays on. Camera and doorbell events interrupt the nap and restart the patrol interval. Meetings always take priority. Interrupted shifts can therefore show more than 80% active duty.

Use a continuous guard sensor during night hours. A helper that toggles the guard signal off for breaks also removes Paul's uniform. The nap scheduler only controls the animation and never changes security monitoring.
