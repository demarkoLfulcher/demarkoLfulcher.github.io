---
title: Source Code Review of SEAL-C
description: A security review of the SEAL-C media authentication framework that found RSA padding bypasses, revoked-key bypasses, private key exposure and memory leaks.
---

# Source Code Review of SEAL-C

*Feb 2026 – June 2026 · C, Rust, manual code review*

SEAL is a framework for authenticating digital media. I reviewed the source of its C implementation, SEAL-C, for memory safety, reliability, and the correctness of its cryptographic signing and validation.

## Findings

- RSA padding bypasses
- Revoked-key bypasses
- Global private key exposure
- Memory leaks

## Outcome

I wrote targeted patches for the issues and proposed a memory-safe **Rust re-implementation** of SEAL to eliminate memory corruption vulnerabilities and make media authentication more trustworthy.

[← All projects](/projects/)
