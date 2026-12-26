use esp_cat::{
    notice::{Contact, Touch},
    pet::{
        Engine, Gesture, Id,
        art::{Dish, Eyes, Prop},
    },
    screen::{DirtyColumns, Gestures, LivePet, PageTurn, ViewState},
    state::{self, Data, Room, Theme, Weather},
};

fn panel() -> Data {
    state::parse("POST /21.77/off/42.61/100023122026/below_horizon/34.3/7.8/disabled/-/69/n HTTP/1.1\r\nX-Panel-Key: k\r\n", "k").unwrap().0
}

fn down(x: u16, y: u16) -> Contact {
    Contact::Down(319 - y, x)
}

fn tap(g: &mut Gestures, d: &Data, e: &Engine, input: Contact, now: u64) -> Option<Gesture> {
    assert_eq!(g.sample(input, d, e, now), None);
    g.sample(Contact::Up, d, e, now + 60)
}

fn room(theme: Theme) -> Room {
    Room {
        theme,
        phase: 2,
        weather: Weather::Clear,
        warning: 0,
        pollen: 0,
    }
}

#[test]
fn raw_touch_polls_only_during_contact_and_cancels_multitouch() {
    let mut touch = Touch::default();
    let mut g = Gestures::default();
    let d = panel();
    let e = Engine::new(d.context(), 0);
    assert!(!touch.needs_poll());
    for (i, (sample, expected)) in [
        ([0, 1, 0, 200, 0, 150, 0, 0], Contact::Down(200, 150)),
        ([0, 1, 128, 201, 0, 152, 0, 0], Contact::Move(201, 152)),
        ([0, 2, 128, 201, 0, 152, 0, 0], Contact::Cancel),
        ([0, 1, 128, 201, 0, 152, 0, 0], Contact::Move(201, 152)),
        ([0; 8], Contact::Up),
    ]
    .into_iter()
    .enumerate()
    {
        let c = touch.sample(sample);
        assert_eq!(c, expected);
        assert_eq!(touch.needs_poll(), c != Contact::Up);
        assert_eq!(g.sample(c, &d, &e, i as u64 * 25), None);
    }
}

#[test]
fn hit_testing_uses_the_rendered_room_and_excludes_controls() {
    let mut d = panel();
    let e = Engine::new(d.context(), 0);
    for (theme, x, y, wx, wy, window) in [
        (None, 130, 110, 12, 120, None),
        (
            Some(Theme::City),
            326,
            151,
            240,
            46,
            Some(Gesture::WindowLeft),
        ),
        (
            Some(Theme::Mountains),
            326,
            151,
            460,
            80,
            Some(Gesture::WindowRight),
        ),
        (
            Some(Theme::Office),
            105,
            130,
            225,
            95,
            Some(Gesture::WindowRight),
        ),
        (
            Some(Theme::Retreat),
            220,
            100,
            23,
            100,
            Some(Gesture::WindowLeft),
        ),
        (Some(Theme::Sign), 350, 112, 12, 120, None),
    ] {
        d.room = theme.map(room);
        for (a, b, expected) in [
            (x, y, Some(Gesture::Head)),
            (wx, wy, window),
            (65, 300, None),
        ] {
            assert_eq!(
                tap(&mut Gestures::default(), &d, &e, down(a, b), 0),
                expected,
                "{theme:?} at {a},{b}"
            );
        }
    }
}

#[test]
fn short_taps_strokes_long_presses_and_repetition_are_distinct() {
    let mut d = panel();
    let mut e = Engine::new(d.context(), 0);
    let mut g = Gestures::default();
    let head = down(125, 110);
    for (i, expected) in [Gesture::Head, Gesture::Head, Gesture::Annoyed]
        .into_iter()
        .enumerate()
    {
        assert_eq!(tap(&mut g, &d, &e, head, i as u64 * 350), Some(expected));
    }
    assert_eq!(
        tap(&mut g, &d, &e, down(130, 192), 2200),
        Some(Gesture::Belly)
    );
    assert_eq!(
        tap(&mut g, &d, &e, down(230, 172), 3800),
        Some(Gesture::Tail)
    );
    assert_eq!(g.sample(head, &d, &e, 4100), None);
    assert_eq!(
        g.sample(Contact::Move(209, 160), &d, &e, 4250),
        Some(Gesture::Stroke)
    );
    assert_eq!(g.sample(Contact::Up, &d, &e, 4270), None);
    assert_eq!(g.sample(head, &d, &e, 5000), None);
    assert_eq!(g.sample(Contact::Move(209, 125), &d, &e, 5649), None);
    assert_eq!(
        g.sample(Contact::Move(209, 125), &d, &e, 5650),
        Some(Gesture::Snuggle)
    );
    assert_eq!(g.sample(Contact::Up, &d, &e, 5700), None);
    e.frame = Id::Lunch.rest();
    let dish = Dish::daily(&d.date);
    assert_eq!(
        tap(&mut g, &d, &e, down(130, 208), 6000),
        Some(Gesture::Feed(dish))
    );
    assert_eq!(g.sample(head, &d, &e, 7000), None);
    d.active = true;
    assert_eq!(g.sample(Contact::Up, &d, &e, 7150), None);
    assert!(!e.respond(d.context(), 7200, Gesture::Stroke));
    d.active = false;
    assert_eq!(g.sample(Contact::Up, &d, &e, 7300), None);
}

