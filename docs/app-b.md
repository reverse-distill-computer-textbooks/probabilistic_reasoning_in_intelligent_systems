# Appendix 4-A. Computing joint event probabilities

## 4-A Derivation companion
For evidence e with positive mass, a conjunction indexed by a set J has probability equal to the total joint mass compatible with both e and the selected values for J, divided by the total mass compatible with e. This follows by restricting the numerator to the intersection before summing out other variables. Another implementation asks successive marginal queries and adds the preceding conjuncts to the conditioning evidence. Stop if an intermediate event has probability zero; the joint is then zero, even though subsequent conditionals on it would be undefined.

## Worked example

If `P(U=1 | e)=0.5` and `P(V=1 | U=1,e)=0.7`, the joint posterior is 0.35. A separate `P(V=1 | e)=0.6` cannot replace the second conditional unless evidence makes U and V independent.


**Check.** Why not attach conjunctions as evidence and simply read their marginals? Their marginals are then one; the needed quantity is the relative evidence weight before and after the added restrictions.
