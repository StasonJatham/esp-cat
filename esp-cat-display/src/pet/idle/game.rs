use super::{Feelings, Id, IdleScene, Story};
use Id::*;

#[derive(Clone, Copy)]
struct Game {
    toy: Story,
    approach: [Id; 2],
    endings: [Id; 3],
}

const GAMES: [Game; 2] = [game(Story::Yarn), game(Story::Cardboard)];

const fn game(toy: Story) -> Game {
    let path = Game {
        toy,
        approach: [ReactCurious, ReactJump],
        endings: [ReactBashful, ReactProud, ReactSleepy],
    };
    assert!(path.valid());
    path
}

const fn duration(steps: crate::pet::Steps) -> Option<u32> {
    let mut total = 0;
    let mut i = 0;
    while i < steps.len() {
        let (f, ms) = steps[i];
        if ms == 0 || f >= 4 {
            return None;
        }
        total += ms as u32;
        i += 1;
    }
    if total == 0 { None } else { Some(total) }
}

impl Game {
    const fn valid(self) -> bool {
        let mut i = 0;
        let mut elapsed = 0;
        while i < self.approach.len() {
            let Some(ms) = duration(self.toy.timing(self.approach[i])) else {
                return false;
            };
            elapsed += ms + 470;
            i += 1;
        }
        i = 0;
        while i < self.endings.len() {
            let Some(ms) = duration(self.toy.timing(self.endings[i])) else {
                return false;
            };
            if elapsed + ms + 470 > 10000 {
                return false;
            }
            i += 1;
        }
        matches!(self.toy, Story::Yarn | Story::Cardboard)
            && matches!(self.approach, [ReactCurious, ReactJump])
            && matches!(self.endings, [ReactBashful, ReactProud, ReactSleepy])
    }
}

impl IdleScene {
    pub(super) fn plan(&mut self, needs: Feelings, previous: &mut Option<Id>) {
        if let Some(game) = GAMES.iter().find(|g| g.toy == self.story) {
            let outcome = if needs.tired >= 60 {
                2
            } else {
                usize::from(*previous == Some(ReactBashful) || needs.happy >= 60)
            };
            self.ending = game.endings[outcome];
            *previous = Some(self.ending);
        }
    }

    pub(super) fn game_finished(self) -> bool {
        matches!(self.story, Story::Cardboard | Story::Yarn) && self.stage == 3
    }

    pub(super) fn game_beat(self) -> Option<Id> {
        let game = GAMES.iter().find(|g| g.toy == self.story)?;
        game.approach
            .get(self.stage as usize)
            .copied()
            .or(Some(self.ending))
    }
}

#[test]
fn rejects_missing_toys_and_unreachable_endings() {
    assert_eq!(duration(&[(4, 500)]), None);
    assert_eq!(duration(&[(1, 0)]), None);
    let mut game = GAMES[0];
    game.toy = Story::Classic;
    assert!(!game.valid());
    let mut game = GAMES[1];
    game.endings[2] = ReactJump;
    assert!(!game.valid());
}
