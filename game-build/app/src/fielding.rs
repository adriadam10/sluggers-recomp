//! What whoever defends would press, for a test run to be a whole match: the fielder the game has chosen runs to where the
//! ball can be caught, and throws it to the first base. Without it the console bats for ever, as nobody gets its batters out.
//!
//! The directions are the field's own: right is towards the first base, and up is away from the plate.

use crate::sideways::directions;
use wii_orders::Press;
use wii_input::button;
use wii_runtime::Mem;

/// The game's variables that lead to what is needed: they stay where they are.
const PLAY: u32 = 0x8079_4B3C;
const MATCH: u32 = 0x8079_4B84;
const TEAMS: u32 = 0x8079_4468;
const BALL: u32 = 0x8079_442C;
/// The one there is of these is who moves the fielders, and each fielder is in one of three tables, in the order in which the game
/// looks (0x804E4B80, 0x800E21EC).
const MOVERS: [u32; 4] = [0x8079_44AC, 0x8079_44B0, 0x8079_44A8, 0x8079_44A4];
const FIELDERS: [u32; 3] = [0x8070_8D9C, 0x8070_8DC0, 0x8070_8D78];

/// Whoever has just batted, as a runner, and whether they are still running (1) or done (out, or 3, home).
const BATTER: u32 = 0x8070_98C8;
const RUNS: u32 = 374;

/// What is thrown at the fielders (`GmOjyama::COjyamaManager`): the shells, bombs and the rest it has, all of a size, from
/// one place to another; and where each is, which is nowhere until it is thrown.
const THROWN: u32 = 0x8079_5E6C;
const THROWN_THINGS: [u32; 2] = [4, 764];
const THROWN_SIZE: u32 = 64;
const THROWN_AT: u32 = 4;

/// Fields since the ball was hit, while it is in play.
const SINCE_HIT: u32 = 2;
/// The team in the field, and whether the console plays for each.
const IN_THE_FIELD: u32 = 45;
const CONSOLES: u32 = 30;
/// The fielder that has the ball, and the one the player moves; -1, none.
const HOLDER: u32 = 10828;
const CHOSEN: u32 = 728;
/// Three numbers each: across, up and away from the plate.
const BALL_AT: u32 = 164;
const FIELDER_AT: u32 = 4;
/// Where the ball will be, as the game has worked it out: one place for each of the fields to come, the first of them now.
const PATH: u32 = 1068;
const PATH_STEP: u32 = 20;
const PATH_FIELDS: u32 = 480;
/// How far ahead a ball that is low is looked at.
const SOON: u32 = 60;

/// Metres: higher, the ball goes over a fielder; as high as a glove; and nearer, there is nowhere to run.
const REACH: f32 = 2.5;
const GLOVE: f32 = 1.5;
const THERE: f32 = 0.4;
/// How high it is caught with a jump, how near it has to pass, and how many fields before it does the jump is.
const JUMP: f32 = 4.4;
const JUMP_NEAR: f32 = 1.0;
const JUMP_SOON: u32 = 10;
/// How near something thrown is knocked away.
const KNOCK: f32 = 5.0;
/// What a fielder runs in a field, to begin with.
const STRIDE: f32 = 0.15;

/// What to do now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Move {
    /// Hold these directions, if any.
    Run(u32),
    /// Press these, and see where the ball goes.
    Throw(u32),
    /// The ball is about to pass overhead.
    Jump,
    /// Something thrown is about to hit the fielder.
    Knock,
}

impl Move {
    pub fn press(self) -> Press {
        match self {
            Move::Run(buttons) => Press { buttons, held: 6, after: 0 },
            Move::Throw(buttons) => Press { buttons, held: 3, after: 45 },
            Move::Jump => Press { buttons: button::A, held: 3, after: 20 },
            Move::Knock => Press { buttons: button::A | button::B, held: 3, after: 12 },
        }
    }
}

fn first(mem: Mem, variables: impl IntoIterator<Item = u32>) -> Option<u32> {
    variables.into_iter().map(|one| mem.r32(one)).find(|&to| to != 0)
}

/// Across and away from the plate, and how high.
fn place(mem: Mem, address: u32) -> ([f32; 2], f32) {
    let [x, y, z] = [0, 4, 8].map(|at| f32::from_bits(mem.r32(address + at)));
    ([x, z], y)
}

/// Where a ball that goes from `ball` to `lands` is nearest to `from`.
fn nearest(from: [f32; 2], ball: [f32; 2], lands: [f32; 2]) -> [f32; 2] {
    let way = [lands[0] - ball[0], lands[1] - ball[1]];
    let long = way[0] * way[0] + way[1] * way[1];
    let done = if long > 0.0 { ((from[0] - ball[0]) * way[0] + (from[1] - ball[1]) * way[1]) / long } else { 0.0 };
    let done = done.clamp(0.0, 1.0);
    [ball[0] + way[0] * done, ball[1] + way[1] * done]
}

