"""Exact binary variable elimination for A,B -> Warning -> Log."""
from itertools import product
import sys

N = 4
# (scope bit mask, true probability in tenths indexed by parent configuration)
CPTS = [(1, [2]), (2, [3]), (7, [0, 10, 10, 10]), (12, [1, 8])]


def project(world, scope):
    return sum(((world >> v) & 1) << i
               for i, v in enumerate(v for v in range(N) if scope >> v & 1))


def worlds(scope):
    return (w for w in range(1 << N) if w & scope == w)


def weight(v, world):
    scope, probs = CPTS[v]
    p = probs[project(world, scope ^ (1 << v))]
    return p if world >> v & 1 else 10 - p


def eliminate(query, evidence):
    factors = [(scope, {w: weight(v, w) for w in worlds(scope)})
               for v, (scope, _) in enumerate(CPTS)]
    factors += [(1 << v, {0: int(e == 0), 1 << v: int(e == 1)})
                for v, e in enumerate(evidence) if e != -1]
    for v in range(N):
        if v == query:
            continue
        bit = 1 << v
        bucket = [(s, t) for s, t in factors if s & bit]
        factors = [(s, t) for s, t in factors if not s & bit]
        scope = 0
        for s, _ in bucket:
            scope |= s
        reduced = scope ^ bit
        table = {}
        for w in worlds(reduced):
            table[w] = 0
            for a in (w, w | bit):
                x = 1
                for s, t in bucket:
                    x *= t[a & s]
                table[w] += x
        factors.append((reduced, table))
    masses = []
    for w in (0, 1 << query):
        x = 1
        for s, t in factors:
            x *= t[w & s]
        masses.append(x)
    return tuple(masses)


def enumerate_joint(query, evidence):
    masses = [0, 0]
    for a, b, warning, log in product((0, 1), repeat=N):
        state = (a, b, warning, log)
        if warning != (a or b) or any(e != -1 and e != x for e, x in zip(evidence, state)):
            continue
        masses[state[query]] += (2 if a else 8) * (3 if b else 7) * 10 * (
            (8 if log else 2) if warning else (1 if log else 9))
    return tuple(masses)


def posterior(query, evidence):
    f, t = eliminate(query, evidence)
    return t / (f + t) if f + t else None


def run_tests():
    for evidence in product((-1, 0, 1), repeat=N):
        for query in range(N):
            if eliminate(query, evidence) != enumerate_joint(query, evidence):
                raise AssertionError((query, evidence))
    assert posterior(0, (1, 1, 0, -1)) is None
    assert posterior(0, (1, -1, 1, -1)) == 1
    print("324 exact comparisons passed")


if __name__ == "__main__":
    if sys.argv[1:] == ["--test"]:
        run_tests()
    else:
        for label, e in (("prior", (-1, -1, -1, -1)),
                         ("warning", (-1, -1, 1, -1)),
                         ("warning, B present", (-1, 1, 1, -1))):
            print(f"{label}: P(A=1) = {posterior(0, e):.6f}")
