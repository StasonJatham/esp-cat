use super::*;
pub const SPEC: Clip = Clip { ..REACT };
pub fn pose(f: usize) -> Pose {
    Pose { ..bob(f) }
}