#[test]
fn gestures_reach_compositor_then_yield_to_meeting() {
    let mut d = panel();
    let mut live = LivePet::EMPTY;
    for gesture in [
        Gesture::Head,
        Gesture::Tail,
        Gesture::Belly,
        Gesture::Stroke,
        Gesture::Snuggle,
        Gesture::Feed(Dish::Fish),
        Gesture::Annoyed,
        Gesture::WindowLeft,
        Gesture::WindowRight,
    ] {
        let mut engine = Engine::new(d.context(), 0);
        assert!(engine.respond(d.context(), 200, gesture));
        assert_eq!(engine.gesture(), Some(gesture));
        let composition = engine.display_composition(200).unwrap();
        assert_eq!(composition.gesture, Some(gesture));
        let view = ViewState::dashboard(d, d.day, engine.frame);
        assert!(live.prepare(&view, Some(&composition), &mut DirtyColumns::all()));
        d.active = true;
        engine.advance(d.context(), 201, 0);
        assert_eq!(engine.frame.id, Id::Meeting);
        assert_eq!(engine.gesture(), None);
        d.active = false;
    }
    assert_eq!(Gesture::Stroke.pose(1).eyes, Eyes::Closed);
    assert_eq!(Gesture::Annoyed.pose(1).eyes, Eyes::Angry);
    assert_eq!(
        Gesture::Feed(Dish::Fish).pose(2).prop,
        Prop::Meal(Dish::Fish, 9)
    );
    assert_eq!(Gesture::WindowLeft.pose(2).gaze, -1);
    assert_eq!(Gesture::WindowRight.pose(2).gaze, 1);
}

#[test]
fn feeding_keeps_the_selected_dish_through_one_bite_and_returns_to_work() {
    let d = panel();
    for &dish in Dish::ALL {
        let mut engine = Engine::new(d.context(), 0);
        let mut gestures = Gestures::default();
        assert!(engine.respond(d.context(), 200, Gesture::Feed(dish)));
        for frame in [6, 9, 12, 15] {
            let response = engine.gesture().unwrap();
            assert_eq!(
                response.pose(engine.frame.index).prop,
                Prop::Meal(dish, frame)
            );
            assert_eq!(
                tap(&mut gestures, &d, &engine, down(130, 208), engine.due - 80),
                Some(response)
            );
            engine.advance(d.context(), engine.due, 0);
        }
        assert_eq!(engine.frame.id, Id::Work);
        assert!(engine.gesture().is_none());
    }
}

#[test]
fn interruption_cancels_the_press_instead_of_deferring_it() {
    let mut d = panel();
    d.room = Some(room(Theme::City));
    let mut engine = Engine::new(d.context(), 0);
    let mut g = Gestures::default();
    for invalid in [Contact::Down(330, 120), down(455, 35)] {
        assert_eq!(tap(&mut g, &d, &engine, invalid, 0), None);
    }
    for id in [Id::Doorbell, Id::Meeting] {
        assert_eq!(g.sample(down(330, 147), &d, &engine, 100), None);
        engine.frame = id.rest();
        d.active = id == Id::Meeting;
        assert_eq!(g.sample(Contact::Move(172, 330), &d, &engine, 810), None);
        engine.frame = Id::Work.rest();
        d.active = false;
        assert_eq!(g.sample(Contact::Up, &d, &engine, 820), None);
    }
    assert_eq!(g.sample(down(330, 147), &d, &engine, 900), None);
    g.cancel();
    assert_eq!(g.sample(Contact::Up, &d, &engine, 970), None);
}

#[test]
fn page_navigation_follows_visible_regions_and_only_fires_on_press() {
    let path = "POST /21/off/42/151923122026/below_horizon/34/7/disabled/-/69/n/@1S,Z80000002004869,$24869./1798095000 HTTP/1.1\r\nX-Panel-Key: k\r\n";
    let data = state::parse(path, "k").unwrap().0;
    let mut view = ViewState::dashboard(data, true, Id::Work.rest());
    assert_eq!(view.page_turn(down(107, 94)), Some(PageTurn::WidgetBack));
    assert_eq!(view.page_turn(down(108, 186)), Some(PageTurn::WidgetNext));
    assert_eq!(view.page_turn(down(108, 187)), None);
    assert_eq!(view.page_turn(down(260, 105)), Some(PageTurn::SpeechBack));
    assert_eq!(view.page_turn(down(390, 105)), Some(PageTurn::SpeechNext));
    assert_eq!(view.page_turn(down(390, 155)), None);
    assert_eq!(view.page_turn(Contact::Move(210, 390)), None);
    assert_eq!(view.page_turn(Contact::Up), None);
    for id in [Id::Visitor, Id::Doorbell] {
        view.frame = id.rest();
        assert_eq!(view.page_turn(down(110, 100)), None);
        assert_eq!(view.page_turn(down(390, 105)), None);
    }
    view.frame = Id::Work.rest();
    view.data.active = true;
    assert_eq!(view.page_turn(down(110, 100)), None);
    assert_eq!(view.page_turn(down(390, 105)), None);
    view.data.active = false;
    view.data.room = None;
    assert_eq!(view.page_turn(down(110, 100)), None);
    assert_eq!(view.page_turn(down(160, 65)), Some(PageTurn::SpeechNext));
    view.data.speech.as_mut().unwrap().touch = false;
    assert_eq!(view.page_turn(down(160, 65)), None);
}
