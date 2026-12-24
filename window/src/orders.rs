//! The orders in which the window's systems run, checked as the window starts for the native test.
//! Where two systems use the same thing and nothing says which of them comes first, Bevy picks one,
//! and a later change can turn that round without a sign. With [`StatedOrders`] the program ends
//! instead. The README says how to see the names of the two.

use bevy::ecs::schedule::{LogLevel, ScheduleBuildSettings, Schedules};
use bevy::prelude::*;
use bevy::render::RenderApp;

pub struct StatedOrders;

/// A set of no systems.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
struct Nothing;

impl Plugin for StatedOrders {
    fn build(&self, _: &mut App) {}

    /// Once every plugin has added its systems, and before the first frame.
    fn finish(&self, app: &mut App) {
        let schedules = app.world().resource::<Schedules>().iter();
        let labels: Vec<_> = schedules.map(|(_, schedule)| schedule.label()).collect();
        let world = app.world_mut();
        for label in labels {
            world.schedule_scope(label, refuse_unstated);
        }
        // The world that draws can be built only in a frame, because it takes from this one. So
        // Bevy looks at it then, and takes the orders that its own sync points give for stated.
        let drawing = app.sub_app_mut(RenderApp).world_mut();
        for (_, schedule) in drawing.resource_mut::<Schedules>().iter_mut() {
            schedule.set_build_settings(refusing(schedule.get_build_settings()));
        }
    }
}

/// Has Bevy build a schedule once without the sync points that it adds by itself. They put pairs in
/// order by accident, and Bevy would take that for a stated order. For the first frame it builds
/// the schedule again, with them, as in the window that the owner starts.
fn refuse_unstated(world: &mut World, schedule: &mut Schedule) {
    let settings = schedule.get_build_settings();
    schedule.set_build_settings(ScheduleBuildSettings {
        auto_insert_apply_deferred: false,
        ..refusing(settings.clone())
    });
    if let Err(error) = schedule.initialize(world) {
        let error = error.to_string(schedule.graph(), world);
        panic!("the schedule {:?} is refused: {error}", schedule.label());
    }
    schedule.set_build_settings(settings);
    // Bevy builds a schedule again only after a change to it.
    schedule.configure_sets(Nothing);
}

fn refusing(settings: ScheduleBuildSettings) -> ScheduleBuildSettings {
    ScheduleBuildSettings {
        ambiguity_detection: LogLevel::Error,
        ..settings
    }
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
    fn told_by(first: ScheduleConfigs<ScheduleSystem>) -> Vec<&'static str> {
        let mut world = World::new();
        world.init_resource::<Told>();
        let mut schedule = Schedule::new(Update);
        schedule.add_systems(((first, make, || {}).chain(), (make, second).chain()));
        refuse_unstated(&mut world, &mut schedule);
        schedule.run(&mut world);
        world.resource::<Told>().0.clone()
    }

    #[test]
    #[should_panic(expected = "the schedule Update is refused: 1 pairs of systems")]
    fn an_order_that_only_a_sync_point_gives_is_refused() {
        told_by(first.into_configs());
    }

    #[test]
    fn a_schedule_with_stated_orders_runs_with_its_sync_points() {
        assert_eq!(told_by(first.before(second)), ["first", "made"]);
    }
}
