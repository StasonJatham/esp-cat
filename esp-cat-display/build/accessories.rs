use crate::{cat, pet, tabby};
use pet::art::*;
use std::fmt::Write;

pub fn emit(model: &cat::Model, out: &mut String) {
    let mut anchors = Vec::new();
    for &id in pet::ALL {
        for f in 0..id.spec().frames as usize {
            let pose = cat::bake_pose(model, id, f).unwrap_or_else(|| id.pose(f));
            let (x, y) = pose.head_origin();
            anchors.push((
                x,
                y,
                [
                    pose.look.hat as u8,
                    pose.look.glasses as u8,
                    pose.look.item as u8,
                ],
            ));
        }
    }
    writeln!(out, "static ANCHORS: &[(i8,i8,[u8;3])] = &{anchors:?};").unwrap();
    writeln!(out, "const SANTA_HAT:u8={};", HAT_TOKENS.len()).unwrap();
    let mut spans = Vec::new();
    let mut offsets = Vec::new();
    let mut starts = Vec::new();
    for (layer, tokens) in [
        (Layer::Hat, HAT_TOKENS),
        (Layer::Glasses, GLASSES_TOKENS),
        (Layer::Item, ITEM_TOKENS),
    ] {
        starts.push(offsets.len());
        let santa = (layer == Layer::Hat).then_some("santa");
        for (index, token) in tokens.iter().copied().chain(santa).enumerate() {
            let mut pose = sitting(0);
            let id = match layer {
                Layer::Hat if token == "santa" => {
                    pose.paint = |s, _| {
                        s(
                            11,
                            0,
                            1,
                            &[
                                ".........#######",
                                ".......##ppPPPPP##",
                                ".....##ppPPPPPPPpp##",
                                "....#ppPPPPPPPPP##pp#",
                                "...#pPPPPPPPPPPPP#.###",
                                "..#################www#",
                                ".#wwwwwwwwwwwwwwww#www#",
                                ".#wwwwwwwwwwwwwwww####",
                                "..################",
                            ],
                        )
                    };
                    pose.y = 4;
                    HAT_TOKENS.len()
                }
                Layer::Hat => {
                    pose.look.hat = Hat::parse(token).unwrap();
                    pose.look.hat as usize
                }
                Layer::Glasses => {
                    pose.look.glasses = Glasses::parse(token).unwrap();
                    pose.look.glasses as usize
                }
                _ => {
                    pose.look.item = Item::parse(token).unwrap();
                    pose.look.item as usize
                }
            };
            assert_eq!(id, index);
            let canvas = tabby::layer_canvas(
                pose,
                0,
                if token == "santa" {
                    Layer::Effects
                } else {
                    layer
                },
            );
            for x in 0..48 {
                offsets.push(spans.len());
                let mut y = 0;
                while y < 40 {
                    let color = canvas.p[y * 48 + x];
                    let start = y;
                    y += 1;
                    while y < 40 && canvas.p[y * 48 + x] == color {
                        y += 1;
                    }
                    if color != tabby::TRANSPARENT {
                        let rgb =
                            ((color >> 8) & 0xf800) | ((color >> 5) & 0x7e0) | ((color >> 3) & 31);
                        spans.push((start as i32 - pose.head_origin().1, y - start, rgb));
                    }
                }
            }
        }
    }
    starts.push(offsets.len());
    offsets.push(spans.len());
    writeln!(out, "static ACCESSORY_START: [usize;4] = {starts:?};").unwrap();
    writeln!(out, "static ACCESSORY_COLS: &[u16] = &{offsets:?};").unwrap();
    writeln!(out, "static ACCESSORY_RUNS: &[(i8,u8,u16)] = &{spans:?};").unwrap();
}
