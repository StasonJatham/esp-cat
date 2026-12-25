use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Serving {
    Hand,
    Noodles,
    Plate,
}

#[derive(Clone, Copy)]
pub struct Recipe {
    pub serving: Serving,
    pub sauce: bool,
    weights: [u8; 3],
    contacts: u16,
}

impl Recipe {
    pub const fn bites(self) -> u32 {
        self.contacts.count_ones()
    }
}

macro_rules! menu {
    ($($dish:ident => $token:literal, $kind:ident, $sauce:literal, $weights:expr, $contacts:expr);+ $(;)?) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum Dish { $($dish),+ }
        impl Dish {
            pub const ALL: &[Self] = &[$(Self::$dish),+];
            pub const fn recipe(self)-> Recipe {
                match self { $(Self::$dish=> Recipe{serving:Serving::$kind,sauce:$sauce,weights:$weights,contacts:$contacts}),+ }
            }
            pub fn token(self) -> &'static str {
                match self { $(Self::$dish => $token),+ }
            }
            pub fn parse(token: &str) -> Option<Self> {
                match token { $($token => Some(Self::$dish),)+ _ => None }
            }
        }
    };
}

const THREE_BITES: u16 = (1 << 9) | (1 << 11) | (1 << 13);
const BITE: u16 = 1 << 9;
menu! {
    Pizza => "pizza", Hand,false,[0,0,1],THREE_BITES;
    Fish => "grilled_fish", Hand,false,[0,0,1],THREE_BITES;
    Spaghetti => "spaghetti", Noodles,true,[0,0,1],BITE;
    Ramen => "ramen", Noodles,false,[0,0,1],BITE;
    Burger => "burger", Plate,false,[0,0,1],BITE;
    Sushi => "sushi", Hand,false,[0,0,1],THREE_BITES;
    Taco => "taco", Hand,false,[0,0,1],THREE_BITES;
    Pancakes => "pancakes", Plate,false,[1,1,0],BITE;
    Eggs => "fried_eggs", Plate,false,[3,0,0],BITE;
    Cake => "cake", Plate,false,[0,3,0],BITE;
}

impl Dish {
    pub fn snack(hour: u8, seed: u32) -> Self {
        let weight = |dish: Self| {
            let [morning, tea, evening] = dish.recipe().weights;
            u32::from(match hour {
                6..=10 => morning,
                14..=16 => tea,
                17..=20 => evening,
                _ => 1,
            })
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

    pub fn contact(self, phase: u8) -> bool {
        phase < 16 && self.recipe().contacts & (1 << phase) != 0
    }

    pub const fn held(self) -> bool {
        matches!(self.recipe().serving, Serving::Hand)
    }

    pub fn serve(self, pose: &mut Pose, frame: usize) {
        pose.prop = Prop::Meal(self, frame as u8);
        pose.look.item = Item::None;
        pose.milk_foam = false;
        pose.look.arms = Arms::Down;
        pose.look.mouth = Mouth::Neutral;
        pose.x = 20;
        pose.head_dx = 0;
        pose.gaze_y = 1;
        pose.head_dy = 0;
        pose.y = 2;
        pose.mouth = 0;
        if self.held() {
            pose.paw_item_r = Item::None;
            if self.contact(frame as u8) {
                pose.mouth = 2;
                pose.eyes = Eyes::Closed;
            }
        } else {
            pose.y += 2 * bend(frame);
            if bend(frame) >= 2 {
                pose.eyes = Eyes::Closed;
            }
            if self.recipe().serving == Serving::Noodles && (8..=12).contains(&frame) {
                pose.mouth = 2;
            }
        }
        if frame == 15 {
            pose.eyes = Eyes::Happy;
            pose.look.mouth = Mouth::Smile;
        }
    }
}

#[derive(Clone, Copy)]
pub struct Grip {
    pub wrist: (i32, i32),
    pub food: (i32, i32),
    pub stage: u8,
}

impl Pose {
    pub fn meal_grip(&self, side: i32) -> Option<Grip> {
        let Prop::Meal(dish, phase) = self.prop else {
            return None;
        };
        if !dish.held() {
            return None;
        }
        let &(dx, height) = [
            (9i8, 28i8),
            (8, 26),
            (9, 22),
            (8, 17),
            (9, 23),
            (5, 17),
            (8, 23),
            (2, 17),
            (7, 23),
            (10, 28),
        ]
        .get(usize::from(phase.checked_sub(6)?))?;
        let (hx, hy) = self.head_origin();
        let x = if dish.contact(phase) {
            hx.clamp(18, 22)
        } else {
            20
        } + side * i32::from(dx);
        let y = if dish.contact(phase) {
            (hy + 15).clamp(15, 24)
        } else {
            i32::from(height)
        };
        let stage = if phase == 6 {
            3
        } else {
            (dish.recipe().contacts & ((1 << phase) - 1)).count_ones() as u8
        };
        Some(Grip {
            wrist: (x + 2 * side, y + 2),
            food: (x, y),
            stage,
        })
    }
}
