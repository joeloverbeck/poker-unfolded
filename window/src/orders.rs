//! The orders in which the window's systems run, checked as the window starts for a test. Where two
//! systems use the same thing and nothing says which of them comes first, Bevy picks one, and a
//! later change can turn that round without a sign. With [`StatedOrders`] the program ends instead.
//! The README says how to see the names of the two.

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
        look_at(app.world_mut());
        // The fast tests draw nothing, so they have no such part.
        if let Some(drawing) = app.get_sub_app_mut(RenderApp) {
            look_at(drawing.world_mut());
        }
    }
}

fn look_at(world: &mut World) {
    let schedules = world.resource::<Schedules>().iter();
    let labels: Vec<_> = schedules.map(|(_, schedule)| schedule.label()).collect();
    for label in labels {
        world.schedule_scope(label, refuse_unstated);
    }
}

/// Has Bevy build a schedule once without the sync points that it adds by itself. They put pairs in
/// order by accident, and Bevy would take that for a stated order. For the first frame it builds
/// the schedule again, with them, as in the window that the owner starts. An order that is stated
/// to need no sync point would be lost by this. Neither Bevy nor the window has one.
///
/// Bevy adds none to a few schedules, and its own look at them in the first frame will do. One of
/// them, `ExtractSchedule`, can be built only then.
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
    use bevy::render::Render;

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

    /// Starts an app that has the accident in one of its worlds.
    fn start(place: impl FnOnce(&mut App, ScheduleConfigs<ScheduleSystem>)) {
        let mut app = App::new();
        app.insert_sub_app(RenderApp, SubApp::new());
        place(&mut app, systems(first.into_configs()));
        app.add_plugins(StatedOrders);
        app.finish();
    }

    #[test]
    #[should_panic(expected = "the schedule Update is refused: 1 pairs of systems")]
    fn an_order_that_only_a_sync_point_gives_is_refused() {
        start(|app, accident| {
            app.add_systems(Update, accident);
        });
    }

    #[test]
    #[should_panic(expected = "the schedule Render is refused: 1 pairs of systems")]
    fn it_is_refused_in_the_world_that_draws_too() {
        start(|app, accident| {
            let drawing = app.sub_app_mut(RenderApp);
            drawing.init_schedule(Render);
            drawing.add_systems(Render, accident);
        });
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
