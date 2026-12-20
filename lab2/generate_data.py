"""Генерация синтетического экземпляра задачи выбора функций продукта."""

from __future__ import annotations

import json
from pathlib import Path

import numpy as np

SEED = 527194
N_FEATURES = 36
ROOT = Path(__file__).resolve().parent
OUT = ROOT / "data" / "features.json"

NAMES = [
    "Регистрация пользователя",
    "Авторизация по паролю",
    "Восстановление доступа",
    "Профиль пользователя",
    "Роли и права доступа",
    "Каталог учебных курсов",
    "Карточка курса",
    "Поиск по каталогу",
    "Фильтрация курсов",
    "Запись на курс",
    "Личный кабинет студента",
    "Личный кабинет преподавателя",
    "Загрузка учебных материалов",
    "Просмотр материалов",
    "Видеолекции",
    "Тесты и задания",
    "Автопроверка тестов",
    "Ручная проверка заданий",
    "Журнал успеваемости",
    "Комментарии к заданиям",
    "Уведомления по почте",
    "Уведомления в кабинете",
    "Календарь занятий",
    "Расписание преподавателя",
    "Отчёт по группе",
    "Экспорт оценок",
    "Административная панель",
    "Модерация курсов",
    "Платежи за обучение",
    "История платежей",
    "Промокоды",
    "Техническая поддержка",
    "Чат с преподавателем",
    "Мобильная адаптация",
    "Журнал действий",
    "Резервное копирование",
]


def main() -> None:
    rng = np.random.default_rng(SEED)
    features = []

    for i, name in enumerate(NAMES):
        value = int(rng.integers(18, 96))
        cost = int(rng.integers(6, 28))
        duration = int(rng.integers(2, 12))
        deps: list[int] = []
        if i > 0:
            max_deps = 1 if i < 6 else 3
            n_deps = int(rng.integers(1 if i > 8 else 0, max_deps + 1))
            if n_deps:
                chosen = rng.choice(i, size=min(n_deps, i), replace=False)
                deps = sorted(int(x) for x in chosen)
        features.append(
            {
                "id": i,
                "name": name,
                "value": value,
                "cost": cost,
                "duration": duration,
                "deps": deps,
            }
        )

    total_cost = sum(item["cost"] for item in features)
    total_duration = sum(item["duration"] for item in features)
    instance = {
        "seed": SEED,
        "budget": int(round(total_cost * 0.30)),
        "max_duration": int(round(total_duration * 0.30)),
        "features": features,
    }

    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(instance, ensure_ascii=False, indent=2), encoding="utf-8")
    print(f"Записан {OUT}")
    print(f"Функций: {len(features)}")
    print(f"Бюджет: {instance['budget']} из {total_cost}")
    print(f"Срок: {instance['max_duration']} из {total_duration}")


if __name__ == "__main__":
    main()
