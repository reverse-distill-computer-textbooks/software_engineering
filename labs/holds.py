"""Original requirements-to-tests exercise for a three-customer reservation model."""
from itertools import product

def run(capacity, actions):
    held = [False, False, False]
    for reserve, customer in actions:
        if reserve:
            if held[customer]:
                outcome = "already_held"
            elif sum(held) >= capacity:
                outcome = "full"
            else:
                held[customer] = True
                outcome = "accepted"
        elif held[customer]:
            held[customer] = False
            outcome = "released"
        else:
            outcome = "not_held"
        yield outcome, tuple(i for i, value in enumerate(held) if value)

def reference(capacity, actions):
    holders = set()
    for reserve, customer in actions:
        single = {customer}
        union = holders | single
        without = holders - single
        if not reserve:
            outcome = "released" if without != holders else "not_held"
            holders = without
        elif union == holders:
            outcome = "already_held"
        elif len(union) > capacity:
            outcome = "full"
        else:
            holders, outcome = union, "accepted"
        yield outcome, tuple(sorted(holders))

def main():
    checks = 0
    steps = tuple(product((False, True), range(3)))
    for capacity in range(4):
        for size in range(6):
            for trace in product(steps, repeat=size):
                obs = list(run(capacity, trace))
                assert obs == list(reference(capacity, trace))
                assert all(len(holders) <= capacity for _, holders in obs)
                checks += 1
    assert checks == 37324
    print("trace/capacity checks:", checks)
    print("demo:", *(k for k, _ in run(1, [(True, 0), (True, 0), (True, 1), (False, 0), (True, 1)])))

if __name__ == "__main__":
    main()
