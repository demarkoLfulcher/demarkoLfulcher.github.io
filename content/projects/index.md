---
title: Projects
description: Research and security projects: verified molecular ML in Lean 4, a security review of SEAL-C, and a formal analysis of the Polymer protocol.
---

# Projects

Research, security and systems projects. Each title links to a write-up or to the code.

## [LeanSMILES: Formally Verified Molecular Machine Learning in Lean 4](/projects/leansmiles/)

*Oct 2026 · Lean 4, Mathlib*

A molecular ML pipeline written in Lean 4, from SMILES parsing to ridge regression, with machine-checked proofs that its solvers converge and certificates that guarantee error bounds before training.

[Demo](https://leansmiles.netlify.app/)

## [Counting Primes using Concurrency](https://github.com/demarkoLfulcher/cmsc-621-counting-primes-using-concurrency)

*Mar 2026 · Go · code on GitHub*

A concurrent prime counter built from a dispatcher, a pool of workers and a consolidator. It processes a 1 GB file in about 44 seconds and a 4 GB file in under 3 minutes. I benchmarked it across worker counts, partition sizes and chunk sizes to find where adding workers stops helping.

## [Source Code Review of SEAL-C](/projects/seal-c-review/)

*Feb 2026 – June 2026 · C, Rust, manual code review*

A security review of the SEAL-C media authentication framework. It found RSA padding bypasses, revoked-key bypasses, global private key exposure and memory leaks, and led to a proposed memory-safe Rust re-implementation.

## [S-DES Cryptanalysis: Meet-in-the-Middle Attack](https://github.com/demarkoLfulcher/cmsc-487-s-des-project)

*Feb 2025 · Python · code on GitHub*

The Simplified DES block cipher written from scratch, plus an attack that recovers a 20-bit Double S-DES key in about 0.9 seconds, roughly 190× faster than brute force.

## [Formal Methods Security Analysis of the Polymer Protocol](/projects/polymer-protocol/)

*Aug 2024 – May 2025 · CPSA, Dolev–Yao model*

A formal analysis in CPSA of Polymer, a post-quantum symmetric key agreement protocol. It found a malicious trust agent attack caused by improper low-depth HARPS key generation.
