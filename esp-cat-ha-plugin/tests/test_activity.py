from custom_components.esp_cat.activity import Activity


def test_confirmed_activity_only_and_repeated_header() -> None:
    activity = Activity()
    raw = "3000,2,1,0;1000,Work,office,none,0,000000;2500,ReactDance,idle,yarn,2,030400"
    activity.read(raw)
    activity.read(raw)
    activity.read("8100,3,1,0;5000,invalid")
    assert activity.current == "ReactDance"
    summary = activity.snapshot()
    assert summary["visible_seconds"] == {"Work": 1.5, "ReactDance": 0.5}
    assert summary["movements"] == summary["outfits"] == 2
    assert summary["rejected_since_boot"] == 1


def test_loss_reboot_and_rolling_window() -> None:
    activity = Activity()
    activity.read("4000,1,0,0;0,Work,office,none,0,000000")
    activity.read("10000,9,0,2;8000,Guard,guard,none,0,010000")
    assert activity.snapshot()["visible_seconds"] == {"Work": 4, "Guard": 2}
    activity.read("1300000,9,0,2;8000,Guard,guard,none,0,010000")
    assert activity.snapshot()["visible_seconds"] == {"Guard": 1200}
    activity.read("2000,1,0,0;500,head,touch,none,0,000000")
    assert activity.snapshot()["visible_seconds"] == {"head": 1.5}


def test_repeated_outfit_is_not_a_new_action() -> None:
    activity = Activity()
    activity.read("2000,2,0,0;0,Work,office,none,0,000000;500,Work,office,none,0,010000")
    assert activity.snapshot()["repeat_pct"] == 100
    assert activity.snapshot()["movements"] == 1
    assert activity.snapshot()["movement_repeat_pct"] == 100
    assert activity.snapshot()["episodes"] == {"Work": 1}


def test_guard_patrol_and_unknown_intervals() -> None:
    activity = Activity()
    for i in range(1, 9):
        activity.read(f"{i * 1000},{i},0,0;{(i - 1) * 1000},Guard,guard,none,{i},000000")
    summary = activity.snapshot()
    assert summary["episodes"] == {"Guard": 1}
    assert summary["movements"] == 8
    assert summary["action_repeat_pct"] == 100
    assert summary["movement_repeat_pct"] == 0
    assert summary["longest_episode_seconds"] == {"Guard": 8}
    activity.read("15000,12,0,2;10000,Guard,guard,none,8,000000;12000,Work,office,none,1,000000")
    summary = activity.snapshot()
    assert summary["episodes"] == {"Guard": 2, "Work": 1}
    assert summary["longest_episode_seconds"] == {"Guard": 8, "Work": 3}
    assert summary["action_share_pct"] == {"Guard": 76.9, "Work": 23.1}
    assert summary["movement_repeat_pct"] == 0
    assert summary["action_repeat_pct"] == 87.5


def test_meeting_preempts_idle_and_rejected_request_is_not_played() -> None:
    activity = Activity()
    activity.read(
        "4200,2,1,0,meeting;0,ReactDance,idle,yarn,2,010000;2000,Meeting,meeting,none,0,000000"
    )
    summary = activity.snapshot()
    assert summary["interruptions"] == 1
    assert summary["last_rejection"] == "meeting"
    assert summary["visible_seconds"] == {"Meeting": 2.2, "ReactDance": 2}


def test_full_window_while_patrolling_and_eviction() -> None:
    activity = Activity()
    for i in range(900):
        activity.read(f"{(i + 1) * 1500},{i + 1},0,0;{i * 1500},Guard,guard,none,{i % 8},000000")
    summary = activity.snapshot(12)
    assert summary["visible_seconds"] == {"Guard": 1200}
    assert summary["longest_episode_seconds"] == {"Guard": 1200}
    assert summary["movements"] == 8
    assert summary["movement_repeat_pct"] == 0
    assert summary["history_truncated"] is False
    assert len(list_rows(summary)) == 12
    assert len(list_rows(activity.snapshot())) == 512
    activity.read("1350200,901,0,0;1350100,Work,idle,none,0,100000")
    assert activity.snapshot()["visible_seconds"] == {"Guard": 1199.9, "Work": 0.1}
    activity.read("2550200,901,0,0;1350100,Work,idle,none,0,100000")
    summary = activity.snapshot()
    assert summary["visible_seconds"] == {"Work": 1200}
    assert summary["movements"] == summary["outfits"] == 1
    assert summary["action_repeat_pct"] == 0


def list_rows(snapshot: dict[str, object]) -> list[object]:
    rows = snapshot["timeline"]
    assert isinstance(rows, list)
    return rows


def test_history_cap_recovery_and_rejected_gap_does_not_mutate() -> None:
    activity = Activity()
    for i in range(4100):
        activity.read(f"{i + 1},{i + 1},0,0;{i},Work,idle,none,0,000000")
    initial = activity.snapshot(12)
    assert initial["history_truncated"] is True
    activity.read("4200,4110,0,3;3000,Meeting,meeting,none,0,000000")
    assert activity.snapshot(12) == initial
    activity.read("1204200,4101,0,0;4200,Meeting,meeting,none,0,000000")
    summary = activity.snapshot()
    assert summary["history_truncated"] is False
    assert summary["interruptions"] == 0
    assert summary["visible_seconds"] == {"Meeting": 1200}
    activity.read("200,1,0,0;0,Guard,guard,none,7,000000")
    assert activity.snapshot()["episodes"] == {"Guard": 1}
