//! The orders in which the window's systems run, checked as the window's app starts for a test.
//! Where two systems use the same thing and nothing says which of them comes first, Bevy picks one,
//! and a later change can turn that round without a sign. With [`StatedOrders`] the test ends
//! instead. Bevy names the two only with `--features bevy/debug`. A test neither draws nor sleeps,
//! so what runs for the drawing and what [`crate::by_itself::wake`] adds are not checked.

use bevy::ecs::schedule::{LogLevel, ScheduleBuildSettings, Schedules};
use bevy::prelude::*;

pub struct StatedOrders;

/// A set of no systems.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
struct Nothing;

impl Plugin for StatedOrders {
    fn build(&self, _: &mut App) {}

    /// Once every plugin has added its systems, and before the first frame.
    fn finish(&self, app: &mut App) {
        let world = app.world_mut();
        let schedules = world.resource::<Schedules>().iter();
        let labels: Vec<_> = schedules.map(|(_, schedule)| schedule.label()).collect();
        for label in labels {
            world.schedule_scope(label, refuse_unstated);
        }
    }
}

/// Has Bevy build a schedule once without the sync points that it adds by itself. They put pairs in
/// order by accident, and Bevy would take that for a stated order. For the first frame it builds
/// the schedule again, with them, as in the window that the owner starts. An order that is stated
/// to need no sync point would be lost by this. Neither Bevy nor the window has one.
///
/// Bevy adds none to a few schedules, and its own look at them in the first frame will do.
fn refuse_unstated(world: &mut World, schedule: &mut Schedule) {
    let settings = ScheduleBuildSettings {
        ambiguity_detection: LogLevel::Error,
        ..schedule.get_build_settings()
    };
    if settings.auto_insert_apply_deferred {
        schedule.set_build_settings(ScheduleBuildSettings {
            auto_insert_apply_deferred: false,
            ..settings.clone()
        });
        if let Err(error) = schedule.initialize(world) {
            let error = error.to_string(schedule.graph(), world);
            panic!("the schedule {:?} is refused: {error}", schedule.label());
        }
        // Bevy builds a schedule again only after a change to it.
        schedule.configure_sets(Nothing);
    }
    schedule.set_build_settings(settings);
}

#[cfg(test)]
mod tests {
    use bevy::ecs::schedule::ScheduleConfigs;
    use bevy::ecs::system::ScheduleSystem;

    use super::*;

    #[derive(Resource, Default)]
    struct Told(Vec<&'static str>);

    #[derive(Resource)]
    struct Made;

    /// It is there once a sync point has come.
    fn make(mut commands: Commands) {
        commands.insert_resource(Made);
    }

    fn first(mut told: ResMut<Told>) {
        told.0.push("first");
    }

    fn second(mut told: ResMut<Told>, made: Option<Res<Made>>) {
        told.0
            .push(if made.is_some() { "made" } else { "not made" });
    }

    /// Bevy uses one sync point after both of `make`. So `first` comes before `second` in any case,
    /// by accident.
    fn systems(first: ScheduleConfigs<ScheduleSystem>) -> ScheduleConfigs<ScheduleSystem> {
        ((first, make, || {}).chain(), (make, second).chain()).into_configs()
    }

    #[test]
    #[should_panic(expected = "the schedule Update is refused: 1 pairs of systems")]
    fn an_order_that_only_a_sync_point_gives_is_refused() {
        let mut app = App::new();
        app.add_systems(Update, systems(first.into_configs()));
        app.add_plugins(StatedOrders);
        app.finish();
    }

    #[test]
    fn a_pair_that_comes_after_the_check_is_refused_in_its_first_frame() {
        let mut world = World::new();
        let mut schedule = Schedule::new(Update);
        refuse_unstated(&mut world, &mut schedule);
        schedule.add_systems((first, second));
        assert!(schedule.initialize(&mut world).is_err());
    }

    #[test]
    fn a_schedule_with_stated_orders_runs_with_its_sync_points() {
        let mut world = World::new();
        world.init_resource::<Told>();
        let mut schedule = Schedule::new(Update);
        schedule.add_systems(systems(first.before(second)));
        refuse_unstated(&mut world, &mut schedule);
        schedule.run(&mut world);
        assert_eq!(world.resource::<Told>().0, ["first", "made"]);
    }
}
