use super::*;

fn instance(bits: u64) -> InstanceId {
    InstanceId::from_bits(bits)
}

#[test]
fn allows_one_operation_per_instance() {
    let activity = InstanceActivity::new();
    let _lease = activity.start_operation(&instance(1)).unwrap();

    assert_eq!(
        activity.start_operation(&instance(1)).err(),
        Some(Busy::OperationRunning)
    );
    assert_eq!(
        activity.start_maintenance(&instance(1)).err(),
        Some(Busy::OperationRunning)
    );
    assert!(activity.start_operation(&instance(2)).is_ok());
}

#[test]
fn frees_the_instance_when_the_lease_drops() {
    let activity = InstanceActivity::new();
    drop(activity.start_operation(&instance(1)).unwrap());
    drop(activity.start_maintenance(&instance(1)).unwrap());

    assert!(activity.start_operation(&instance(1)).is_ok());
}

#[test]
fn frees_the_instance_when_the_work_panics() {
    let activity = InstanceActivity::new();
    let shared = activity.clone();
    let outcome = std::panic::catch_unwind(move || {
        let _lease = shared.start_operation(&instance(1)).unwrap();
        panic!("the operation failed badly");
    });

    assert!(outcome.is_err());
    assert!(activity.start_operation(&instance(1)).is_ok());
}

#[test]
fn gives_every_operation_a_new_identifier() {
    let activity = InstanceActivity::new();
    let first = activity.start_operation(&instance(1)).unwrap().id();
    let second = activity.start_operation(&instance(1)).unwrap().id();

    assert_ne!(first, second);
    assert_eq!(OperationId::from_value(second.value()), second);
    assert_eq!(second.to_string(), format!("op-{}", second.value()));
}

#[test]
fn cancels_an_operation_by_its_identifier() {
    let activity = InstanceActivity::new();
    let lease = activity.start_operation(&instance(1)).unwrap();
    let other = activity.start_operation(&instance(2)).unwrap();

    assert_eq!(activity.cancel(lease.id()), Ok(()));

    assert!(lease.cancellation().is_cancelled());
    assert!(!other.cancellation().is_cancelled());
}

#[test]
fn refuses_to_cancel_an_operation_that_finished() {
    let activity = InstanceActivity::new();
    let id = activity.start_operation(&instance(1)).unwrap().id();

    assert_eq!(activity.cancel(id), Err(UnknownOperation));
}

#[test]
fn a_started_game_keeps_the_instance_busy_and_cannot_be_cancelled() {
    let activity = InstanceActivity::new();
    let lease = activity.start_operation(&instance(1)).unwrap();

    lease.mark_game_running();

    assert!(activity.has_running_games());
    assert_eq!(
        activity.start_operation(&instance(1)).err(),
        Some(Busy::GameRunning)
    );
    assert_eq!(activity.cancel(lease.id()), Err(UnknownOperation));
    drop(lease);
    assert!(!activity.has_running_games());
}

#[test]
fn cancels_every_operation_but_no_game() {
    let activity = InstanceActivity::new();
    let installing = activity.start_operation(&instance(1)).unwrap();
    let playing = activity.start_operation(&instance(2)).unwrap();
    playing.mark_game_running();

    activity.cancel_all_operations();

    assert!(installing.cancellation().is_cancelled());
    assert!(!playing.cancellation().is_cancelled());
}

#[test]
fn tells_whether_an_operation_is_running_apart_from_games() {
    let activity = InstanceActivity::new();
    assert!(!activity.has_running_operations());

    let installing = activity.start_operation(&instance(1)).unwrap();
    assert!(activity.has_running_operations());

    installing.mark_game_running();
    assert!(!activity.has_running_operations());
    assert!(activity.has_running_games());

    let _maintenance = activity.start_maintenance(&instance(2)).unwrap();
    assert!(!activity.has_running_operations());
}
