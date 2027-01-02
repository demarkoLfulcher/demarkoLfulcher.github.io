---
title: Polymer Protocol Analysis
description: A formal CPSA analysis of Polymer, a post-quantum symmetric key agreement protocol, that found a malicious trust agent attack.
---

# Formal Methods Security Analysis of the Polymer Protocol

*Aug 2024 – May 2025 · CPSA, Dolev–Yao model*

Polymer is a post-quantum symmetric key agreement framework that combines **HARPS** and **Leighton–Micali** schemes. We analyzed it formally with the Cryptographic Protocol Shapes Analyzer (CPSA) under the Dolev–Yao threat model.

## Approach

- Modeled the multi-party protocol strands in CPSA.
- Wrote custom encryption macros to simulate XOR, which CPSA does not support natively.

## Result

We found a **malicious trust agent attack** caused by improper low-depth HARPS key generation. We wrote a paper documenting the findings and the methods and tools we used.

[← All projects](/projects/)
