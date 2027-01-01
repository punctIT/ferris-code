mod away;
mod ending;
mod idle;
mod telling;
mod thinking;
mod working;

use crate::ferris::Mood;
use crate::ferris::show::Show;

pub type Act = fn(&mut Show<'_>);

pub fn of(mood: Mood) -> &'static [Act] {
    match mood {
        Mood::Idle => &[idle::greets, idle::strolls, idle::juggles, idle::looks],
        Mood::Thinks => &[thinking::ponders, thinking::reads, thinking::conjures],
        Mood::Works => &[
            working::types,
            working::hammers,
            working::searches,
            working::stacks,
        ],
        Mood::Asks => &[telling::raises_a_claw, telling::hops, telling::rings],
        Mood::Rests => &[away::sleeps, away::fishes, away::drinks],
        Mood::Sleeps => &[away::sleeps],
        Mood::Offline => &[away::holds_the_plug, away::seeks_a_signal, away::sleeps],
        Mood::Happy => &[ending::cheers, ending::waves_a_flag, ending::dances],
        Mood::Hurt => &[
            ending::sees_stars,
            ending::stands_in_the_rain,
            ending::sweats,
        ],
        Mood::Poked => &[telling::loves],
    }
}
