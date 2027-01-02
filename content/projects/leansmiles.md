---
title: LeanSMILES
description: A molecular ML pipeline in Lean 4 with machine-checked convergence proofs for its ridge regression solvers and certified error bounds.
---

# LeanSMILES: Formally Verified Molecular Machine Learning in Lean 4

*Oct 2026 · Lean 4, Mathlib*

[Demo](https://leansmiles.netlify.app/)

LeanSMILES is a molecular machine learning pipeline written and verified in Lean 4. It is demonstrated on **aqueous solubility prediction**.

## What I built

- **Verified iterative solvers.** I implemented ridge regression solvers (gradient descent, Jacobi, and Gauss–Seidel) and proved in Mathlib that each converges to the loss minimizer, using contraction bounds under weighted diagonal dominance.
- **Certified error bounds.** Exact rational-arithmetic certificate checks guarantee, *before training*, that a model will reach a given error tolerance. Each check is proved sound.
- **End-to-end pipelines.** I designed the Pipelines module, which links SMILES parsing, molecular fingerprint representations and certified regression into verified end-to-end ML pipelines.

[← All projects](/projects/)
