use super::*;
use art::*;

#[path = "catalog/blocks.rs"]
mod blocks;
use blocks::*;

macro_rules! register {
    ($($id:ident:$module:ident:$path:literal),+ $(,)?) => {
        $(#[path = $path] mod $module;)+
        #[repr(u8)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Id { $($id),+ }
        pub const ALL: &[Id] = &[$(Id::$id),+];
        static CLIPS: [Clip; ALL.len()] = [$($module::SPEC),+];
        const OFFSETS: [usize; ALL.len()] = {
            let mut v = [0; ALL.len()];
            let mut n = 0;
            let mut i = 0;
            $(v[i] = n; n += $module::SPEC.frames as usize; i += 1;)+
            let _ = (n, i);
            v
        };
        impl Id {
            pub fn name(self) -> &'static str {
                match self { $(Self::$id => stringify!($id)),+ }
            }
            pub fn spec(self) -> &'static Clip { &CLIPS[self as usize] }
            pub fn offset(self) -> usize { OFFSETS[self as usize] }
            pub fn rest(self) -> Frame { Frame { id: self, index: 0 } }
            pub fn pose(self, f: usize) -> Pose {
                match self { $(Self::$id => $module::pose(f)),+ }
            }
        }
    };
}

macro_rules! holiday {
    ($code:literal, $cloth:literal, $shade:literal, $hat:ident, $glasses:ident, $stitches:expr) => {
        pub const SPEC: Clip = Clip {
            trigger: |c, _| c.holiday($code),
            ..WEATHER
        };

        pub fn pose(f: usize) -> Pose {
            Pose {
                eyes: if f == 2 {
                    Eyes::Closed
                } else if $code == 'I' {
                    Eyes::Half
                } else if f == 3 {
                    Eyes::Happy
                } else {
                    Eyes::Open
                },
                gaze: if f == 1 { 1 } else { 0 },
                head_dy: [0, -1, 0, 0][f],
                tail: [0, 1, 3, 1][f],
                look: CatLook {
                    hat: Hat::$hat,
                    glasses: Glasses::$glasses,
                    ..CatLook::DEFAULT
                },
                paint: |s, _| {
                    jacket(s, $cloth, $shade);
                    for side in [-1, 1] {
                        s(20 + side * 9, 29, side, &["1111"]);
                    }
                    s(20, 25, 1, &[$cloth; 7]);
                    s(16, 25, 1, $stitches);
                },
                ..sitting(0)
            }
        }
    };
}

register! {
    Morning:morning:"catalog/morning.rs",
    Work:work:"catalog/work.rs",
    Coffee:coffee:"catalog/coffee.rs",
    Yawn:yawn:"catalog/yawn.rs",
    Lunch:lunch:"catalog/lunch.rs",
    Sleep:sleep:"catalog/sleep.rs",
    Meeting:meeting:"catalog/meeting.rs",
    Cold:cold:"catalog/cold.rs",
    Door:door:"catalog/door.rs",
    Gain:gain:"catalog/gain.rs",
    Hearts:hearts:"catalog/hearts.rs",
    Chase:chase:"catalog/chase.rs",
    Guard:guard:"catalog/guard.rs",
    Petting:petting:"catalog/petting.rs",
    Rain:rain:"catalog/rain.rs",
    Heat:heat:"catalog/heat.rs",
    Box:parcel:"catalog/parcel.rs",
    Christmas:christmas:"catalog/christmas.rs",
    Break:rest:"catalog/rest.rs",
    Espresso:espresso:"catalog/espresso.rs",
    Latte:latte:"catalog/latte.rs",
    ReactIdle:react_idle:"catalog/react_idle.rs",
    ReactHappy:react_happy:"catalog/react_happy.rs",
    ReactCurious:react_curious:"catalog/react_curious.rs",
    ReactLoved:react_loved:"catalog/react_loved.rs",
    ReactSurprised:react_surprised:"catalog/react_surprised.rs",
    ReactSad:react_sad:"catalog/react_sad.rs",
    ReactSleepy:react_sleepy:"catalog/react_sleepy.rs",
    ReactEat:react_eat:"catalog/react_eat.rs",
    ReactDrink:react_drink:"catalog/react_drink.rs",
    ReactWave:react_wave:"catalog/react_wave.rs",
    ReactDance:react_dance:"catalog/react_dance.rs",
    ReactJump:react_jump:"catalog/react_jump.rs",
    ReactShiver:react_shiver:"catalog/react_shiver.rs",
    ReactAngry:react_angry:"catalog/react_angry.rs",
    ReactChristmas:react_christmas:"catalog/react_christmas.rs",
    LookCap:look_cap:"catalog/look_cap.rs",
    LookBeanie:look_beanie:"catalog/look_beanie.rs",
    LookCrown:look_crown:"catalog/look_crown.rs",
    LookParty:look_party:"catalog/look_party.rs",
    LookHeadset:look_headset:"catalog/look_headset.rs",
    LookFish:look_fish:"catalog/look_fish.rs",
    Snow:snow:"catalog/snow.rs",
    Sun:sun:"catalog/sun.rs",
    Overcast:overcast:"catalog/overcast.rs",
    Warm:warm:"catalog/warm.rs",
    Frost:frost:"catalog/frost.rs",
    LookStraw:look_straw:"catalog/look_straw.rs",
    LookPilot:look_pilot:"catalog/look_pilot.rs",
    LookSweetheart:look_sweetheart:"catalog/look_sweetheart.rs",
    LookMagic:look_magic:"catalog/look_magic.rs",
    LookArtist:look_artist:"catalog/look_artist.rs",
    LookPatisserie:look_patisserie:"catalog/look_patisserie.rs",
    ReactRelaxed:react_relaxed:"catalog/react_relaxed.rs",
    ReactBashful:react_bashful:"catalog/react_bashful.rs",
    ReactProud:react_proud:"catalog/react_proud.rs",
    Bloom:bloom:"catalog/bloom.rs",
    Crescent:crescent:"catalog/crescent.rs",
    Candle:candle:"catalog/candle.rs",
    Lotus:lotus:"catalog/lotus.rs",
    Lantern:lantern:"catalog/lantern.rs",
    Diya:diya:"catalog/diya.rs",
    Harvest:harvest:"catalog/harvest.rs",
    Quiet:quiet:"catalog/quiet.rs",
    Confetti:confetti:"catalog/confetti.rs",
    Starry:starry:"catalog/starry.rs",
    Evergreen:evergreen:"catalog/evergreen.rs",
    Visitor:visitor:"catalog/visitor.rs",
    Disconnected:disconnected:"catalog/disconnected.rs",
    Doorbell:doorbell:"catalog/doorbell.rs",
    HayFever:hay_fever:"catalog/hay_fever.rs",
    Fright:fright:"catalog/fright.rs",
    Loss:loss:"catalog/loss.rs",
    NightWork:night_work:"catalog/night_work.rs",
}

impl Id {
    pub fn allows_idle(self) -> bool {
        matches!(self, Self::Work | Self::Morning)
    }

    pub fn is_visitor(self) -> bool {
        matches!(self, Self::Visitor | Self::Doorbell)
    }
    pub fn bubble(self) -> Option<usize> {
        match self.spec().bubble {
            Bubble::None => None,
            _ => Some(self as usize),
        }
    }

    pub fn compact(self) -> bool {
        self.bubble().is_some()
    }
}
