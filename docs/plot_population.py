# Draws docs/images/population.png from the characterize CSV.
# Usage: python3 docs/plot_population.py docs/data/characterization.csv docs/images/population.png
# Needs matplotlib.
import csv, collections, sys
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
src, out = sys.argv[1], sys.argv[2]
d = collections.defaultdict(list)
for r in csv.DictReader(open(src)):
    d[(int(r["wait_time"]), int(r["death_time"]))].append(int(r["population"]))
series = [((0, 1), "#257de0"), ((5, 1), "#f47230"), ((5, 2), "#00b894"), ((5, 6), "#f2a600")]
fig, ax = plt.subplots(figsize=(9, 4.6), dpi=150)
fig.patch.set_facecolor("white")
for (w, dt), color in series:
    p = d[(w, dt)]
    ax.plot(range(len(p)), p, color=color, lw=1.6, label=f"wait {w}, death {dt}")
    ax.annotate(f"wait {w}, death {dt}", (len(p) - 1, p[-1]), xytext=(6, 0),
                textcoords="offset points", va="center", fontsize=9, color="#333333")
ax.set_xlim(0, 256)
ax.set_ylim(0)
ax.set_xlabel("generation", color="#555555")
ax.set_ylabel("cells on", color="#555555")
ax.set_title("Cells on per generation, advanced Ulam-Warburton from a plus seed", loc="left", fontsize=11, color="#222222")
ax.yaxis.set_major_formatter(matplotlib.ticker.FuncFormatter(lambda v, _: f"{int(v):,}"))
ax.grid(axis="y", color="#e6e6e6", lw=0.8)
for s in ("top", "right"):
    ax.spines[s].set_visible(False)
for s in ("left", "bottom"):
    ax.spines[s].set_color("#bbbbbb")
ax.tick_params(colors="#555555", labelsize=9)
ax.legend(frameon=False, fontsize=9, loc="upper left")
fig.subplots_adjust(right=0.8)
fig.savefig(out, bbox_inches="tight")
