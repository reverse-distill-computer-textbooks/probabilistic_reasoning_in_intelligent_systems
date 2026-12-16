# Start here

A probability table gives a number for each complete assignment. A graphical model gives a reason you need not write all those numbers independently. This guide turns that distinction into three questions: what does the graph assert, what computation does it support, and when does the resulting number justify a decision?

![Two independent potential faults converge at an observed warning; a downstream display copies the signal.](../assets/collider.svg)

## Collider lab

An equipment warning might be caused by independent faults A and B. Before seeing any signal, the supplied model puts A at 20%. Observing the warning raises A to about 45.45%. Learning that B is present gives another explanation for the warning and, for these particular deterministic warning parameters, takes A back to 20%. The same graph with a different warning table need not give those numbers.

The paired **exact variable elimination** programs multiply and sum integer-scaled factors. The common scale cancels when the two query states are normalized. Full joint enumeration provides a separate arithmetic check. Neither calculation estimates unknown probabilities from data or substitutes for a causal intervention.

[Python implementation](../labs/bayes_elimination.py) · [Rust implementation](../labs/bayes_elimination.rs) · [Run instructions](../labs/README.md)

## How to use the guide

Read chapters 1–3 for likelihoods and conditional independence, 4–5 for summing versus maximizing, and 6–8 for selecting actions, extending models and learning structure. Chapters 9–10 compare alternate treatments of incomplete or defeasible knowledge. Try a tiny truth-table or joint-enumeration oracle before scaling any inference routine.

[Publisher's table of contents](https://shop.elsevier.com/books/probabilistic-reasoning-in-intelligent-systems/pearl/978-0-08-051489-5) · [Publisher's 1988 edition record](https://www.sciencedirect.com/book/monograph/9780080514895/probabilistic-reasoning-in-intelligent-systems)
