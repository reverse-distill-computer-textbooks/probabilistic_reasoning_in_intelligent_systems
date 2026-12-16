# Chapter 3 appendices: checking graphical claims

These companion notes give independent proof techniques for the two theorem-proof appendices identified as 3-A and 3-B in the publisher's contents. They do not reproduce or equate their arguments with the book's numbered theorems.

## 3-A From a factored model to separation

For an undirected model with a product of clique potentials, fix a separator S that disconnects sides U and V. No clique includes members of both sides. With S fixed, gather every remaining factor into a U-only group or a V-only group. The normalizer then factors as a product of two sums, so the conditional distribution factors too, provided the separator event has positive mass. Extra components can be summed out separately. This proves a soundness direction for graphical separation, not the converse.

## 3-B A second test for directed relevance

For a DAG query about X and Y given Z, restrict the graph to ancestors of X, Y, and Z (including those sets themselves). Connect co-parents of every vertex in the restricted graph and drop directions. Then ordinary separation by Z is equivalent to directed separation in the original DAG. In the original graph A→C←B with C→D, querying A and B unconditionally discards C and D, leaving separate vertices. Conditioning on D keeps the ancestor C and adds the co-parent edge A—B, correctly showing that independence is no longer implied.

**Check:** Why restrict to ancestors first? Moralizing a discarded, unobserved collider would otherwise add a spurious connection.
