# ActionButton

Прямокутна кнопка, яка запускає асинхронну дію та показує її результат.

## Анатомія

* **Контейнер:** володіє контуром стану та тлом результату.
* **Підпис:** необов’язкова піктограма, після якої йде текст.
* **Індикатор очікування:** спінер у центрі, що плавно змінюється сегментом, який біжить усередині рамки.
* **Вміст статусу:** піктограма результату або `pending_content`, що малюються на місці підпису.
* **Примарний підпис:** невидимі копії підпису та `pending_content`, які зберігають ширину ширшого з них під час показу вмісту статусу.

## Геометрія

| Властивість | Значення |
| :--- | :--- |
| Висота | `row_standard` (`10 DU`). |
| Ширина | Вміст плюс `margin_screen` (`4 DU`) з кожного боку. |
| Радіус кутів | `0 DU`. |
| Піктограма | `icon_small` (`4 DU`), проміжок `gutter` (`2 DU`) до тексту. |
| Текст | Розмір `body`, насиченість 500, центрований у кожному рядку. |

## Стани

| Стан | Тло | Вміст | Контур |
| :--- | :--- | :--- | :--- |
| `Idle` | `surface` | `text_primary` | `border` |
| `Pressed` | `pressed` | `text_primary` | `border_strong` |
| `Pending` | `surface` | Нічого, поки обертається спінер, потім підпис або `pending_content` | `border` з індикатором очікування всередині (див. нижче) |
| `Success` | `success` із 15% | `success` | Пульсівний `success` |
| `Error` | `error` із 15% | `error` | Пульсівний `error` |
| `Disabled` | `disabled_surface` | `text_disabled` | `disabled_border` |

## Варіанти

`variant` задає кольори стану спокою, наведення, натискання й очікування.
Фокус, вибір і вимкнений вигляд однакові для всіх варіантів.
Результати теж, крім `Primary` і `DangerSolid`: там тло — суцільна заливка `success_fill` або `error_fill` із вмістом `on_result`, тож результат яскравіший за приглушену заливку у спокої.

| Варіант | Призначення | Тло | Вміст | Контур |
| :--- | :--- | :--- | :--- | :--- |
| `Standard` | Більшість дій. | `surface`; наведення `hover`; натискання `pressed` | `text_primary` | `border`; наведення й натискання `border_strong` |
| `Primary` | Головна дія групи, наприклад OK, Зберегти чи Далі. | `solid_primary`; наведення — змішування 12%, натискання — 24% з `text_primary` | `on_solid` | `solid_primary` |
| `Ghost` | Другорядні дії на панелях інструментів і в щільних панелях. | Прозоре; наведення `hover`; натискання `pressed` | `text_primary` | Немає |
| `Danger` | Руйнівні дії. | `error` із 15%; наведення 22%; натискання 30% | `error` | `border`; наведення й натискання `border_strong` |
| `DangerSolid` | Незворотні дії, що потребують найсильнішого попередження. | `solid_danger`; наведення — змішування 12%, натискання — 24% з `text_primary` | `on_solid` | `solid_danger` |
| `Success` | Підтвердження доброго результату, наприклад Прийняти. | `success` із 15%; наведення 22%; натискання 30% | `success` | `border`; наведення й натискання `border_strong` |
| `Warning` | Продовження попри ризик. | `warning` із 15%; наведення 22%; натискання 30% | `warning` | `border`; наведення й натискання `border_strong` |

Рухомий сегмент однаковий у всіх варіантах: `pending` по краю. На `Primary` і `DangerSolid` край під ним під час очікування стає кільцем `surface`, бо `pending` може збігатися із заливкою, а спінер має колір вмісту.
Група показує щонайбільше одну кнопку `Primary`.

## Поведінка

* Усередині [ButtonGroup](button-group.md) кнопка також враховує `enabled` групи і, з `exclusive`, вимкнена, поки виконується інша кнопка групи.
1. Клік запускає дію та переводить у `Pending`; під час очікування кліки ігноруються.
2. Після завершення кнопка переходить у стан результату на `800 ms`.
   Протягом перших `500 ms` показується лише піктограма результату.
   Протягом решти `300 ms` підпис повертається в кольорі результату.
3. Після цього результат згасає протягом `500 ms`.

