"""Toy context-keyed preference cache, not a Soar implementation."""
import sys


def choose(cache, context, *, learn=True):
    if learn and context in cache:
        return cache[context], 0
    # Both operators initially tie; inspect a diagnostic sign to resolve.
    winner = int(context[0] != context[1])
    if learn:
        cache[context] = winner
    return winner, 1


def test():
    checked = 0
    # Enumerate all preloaded subsets and all next observations.
    for mask in range(16):
        for i in range(4):
            cache = {}
            for k in range(4):
                if mask & (1 << k):
                    choose(cache, divmod(k, 2))
            context = divmod(i, 2)
            # Independent tabular oracle. A held-out context must deliberate.
            expected = ((0, 1, 1, 0)[i], int(not (mask & (1 << i))))
            assert choose(cache, context) == expected
            assert choose(cache, context) == (expected[0], 0)
            assert choose(cache, context, learn=False) == (expected[0], 1)
            checked += 1
    print(f"{checked} context/cache comparisons passed")


if __name__ == "__main__":
    if sys.argv[1:] == ["--test"]:
        test()
    else:
        cache = {}
        for context in [(0, 1), (0, 1), (1, 1)]:
            action, probes = choose(cache, context)
            _, baseline = choose(cache, context, learn=False)
            print(f"context={context[0]}{context[1]} action={action} probes={probes} baseline={baseline}")
