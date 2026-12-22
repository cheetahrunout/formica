"""Does a fixed-point surface mark decay as exp(-t/tau)? (findings A10, B4)

Compares the planned u16 with a u32, and round-to-nearest with unbiased
rounding (round up with probability equal to the remainder; in the engine the
draw would come from the counter-based generator keyed by cell and pass).
Stdlib only.
"""
import math, random
random.seed(1)
CELLS = 4000

def decay(step, v0, tau, every, until, rounding):
    n0 = round(v0 / step)
    keep = math.exp(-every / tau)
    cells = [n0] * CELLS
    t = 0.0
    while t < until:
        t += every
        out = []
        for n in cells:
            x = n * keep
            if rounding == "nearest":
                out.append(int(x + 0.5))
            else:
                f = int(x)
                out.append(f + (random.random() < x - f))
        cells = out
        if rounding == "nearest":            # all cells identical, no need to repeat
            cells = [cells[0]] * CELLS
    return sum(cells) / CELLS * step, v0 * math.exp(-t / tau)

LOST = 0.0032                                # TRAIL_LOST
print(f"{'format':26s} {'tau s':>7s} {'pass s':>6s} {'got':>10s} {'exact':>10s} {'ratio':>7s}")
for tau in (98, 2820, 28200):
    until = tau * math.log(0.11 / (LOST / 10))   # down to a tenth of the smallest threshold
    for name, step, rounding in (
        ("u16, step 1.5/65535, near", 1.5 / 65535, "nearest"),
        ("u32, step 1e-6, nearest", 1e-6, "nearest"),
        ("u32, step 1e-6, unbiased", 1e-6, "unbiased"),
    ):
        for every in (1, 60):
            if every == 1 and (rounding == "unbiased" or tau > 3000):
                continue                      # slow and not needed
            got, exact = decay(step, 0.11, tau, every, until, rounding)
            print(f"{name:26s} {tau:7d} {every:6d} {got:10.6f} {exact:10.6f} {got/exact:7.3f}")

print("\nOne tick of the use mark: 1/3.76/(15*180000) =", f"{1/3.76/(15*180000):.2e} per mm2")
for name, step in (("u16, full scale 1", 1 / 65535), ("u16, full scale 0.27", 0.27 / 65535), ("u32, step 1e-6", 1e-6)):
    d = 1 / 3.76 / (15 * 180000)
    print(f"  {name:22s} per tick {d/step:9.4f} steps   summed over a sim-day {d*180000/step:9.0f} steps")
cells = 220_000
print(f"\nMemory: {cells} cells of 1 mm2 x 4 marks x 4 bytes = {cells*16/1e6:.1f} MB")