fn apart(one: [f32; 2], other: [f32; 2]) -> f32 {
    (one[0] - other[0]).hypot(one[1] - other[1])
}

/// Where to be for a ball in the air, and in how many fields it is there and how high: where it comes down to a glove; but if
/// it does so too far from `from` to be there in time, where it passes within a jump before that. Or where it is last known to be.
fn comes_down(mem: Mem, ball: u32, from: [f32; 2]) -> ([f32; 2], u32, f32) {
    let path = |field: u32| {
        let (at, high) = place(mem, ball + PATH + PATH_STEP * field);
        (at, field, high)
    };
    let in_time = |&(at, field, _): &([f32; 2], u32, f32)| apart(at, from) <= STRIDE * field as f32 + THERE;
    let lands = (1..PATH_FIELDS).map(path).find(|&(.., high)| high <= GLOVE).unwrap_or_else(|| path(PATH_FIELDS - 1));
    if in_time(&lands) {
        return lands;
    }
    // (The nearest it passes, and not the first place within reach: there is time to stand there.)
    let passes = (1..lands.1).map(path).filter(|one| one.2 <= JUMP && in_time(one));
    passes.min_by(|one, other| apart(one.0, from).total_cmp(&apart(other.0, from))).unwrap_or(lands)
}

/// What to do now, if a ball is in play and a player's team is in the field.
pub fn needs(mem: Mem) -> Option<Move> {
    let [play, teams, ball] = [PLAY, TEAMS, BALL].map(|one| first(mem, [one]));
    let (play, teams, ball) = (play?, teams?, ball?);
    // (A practice is no match and has nobody else to field.)
    let a_match = first(mem, [MATCH]);
    let consoles = a_match.is_some_and(|a_match| mem.r8(teams + CONSOLES + u32::from(mem.r8(a_match + IN_THE_FIELD))) != 0);
    if mem.r16(play + SINCE_HIT).cast_signed() <= 0 || consoles {
        return None;
    }
    if mem.r16(ball + HOLDER).cast_signed() >= 0 {
        // (That of high balls is over once one is held; in that of low ones the batter is still to be put out.)
        let runs = first(mem, [BATTER]).is_some_and(|batter| mem.r8(batter + RUNS) == 1);
        return (a_match.is_some() || runs).then_some(Move::Throw(button::RIGHT | button::A));
    }
    let chosen = u32::try_from(mem.r16(first(mem, MOVERS)? + CHOSEN).cast_signed()).ok();
    let Some(fielder) = chosen.and_then(|chosen| first(mem, FIELDERS.map(|table| table + 4 * chosen))) else {
        return Some(Move::Run(0));
    };
    let (from, _) = place(mem, fielder + FIELDER_AT);
    let thrown = first(mem, [THROWN]).into_iter().flat_map(|all| (all + THROWN_THINGS[0]..all + THROWN_THINGS[1]).step_by(THROWN_SIZE as usize));
    if thrown.map(|one| place(mem, one + THROWN_AT).0).any(|at| at != [0.0; 2] && apart(at, from) < KNOCK) {
        return Some(Move::Knock);
    }
    let (at, high) = place(mem, ball + BALL_AT);
    let to = if high > REACH {
        let (to, soon, high) = comes_down(mem, ball, from);
        if high > REACH && soon <= JUMP_SOON && apart(to, from) < JUMP_NEAR {
            return Some(Move::Jump);
        }
        to
    } else {
        nearest(from, at, place(mem, ball + PATH + PATH_STEP * SOON).0)
    };
    let away = [to[0] - from[0], to[1] - from[1]];
    let far = apart(to, from);
    Some(Move::Run(if far < THERE { 0 } else { directions(away.map(|one| one / far)) }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(mem: Mem, address: u32, [x, y, z]: [f32; 3]) {
        for (at, one) in [(0, x), (4, y), (8, z)] {
            mem.w32(address + at, one.to_bits());
        }
    }

    /// A ball at `ball` that will land at `lands` in a second and a half, straight, and roll on for as long, and the third fielder, the chosen one, at the middle of the field.
    fn hit(ball: [f32; 3], lands: [f32; 3]) -> Mem {
        let mem = Mem::new();
        for (variable, to) in [(PLAY, 0x8100_0000), (TEAMS, 0x8100_0100), (MATCH, 0x8100_0200), (BALL, 0x8101_0000), (MOVERS[3], 0x8100_1000), (FIELDERS[2] + 8, 0x8100_2000)] {
            mem.w32(variable, to);
        }
        mem.write_bytes(0x8100_0000 + SINCE_HIT, &[0, 9]);
        mem.write_bytes(0x8101_0000 + HOLDER, &[0xFF, 0xFF]);
        mem.write_bytes(0x8100_1000 + CHOSEN, &[0, 2]);
        put(mem, 0x8101_0000 + BALL_AT, ball);
        for field in 0..PATH_FIELDS {
            let done = field.min(180) as f32 / 90.0;
            let [x, y, z] = std::array::from_fn(|i| ball[i] + (lands[i] - ball[i]) * done);
            put(mem, 0x8101_0000 + PATH + PATH_STEP * field, [x, y.max(0.0), z]);
        }
        put(mem, 0x8100_2000 + FIELDER_AT, [0.0, 0.0, 20.0]);
        mem
    }

    #[test]
    fn a_high_ball_is_waited_for_where_it_lands() {
        assert_eq!(needs(hit([0.0, 9.0, 21.0], [20.0, 0.0, 20.0])), Some(Move::Run(button::RIGHT)));
        // (It comes down to a glove a little before the ground.)
        assert_eq!(needs(hit([0.0, 90.0, 0.0], [0.1, 0.0, 20.0])), Some(Move::Run(0)));
    }

    #[test]
    fn a_practice_has_no_match_and_is_fielded_all_the_same() {
        let mem = hit([0.0, 9.0, 21.0], [20.0, 0.0, 20.0]);
        mem.w32(MATCH, 0);
        mem.w8(0x8100_0100 + CONSOLES, 1);
        assert_eq!(needs(mem), Some(Move::Run(button::RIGHT)));
        mem.write_bytes(0x8101_0000 + HOLDER, &[0, 2]);
        assert_eq!(needs(mem), None);
        mem.w32(BATTER, 0x8100_3000);
        mem.w8(0x8100_3000 + RUNS, 1);
        assert_eq!(needs(mem), Some(Move::Throw(button::RIGHT | button::A)));
    }

    #[test]
    fn a_ball_that_lands_too_far_is_jumped_for() {
        // (It passes 1 to the left of the fielder in half a second, 3 high, and comes down 30 behind in less than a second.)
        let mem = hit([-1.0, 4.0, 0.0], [-1.0, 1.0, 60.0]);
        assert_eq!(needs(mem), Some(Move::Run(button::LEFT)));
        put(mem, 0x8100_2000 + FIELDER_AT, [-0.9, 0.0, 1.0]);
        assert_eq!(needs(mem), Some(Move::Jump));
    }

    #[test]
    fn what_is_thrown_at_a_fielder_is_knocked_away() {
        let mem = hit([0.0, 9.0, 21.0], [20.0, 0.0, 20.0]);
        mem.w32(THROWN, 0x8100_4000);
        assert_eq!(needs(mem), Some(Move::Run(button::RIGHT)));
        put(mem, 0x8100_4000 + THROWN_THINGS[0] + THROWN_SIZE + THROWN_AT, [2.0, 0.0, 21.0]);
        assert_eq!(needs(mem), Some(Move::Knock));
    }

    #[test]
    fn a_low_ball_is_cut_off_on_its_way() {
        assert_eq!(needs(hit([-10.0, 0.3, 0.0], [-10.0, 0.0, 60.0])), Some(Move::Run(button::LEFT)));
        // (Already past.)
        assert_eq!(needs(hit([0.0, 0.3, 40.0], [0.0, 0.0, 60.0])), Some(Move::Run(button::UP)));
    }

    #[test]
    fn whoever_has_the_ball_throws_it() {
        let mem = hit([0.0, 1.0, 20.0], [0.0, 0.0, 20.0]);
        mem.write_bytes(0x8101_0000 + HOLDER, &[0, 2]);
        assert_eq!(needs(mem), Some(Move::Throw(button::RIGHT | button::A)));
    }

    #[test]
    fn there_is_nothing_to_do_before_the_hit_nor_for_the_consoles_team() {
        let mem = hit([0.0, 1.0, 20.0], [0.0, 0.0, 20.0]);
        mem.w8(0x8100_0100 + CONSOLES, 1);
        assert_eq!(needs(mem), None);
        mem.w8(0x8100_0200 + IN_THE_FIELD, 1);
        assert!(needs(mem).is_some());
        mem.write_bytes(0x8100_0000 + SINCE_HIT, &[0, 0]);
        assert_eq!((needs(mem), needs(Mem::new())), (None, None));
    }
}
