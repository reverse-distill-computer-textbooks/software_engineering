use std::collections::BTreeSet;

type Step = (bool, usize);
type Observation = (&'static str, Vec<usize>);

fn run(capacity: usize, actions: &[Step]) -> Vec<Observation> {
    let mut held = [false; 3];
    actions.iter().map(|&(reserve, id)| {
        let outcome = if reserve {
            if held[id] {
                "already_held"
            } else if held.iter().filter(|&&h| h).count() >= capacity {
                "full"
            } else {
                held[id] = true;
                "accepted"
            }
        } else if held[id] {
            held[id] = false;
            "released"
        } else {
            "not_held"
        };
        (outcome, (0..3).filter(|&i| held[i]).collect())
    }).collect()
}

fn reference(capacity: usize, actions: &[Step]) -> Vec<Observation> {
    let mut held = BTreeSet::new();
    actions.iter().map(|&(reserve, id)| {
        let singleton = BTreeSet::from([id]);
        let outcome = if !reserve {
            let difference: BTreeSet<_> = held.difference(&singleton).copied().collect();
            let result = if difference != held { "released" } else { "not_held" };
            held = difference;
            result
        } else {
            let union: BTreeSet<_> = held.union(&singleton).copied().collect();
            if union == held { "already_held" } else if union.len() > capacity { "full" } else {
                held = union;
                "accepted"
            }
        };
        (outcome, held.iter().copied().collect())
    }).collect()
}

fn test_tree(capacity: usize, trace: &mut Vec<Step>, checks: &mut usize) {
    let observations = run(capacity, trace);
    assert_eq!(observations, reference(capacity, trace));
    assert!(observations.iter().all(|(_, ids)| ids.len() <= capacity));
    *checks += 1;
    if trace.len() < 5 {
        for reserve in [false, true] {
            for id in 0..3 {
                trace.push((reserve, id));
                test_tree(capacity, trace, checks);
                trace.pop();
            }
        }
    }
}

fn main() {
    let mut checks = 0;
    for capacity in 0..4 {
        test_tree(capacity, &mut Vec::new(), &mut checks);
    }
    assert_eq!(checks, 37324);
    println!("trace/capacity checks: {checks}");
    let trace = [(true, 0), (true, 0), (true, 1), (false, 0), (true, 1)];
    let results: Vec<_> = run(1, &trace).into_iter().map(|o| o.0).collect();
    println!("demo: {}", results.join(" "));
}
