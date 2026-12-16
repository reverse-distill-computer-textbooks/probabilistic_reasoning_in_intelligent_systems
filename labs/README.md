# Exact inference in a warning network

Two independently sampled equipment faults A and B have probabilities 0.2 and 0.3. A warning is the OR of the faults; an optional log entry occurs with probability 0.8 after a warning and 0.1 without it. The graph is a teaching fixture, not a fitted model. The warning raises A's probability to 5/11; learning that B was present supplies an alternative explanation and returns it to 0.2. Conditioning on a warning is not a physical intervention.

Each CPT is scaled by 10, so all joint masses have a common denominator of 10,000 and tests can compare integer results exactly. Evidence is represented by unary indicator factors. A bucket of factors involving the eliminated bit is multiplied before summing over the bit; other factors are untouched. We retain the query variable even when it is observed. Impossible evidence returns no posterior rather than dividing by zero. Full assignment enumeration independently verifies all 81 evidence patterns for each of four query variables, including impossible and observed cases. The implementation uses tiny fixed-size tables; a general implementation scales exponentially in induced width rather than enumerating every assignment.

```sh
python3 labs/bayes_elimination.py
python3 labs/bayes_elimination.py --test
rustc --edition=2021 -D warnings labs/bayes_elimination.rs -o /tmp/bayes_elimination
/tmp/bayes_elimination
/tmp/bayes_elimination --test
```
