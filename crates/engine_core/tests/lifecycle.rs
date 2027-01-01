use engine_core::{Action, Lifecycle, Phase};
#[test]
fn transitions_are_guarded() {
    let mut state = Lifecycle::default();
    assert!(state.transition(Action::Stop).is_err());
    assert_eq!(state.phase(), Phase::Ready);
    assert_eq!(state.transition(Action::Start), Ok(Phase::Running));
    assert!(state.transition(Action::Start).is_err());
    assert_eq!(state.phase(), Phase::Running);
    assert_eq!(state.transition(Action::Stop), Ok(Phase::Stopped));
    assert!(state.transition(Action::Start).is_err());
    assert_eq!(state.phase(), Phase::Stopped);
}
