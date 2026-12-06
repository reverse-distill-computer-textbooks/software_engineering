# From requirements to a test oracle

Run `sh labs/check.sh` from the repository root with Python 3, Rust 1.56
or newer, and standard shell utilities.

Imagine a library offering a limited number of equipment holds. In this
model, capacity is fixed. One customer can have at most one hold. A retry
by an existing holder returns `already_held` even if capacity is full.
Releasing a hold frees one slot; releasing a nonexistent hold changes nothing.

The boolean-array implementation is compared to a reference defined by set
union and difference. For three customer IDs, every trace of up to five
actions over six action kinds is checked at four capacities. That gives
37,324 trace/capacity combinations per language; each compares the entire
sequence of responses and states, not just the final count. State capacity is
also checked directly. The shell runner compares demonstration output.

This model serializes all actions. It does not address concurrency, persistent
storage, request identifiers, fairness, expiration, or crash recovery.
Discuss what a production acceptance test would need for the case where a
client does not know whether its request took effect before disconnection.
