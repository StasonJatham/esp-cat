use super::{Data, Id, Mood, data, screen};

#[test]
fn quote_header_accepts_bounded_pages_and_rejects_bad_input() {
    let a = data("140023122026", "q1-5550-19~REALTY_INCOME~RY6.F", false);
    let b = data("140023122026", "q1-5550-19~ANOTHER~RY6.F", false);
    assert!(a.context().gain && b.context().gain);
    let mut changed = 0;
    for x in 32..272 {
        let pixels = |d: &Data| {
            let mut out = [0; 320];
            screen::column(
                d,
                false,
                x,
                &mut out,
                &mut [usize::MAX; 12],
                Id::Gain.rest(),
            );
            out
        };
        let (left, right) = (pixels(&a), pixels(&b));
        assert_eq!(&left[..254], &right[..254]);
        changed += usize::from(left != right);
    }
    assert!(changed > 60);
    for mood in ["q0-999-20~AB~C~D", "l2-5550-19~REALTY_INCOMES~RY6.F"] {
        assert_eq!(data("140023122026", mood, false).mood, Mood::Normal);
    }
}

#[test]
fn precise_quote_keeps_hundredths_and_bounds() {
    for (wire, expected) in [
        ("Q0-100-151~EXAMPLE~ABC", *b"+1,51%  "),
        ("L2-100-1", *b"-0,01%  "),
        ("Q3-100-99999", *b"+999,99%"),
        ("l0-100-9999", *b"-999,90%"),
    ] {
        assert!(
            matches!(data("140023122026", wire, false).mood, Mood::Quote{change,..} if change == expected)
        );
    }
    for wire in ["Q0-100", "L1-100-0", "Q1-100-100000", "l2-100-10000"] {
        assert_eq!(data("140023122026", wire, false).mood, Mood::Normal);
    }
}
