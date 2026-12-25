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


def test_meeting_preempts_idle_and_rejected_request_is_not_played() -> None:
    activity = Activity()
    activity.read(
        "4200,2,1,0,meeting;0,ReactDance,idle,yarn,2,010000;2000,Meeting,meeting,none,0,000000"
    )
    summary = activity.snapshot()
    assert summary["interruptions"] == 1
    assert summary["last_rejection"] == "meeting"
    assert summary["visible_seconds"] == {"Meeting": 2.2, "ReactDance": 2}
