---
title: CV
description: CV of DeMarko Fulcher: education, research and teaching experience, projects, competitions and skills.
---

# CV

[Education](#education) · [Experience](#experience) · [Projects](#projects) · [Competitions](#competitions) · [Skills](#skills) · [Certifications](#certifications)

Graduate research assistant and computer science M.S. student specializing in scientific computing, machine learning and cryptographic formal verification in Lean and other tools. Also interested in symbolic execution, binary analysis and static analysis. Currently funded by an Amazon Scientist grant for a project on probabilistic programming in Lean in the ATOMS Lab.

## Education {#education}

### M.S., Computer Science

*Feb 2026 – May 2027 (expected) · University of Maryland, Baltimore County (UMBC), Baltimore, MD*

### B.A., Mathematics

*Aug 2020 – May 2025 · University of Maryland, Baltimore County (UMBC), Baltimore, MD*

## Experience {#experience}

### Graduate Research Assistant, [ATOMS Lab](https://atomslab.github.io/), UMBC

*July 2026 – Present · AI-Theory Oriented Molecular Science Lab · funded by an Amazon Scientist grant*

- Define statistical thermodynamic ensembles in a formal environment and formalize the mathematics needed to derive their properties.
- Implement Markov chain Monte Carlo code, in general and for simulations of molecular systems in particular, and verify it using definitions and theorems.
- Develop training materials that teach scientists and engineers to use these methods and to reason rigorously about chemistry and chemical engineering.

### Graduate Research Assistant, [Estel Lab](https://yiwenhu556.github.io/estel-lab.html)

*March 2026 – Present*

- Research network security for Integrated Space-Air-Ground Networks (ISAGN) and Non-Terrestrial Networks (NTN), evaluating how resilient protocols are across LEO satellite constellations and terrestrial links.
- Apply formal verification frameworks and mathematical modeling to analyze state-machine correctness, key exchange invariants and threat models in emerging 5G/6G wireless architectures.
- Study mobile and IoT communication mechanisms and develop lightweight security protocols that maintain data integrity and prevent cross-layer network attacks.

### IT Intern, [Bello Machre](https://bellomachre.org/)

*Jan 2026 – May 2026*

- Tracked and documented end-of-life IT inventory slated for recycling, keeping records compliant across all retired hardware.
- Researched companies in the DC and Baltimore area that offer HIPAA-compliant data and device destruction, and compiled a list of their services and price ranges.
- Configured, cataloged and deployed workstations, mobile devices and peripherals for incoming staff.

### Graduate Research Assistant, Cyber Defense Education with Naval Academy

*Aug 2025 – Dec 2025 · [Repo](https://github.com/j027/Epic-Research-Infra)*

- Designed hands-on modules and containerized virtual environments with automated assessment checkers for a Naval Academy cyber defense course.
- Built lab environments for non-technical students, so midshipmen could practice complex defensive techniques.
- Evaluated student performance, engagement and knowledge retention to measure the impact of the teaching and improve the curriculum.

### Graduate Teaching Assistant, [Protocol Analysis Lab (PAL)](https://cybersecurity.umbc.edu/protocol-analysis-lab-pal/), UMBC

*Sep 2025 – Aug 2026*

- Ran interactive Cryptographic Protocol Shapes Analyzer (CPSA) workshops that taught students the core methods of formal verification and security protocol analysis.
- Guided students in building formal models of complex cryptographic protocols and in using CPSA to analyze their structural security properties and find vulnerabilities.
- Taught students to apply the Dolev–Yao threat model to judge how well a protocol holds up against active network adversaries.

### Student Intern, [AI4ALL](https://ai-4-all.org/)

*Jul 2024 – Dec 2024*

- Guided students through foundational AI/ML coursework, explaining algorithms, the underlying math and core machine learning concepts.
- Supported students through end-to-end ML projects, with hands-on help on model architecture, data preprocessing, hyperparameter tuning and debugging.
- Helped students turn theory into working supervised and unsupervised models, neural networks and data pipelines.

## Projects {#projects}

More detail on each is on the [Projects page](/projects/).

### [LeanSMILES: Formally Verified Molecular Machine Learning in Lean 4](/projects/leansmiles/)

*Oct 2026 · [Demo](https://leansmiles.netlify.app/)*

- Implemented iterative ridge regression solvers (gradient descent, Jacobi, Gauss–Seidel) in Lean 4 and proved in Mathlib that they converge to the loss minimizer, using contraction bounds under weighted diagonal dominance.
- Built exact rational-arithmetic certificate checks that guarantee, before training, that a model will reach a given error tolerance, and proved each check sound.
- Designed the Pipelines module, which links SMILES parsing, molecular fingerprints and certified regression into verified end-to-end ML pipelines, demonstrated on aqueous solubility prediction.

### Counting Primes using Concurrency

*Mar 2026 · [Repo](https://github.com/demarkoLfulcher/cmsc-621-counting-primes-using-concurrency)*

- Built a concurrent prime counter in Go using a dispatcher, worker and consolidator pipeline with goroutines, buffered channels and WaitGroups.
- Processed a 1 GB file in about 44 seconds and a 4 GB file in under 3 minutes; ran with up to 100 million concurrent workers on a small test file.
- Benchmarked runtime across worker counts, partition sizes and chunk sizes, and found where scheduling overhead stops extra workers from helping.

### [Source Code Review of SEAL-C](/projects/seal-c-review/)

*Feb 2026 – June 2026*

- Reviewed the source of the SEAL-C digital media authentication framework for memory safety, reliability, and the correctness of its cryptographic signing and validation.
- Found critical security flaws, including RSA padding bypasses, revoked-key bypasses, global private key exposure and memory leaks.
- Wrote targeted patches and proposed a memory-safe Rust re-implementation of SEAL to eliminate memory corruption vulnerabilities.

### S-DES Cryptanalysis: Meet-in-the-Middle Attack

*Feb 2025 · [Repo](https://github.com/demarkoLfulcher/cmsc-487-s-des-project)*

- Implemented the Simplified Data Encryption Standard (S-DES) block cipher in Python from scratch, including key scheduling, Feistel rounds and weak-key analysis.
- Recovered a 20-bit Double S-DES key with a meet-in-the-middle attack in about 0.9 seconds, roughly 190× faster than brute force (about 2.9 minutes).

### [Formal Methods Security Analysis of the Polymer Protocol](/projects/polymer-protocol/)

*Aug 2024 – May 2025*

- Formally analyzed Polymer, a post-quantum symmetric key agreement framework that combines HARPS and Leighton–Micali schemes, using CPSA under the Dolev–Yao threat model.
- Modeled multi-party protocol strands, wrote custom encryption macros to simulate XOR (which CPSA does not support natively), and found a malicious trust agent attack caused by improper low-depth HARPS key generation.
- Co-wrote a paper documenting the findings and the methods and tools used in the analysis.

## Competitions {#competitions}

| Competition | Result | Date |
|---|---|---|
| DawgCTF 2025 (national CTF hosted by UMBC) | **1st Place** | Apr 2025 |
| Spring NCL CTF | **13th Place** (98th percentile) | Apr 2025 |
| UMBC Cyber Defense Exercise (CDE) 2024 | **2nd Place** | Oct 2024 |

- **DawgCTF:** solved challenges in web exploitation, reverse engineering, cryptography and forensics, and worked with teammates to analyze vulnerabilities and write custom exploits.
- **NCL:** solved challenges in OSINT, web exploitation, cryptography, network traffic analysis and password cracking.
- **CDE:** secured Windows systems in a simulated enterprise network (Registry, Active Directory, IIS hardening) and set up access controls and network defenses against live simulated attacks.

## Technical skills {#skills}

| Area | Tools |
|---|---|
| Programming languages | Python, C/C++, Rust |
| Assembly | x86 |
| Formal methods | Lean, Z3, CPSA, ProVerif |
| Program analysis | Ghidra, GDB, angr |
| Virtualization | VMware, VirtualBox, QEMU |
| Development tools | Git, Docker, Nix |
| Linux | NixOS, Arch, Ubuntu |

## Certifications {#certifications}

- **CompTIA Security+ CE**: issued Sep 2025, expires Sep 2028
