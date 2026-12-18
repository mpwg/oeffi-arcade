# SPDX-License-Identifier: AGPL-3.0-or-later
"""Präsentationsintervalle der drei Vollbildabschnitte aus dem Metal-HUD."""
import argparse
import math
from pathlib import Path
from statistics import median


def intervals(lines):
    last = 0
    for line in lines:
        _, tag, data = line.partition("metal-HUD: ")
        if not tag:
            continue
        frame, _, _, *values = data.strip().split(",")
        if len(values) % 2 or int(frame) <= last:
            raise ValueError(f"Unvollständige oder ungeordnete HUD-Daten bei Bild {frame}")
        last = int(frame)
        for present, gpu in zip(values[::2], values[1::2], strict=True):
            yield float(present), float(gpu)


def report(lines):
    # Die auf Hundertstel gerundeten Intervalle erlauben nur eine näherungsweise
    # Zuordnung der Abschnittsgrenzen. Die App rendert am Ende zwei Sekunden weiter.
    windows = [[], [], []]
    elapsed = 0
    for present, gpu in intervals(lines):
        elapsed += present
        index, time = divmod(elapsed, 150_000)
        if index < len(windows) and time >= 30_000:
            windows[int(index)].append((present, gpu))
    if elapsed < 450_000:
        raise ValueError(f"Messfahrt unvollständig ({elapsed / 1000:.2f} s)")
    passed = True
    for index, window in enumerate(windows, 1):
        times, gpu = zip(*window)
        n = len(times)
        fast = sum(0 < t < 16.67 for t in times)
        p99 = sorted(times)[math.ceil(.99 * n) - 1]
        fps = 1000 * n / sum(times)
        passed &= fast * 100 >= 99 * n and fps > 60
        print(f"{index} · {fps:.2f} fps · {fast}/{n} ({fast/n:.3%}) unter 16,67 ms"
              f" · p99 {p99:.2f} ms · Maximum {max(times):.2f} ms"
              f" · GPU-Median {median(gpu):.2f} ms")
    return passed


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("log", type=Path)
    with parser.parse_args().log.open() as stream:
        raise SystemExit(0 if report(stream) else 1)
