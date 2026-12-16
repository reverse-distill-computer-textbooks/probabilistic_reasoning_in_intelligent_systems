# Appendices: continuous messages and latent trees

## 7-A. Gaussian message algebra
The product of independent one-dimensional Gaussian information factors adds their quadratic and linear coefficients. Write each factor as exp(−τx²/2 + ηx + c), sum τ and η, and recover the mean η/τ and variance 1/τ when τ>0. A linear transformation plus independent noise instead changes the mean by the affine map and adds noise variance after scaling the original variance.

## 8-A. Checking candidate reconstruction identities
Work from conditional independence around an interior node: each leaf pair moment is mediated by the root distribution. For a standardized Gaussian star with loadings .4, .5, .6, the pair correlations are .20, .24, .30. The ratio .20 × .24 / .30 recovers .16, the squared first loading. Reconstructing loadings is only one moment identity, not a proof of hidden-node identifiability for arbitrary discrete distributions.

## 8-B. Screening star decompositions
For a proposed discrete latent star, check that conditional mass entries are nonnegative and normalized and verify every joint cell against the observed array. Pairwise correlations alone can miss three-way interaction: fair bits U and V with W = U XOR V are pairwise independent but cannot be replaced by three independent fair bits without changing the joint law.

## Self-check
When is the Gaussian ratio unreliable? When its denominator is zero or nearly zero, the identity cannot give a stable estimate.
