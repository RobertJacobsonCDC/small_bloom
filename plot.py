import json
import matplotlib.pyplot as plt

# Load benchmark data
with open("results.json") as f:
    data = json.load(f)

# Prepare data for plotting
n_values = sorted(map(int, data.keys()))
methods = list(next(iter(data.values())).keys())

for method in methods:
    times = [data[str(n)][method] for n in n_values]
    plt.plot(n_values, times, marker='o', label=method.replace("_", " "))

# Configure chart
plt.title("Small Bloom Filter Benchmark")
plt.xlabel("Number of items (n)")
plt.ylabel("Time (ns)")
plt.legend()
plt.grid(True, linestyle="--", alpha=0.6)
plt.tight_layout()

# Save or display
plt.savefig("bloom_bench.svg", dpi=150)
plt.show()
