# Operator impasse lab

Two candidate operators initially tie. A fallback probe resolves the tie from two diagnostic bits; a remembered context-specific preference avoids a repeat probe. The baseline always probes. The demo presents a new context, a repeated context, and a held-out context.

```sh
python3 labs/impasse_cache.py --test
rustc --edition=2021 -D warnings labs/impasse_cache.rs -o /tmp/impasse-cache
/tmp/impasse-cache --test
```

Run without `--test` for the trace. Tests compare all 64 cache-subset/context pairs against an independent four-row truth table and check revisit and baseline costs. The cache is literal memoization: it cannot generalize to unseen contexts, and assumes preferences never change. The counted probes are not measured reaction times. This is not a reconstruction of Soar or of its explanation-based chunking.
