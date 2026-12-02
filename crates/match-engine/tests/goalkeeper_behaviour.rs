pub use touchline_match_engine::domain;
#[path = "../src/simulation/actions/goalkeeper.rs"]
mod goalkeeper;

use goalkeeper::{positioning_quality, resolve_save, GoalkeeperContext, GoalkeeperOutcome, ShotTrajectory};
use touchline_match_engine::domain::event::Coordinates;
use touchline_match_engine::domain::model::{Player, PlayerAttributes, PlayerId, PlayerPosition};

fn player() -> Player {
    Player { id: PlayerId(1), name: "Keeper".to_owned(), shirt_number: 1,
        position: PlayerPosition::Goalkeeper,
        attributes: PlayerAttributes { goalkeeping: 20, handling: 20, reflexes: 20,
            positioning: 20, decisions: 20, ..PlayerAttributes::default() }, condition: 100 }
}
fn context() -> GoalkeeperContext {
    GoalkeeperContext { position: Coordinates { x_meters: 100.0, y_meters: 34.0 },
        goal_centre: Coordinates { x_meters: 105.0, y_meters: 34.0 } }
}
fn shot() -> ShotTrajectory {
    ShotTrajectory { origin: Coordinates { x_meters: 85.0, y_meters: 34.0 },
        target: Coordinates { x_meters: 104.0, y_meters: 34.0 }, speed_mps: 20.0, height_m: 1.0 }
}

#[test]
fn strong_keeper_catches_central_moderate_shot_on_low_roll() {
    let result = resolve_save(&player(), context(), shot(), 0).unwrap();
    assert_eq!(result.outcome, GoalkeeperOutcome::Catch);
    assert!(result.save_probability_bps > 0);
    assert!(result.reaction_time_s.is_finite());
    assert!(result.rebound_direction.is_none());
}
#[test]
fn high_roll_can_produce_failed_save() {
    let result = resolve_save(&player(), context(), shot(), 9_999).unwrap();
    assert_eq!(result.outcome, GoalkeeperOutcome::FailedSave);
    assert!(result.rebound_direction.is_none());
}
#[test]
fn weak_handling_can_parry_and_returns_unit_rebound() {
    let mut keeper = player();
    keeper.attributes.handling = 1;
    let result = resolve_save(&keeper, context(), shot(), 4_000).unwrap();
    if result.outcome == GoalkeeperOutcome::Parry {
        let d = result.rebound_direction.unwrap();
        assert!(((d.x * d.x + d.y * d.y).sqrt() - 1.0).abs() < 0.001);
    } else { assert_ne!(result.outcome, GoalkeeperOutcome::Catch); }
}
#[test]
fn rejects_invalid_roll_and_non_goalkeeper() {
    assert!(resolve_save(&player(), context(), shot(), 10_000).is_err());
    let mut outfield = player();
    outfield.position = PlayerPosition::Striker;
    assert!(resolve_save(&outfield, context(), shot(), 0).is_err());
}
#[test]
fn rejects_invalid_shot_measurements() {
    let mut invalid = shot();
    invalid.speed_mps = f32::NAN;
    assert!(resolve_save(&player(), context(), invalid, 0).is_err());
}
#[test]
fn positioning_rewards_alignment_with_shot_line() {
    let origin = Coordinates { x_meters: 85.0, y_meters: 34.0 };
    let goal = Coordinates { x_meters: 105.0, y_meters: 34.0 };
    let aligned = Coordinates { x_meters: 100.0, y_meters: 34.0 };
    let wide = Coordinates { x_meters: 100.0, y_meters: 44.0 };
    assert!(positioning_quality(aligned, origin, goal) > positioning_quality(wide, origin, goal));
}
