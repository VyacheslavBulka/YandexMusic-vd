# Ветки YandexMusic VD

Основано на [SpolzerMod/yamusic-rs](https://github.com/SpolzerMod/yamusic-rs).  
Эту ветку Windows / YandexMusic VD ведёт **vyachdev**.

## `debug`
Рабочая ветка. Сюда идут все повседневные правки и новые функции.

```bash
git checkout debug
git pull
# …правки…
git commit -am "…"
git push origin debug
```

## `release`
Стабильная ветка для пользователей и автообновлений.  
**В `release` ничего не пушим, пока владелец явно не скажет выпустить.**

Когда сказано «выпусти в release»:

```bash
git checkout release
git merge debug
# версия в Cargo.toml уже поднята
git tag vX.Y.Z
git push origin release
git push origin vX.Y.Z
```

GitHub Actions соберёт Windows `yamusic-rs.exe` и приложит к релизу.

## Правила
- Платформа этой версии — **только Windows**.
- Не коммитить `YaMusic.exe`, `target/`, токены и `config.json`.
- Картинки/GIF для README добавляем отдельно, когда будут готовы.
