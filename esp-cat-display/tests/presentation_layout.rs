use esp_cat::state::Idle;
#[test]
fn widget_samples_match_compiler() {
    for wire in [
        "Z1009000100416b7469656e0a2b342c383220250a3138372c343220e282ac,",
        "Z2009000100576f686e7a696d6d65720a32312c3520c2b043,",
        "Z100900014a447275636b206cc3a47566740a37332025,",
        "Zc4000002004350553a20343220250a52414d3a2035204742,",
        "Z10010001ff0c0209070c0e0200091a131107566572627261756368,",
        "Z00010001004261686e7665726b6568720a46c3a46872742077696564657221,",
        "Z300900b5004e6f63680a30303a30333a3030,",
    ] {
        let (info, rest) = Idle::parse(&format!("{wire}Zv"))
            .map(|(i, r)| (i, r.to_owned()))
            .unwrap();
        assert_eq!(info.kind, b'Z');
        assert_eq!(rest, "Zv");
    }
}
#[test]
fn bounded_page_decoder() {
    for s in [
        "",
        "00000001",
        "0000000100",
        "0000000100ff",
        "00000001ff0201",
        "00000001ff0201ff41",
        "00000001000a41",
        "0000000100410a",
        "0000000100410a410a410a41",
        "030000010041",
        "000001010041",
        "0000000100f09f9bb8",
    ] {
        assert!(Idle::parse(&format!("Z{s},")).is_none(), "{s}");
    }
    for i in 0..10000 {
        let pages = i % 255 + 1;
        let index = i % pages;
        let width = (i * 17) % 30 + 1;
        let graph = (i * 7) % 105;
        let wire = format!(
            "Zc009{index:02x}{pages:02x}{graph:02x}{},",
            "41".repeat(width)
        );
        assert_eq!(Idle::parse(&wire).is_some(), width <= 16 && graph <= 101);
    }
}
