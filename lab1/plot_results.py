from pathlib import Path

import matplotlib.pyplot as plt
import pandas as pd

ROOT = Path(__file__).resolve().parent
RESULTS = ROOT / "results"
PLOTS = ROOT / "plots"
PLOTS.mkdir(exist_ok=True)

LABELS = {
    "ga_mutation_1_over_9": "ГА, мутация 1/9",
    "ga_mutation_0_2": "ГА, мутация 0.2",
    "random_search": "Случайный поиск",
}


def label_of(name: str) -> str:
    return LABELS.get(name, name)


def main() -> None:
    runs = pd.read_csv(RESULTS / "runs.csv")
    trace = pd.read_csv(RESULTS / "convergence.csv")

    summary = (
        runs.groupby("experiment")["best_fitness"]
        .agg(best="min", mean="mean", median="median", std="std", worst="max")
        .reset_index()
    )
    summary.to_csv(RESULTS / "summary.csv", index=False)

    print("\nИтоговая статистика:")
    print(summary.to_string(index=False, float_format=lambda x: f"{x:.8g}"))

    plt.figure(figsize=(10, 6))
    for experiment, group in trace.groupby("experiment"):
        pivot = group.pivot(index="evaluations", columns="run", values="best_fitness")
        stats = pivot.agg(["mean", "min", "max"], axis=1)
        plt.plot(stats.index, stats["mean"], label=f"{label_of(experiment)}: среднее")
        plt.fill_between(stats.index, stats["min"], stats["max"], alpha=0.15)

    plt.xlabel("Количество вычислений целевой функции")
    plt.ylabel("Лучшее найденное значение f(x)")
    plt.title("Сходимость на функции Экли (d = 9)")
    plt.yscale("log")
    plt.grid(True, alpha=0.3)
    plt.legend()
    plt.tight_layout()
    plt.savefig(PLOTS / "convergence.png", dpi=180)
    plt.close()

    order = list(runs["experiment"].drop_duplicates())
    fig, axes = plt.subplots(1, 2, figsize=(12, 5.5))

    data_all = [runs.loc[runs["experiment"] == name, "best_fitness"].values for name in order]
    axes[0].boxplot(data_all, tick_labels=[label_of(name) for name in order], showmeans=True)
    axes[0].set_ylabel("Лучшее найденное значение f(x)")
    axes[0].set_title("Все методы")
    axes[0].tick_params(axis="x", rotation=10)
    axes[0].grid(True, axis="y", alpha=0.3)

    ga_order = [name for name in order if name.startswith("ga_")]
    data_ga = [runs.loc[runs["experiment"] == name, "best_fitness"].values for name in ga_order]
    axes[1].boxplot(data_ga, tick_labels=[label_of(name) for name in ga_order], showmeans=True)
    axes[1].set_ylabel("Лучшее найденное значение f(x)")
    axes[1].set_title("Только конфигурации ГА")
    axes[1].tick_params(axis="x", rotation=10)
    axes[1].grid(True, axis="y", alpha=0.3)

    fig.suptitle("Распределение результатов 20 независимых запусков")
    fig.tight_layout()
    fig.savefig(PLOTS / "final_results.png", dpi=180)
    plt.close(fig)

    print("\nГрафики сохранены в каталоге plots/.")


if __name__ == "__main__":
    main()
