---
title: Teaching
description: Teaching and mentoring in formal security protocol analysis (CPSA) and machine learning.
---

# Teaching

Teaching and mentoring in protocol analysis, cyber defense and machine learning.

## Protocol Analysis Lab {#cpsa}

*Graduate Teaching Assistant · Sep 2025 – Aug 2026 · UMBC*

UMBC's [Protocol Analysis Lab](https://cybersecurity.umbc.edu/protocol-analysis-lab-pal/) (PAL) uses formal methods to look for structural weaknesses in cryptographic protocols, the rules computers follow when they set up secure communication. The lab has modeled protocols such as FIDO, SRP and SecureDNA, and [publishes its models on GitHub](https://github.com/egolaszewski/UMBC-Protocol-Analysis-Lab).

As a teaching assistant, I helped teach the lab's workshops on the [Cryptographic Protocol Shapes Analyzer](https://github.com/mitre/cpsa) (CPSA). You give CPSA a model of a protocol, and it works out every essentially different way the protocol can run while an attacker controls the network. Students learn to read those results, called shapes, and spot the attacks in them.

### What the workshops cover

- **Foundations:** encryption, signatures, hashing and nonces, security goals, and the Dolev–Yao attacker, who can read, block and change any message but can't break the cryptography.
- **Modeling:** strand spaces, and writing protocol roles and assumptions in CPSA.
- **Finding attacks:** students analyze the Needham–Schroeder protocol, find the man-in-the-middle attack on it, and then look for flaws in other protocols.
- **Design:** students invent their own protocol for Alice and Bob to agree on a secret meeting, then use CPSA to break it and fix it.

### Workshops I helped teach

- **Protocol Analysis Workshop, SSR 2026** (Dec 2026): a workshop held alongside the [Security Standardisation Research conference](https://ssresearch26.umbc.edu/) in Baltimore. I was one of four instructors.
- **PAL summer workshops** (summer 2026): a multi-session course with homework, a final project and a final exam. The [course materials](https://github.com/UMBC-Protocol-Analysis-Lab/CPSA-Summer-Session) are public.

### Assignments I created with the PAL education team

- **Final project** (INSuRE summer session): students play a PAL researcher deciding whether a new protocol is safe for the lab to use. In it, a client and a storage server prove who they are with help from an authentication server. Students model it in CPSA, check it against the lab's security goals, and defend their conclusion in a one-page write-up and a short talk.
- **Final exam** (summer session 2): open-note, free-response questions that ask students to explain what CPSA's results mean, including what a set of shapes does and doesn't prove about a protocol.

## Other teaching

### Graduate Research Assistant: Cyber Defense Education with Naval Academy {#cyber-defense}

*Aug 2025 – Dec 2025 · [Repo](https://github.com/j027/Epic-Research-Infra)*

- Designed hands-on modules and containerized virtual environments with automated assessment checkers for a Naval Academy cyber defense course.
- Built lab environments for non-technical students, so midshipmen could practice complex defensive techniques.
- Evaluated student performance, engagement and knowledge retention to measure the impact of the teaching and improve the curriculum.

### Student Intern: AI/ML Mentoring {#ai4all}

*Jul 2024 – Dec 2024 · AI4ALL*

- Guided students through foundational AI/ML coursework, explaining algorithms, the underlying math and core machine learning concepts.
- Supported students through end-to-end ML projects, with hands-on help on model architecture, data preprocessing, hyperparameter tuning and debugging.
- Helped students turn theory into working supervised and unsupervised models, neural networks and data pipelines.
