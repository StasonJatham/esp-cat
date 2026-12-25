use super::{Engine, IdleScene, Story};
use crate::state::Theme;

#[derive(Debug, Eq, PartialEq, Clone, Copy)]
pub(crate) enum Object {
    Window,
    Plant,
    Lamp,
    Book,
    Calendar,
    Cushion,
    Sill,
}

fn inventory(theme: Option<Theme>) -> &'static [Object] {
    use Object::*;
    match theme {
        Some(Theme::City | Theme::Mountains) => &[Window, Lamp, Cushion, Sill],
        Some(Theme::Office) => &[Window, Calendar, Plant, Book, Sill],
        Some(Theme::Retreat) => &[Window, Plant, Book, Cushion, Sill],
        Some(Theme::Sign) | None => &[Book, Cushion],
    }
}

#[derive(Default, Clone, Copy)]
struct Memory {
    last: Option<Object>,
    book_open: bool,
}

#[derive(Default)]
pub(crate) struct Rooms {
    theme: Option<Theme>,
    history: [Memory; 6],
}

impl Engine {
    pub fn set_theme(&mut self, theme: Option<Theme>) {
        self.rooms.theme = theme;
    }
}

impl Rooms {
    fn current(&mut self) -> &mut Memory {
        &mut self.history[self.theme.map_or(0, |t| t as usize + 1)]
    }

    pub(in crate::pet) fn fits(&self, scene: IdleScene) -> bool {
        scene.story != Story::Room || scene.room == self.theme
    }

    pub(super) fn assign(&mut self, scene: &mut IdleScene) {
        if scene.story != Story::Room {
            return;
        }
        scene.room = self.theme;
        let offers = inventory(self.theme);
        let memory = self.current();
        let count = offers.len() - usize::from(memory.last.is_some());
        scene.object = offers
            .iter()
            .copied()
            .filter(|&o| Some(o) != memory.last)
            .nth(usize::from(scene.variant) % count);
        scene.book_open = memory.book_open;
    }

    pub(in crate::pet) fn contact(&mut self, scene: IdleScene) {
        if scene.story == Story::Room && scene.stage == 2 && self.fits(scene) {
            let memory = self.current();
            memory.last = scene.object;
            memory.book_open |= scene.object == Some(Object::Book);
        }
    }
}

impl IdleScene {
    pub(crate) fn selection(self, theme: Option<Theme>) -> Option<Object> {
        if self.room == theme {
            self.object
        } else {
            None
        }
    }
}

#[test]
fn book_opens_only_on_contact_and_survives_visits_to_other_rooms() {
    use crate::pet::{Context, Id};
    let c = Context {
        online: true,
        hour: 15,
        ..Default::default()
    };
    let mut e = Engine::new(c, 0);
    e.set_theme(Some(Theme::Sign));
    let mut scene = IdleScene::new(Id::ReactProud, c, 0, &mut 0);
    scene.story = Story::Room;
    scene.variant = 0;
    scene.stage = 1;
    e.rooms.assign(&mut scene);
    assert_eq!(scene.object, Some(Object::Book));
    e.rooms.contact(scene);
    e.rooms.assign(&mut scene);
    assert!(!scene.book_open);
    scene.stage = 2;
    e.rooms.contact(scene);
    e.rooms.assign(&mut scene);
    assert_eq!(scene.object, Some(Object::Cushion));
    e.rooms.contact(scene);
    e.idle = Some(scene);
    e.set_theme(None);
    e.sync(c, 1);
    assert!(e.idle_scene().is_none());
    e.rooms.assign(&mut scene);
    assert!(!scene.book_open);
    e.set_theme(Some(Theme::Sign));
    e.rooms.assign(&mut scene);
    assert_eq!(scene.object, Some(Object::Book));
    assert!(scene.book_open);
}
