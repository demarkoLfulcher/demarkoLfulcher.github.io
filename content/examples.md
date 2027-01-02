---
title: Examples
description: How to write math, figures, videos and GIFs on this site.
draft: true
---

# Examples

This page is a draft, so only `cargo site serve` shows it. Copy from `content/examples.md`.

## Symbols and equations

Write LaTeX between dollar signs: the Boltzmann weight is $p(x) \propto e^{-\beta E(x)}$, and $\forall x \in \mathbb{R},\ x^2 \ge 0$. Double dollar signs put an equation on its own line:

$$
Z = \sum_{\sigma \in \{-1,+1\}^N} \exp\left( \beta J \sum_{\langle i,j \rangle} \sigma_i \sigma_j \right)
$$

$$
\begin{align}
A(x \to y) &= \min\left(1, \frac{\pi(y)\, q(y, x)}{\pi(x)\, q(x, y)}\right) \\
\pi(x)\, P(x, y) &= \pi(y)\, P(y, x)
\end{align}
$$

$$
f(x) = \begin{cases} 1 & \text{if } x > 0 \\ 0 & \text{otherwise} \end{cases}
\qquad
M = \begin{pmatrix} a & b \\ c & d \end{pmatrix}
$$

## Graphs and figures

A code block marked `tikz` is drawn by LaTeX. The words after `tikz` are the caption.

```tikz Spontaneous magnetization of the two-dimensional Ising model (Onsager's solution).
\begin{tikzpicture}
\begin{axis}[
  width=11cm, height=7cm, xlabel={$k_B T / J$}, ylabel={$|m|$},
  xmin=1, xmax=3.2, ymin=0, ymax=1.1, grid=major, samples=200,
]
\addplot[thick, blue, domain=1:2.2691] {(1 - (sinh(2/x))^(-4))^(1/8)};
\addplot[thick, blue, domain=2.2692:3.2] {0};
\end{axis}
\end{tikzpicture}
```

```tikz A commutative diagram.
\begin{tikzcd}
A \arrow[r, "f"] \arrow[d, "g"'] & B \arrow[d, "h"] \\
C \arrow[r, "k"'] & D
\end{tikzcd}
```

```tikz Needham–Schroeder public-key protocol.
\begin{tikzpicture}[>=Stealth, thick]
  \node (A) at (0,0) {Alice}; \node (B) at (7,0) {Bob};
  \draw (A) -- (0,-4); \draw (B) -- (7,-4);
  \draw[->] (0,-1) -- node[above] {$\{N_A, A\}_{K_B}$} (7,-1);
  \draw[<-] (0,-2.25) -- node[above] {$\{N_A, N_B\}_{K_A}$} (7,-2.25);
  \draw[->] (0,-3.5) -- node[above] {$\{N_B\}_{K_B}$} (7,-3.5);
\end{tikzpicture}
```

## Videos

A video, with controls:

![Teal and white squares merging into larger and larger patches.](/media/ising-video.mp4 "Metropolis sampling of a 64 × 64 Ising model, as a video.")

The same file with `#loop` after its name plays by itself and repeats:

![Teal and white squares merging into larger and larger patches.](/media/ising-video.mp4#loop "The same video, looping.")

## GIFs and pictures

![Teal and white squares merging into larger and larger patches.](/media/ising.gif "The same simulation as a GIF.")

## Everything else

| Markdown | Result |
|---|---|
| `**bold**` | **bold** |
| `*italic*` | *italic* |
| `[a link](/cv/)` | [a link](/cv/) |
| `` `code` `` | `code` |

```lean
theorem add_comm' (a b : Nat) : a + b = b + a := Nat.add_comm a b
```
