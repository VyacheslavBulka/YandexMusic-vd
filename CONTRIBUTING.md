# Как устроены ветки

## `debug`
Рабочая ветка. Сюда идут все повседневные правки, фичи и эксперименты.

```bash
git checkout debug
git pull
# …правки…
git add -A
git commit -m "…"
git push origin debug
```

## `release`
Стабильная ветка для пользователей и автообновлений.
**В `release` ничего не пушим, пока владелец явно не попросит выпустить.**

Когда сказано «выпусти в release»:

```bash
git checkout release
git merge --ff-only debug   # или обычный merge, если нужно
# версия в Cargo.toml уже должна быть поднята
git tag vX.Y.Z
git push origin release
git push origin vX.Y.Z
```

Релизные файлы собирает GitHub Actions по тегу (см. `.github/workflows/`).

## Правила
- Одна логическая правка — один commit / PR.
- Перед крупным изменением лучше обсудить в issue.
- Не коммитить `YaMusic.exe`, `target/`, токены и `config.json`.