Із `keep_flash_icon_on_success` успішне завершення зберігає піктограму галочки протягом усіх `800 ms`.

### Індикатор очікування

ActionButton дотримується [передачі очікування](../foundations/states.md#pending-hand-off):

1. Під час переходу в `Pending` індикатор — це спінер розміру `icon_small` і товщини спінера в центрі, на місці підпису.
2. Через `pending_handoff_delay` (`500 ms`) спінер згасає протягом `pending_handoff` (`600 ms`), а сегмент 25% тієї самої товщини, що пробігає всередині `border` одне коло за `pending_lap`, і підпис або `pending_content` проявляються.
3. Запит, швидший за `pending_handoff_delay`, показує лише спінер, а потім результат.

Індикатор має колір `pending`, а на `Primary` і `DangerSolid` — колір вмісту, бо він завжди лишається на заливці.
Із `show_pending_border = false` спінер лишається в центрі до результату.
Кнопки `Danger` і `DangerSolid` ігнорують кліки під час своєї фази результату.

## Режим посилання

Встановлення `href` перетворює кнопку на навігаційне посилання з таким самим виглядом.
Використовуйте його, коли натискання відкриває сторінку або зовнішній ресурс, а не запускає дію.

* Застосовуються лише `Idle`, `Pressed` та `Disabled`.
  `state`, `on_click`, `show_pending_border` та `keep_flash_icon_on_success` ігноруються.
* `new_tab` відкриває ціль у новій вкладці чи вікні, якщо платформа підтримує цю концепцію.
* Вимкнене посилання зберігає свій вигляд, але не здійснює навігацію.

### Примітки щодо платформ

| Платформа | Реалізація |
| :--- | :--- |
| Web | Справжній елемент `<a href>`, тому пошукові роботи переходять за ним, а клік коліщатком, кліки з модифікаторами та контекстне меню посилання працюють. `new_tab` додає `target="_blank"` і `rel="noopener noreferrer"`. Вимкнене посилання скидає `href` і встановлює `aria-disabled`. |
| Native toolkits | Звичайна кнопка, натискання якої відкриває ціль через системний обробник URL платформи, наприклад `open_url` в egui. |

## API

| Властивість | Тип | Типове значення |
| :--- | :--- | :--- |
| `text` | string | `action-button.text` |
| `icon` | icon | немає |
| `state` | `ControlState?` | немає |
| `enabled` | bool | `true` |
| `show_pending_border` | bool | `true` |
| `keep_flash_icon_on_success` | bool | `false` |
| `variant` | `ButtonVariant` | `Standard` |
| `on_click` | async `() -> ActionResult` | немає |
| `href` | string | немає |
| `new_tab` | bool | `false` |
| `height` | reactive DU | не встановлено |
| `padding_x` | reactive DU | не встановлено |
| `gap` | reactive DU | не встановлено |
| `icon_size` | reactive DU | не встановлено |
| `font_size` | reactive TU | не встановлено |
| `line_height` | reactive TU | не встановлено |
| `spinner_stroke` | reactive DU | не встановлено |
| `class` | reactive string | немає |
| `style` | reactive string | немає |
| `leading` | slot | немає |
| `trailing` | slot | немає |
| `content` | slot | немає |
| `pending_content` | slot | підпис |
| `loading_label` | reactive string | `action-button.loading` |
| `success_label` | reactive string | `action-button.success` |
| `error_label` | reactive string | `action-button.error` |
| `success_icon` | icon | `action-button.success` |
| `error_icon` | icon | `action-button.error` |

## Кастомізація

`class` та `style` застосовуються до кореневого елемента.
Метричні пропси приймають реактивні значення DU або TU; невстановлені пропси зберігають CSS-змінну або її точний запасний варіант із дизайн-системи.
`style` викликача додається після оголошень метрик і має пріоритет.
ActionButton та IconButton спільно використовують змінні `--op-button-*` для метрик і кольорів з однаковим значенням.

| Метричний проп | Одиниця | Змінна | Типове значення |
| :--- | :--- | :--- | :--- |
| `height` | DU | `--op-button-height` | `var(--op-dim-row-standard)` |
| `padding_x` | DU | `--op-button-padding-x` | `var(--op-dim-margin-screen)` |
| `gap` | DU | `--op-button-gap` | `var(--op-dim-gutter)` |
| `icon_size` | DU | `--op-button-icon-size` | `var(--op-dim-icon-small)` |
| `font_size` | TU | `--op-button-font-size` | `var(--op-type-body-size)` |
| `line_height` | TU | `--op-button-line-height` | `var(--op-type-body-line)` |
| `spinner_stroke` | DU | `--op-button-spinner-stroke` | `var(--op-dim-spinner-stroke)` |
| Змінна кольору | Типове значення |
| :--- | :--- |
| `--op-button-accent` | `var(--op-accent)` |
| `--op-button-border` | `var(--op-border)` |
| `--op-button-emphasis-border` | `var(--op-border-strong)` |
| `--op-button-disabled-border` | `var(--op-disabled-border)` |
| `--op-button-disabled-background` | `var(--op-disabled-surface)` |
| `--op-button-error` | `var(--op-error)` |
| `--op-button-hover` | `var(--op-hover)` |
| `--op-button-icon` | `var(--op-icon)` |
| `--op-button-disabled-icon` | `var(--op-icon-disabled)` |
| `--op-button-pending` | `var(--op-pending)` |
| `--op-button-pressed` | `var(--op-pressed)` |
| `--op-button-ripple` | `var(--op-ripple)` |
| `--op-button-selection` | `var(--op-selection)` |
| `--op-button-success` | `var(--op-success)` |
| `--op-button-background` | `var(--op-surface)` |
| `--op-button-disabled-text` | `var(--op-text-disabled)` |
| `--op-button-text` | `var(--op-text-primary)` |
| `--op-button-primary` | `var(--op-solid-primary)` |
| `--op-button-danger-solid` | `var(--op-solid-danger)` |
| `--op-button-on-solid` | `var(--op-on-solid)` |
| `--op-button-success-fill` | `var(--op-success-fill)` |
| `--op-button-error-fill` | `var(--op-error-fill)` |
| `--op-button-on-result` | `var(--op-on-result)` |
| `--op-button-warning` | `var(--op-warning)` |
| Слот | Розташування |
| :--- | :--- |
| `leading` | Перед типовим вмістом. |
| `trailing` | Після типового вмісту. |
| `content` | Замінює типовий текст або піктограму; зворотний зв’язок очікування та результату зберігає пріоритет. |
| `pending_content` | Замінює підпис під час очікування, щойно спінер передав роль сегменту рамки. |

### Рядки

| Проп | Ключ | Типове значення |
| :--- | :--- | :--- |
| `loading_label` | `action-button.loading` | `Loading` |
| `success_label` | `action-button.success` | `Success` |
| `error_label` | `action-button.error` | `Error` |
| `text` | `action-button.text` | порожній рядок |

### Піктограми

| Проп | Ключ | Типове значення |
| :--- | :--- | :--- |
| `success_icon` | `action-button.success` | `check` |
| `error_icon` | `action-button.error` | `close` |

Піктограми, передані як дані елемента або через наявний проп `icon`, залишаються у власності викликача.

## Живі приклади

Демонстраційна сторінка показує такі приклади:

* **Налаштування**: Параметри розмірів і слоти налаштовують цей екземпляр; переклад напису відповідає вибраній мові.
* **Інтерактивний приклад**: Асинхронна дія з рухомою рамкою під час очікування, спалахом піктограми результату на 500 мс і завершальною анімацією на 300 мс. Під час очікування натискання заблоковано.
* **Вміст під час очікування**: Спінер обертається на місці підпису, а потім плавно змінюється сегментом усередині рамки. Відтоді pending_content замінює підпис: тут текстом і піктограмою.
* **Варіанти**: Кожен варіант змінює кольори спокою, наведення, натискання й очікування; фокус, вибір і вимкнений стан однакові. Primary і Danger solid показують результат суцільною заливкою, решта — відтінком. Перша кнопка в рядку виконує дію.
* **Статичні стани**.
* **Довгий текст**.
* **Режим посилання**: З href кнопка стає справжнім посиланням: пошукові роботи переходять за ним, працюють середня кнопка миші, Ctrl+клацання та контекстне меню. Доступні лише стани Idle, Pressed і Disabled.
