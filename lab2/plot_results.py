from pathlib import Path

import matplotlib.pyplot as plt
import pandas as pd

ROOT = Path(__file__).resolve().parent
RESULTS = ROOT / "results"
PLOTS = ROOT / "plots"
PLOTS.mkdir(exist_ok=True)

LABELS = {
    "ga_repair_one_point": "Ремонт + одноточечный",
    "ga_repair_uniform": "Ремонт + равномерный",
    "ga_penalty_low": "Штраф 2.0",
    "ga_penalty_high": "Штраф 12.0",
    "ga_repair_swap_mutation": "Ремонт + обмен",
    "random_feasible": "Случайный допустимый поиск",
}


def label_of(name: str) -> str:
    return LABELS.get(name, name)


def main() -> None:
    runs = pd.read_csv(RESULTS / "runs.csv")
    trace = pd.read_csv(RESULTS / "convergence.csv")

    summary = (
        runs.groupby("experiment")["best_value"]
        .agg(best="max", mean="mean", median="median", std="std", worst="min")
        .reset_index()
    )
    summary.to_csv(RESULTS / "summary.csv", index=False)

    print("\nИтоговая статистика:")
    print(summary.to_string(index=False, float_format=lambda x: f"{x:.8g}"))

    plt.figure(figsize=(11, 6))
    for experiment, group in trace.groupby("experiment"):
        pivot = group.pivot(index="evaluations", columns="run", values="best_value")
        stats = pivot.agg(["mean", "min", "max"], axis=1)
        plt.plot(stats.index, stats["mean"], label=f"{label_of(experiment)}: среднее")
        plt.fill_between(stats.index, stats["min"], stats["max"], alpha=0.12)

    plt.xlabel("Количество оценок решений")
    plt.ylabel("Лучшая найденная ценность набора")
    plt.title("Сходимость методов выбора функций продукта")
    plt.grid(True, alpha=0.3)
    plt.legend(fontsize=8)
    plt.tight_layout()
    plt.savefig(PLOTS / "convergence.png", dpi=180)
    plt.close()

    order = list(runs["experiment"].drop_duplicates())
    plt.figure(figsize=(12, 6))
    data = [runs.loc[runs["experiment"] == name, "best_value"].values for name in order]
    plt.boxplot(data, tick_labels=[label_of(name) for name in order], showmeans=True)
    plt.ylabel("Лучшая ценность за запуск")
    plt.title("Распределение результатов 20 независимых запусков")
    plt.xticks(rotation=15, ha="right")
    plt.grid(True, axis="y", alpha=0.3)
    plt.tight_layout()
    plt.savefig(PLOTS / "final_results.png", dpi=180)
    plt.close()

    print("\nГрафики сохранены в каталоге plots/.")


if __name__ == "__main__":
    main()
