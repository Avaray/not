use not::queue::*;
use std::sync::Arc;

fn buf() -> SharedBuffer {
    Arc::new(vec![[0.0, 0.0]; 100])
}

fn drive(s: &mut Scheduler<MockClock>, clock: &MockClock) -> Vec<String> {
    let mut order = Vec::new();
    loop {
        let Some(index) = s.next() else {
            if s.is_empty() {
                return order;
            }
            match s.wait_until() {
                Some(at) => clock.advance(at.saturating_sub(clock.now_ms()) + 1),
                None => return order,
            }
            continue;
        };
        let (id, key, duration) = {
            let entry = &s.entries()[index];
            (entry.id, entry.key.clone(), entry.duration_ms)
        };
        order.push(key);
        clock.advance(duration);
        s.finish(id, clock.now_ms());
    }
}

#[test]
fn canonical_round_robin_order() {
    let clock = MockClock::default();
    let mut s = Scheduler::new(clock.clone(), 10, 120);
    s.push("a".to_string(), buf(), 100, 5, 0, 1.0);
    s.push("b".to_string(), buf(), 100, 1, 0, 1.0);
    s.push("c".to_string(), buf(), 100, 5, 0, 1.0);
    let order = drive(&mut s, &clock);
    let joined: Vec<&str> = order.iter().map(|s| s.as_str()).collect();
    assert_eq!(joined, vec!["a", "b", "c", "a", "c", "a", "c", "a", "c", "a", "c"]);
}

#[test]
fn single_entry_replays_after_gap() {
    let clock = MockClock::default();
    let mut s = Scheduler::new(clock.clone(), 10, 120);
    s.push("a".to_string(), buf(), 100, 2, 500, 1.0);
    let index = s.next().expect("first play ready");
    let id = s.entries()[index].id;
    clock.advance(100);
    s.finish(id, clock.now_ms());
    assert_eq!(s.next(), None, "gap not elapsed yet");
    assert_eq!(s.wait_until(), Some(600));
    clock.advance(500);
    assert!(s.next().is_some(), "replays after gap");
}

#[test]
fn new_entry_joins_end_of_round() {
    let clock = MockClock::default();
    let mut s = Scheduler::new(clock.clone(), 10, 120);
    s.push("a".to_string(), buf(), 100, 3, 0, 1.0);
    let index = s.next().unwrap();
    let id = s.entries()[index].id;
    clock.advance(100);
    s.finish(id, clock.now_ms());
    s.push("b".to_string(), buf(), 100, 1, 0, 1.0);
    let mut order = vec!["a".to_string()];
    order.extend(drive(&mut s, &clock));
    let joined: Vec<&str> = order.iter().map(|s| s.as_str()).collect();
    assert_eq!(joined, vec!["a", "b", "a", "a"]);
}

#[test]
fn identical_unstarted_entries_coalesce() {
    let clock = MockClock::default();
    let mut s = Scheduler::new(clock.clone(), 10, 120);
    let first = s.push("a".to_string(), buf(), 100, 2, 0, 1.0);
    let second = s.push("a".to_string(), buf(), 100, 2, 0, 1.0);
    assert!(matches!(first, PushOutcome::Queued { .. }));
    assert!(matches!(second, PushOutcome::Coalesced { .. }));
    assert_eq!(s.len(), 1);
    let index = s.next().unwrap();
    let id = s.entries()[index].id;
    clock.advance(100);
    s.finish(id, clock.now_ms());
    let third = s.push("a".to_string(), buf(), 100, 2, 0, 1.0);
    assert!(matches!(third, PushOutcome::Queued { .. }), "no coalescence once started");
}

#[test]
fn queue_limits_reject_overflow() {
    let clock = MockClock::default();
    let mut s = Scheduler::new(clock.clone(), 2, 120);
    s.push("a".to_string(), buf(), 100, 1, 0, 1.0);
    s.push("b".to_string(), buf(), 100, 1, 0, 1.0);
    assert!(matches!(s.push("c".to_string(), buf(), 100, 1, 0, 1.0), PushOutcome::QueueFull));

    let clock = MockClock::default();
    let mut s = Scheduler::new(clock.clone(), 100, 1);
    assert!(matches!(s.push("a".to_string(), buf(), 5000, 1, 0, 1.0), PushOutcome::QueueFull));
}

#[test]
fn clear_empties_everything() {
    let clock = MockClock::default();
    let mut s = Scheduler::new(clock.clone(), 10, 120);
    s.push("a".to_string(), buf(), 100, 5, 0, 1.0);
    s.clear();
    assert!(s.is_empty());
    assert_eq!(s.next(), None);
}
