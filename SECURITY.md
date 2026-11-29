# Безопасность

Если нашли проблему с безопасностью (утечка токена, подмена обновления и т.п.):

1. **Не открывайте публичный issue.**
2. Напишите через [Security advisories](https://github.com/VyacheslavBulka/YandexMusic-vd/security/advisories/new).

Токен хранится через Windows DPAPI и отправляется только на `yandex.ru` / `yandex.net` по HTTPS.  
Обновления скачиваются с GitHub Releases этого репозитория и сверяются по digest.
