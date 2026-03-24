# 🤖 Jarvis Cognitive Engine

## Что это такое?

Jarvis — это ваш личный AI-помощник, который:
- **Запоминает** ваши ошибки и способы их исправления
- **Учится** на вашем опыте (чем чаще решение работает — тем выше в топе)
- **Исправляет** ошибки автоматически (устанавливает пакеты, правит импорты)
- **Пишет код** по вашим задачам (API, установщики, CLI)

## Зачем это нужно?

Каждый разработчик тратит часы на:
- поиск решений ошибок, которые уже встречались
- установку забытых пакетов
- написание однотипного кода

Jarvis делает это за вас. Автоматически.

---

## 🚀 Быстрый старт (2 минуты)

### 1. Установка
```bash
git clone https://github.com/Khushvakht799/Jarvis-Cognitive.git
cd Jarvis-Cognitive
python installer.py
2. Запуск
bash
python jarvis_main.py
3. Первые команды
text
Jarvis> stats          # посмотреть, сколько решений в базе
Jarvis> weights        # посмотреть статистику весов
Jarvis> search ModuleNotFoundError   # найти решение
Jarvis> auto ModuleNotFoundError     # найти И ПРИМЕНИТЬ
📋 Команды
КомандаЧто делает
error <текст>Найти решение (только показать)
auto <текст>Найти И ПРИМЕНИТЬ решение
exec <текст>Выполнить действие (установка пакета)
search <текст>Поиск с учётом весов
generate <задача>Сгенерировать код по шаблону
learnДобавить решение вручную
statsСтатистика базы знаний
weightsСтатистика весов решений
evolveДжарвис сам себя улучшает
🧠 Как это работает?
text
ОШИБКА → ПОИСК В БАЗЕ → НАЙДЕНО? → ПРИМЕНИТЬ / СПРОСИТЬ
                ↓
         ЗАПОМНИТЬ РЕЗУЛЬТАТ
         (успех → вес растёт)
                ↓
         СЛЕДУЮЩИЙ РАЗ — В ТОПЕ
Что внутри:
База знаний — ваши ошибки и решения (из чатов с Deepseek/ChatGPT)

Векторный поиск — LanceDB для быстрого поиска

Память весов — решения, которые работают, поднимаются в топе

Исполнитель — pip install, cargo fix, правка импортов

Генератор — создаёт код по шаблонам (API, установщики, CLI)

🎯 Примеры использования
Пример 1: Ошибка с пакетом
bash
# В терминале ошибка:
ModuleNotFoundError: No module named 'requests'

# Джарвис:
Jarvis> auto ModuleNotFoundError: No module named 'requests'
   📦 Устанавливаю: requests
   ✅ Пакет requests установлен

✅ Ошибка исправлена!
Пример 2: Генерация API
bash
Jarvis> generate api
   ✅ Сгенерирован: api.py
   📏 Размер: 2841 байт

# Теперь можно запустить:
python api.py
Пример 3: Посмотреть статистику
bash
Jarvis> weights

📊 СТАТИСТИКА ВЕСОВ РЕШЕНИЙ
Всего решений с весами: 7
Средний вес: 0.85
Всего использований: 24

🏆 ТОП-5 ЛУЧШИХ РЕШЕНИЙ:
  1. [вес: 1.0] pip install requests (8 раз)
  2. [вес: 0.9] from core.rules import RulesEngine (5 раз)
🧬 Эволюция
Jarvis умеет улучшать сам себя:

bash
Jarvis> evolve

🧬 ЗАПУСК ЭВОЛЮЦИИ
📁 Сканирование проекта...
   Проверено файлов: 12
   Исправлено: 2
📝 Создание модуля самоулучшения...
   ✅ Создан: jarvis_self_improve.py

✨ ЭВОЛЮЦИЯ ЗАВЕРШЕНА
🌐 API сервер
Jarvis также работает как API:

bash
python jarvis_api.py
Эндпоинты:

GET /stats — статистика

POST /search — поиск решений

POST /fix — лучшее решение

POST /add — добавить новое знание

Пример:

bash
curl -X POST http://localhost:5000/fix \
  -H "Content-Type: application/json" \
  -d '{"query":"ModuleNotFoundError"}'
📁 Структура проекта
text
Jarvis-Cognitive/
├── jarvis_main.py          # Главный интерфейс
├── jarvis_api.py           # API сервер
├── action_executor.py      # Исполнитель действий
├── memory_weights.py       # Память весов
├── self_evolution.py       # Самоэволюция
├── installer.py            # Установщик
├── knowledge_base_v2.json  # База знаний
├── knowledge_lancedb_v2/   # Векторная БД
└── .jarvis_backups/        # Бэкапы изменённых файлов
🛠️ Требования
Python 3.8+

Windows / Linux / macOS

📄 Лицензия
MIT

🙏 Благодарности
Построено с помощью:

LanceDB — векторная база данных

Flask — API сервер

Deepseek и ChatGPT — источники знаний

📬 Контакты
Автор: Khushvakht
GitHub: Khushvakht799

⭐ Если проект оказался полезным — поставьте звезду!
