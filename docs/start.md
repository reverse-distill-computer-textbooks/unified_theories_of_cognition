# Start here

What would it take for the same cognitive architecture to explain a quick key press, the learning of a skill, and the solution of a puzzle? Newell’s proposal is to constrain one account with data from very different tasks, rather than fit each task independently.

![An impasse sends control through a slower diagnosis; a learned cue can provide a shortcut on a repeat.](../assets/impasse.svg)

## Impasse cache lab

A small model chooses between tied operators by consulting a diagnostic step. Identical context cues on a later trial let a learned preference skip that step. The toy model checks learned and unlearned decisions against the same truth table, counts diagnostic probes, and tests held-out cues. This is an analogy for savings and transfer, not a reconstruction of Soar or a human timing model.

[Python implementation](../labs/impasse_cache.py) · [Rust implementation](../labs/impasse_cache.rs) · [Run instructions](../labs/README.md)

## Reading path

Chapters 1–3 develop the claim and its architectural constraints. Chapters 4–6 put those constraints to work with Soar, immediate responses and learning. Chapters 7–8 turn to deliberative behavior and open research problems.

[1990 edition record](https://catalogue.bnf.fr/ark%3A/12148/cb35529460g) · [Printed contents](https://www.scribd.com/document/453788684/Unified-Theories-of-Cognition-Allen-Newell-1990-pdf)
