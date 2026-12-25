use super::*;

macro_rules! menu {
    ($($dish:ident => $token:literal),+ $(,)?) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum Dish { $($dish),+ }
        impl Dish {
            pub const ALL: &[Self] = &[$(Self::$dish),+];
            pub fn token(self) -> &'static str {
                match self { $(Self::$dish => $token),+ }
            }
            pub fn parse(token: &str) -> Option<Self> {
                match token { $($token => Some(Self::$dish),)+ _ => None }
            }
        }
    };
}

menu! {
    Pizza => "pizza", Fish => "grilled_fish", Spaghetti => "spaghetti",
    Ramen => "ramen", Burger => "burger", Sushi => "sushi", Taco => "taco",
    Pancakes => "pancakes", Eggs => "fried_eggs", Cake => "cake"
}

impl Dish {
    pub fn snack(hour: u8, seed: u32) -> Self {
        let weight = |dish: Self| match (hour, dish) {
            (6..=10, Self::Eggs) | (14..=16, Self::Cake) => 3,
            (6..=10 | 14..=16, Self::Pancakes) => 1,
            (6..=10 | 14..=16, _) | (17..=20, Self::Eggs | Self::Pancakes | Self::Cake) => 0,
            _ => 1,
        };
        let total = Self::ALL.iter().copied().map(weight).sum::<u32>();
        let mut draw = seed % total.max(1);
        for &dish in Self::ALL {
            if draw < weight(dish) {
                return dish;
            }
            draw -= weight(dish);
        }
        Self::ALL[0]
    }

    pub fn daily(date: &[u8]) -> Self {
        let hash = date.iter().fold(0x811c9dc5u32, |h, &b| {
            (h ^ u32::from(b)).wrapping_mul(16777619)
        });
        Self::ALL[hash as usize % Self::ALL.len()]
    }

    pub const fn held(self) -> bool {
        matches!(self, Self::Pizza | Self::Fish | Self::Sushi | Self::Taco)
    }

    pub fn serve(self, pose: &mut Pose, frame: usize) {
        pose.prop = Prop::Meal(self, frame as u8);
        pose.look.item = Item::None;
        pose.look.mouth = Mouth::Neutral;
        pose.x = 20;
        pose.head_dx = 0;
        pose.gaze_y = 1;
        pose.head_dy = 0;
        pose.y = 2;
        pose.mouth = 0;
        if self.held() {
            if matches!(frame, 9 | 11 | 13) {
                pose.mouth = 2;
                pose.eyes = Eyes::Closed;
            }
        } else {
            pose.y += 2 * bend(frame);
            if bend(frame) >= 2 {
                pose.eyes = Eyes::Closed;
            }
            if matches!(self, Self::Spaghetti | Self::Ramen) && (8..=12).contains(&frame) {
                pose.mouth = 2;
            }
        }
        if frame == 15 {
            pose.eyes = Eyes::Happy;
            pose.look.mouth = Mouth::Smile;
        }
    }
}
