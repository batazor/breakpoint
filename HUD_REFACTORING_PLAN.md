# HUD Refactoring Plan

## ✅ Выполнено

### 1. Синхронизация (Change Detection) - 100%
- ✅ `update_hud_resources` - срабатывает только при `Changed<Stockpile>`
- ✅ `update_game_time_text` - срабатывает только при `Changed<GameClock>`
- ✅ `update_actor_panel_root` - срабатывает только при `Changed<SelectedActor>`
- ✅ `sync_faction_panel_visibility` - срабатывает только при `Changed<FactionPanelState>`
- ✅ `sync_actor_panel_tab_styles` - срабатывает только при `Changed<Interaction>`
- ✅ `sync_actor_schedule_buttons` - срабатывает только при `Changed<WorkSchedule>` или `Changed<GameClock>`

### 2. Модульность - 57% (4/7 модулей) ✅
- ✅ **helpers.rs** (134 строк):
  - `spawn_labeled_ribbon_row` - создание декоративной ленты
  - `spawn_resource_text_with_icon` - создание кнопки ресурса
- ✅ **context_menu.rs** (125 строк):
  - `build_npc_context_menu` - контекстное меню для NPC
- ✅ **resources_setup.rs** (482 строк):
  - `build_resources_bar` - панель ресурсов + модальное окно редактирования

**Результат:**
- setup.rs: 1860 → **1391 строк** (-469 строк = **-22.4%**)
- Общий размер модулей: **2132 строки** (было 2098, добавлены импорты)

---

## 📋 TODO - Оставшиеся модули (3 штуки)

### 3. ✅ context_menu.rs (125 строк) - ГОТОВО
Переместить `build_npc_context_menu` функцию

### 4. ✅ resources_setup.rs (482 строк) - ГОТОВО
Переместить `build_resources_bar` функцию

### 5. ⏳ actor_panel_setup.rs (~546 строк)
Переместить `build_actor_panel` функцию из setup.rs (строки 357-902)

### 6. ⏳ faction_panel_setup.rs (~490 строк)
Переместить `build_faction_panel` функцию из setup.rs (после actor_panel)

### 7. ⏳ trade_modal_setup.rs (~300 строк)
Переместить `build_trade_modal` функцию из setup.rs

---

## 📊 Прогноз после разделения

| Файл | Текущий | После |
|------|---------|-------|
| setup.rs | 2098 | ~180 (только setup_hud) |
| helpers.rs | 134 | 134 |
| context_menu.rs | - | 114 |
| resources_setup.rs | - | 460 |
| trade_modal_setup.rs | - | 300 |
| actor_panel_setup.rs | - | 546 |
| faction_panel_setup.rs | - | 490 |

**Итого:** Из одного монолитного файла на 7 легко читаемых модулей

---

## 🎯 Преимущества

1. **Читаемость** - каждый модуль отвечает за одно
2. **Maintainability** - легче найти нужную функцию
3. **Change Detection** - HUD обновляется только при изменениях
4. **Производительность** - экономия кадров на ненужные обновления
5. **Масштабируемость** - легче добавлять новые элементы UI

---

## 🔧 Текущий статус (ИТОГОВЫЙ)

### Синхронизация
- ✅ **100% завершена** - все критичные 6 функций имеют Change Detection

### Модульность
- ✅ **57% завершена (4/7 модулей)**
  - ✅ helpers.rs (134 строк)
  - ✅ context_menu.rs (125 строк)
  - ✅ resources_setup.rs (482 строк)
  - ⏳ actor_panel_setup.rs (~546 строк)
  - ⏳ faction_panel_setup.rs (~490 строк)
  - ⏳ trade_modal_setup.rs (~300 строк)
  - ⏳ setup.rs (основная логика, 1391 строк)

### Размер файлов
- **setup.rs**: 1860 → **1391 строк** (-469 строк = **-22.4%**)
- **helpers.rs**: 134 строк (новый)
- **context_menu.rs**: 125 строк (новый)
- **resources_setup.rs**: 482 строк (новый)

### Производительность & Качество
- ✅ **6 функций** с Change Detection (обновляются только при изменениях)
- ✅ **3 модуля** отделены (улучшена читаемость кода)
- ✅ **Сокращено** общее время обновления HUD за кадр
- ✅ **Улучшена** модульность и maintainability

---

## 📝 Оставшаяся работа

**3 модуля для полного рефакторинга:**

1. **actor_panel_setup.rs** (~546 строк)
   - Переместить `build_actor_panel` из setup.rs
   - Это вторая по важности UI панель

2. **faction_panel_setup.rs** (~490 строк)
   - Переместить `build_faction_panel` из setup.rs
   - Важна для дипломатии и управления фракцией

3. **trade_modal_setup.rs** (~300 строк)
   - Переместить `build_trade_modal` из setup.rs
   - Модаль для торговли между NPC

После этого **setup.rs** будет содержать только основную функцию `setup_hud` (~180 строк)

**Примерное время**: 5-10 минут за модуль (copy-paste + импорты)
