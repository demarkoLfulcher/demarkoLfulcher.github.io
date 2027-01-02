---
title: DeMarko Fulcher
description: CS M.S. student at UMBC and graduate research assistant in the ATOMS Lab and Estel Lab, working on formal verification in Lean 4, probabilistic programming, and security.
---

# DeMarko Fulcher

<div class="intro">
<img src="/images/demarko.jpg" alt="DeMarko Fulcher in a yellow Bmore beanie and glasses, looking off to the side." width="140" height="180">
<div>

CS M.S. student (2026–2027)  
[University of Maryland, Baltimore County](https://umbc.edu/)  
[ATOMS Lab](https://atomslab.github.io/)  
[Estel Lab](https://yiwenhu556.github.io/estel-lab.html)  
Baltimore, MD  
he/him

</div>
<div>

Graduate Research Assistant  
E-mail: [demarkf1@umbc.edu](mailto:demarkf1@umbc.edu)  
[Curriculum Vitae](/cv/)  
[GitHub](https://github.com/demarkoLfulcher)  
[LinkedIn](https://www.linkedin.com/in/demarko-fulcher-UMBC)  
{{fact}}

</div>
</div>

I'm a computer science master's student at the University of Maryland, Baltimore County, where I also got my bachelor's in mathematics. I spend my time proving software correct and finding out where real systems break.

## Current Research

- **[ATOMS Lab](https://atomslab.github.io/):** I work on probabilistic programming in Lean, funded by an Amazon Scientist grant. I define statistical thermodynamic ensembles in Lean and formalize the math needed to derive their properties. I also write Markov chain Monte Carlo code for simulating molecules, and then verify it. Part of the job is making training materials, so that scientists and engineers can use these methods too.
- **[Estel Lab](https://yiwenhu556.github.io/estel-lab.html):** I work on the security of networks that join satellites, aircraft and the ground. I look at how well protocols hold up between low-orbit satellites and ground links, and I use formal models to check key exchanges and state machines in new 5G and 6G designs.

I'd like to do more with symbolic execution, binary analysis and static analysis.

## Projects

- **[LeanSMILES](/projects/leansmiles/)** is molecular machine learning written and verified in Lean 4. SMILES is a way of writing a molecule as a line of text; LeanSMILES reads that text and predicts how well the molecule dissolves in water. Its solvers come with proofs that they converge, and it can guarantee an error bound before any training happens. You can [try the demo](https://leansmiles.netlify.app/).
- **[Polymer](/projects/polymer-protocol/):** I used a protocol analyzer called CPSA to find an attack on this post-quantum key agreement protocol.
- **[SEAL-C](/projects/seal-c-review/):** I reviewed the source code of this framework, which is supposed to prove that digital media is authentic, and found ways around its RSA padding checks and its key revocation.
- **[Double S-DES](https://github.com/demarkoLfulcher/cmsc-487-s-des-project):** I recovered a key with a meet-in-the-middle attack in about 0.9 seconds. Brute force took 2.9 minutes.
- **[Counting primes](https://github.com/demarkoLfulcher/cmsc-621-counting-primes-using-concurrency):** I wrote a Go program that counts primes in very large files. It gets through 4 GB in under 3 minutes. On a small file it will run with 100 million workers. With a billion, it hangs.

**[All projects](/projects/)**

## Teaching

- I helped run [CPSA workshops](/teaching/#cpsa) in UMBC's [Protocol Analysis Lab](https://cybersecurity.umbc.edu/protocol-analysis-lab-pal/).
- I built [hands-on labs](https://github.com/j027/Epic-Research-Infra) for a Naval Academy cyber defense course.
- I helped students with machine learning at [AI4ALL](https://ai-4-all.org/).

**[More about my teaching](/teaching/)**

## Competitions

- 1st place, DawgCTF 2025
- 2nd place, UMBC's 2024 cyber defense exercise
- 13th place (98th percentile), Spring 2025 National Cyber League

{{recent-posts}}

## Away from Research

I'm interested in algorithmic music and in free and open-source software, and I'm a member of the Maryland Beyond40 chapter. If you'd like to talk about any of this, [email me](mailto:demarkf1@umbc.edu).
