use super::*;
pub const SPEC: Clip = Clip {
    mode: Mode::Event,
    priority: 75,
    trigger: |c, _| c.has(Context::PARCEL),
    cooldown: 900000,
    play: |_, _| &[(0, 690), (1, 340), (2, 200), (3, 970), (0, 2400)],
    ..DEFAULT
};
pub fn pose(f: usize) -> Pose {
    Pose {
        paint: box_front,
        ..bob(f)
    }
}
fn box_front(s: &mut Stamp, _: usize) {
    s(
        3,
        22,
        1,
        &[
            "###################################",
            "#yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy#",
            "#ttttttttttttttyyyyttttttttttttttt#",
            "###################################",
            "..#ttttttttttttyyyyttttttttttttt#",
            "..#ttttttttttttyyyyttttttttttttt#",
            "..#ttttttttttttyyyytttwwwwwwwwtt#",
            "..#tttttttttttttttttttw######wtt#",
            "..#tttttttttttttttttttwwwwwwwwtt#",
            "..#tttttttttttttttttttww####wwtt#",
            "..#tttttttttttttttttttwwwwwwwwtt#",
            "..#ttttttttttttttttttttttttttttt#",
            "..#ttttttttttttyyyyttttttttttttt#",
            "..#ttttttttttttyyyyttttttttttttt#",
            "..#ttttttttttttyyyyttttttttttttt#",
            "..###############################",
        ],
    );
    for x in [9, 25] {
        s(x, 21, 1, &[".####.", "#wwww#", "#wtwt#", ".####."]);
    }
}
