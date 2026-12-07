//! Ukrainian explanatory notes for live examples.

pub fn ukrainian(key: &str) -> Option<&'static str> {
    Some(match key {
        "Only one section is open at a time." => "Одночасно відкрито лише один розділ.",
        "Each variant changes the idle, hover, pressed and pending colors; focus, selection and disabled look the same. Primary and Danger solid show a result as a solid fill, the others as a tint. The first button in a row runs an action." => {
            "Кожен варіант змінює кольори спокою, наведення, натискання й очікування; фокус, вибір і вимкнений стан однакові. Primary і Danger solid показують результат суцільною заливкою, решта — відтінком. Перша кнопка в рядку виконує дію."
        }
        "The spinner turns in place of the label, then fades into a segment inside the border. pending_content replaces the label from then on: here with a text and with an icon." => {
            "Спінер обертається на місці підпису, а потім плавно змінюється сегментом усередині рамки. Відтоді pending_content замінює підпис: тут текстом і піктограмою."
        }
        "The variant colors both the main action and the toggle." => {
            "Варіант фарбує і головну дію, і перемикач."
        }
        "Shared metrics, header content and application expansion strings." => {
            "Спільні розміри, вміст заголовка та власні написи для розгортання."
        }
        "Metric props and slots customize this instance; its translated string follows the language selector." => {
            "Параметри розмірів і слоти налаштовують цей екземпляр; переклад напису відповідає вибраній мові."
        }
        "Async action with a pending running border, a 500 ms result icon flash and a 300 ms tail. Clicks are blocked while pending." => {
            "Асинхронна дія з рухомою рамкою під час очікування, спалахом піктограми результату на 500 мс і завершальною анімацією на 300 мс. Під час очікування натискання заблоковано."
        }
        "With href the button renders a real link: crawlers follow it, and middle-click, Ctrl+click, and the context menu work. Only Idle, Pressed, and Disabled apply." => {
            "З href кнопка стає справжнім посиланням: пошукові роботи переходять за ним, працюють середня кнопка миші, Ctrl+клацання та контекстне меню. Доступні лише стани Idle, Pressed і Disabled."
        }
        "Maintains standard widescreen proportions." => {
            "Зберігає стандартні широкоформатні пропорції."
        }
        "Square aspect ratio." => "Квадратне співвідношення сторін.",
        "Color is derived from the id with the same hash on every platform." => {
            "Колір визначається за ідентифікатором з однаковим хешуванням на всіх платформах."
        }
        "Custom badge slot, metric props and aria-label." => {
            "Власний слот позначки, параметри розмірів і aria-label."
        }
        "Path with default separators." => "Шлях зі стандартними роздільниками.",
        "Collapses middle items into a menu when exceeding max_items." => {
            "Згортає середні елементи в меню, коли їхня кількість перевищує max_items."
        }
        "Uses a chevron icon separator." => "Використовує піктограму шеврона як роздільник.",
        "Adjacent buttons share borders. While one action runs, the others wait." => {
            "Сусідні кнопки мають спільні рамки. Поки виконується одна дія, решта чекають."
        }
        "Joined icon actions with their own pending and result feedback." => {
            "З’єднані кнопки дій із піктограмами з власним очікуванням і результатом."
        }
        "One enabled prop turns every button of the group on or off." => {
            "Один проп enabled вмикає або вимикає всі кнопки групи."
        }
        "With exclusive off, every button runs independently." => {
            "Коли exclusive вимкнено, кожна кнопка виконує дію незалежно."
        }
        "Stretches buttons to fill available width." => "Розтягує кнопки на всю доступну ширину.",
        "Icon and text buttons share one row; a variant colors only its own button." => {
            "Кнопки з піктограмою й текстом ділять один ряд; варіант фарбує лише свою кнопку."
        }
        "Vertical stack sharing horizontal borders." => {
            "Вертикальний стос зі спільними горизонтальними рамками."
        }
        "Consecutive message grouping, sender roles, timestamps, and delivery verification." => {
            "Групування послідовних повідомлень, ролі відправників, позначки часу та підтвердження доставки."
        }
        "Voice waveforms, code blocks, blockquotes, media grids with spoilers, polls, and cards." => {
            "Звукові хвилі, блоки коду, цитати, сітки медіа зі спойлерами, опитування та картки."
        }
        "Reply quote, forward attribution, self-destruct countdown, and bot keyboard." => {
            "Цитата відповіді, джерело пересланого повідомлення, відлік до самознищення та клавіатура бота."
        }
        "Pure 1-3 emojis render big without a bubble; circular video note and standalone stickers." => {
            "Повідомлення лише з 1–3 емодзі відображаються великими без бульбашки; кругле відеоповідомлення та окремі наліпки."
        }
        "Tactical delivery checkmarks, Stop sign failure, unread counts, and syncing indicators." => {
            "Чіткі позначки доставки, помилка зі знаком «Стоп», лічильники непрочитаного та індикатори синхронізації."
        }
        "Each tile runs its own request; several can be pending at once." => {
            "Кожна плитка виконує власний запит; кілька запитів можуть очікувати одночасно."
        }
        "User tags with their own colors; the text stays readable in both modes." => {
            "Користувацькі мітки з власними кольорами; текст залишається читабельним в обох режимах."
        }
        "Shows percentage completion or numeric value inside the ring." => {
            "Показує відсоток виконання або числове значення всередині кільця."
        }
        "Spinning mode with success and error indicators." => {
            "Режим обертання з індикаторами успіху та помилки."
        }
        "Custom dimensions in Design Units with scaling center label." => {
            "Власні розміри в одиницях дизайну з масштабуванням напису в центрі."
        }
        "An unknown language is shown without highlighting." => {
            "Невідома мова відображається без підсвічування синтаксису."
        }
        "Code metrics, a header slot and an application copy string." => {
            "Розміри коду, слот заголовка та власний напис для копіювання."
        }
        "Type {{ for variables or | for filters; Ctrl+Space asks again. Unknown filters are underlined; Ctrl+Enter or leaving commits." => {
            "Введіть {{ для змінних або | для фільтрів; Ctrl+Space повторно відкриває підказки. Невідомі фільтри підкреслено; Ctrl+Enter або вихід із поля зберігає зміни."
        }
        "Custom typography, gutter, completion rows and diagnostic help; type {{ to open completion." => {
            "Власна типографіка, поле номерів рядків, рядки доповнення та діагностичні підказки; введіть {{, щоб відкрити доповнення."
        }
        "Focus selects the text: type to replace it and filter, or press an arrow key to continue it. Unknown text reverts on blur." => {
            "Фокус виділяє текст: введіть новий для заміни й фільтрування або натисніть стрілку, щоб продовжити наявний. Невідомий текст скидається після втрати фокуса."
        }
        "20 000 options; the list renders only the visible window." => {
            "20 000 варіантів; список відображає лише видиму частину."
        }
        "Sections, icons and details; the field shows the label, the value is the entity id. Type pow: Power factor comes before Battery power. Type weather: a keyword finds Outdoor temperature." => {
            "Розділи, піктограми та деталі; поле показує підпис, а значенням є ідентифікатор сутності. Введіть pow: Power factor стоїть перед Battery power. Введіть weather: ключове слово знаходить Outdoor temperature."
        }
        "The list and the field show the label, the value is a stable id; the labels follow the language." => {
            "Список і поле показують підпис, а значенням є сталий ідентифікатор; підписи змінюються разом із мовою."
        }
        "Right-click the area: ComboboxPopup opens at the pointer with the search focused (quick add, wire menus)." => {
            "Клацніть область правою кнопкою: ComboboxPopup відкриється біля вказівника з фокусом у пошуку — для швидкого додавання та меню з’єднань."
        }
        "Reload asks the simulated backend. Success shows the list, or EmptyState when Empty is selected; an error shows the compact error state with Retry. Answers under 300 ms show no skeleton." => {
            "Кнопка перезавантаження надсилає запит до симулятора сервера. Успіх показує список або EmptyState, якщо вибрано порожній результат; помилка показує компактний стан помилки з повторною спробою. Якщо відповідь надходить швидше ніж за 300 мс, каркас не з’являється."
        }
        "Confirm runs async: success closes after 500 ms, error pulses and unlocks the dialog." => {
            "Підтвердження виконується асинхронно: успіх закриває вікно через 500 мс, помилка викликає пульсацію та розблоковує вікно."
        }
        "Every simulated request on these pages is logged here. It auto-scrolls to the newest line." => {
            "Тут записується кожен змодельований запит на цих сторінках. Журнал автоматично прокручується до найновішого рядка."
        }
        "Colors and attributes come from SGR sequences; a carriage return rewrites the line." => {
            "Кольори й атрибути задаються послідовностями SGR; повернення каретки перезаписує рядок."
        }
        "Log metrics, a header slot and an application accessible name." => {
            "Розміри журналу, слот заголовка та власна назва для допоміжних технологій."
        }
        "Click the inbox to mark everything read." => {
            "Натисніть вхідні, щоб позначити все прочитаним."
        }
        "Metric props (min_width, height, font_size) and custom label." => {
            "Параметри розмірів (min_width, height, font_size) і власний підпис."
        }
        "Click a header to sort ascending, descending, then back to the original order." => {
            "Натискайте заголовок, щоб сортувати за зростанням, за спаданням, а потім повернути початковий порядок."
        }
        "Scoped header and body cells, custom metrics and application sort strings." => {
            "Слоти комірок заголовка й тіла з доступом до даних, власні розміри та написи для сортування."
        }
        "Save runs inside the dialog: success closes it, error keeps it open. Width follows clamp(75 DU, 90% of the viewport, 140 DU)." => {
            "Збереження виконується у вікні: успіх закриває його, помилка залишає відкритим. Ширина визначається як clamp(75 DU, 90% області перегляду, 140 DU)."
        }
        "Metric props, title and action slots." => "Параметри розмірів, слоти заголовка та дій.",
        "The old card fades out while the new one fades in at the same place." => {
            "Стара картка згасає, а нова проявляється на тому самому місці."
        }
        "A fade-slide: the old value leaves to the top, the new one comes from the bottom." => {
            "Fade-slide: старе значення йде вгору, нове приходить знизу."
        }
        "TabPanels driven by an existing Tabs component selection signal." => {
            "TabPanels, керовані сигналом вибору наявного компонента Tabs."
        }
        "With an exit, the previous panel fades out in the same place while the next one enters." => {
            "Із переходом зникнення попередня панель згасає на тому самому місці, поки входить наступна."
        }
        "Outer slots, inner text slots, and inner icon slots; inner slots sit flush against the edge, an icon gets a square cell and text uses `op-field-affix`." => {
            "Зовнішні слоти, внутрішні текстові слоти та слоти з іконками; внутрішні слоти прилягають до краю, іконка отримує квадратну комірку, а текст використовує `op-field-affix`."
        }
        "Pick a preset and a side, then hide and show the card. Grow scales out of the side; expand with start or end reveals the width." => {
            "Виберіть пресет і бік, потім сховайте й покажіть картку. Grow масштабується з боку; expand зі start чи end відкриває ширину."
        }
        "Each chip is wrapped in its own Presence with the default fade." => {
            "Кожен чип обгорнуто у власний Presence з типовим згасанням."
        }
        "Each row enters `stagger` (30 ms) after the previous one." => {
            "Кожен рядок з'являється через `stagger` (30 ms) після попереднього."
        }
        "The mode applies to the examples inside this box: full, reduced (fades only) or off." => {
            "Режим діє на приклади в цій рамці: повний, зменшений (лише згасання) або вимкнений."
        }
        "Work offsets G54: each value is a borderless field that reads as table text until it is focused. Z holds an invalid value; B is locked." => {
            "Робочі зміщення G54: кожне значення — поле без рамки, яке виглядає як текст таблиці, доки не отримає фокус. У Z неправильне значення, B заблоковано."
        }
        "An explanation icon is an info IconButton inside a HoverCard: hover, a click, a tap or Tab opens the help. A plain Icon in a slot is decoration only." => {
            "Іконка пояснення — це IconButton «інфо» всередині HoverCard: довідку відкриває наведення, клік, дотик або Tab. Звичайна Icon у слоті лише декоративна."
        }
        "Field owns the shell; the caller owns the control and its state." => {
            "Field відповідає за оболонку; викликальний код — за елемент керування та його стан."
        }
        "Switch the mode in the top bar to see the other palette." => {
            "Перемкніть режим у верхній панелі, щоб побачити іншу палітру."
        }
        "1 DU = 4 logical pixels on the web." => "1 DU = 4 логічні пікселі у вебі.",
        "Every icon in tokens/icons, rendered at 6 DU." => {
            "Усі піктограми з tokens/icons, відображені в розмірі 6 DU."
        }
        "Press Play to move each marker with its duration and the standard curve." => {
            "Натисніть відтворення, щоб перемістити кожен маркер із відповідною тривалістю та стандартною кривою."
        }
        "The same visual language applies to every control." => {
            "Єдина візуальна мова застосовується до кожного елемента керування."
        }
        "Drag headers to move nodes, the background or the middle button to pan, the wheel to zoom. Hover the info icon for node help." => {
            "Перетягуйте заголовки, щоб рухати вузли, тло або середню кнопку миші — щоб рухати полотно; коліщатко змінює масштаб. Наведіть вказівник на піктограму інформації, щоб побачити довідку про вузол."
        }
        "Change the row height to check that the measured sockets and wires stay aligned." => {
            "Змініть висоту рядка, щоб перевірити узгоджене розташування виміряних роз’ємів і з’єднань."
        }
        "Custom metrics, colors via CSS variables, translated strings and replaceable icons." => {
            "Власні розміри, кольори через змінні CSS, перекладені написи та замінювані піктограми."
        }
        "Hover the icon, or tap it on touch. The card stays open while the pointer is over it." => {
            "Наведіть вказівник на піктограму або торкніться її на сенсорному екрані. Картка залишається відкритою, поки вказівник над нею."
        }
        "With href the button renders a real link styled as an icon button." => {
            "З href кнопка стає справжнім посиланням, оформленим як кнопка з піктограмою."
        }
        "Maintains 16:9 proportion and renders caption overlay." => {
            "Зберігає пропорції 16:9 і відображає підпис поверх зображення."
        }
        "Shows error icon and message when download fails without touching the network." => {
            "Показує піктограму й повідомлення про помилку завантаження без звернення до мережі."
        }
        "Modifier and editing keys are wider; arrow names print as arrows." => {
            "Клавіші-модифікатори та клавіші редагування ширші; назви стрілок відображаються як стрілки."
        }
        "Metric props and custom separator slot." => {
            "Параметри розмірів і власний слот роздільника."
        }
        "Full built-in language list with flags and standard BCP 47 codes. Type to filter by native name, English name, or language code." => {
            "Повний вбудований список мов із прапорами та стандартними кодами BCP 47. Вводьте текст для пошуку за рідною чи англійською назвою або кодом мови."
        }
        "Apps can supply a custom subset of languages or completely custom LanguageOption items." => {
            "Застосунки можуть надати власну підмножину мов або повністю власні елементи LanguageOption."
        }
        "Setting show_flags=false hides flags in the field and the suggestion list." => {
            "Параметр show_flags=false приховує прапори в полі та списку підказок."
        }
        "Custom flag dimensions (--op-language-picker-flag-width/height), field metrics, and custom label format." => {
            "Власні розміри прапорів (--op-language-picker-flag-width/height), розміри поля та формат підпису."
        }
        "From 5 DU the value moves inside the bar; the text keeps contrast over both parts." => {
            "За товщини від 5 DU значення переходить усередину смуги; текст зберігає контраст на обох частинах."
        }
        "Custom thickness, gap, and value slot." => "Власні товщина, проміжок і слот значення.",
        "Metric props, a content slot and application strings." => {
            "Параметри розмірів, слот вмісту та власні написи застосунку."
        }
        "Thin top indicator showing background page activity." => {
            "Тонкий індикатор угорі показує фонову активність сторінки."
        }
        "Blocks inputs while operation is pending." => "Блокує введення на час виконання операції.",
        "Overflowing text waits 2 s, scrolls at 7.5 DU/s and pauses 1.2 s between loops. Hover or long-press shows the full text." => {
            "Текст, що не вміщується, чекає 2 с, прокручується зі швидкістю 7,5 DU/с і робить паузу 1,2 с між циклами. Наведення або тривале натискання показує повний текст."
        }
        "Text and tooltip metrics, a tooltip slot and application text." => {
            "Розміри тексту й підказки, слот підказки та власний текст застосунку."
        }
        "Opens under the button, aligned to its end edge. Arrow keys move, Escape closes." => {
            "Відкривається під кнопкою з вирівнюванням за її кінцевим краєм. Стрілки переміщують фокус, Escape закриває меню."
        }
        "Right-click inside the area." => "Клацніть правою кнопкою всередині області.",
        "Metric and scoped content overrides apply to submenus too; the header and footer frame only the root menu." => {
            "Перевизначення розмірів і слотів вмісту з доступом до даних застосовуються також до підменю; заголовок і нижній колонтитул обрамлюють лише кореневе меню."
        }
        "2 000 tree rows, virtualized. Arrows navigate the tree; the chevron collapses the panel." => {
            "2 000 віртуалізованих рядків дерева. Стрілки переміщують фокус деревом; шеврон згортає панель."
        }
        "Metric props, header/footer slots and custom labels customize NavigationRail and SidePanel." => {
            "Параметри розмірів, слоти заголовка й підвала та власні підписи налаштовують NavigationRail і SidePanel."
        }
        "Tree row metrics, a scoped node label and an application accessible name." => {
            "Розміри рядків дерева, слот підпису з даними вузла та власна назва для допоміжних технологій."
        }
        "Click the current page, type a number, and press Enter; values past the end go to the last page. Escape restores the page." => {
            "Натисніть поточну сторінку, введіть номер і натисніть Enter; завеликі значення ведуть на останню сторінку. Escape відновлює попередню сторінку."
        }
        "Custom metrics, before/after slots, and custom labels." => {
            "Власні розміри, слоти before/after і власні підписи."
        }
        "The box clips and transforms its content; the layers still open fully on top." => {
            "Блок обрізає та перетворює свій вміст; накладні шари все одно повністю відкриваються поверх нього."
        }
        "The layer exposes offsets, slots, and a reactive accessible name." => {
            "Шар надає зміщення, слоти та реактивну назву для допоміжних технологій."
        }
        "Narrow containers stack the label above the value." => {
            "У вузьких контейнерах підпис розташовується над значенням."
        }
        "A scoped value slot retains the original value for copying." => {
            "Слот значення з доступом до даних зберігає початкове значення для копіювання."
        }
        "The mark moves only after the request succeeds; the target shows a spinner while pending." => {
            "Позначка переміщується лише після успішного запиту; під час очікування цільовий варіант показує індикатор завантаження."
        }
        "Inline control on page surface. Pointer hover previews the score; async save shows a spinner and result flash on the chosen star, with rollback on error." => {
            "Вбудований елемент на поверхні сторінки. Наведення показує попередню оцінку; асинхронне збереження показує індикатор очікування та спалах результату на вибраній зірці, а в разі помилки відновлює попереднє значення."
        }
        "Pending spinner and result flash appear on the chosen star; focus ring highlights the focused star only." => {
            "Індикатор очікування та спалах результату з’являються на вибраній зірці; рамка фокуса виділяє лише зірку у фокусі."
        }
        "Scroll to an edge and keep pulling with touch or the mouse wheel: the content stretches and springs back." => {
            "Прокрутіть до краю та продовжуйте тягнути дотиком або коліщатком миші: вміст розтягується й пружно повертається назад."
        }
        "Custom metrics, header/footer slots, and custom label." => {
            "Власні розміри, слоти заголовка й підвала та власний підпис."
        }
        "Hover the right edge to widen the bar; drag the thumb or press the track to page." => {
            "Наведіть вказівник на правий край, щоб розширити смугу; перетягуйте повзунок або натискайте доріжку для посторінкового прокручування."
        }
        "Each bar stops short of the shared corner." => {
            "Кожна смуга не доходить до спільного кута."
        }
        "Custom track size, thumb thickness, and header/footer slots." => {
            "Власні розмір доріжки, товщина повзунка та слоти заголовка й підвала."
        }
        "The query is reported 300 ms after the last key press; the spinner shows while results load. Escape clears." => {
            "Запит надсилається через 300 мс після останнього натискання клавіші; під час завантаження результатів відображається індикатор. Escape очищає поле."
        }
        "The async variant shows a spinner in the target segment and slides back on error." => {
            "Асинхронний варіант показує індикатор очікування в цільовому сегменті та повертається назад у разі помилки."
        }
        "Escape, the scrim, or the close button dismiss the sheet." => {
            "Escape, натискання на затемнення або кнопка закриття закривають панель."
        }
        "The sheet body scrolls; the page behind it stays still, also when the wheel is over the scrim." => {
            "Вміст панелі прокручується; сторінка позаду залишається нерухомою, навіть коли коліщатко миші працює над затемненням."
        }
        "Custom width, height, gap and label." => "Власні ширина, висота, проміжок і підпис.",
        "Drag or click the track; arrow keys work when focused. The commit after release runs async; on error the value rolls back." => {
            "Перетягуйте повзунок або натискайте доріжку; у фокусі працюють стрілки. Збереження після відпускання виконується асинхронно; у разі помилки значення відновлюється."
        }
        "Pushes buttons to opposite ends of a container." => {
            "Розсуває кнопки до протилежних країв контейнера."
        }
        "Reserves minimum space before expanding." => {
            "Резервує мінімальний простір перед розширенням."
        }
        "Drag the divider, use the arrow keys when it is focused, or double-click to reset." => {
            "Перетягуйте роздільник, використовуйте стрілки, коли він у фокусі, або двічі клацніть для скидання."
        }
        "Custom handle size, custom label, and custom grip slot." => {
            "Власні розмір ручки, підпис і слот захвату."
        }
        "Metric props and caption slot." => "Параметри розмірів і слот підпису.",
        "Stays interactive while pending for continuous input." => {
            "Залишається інтерактивним під час очікування для безперервного введення."
        }
        "The value commits only after success; the thumb parks in the center with a spinner while pending." => {
            "Значення зберігається лише після успіху; під час очікування повзунок зупиняється в центрі з індикатором завантаження."
        }
        "The variant used on the Android main screen: the active tab opens into the content through the accent baseline." => {
            "Варіант із головного екрана Android: активна вкладка з’єднується з вмістом через акцентну базову лінію."
        }
        "Custom metrics, before/after slots, and custom label." => {
            "Власні розміри, слоти before/after і власний підпис."
        }
        "Grows from 3 to 8 lines, then scrolls." => {
            "Зростає від 3 до 8 рядків, а потім прокручується."
        }
        "Edit the first value to reveal the async SAVE button. It hides after a successful save." => {
            "Змініть перше значення, щоб показати кнопку асинхронного збереження. Вона зникає після успішного збереження."
        }
        "The switch in the top bar of this site is the same component." => {
            "Перемикач у верхній панелі цього сайту — той самий компонент."
        }
        "Milestones with tones and icons." => "Етапи з тональностями та піктограмами.",
        "Reduced vertical spacing." => "Зменшені вертикальні проміжки.",
        "Set on ToastHost or at runtime with set_position. Top stacks put the newest toast nearest the edge." => {
            "Задається в ToastHost або під час роботи через set_position. У верхніх стосах найновіше сповіщення розміщується найближче до краю."
        }
        "Checks how wrapped text, the icon and the buttons behave in a tall toast." => {
            "Демонструє поведінку тексту з перенесенням, піктограми та кнопок у високому сповіщенні."
        }
        "The control shows its own result; the toast carries the error message the control cannot show." => {
            "Елемент керування показує власний результат; сповіщення містить повідомлення про помилку, яке елемент не може показати."
        }
        "Arrow keys move focus between the controls. Drag the bottom-right corner to narrow the bar: commands that do not fit move into the overflow menu." => {
            "Стрілки переміщують фокус між елементами керування. Потягніть нижній правий кут, щоб звузити панель: команди, що не вміщуються, переходять у меню додаткових дій."
        }
        "Custom metrics, start/end slots, and translated strings." => {
            "Власні розміри, слоти start/end і перекладені написи."
        }
        "Hover for 500 ms, focus with Tab, or long-press on touch." => {
            "Наведіть вказівник на 500 мс, перейдіть у фокус клавішею Tab або натисніть і утримуйте на сенсорному екрані."
        }
        "Arrow Up/Down steps; invalid or out-of-range text rolls back with the error pulse." => {
            "Стрілки вгору/вниз змінюють значення кроками; некоректний текст або значення поза діапазоном скидається з пульсацією помилки."
        }
        "Durations accept 1h 30m, 90s, 1:30 and a sign; times accept 07:30 or 0730." => {
            "Тривалість приймає 1h 30m, 90s, 1:30 і знак; час приймає 07:30 або 0730."
        }
        "Spectrum, RGB, HSL and temperature editors; the code updates live while dragging. Opacity adds an alpha byte." => {
            "Редактори спектра, RGB, HSL і температури; код оновлюється наживо під час перетягування. Прозорість додає байт альфа-каналу."
        }
        "The arrow opens a dial on the part the caret is in: drag the hand to the hour, then the minute (and the second). The inner ring holds 00 and 13–23. OK keeps the time; Cancel, Escape or the arrow drop it." => {
            "Стрілка відкриває циферблат на частині, де стоїть курсор: перетягніть стрілку на годину, потім на хвилину (і секунду). Внутрішнє коло містить 00 і 13–23. OK зберігає час; Скасувати, Escape або стрілка — відкидають."
        }
        "Press the first day, move to preview, press the last day; or pick a quick range. Text such as 12 Jul – 5 Nov or 2026-07-12..2026-11-05 works too." => {
            "Натисніть перший день, ведіть для попереднього перегляду, натисніть останній; або виберіть швидкий діапазон. Текст на кшталт 12 лип – 5 лис чи 2026-07-12..2026-11-05 теж працює."
        }
        "The arrow opens one column per unit; the buttons carry minutes into hours, and a signed field adds a sign switch." => {
            "Стрілка відкриває колонку для кожної одиниці; кнопки переносять хвилини в години, а поле зі знаком додає перемикач знака."
        }
        "The − and + buttons step within min and max and turn off at the bounds." => {
            "Кнопки − і + змінюють значення в межах min і max та вимикаються на межах."
        }
        "The dial alone, for panels and dialogs; the second one has a seconds hand." => {
            "Лише циферблат — для панелей і діалогів; другий має секундну стрілку."
        }
        "The editor alone, for panels and dialogs." => "Лише редактор — для панелей і діалогів.",
        "The arrow opens a calendar or the swatches; text input works too." => {
            "Стрілка відкриває календар або зразки кольорів; текстове введення також працює."
        }
        "Maintains 16:9 widescreen ratio with visible offline placeholder." => {
            "Зберігає широкоформатні пропорції 16:9 із видимою заглушкою недоступного відео."
        }
        "Only the visible rows and a few above and below exist in the DOM." => {
            "У DOM є лише видимі рядки та кілька рядків вище й нижче."
        }
        "Metric props and header/footer slots customize VirtualList." => {
            "Параметри розмірів і слоти заголовка й підвала налаштовують VirtualList."
        }
        "Hover the buttons: close tints with error, the others with hover. Double-click the title to maximize." => {
            "Наведіть на кнопки: закриття підсвічується кольором error, решта — hover. Двічі клацніть заголовок, щоб розгорнути."
        }
        "Two overlapping windows: the active one has the accent outline and the stronger shadow. A maximized window has neither. Drag an edge or a corner to resize a window." => {
            "Два вікна, що перекриваються: активне має контур accent і сильнішу тінь. Розгорнуте вікно не має ні того, ні іншого. Перетягніть край чи кут, щоб змінити розмір вікна."
        }
        "Custom outline width, shadow blur and colors via CSS variables." => {
            "Власна товщина контуру, розмиття тіні та кольори через CSS-змінні."
        }
        "A gap between the buttons instead of shared borders." => {
            "Проміжок між кнопками замість спільних меж."
        }
        "A hint, an error, custom label and hint slots, and inner icon and text slots." => {
            "Підказка, помилка, власні слоти підпису й підказки та внутрішні слоти з піктограмою і текстом."
        }
        "A larger threshold and a custom puller slot." => {
            "Більший поріг і власний слот індикатора."
        }
        "A menu without items shows its empty slot." => {
            "Меню без пунктів показує слот порожнього стану."
        }
        "A thicker bar." => "Товща смуга.",
        "App shell in container mode with header, drawer, scrollable page container, footer, and PageScroller." => {
            "Каркас застосунку в режимі контейнера із заголовком, бічною панеллю, прокручуваною сторінкою, нижнім колонтитулом і PageScroller."
        }
        "Avatar, name and stamp slots replace the default content." => {
            "Слоти аватара, імені та часу замінюють типовий вміст."
        }
        "Background image moves at fractional scroll speed; respects prefers-reduced-motion." => {
            "Фонове зображення рухається з часткою швидкості прокручування; враховує prefers-reduced-motion."
        }
        "Border width and every slot." => "Товщина межі та всі слоти.",
        "Category tabs from host application packs, live search filtering, and custom image emoji support." => {
            "Вкладки категорій із наборів застосунку, фільтр пошуку на льоту та підтримка власних емодзі-зображень."
        }
        "Center text size and a custom center slot." => {
            "Розмір тексту в центрі та власний центральний слот."
        }
        "Circular round exception, success lock, and disabled state." => {
            "Кругла форма, фіксація успіху та вимкнений стан."
        }
        "Circular round styling option for messaging applications." => {
            "Кругле оформлення для застосунків обміну повідомленнями."
        }
        "Click any quick reaction or press '+' to open the comprehensive categorized picker." => {
            "Клацніть швидку реакцію або натисніть «+», щоб відкрити повний вибір за категоріями."
        }
        "Clicking any tile opens the full-screen viewer at that item. Selection mode toggles selection instead." => {
            "Клацання плитки відкриває повноекранний перегляд на цьому елементі. У режимі вибору клацання перемикає вибір."
        }
        "Complete viewer dialog with multi-touch zoom, double-tap, pan, carousel navigation, and Escape dismissal." => {
            "Повний діалог перегляду з масштабуванням дотиком, подвійним торканням, зсувом, каруселлю та закриттям через Escape."
        }
        "Configurable metric sizes and notification badge slot." => {
            "Налаштовувані розміри та слот значка сповіщень."
        }
        "Configurable size metric props without diagonal arrows." => {
            "Налаштовувані розміри без діагональних стрілок."
        }
        "Connecting spinner, stalled buffer recovery, and error fallback." => {
            "Індикатор підключення, відновлення після зупинки буфера та запасний стан помилки."
        }
        "Custom caption, loading and error slots." => {
            "Власні слоти підпису, завантаження та помилки."
        }
        "Dense height and gap, title padding and font size at non-default values." => {
            "Висота й проміжок щільного режиму, відступ і розмір заголовка з нетиповими значеннями."
        }
        "Dense row height, loading bar thickness, empty padding, and a scoped row slot." => {
            "Висота щільного рядка, товщина смуги завантаження, відступ порожнього стану та слот рядка з даними."
        }
        "Displays live animated stream from a canvas (canvas.captureStream() as MediaStream) with playing state and pulsing live badge." => {
            "Показує живий анімований потік із canvas (canvas.captureStream() як MediaStream) зі станом відтворення та пульсуючим значком наживо."
        }
        "Drag the joystick thumb or use keyboard arrow keys. Supports + and - for zoom." => {
            "Тягніть ручку джойстика або користуйтеся клавішами зі стрілками. Клавіші + і - змінюють масштаб."
        }
        "Edge-to-edge multi-image grid for chat message attachments." => {
            "Сітка зображень без полів для вкладень у повідомленнях."
        }
        "Every metric at a non-default value and the field slots." => {
            "Усі розміри з нетиповими значеннями та слоти поля."
        }
        "Every metric prop at a non-default value, and the icon and content slots." => {
            "Усі параметри розмірів з нетиповими значеннями та слоти піктограми й вмісту."
        }
        "Every metric prop at a non-default value." => {
            "Усі параметри розмірів з нетиповими значеннями."
        }
        "Every remaining metric prop at a non-default value." => {
            "Усі інші параметри розмірів з нетиповими значеннями."
        }
        "Full modal category selector embedded directly." => {
            "Повний модальний вибір категорії, вбудований безпосередньо."
        }
        "Gap and padding of the compact mode at non-default values." => {
            "Проміжок і відступ компактного режиму з нетиповими значеннями."
        }
        "Hold to speak, slide up to lock hands-free, tap when locked to terminate transmission." => {
            "Утримуйте, щоб говорити, проведіть угору, щоб зафіксувати, торкніться у фіксованому стані, щоб завершити передавання."
        }
        "Inner icon and text slots, outer slots, custom label and hint, and inner slots next to the reveal and save buttons." => {
            "Внутрішні слоти з піктограмою і текстом, зовнішні слоти, власні підпис і підказка та внутрішні слоти поруч із кнопками показу й збереження."
        }
        "Inner icon and text slots, outer slots, label and hint slots, borderless, a hint and an error." => {
            "Внутрішні слоти з піктограмою і текстом, зовнішні слоти, слоти підпису й підказки, варіант без рамки, підказка та помилка."
        }
        "Larger arrows and dots." => "Більші стрілки й точки.",
        "Leading, trailing and attachments slots." => "Слоти на початку, в кінці та для вкладень.",
        "Loads additional items incrementally when the bottom sentinel enters the viewport." => {
            "Довантажує елементи, коли нижній маркер з'являється в області перегляду."
        }
        "Maximum width and height limit the box while it keeps its ratio." => {
            "Найбільші ширина й висота обмежують блок, а пропорції зберігаються."
        }
        "Maximum width and height." => "Найбільші ширина й висота.",
        "Minimum widths of wide keys and the space bar at non-default values." => {
            "Найменші ширини широких клавіш і пробілу з нетиповими значеннями."
        }
        "Open the lists: header, before and after options, the empty slot, and every metric at a non-default value." => {
            "Відкрийте списки: заголовок, слоти перед і після варіантів, порожній стан і всі розміри з нетиповими значеннями."
        }
        "Outlined and borderless fields, a hint and an error." => {
            "Поля з рамкою та без рамки, підказка й помилка."
        }
        "Pack navigation, search filtering, and enlarged preview on hover." => {
            "Перехід між наборами, фільтр пошуку та збільшений перегляд під курсором."
        }
        "Plays video when visible in viewport, pauses automatically when scrolled out." => {
            "Відтворює відео, коли воно видиме, і ставить на паузу, коли прокручене за межі."
        }
        "Popup, picker and dial metrics at non-default values; open each picker." => {
            "Розміри спливного вікна, засобів вибору та циферблата з нетиповими значеннями; відкрийте кожен засіб вибору."
        }
        "Renders as a semantic anchor link with href." => {
            "Відображається як семантичне посилання з href."
        }
        "Size limits, a border and every slot." => "Обмеження розміру, межа та всі слоти.",
        "Slides with arrows, dots, keyboard navigation (Left/Right), swipe, and autoplay." => {
            "Слайди зі стрілками, точками, клавішами (Ліворуч/Праворуч), жестом зсуву та автопрокручуванням."
        }
        "Spinner size and stroke, gap and label size at non-default values." => {
            "Розмір і товщина індикатора, проміжок і розмір напису з нетиповими значеннями."
        }
        "Square 24 DU tiles for quick actions and application launching." => {
            "Квадратні плитки 24 DU для швидких дій і запуску застосунків."
        }
        "Start padding applies when there is no back button." => {
            "Початковий відступ діє, коли немає кнопки «Назад»."
        }
        "Step header with validation per step, navigation buttons, and asynchronous finish with Operator states." => {
            "Заголовок кроків із перевіркою кожного кроку, кнопками переходу та асинхронним завершенням зі станами Operator."
        }
        "Swipe left or right to reveal contextual actions." => {
            "Проведіть ліворуч або праворуч, щоб показати контекстні дії."
        }
        "Switch between Emoji, Stickers, and GIFs with search and quick backspace action." => {
            "Перемикання між емодзі, наліпками та GIF з пошуком і швидким видаленням."
        }
        "Tap to toggle Voice/Video mode. Hold to record, slide left to cancel, slide up to lock hands-free." => {
            "Торкніться, щоб перемкнути голос/відео. Утримуйте для запису, проведіть ліворуч, щоб скасувати, угору — щоб зафіксувати."
        }
        "Text size, gap and a custom separator slot." => {
            "Розмір тексту, проміжок і власний слот роздільника."
        }
        "The empty slot shows when the caller has no nodes." => {
            "Слот порожнього стану з'являється, коли вузлів немає."
        }
        "The pickers alone, with header and footer slots and every metric at a non-default value." => {
            "Окремі засоби вибору зі слотами заголовка й нижньої частини та всіма розмірами з нетиповими значеннями."
        }
        "Touch gesture that triggers an async refresh with visual indicators." => {
            "Жест дотику, що запускає асинхронне оновлення з візуальними індикаторами."
        }
        "Type multi-line messages, quote replies, or switch to media record button when empty." => {
            "Пишіть багаторядкові повідомлення, цитуйте відповіді або, коли поле порожнє, перемикайтеся на кнопку запису медіа."
        }
        "Type something that matches nothing to see the empty slot." => {
            "Введіть текст без збігів, щоб побачити слот порожнього стану."
        }
        "When a stream fails to load or the connection is refused, VideoStream automatically enters its error state." => {
            "Коли потік не завантажується або з'єднання відхилено, VideoStream автоматично переходить у стан помилки."
        }
        "Wider action areas and a taller row." => "Ширші області дій і вищий рядок.",
        "Wider entry gap, a thicker rail, and the title, date and icon slots." => {
            "Більший проміжок між записами, товща лінія та слоти заголовка, дати й піктограми."
        }
        "Wider minimum columns, and the empty slot of a gallery without items." => {
            "Ширші найменші стовпці та слот порожнього стану галереї без елементів."
        }
        "Step size, header and content gaps, and the error and navigation slots." => {
            "Розмір кроку, проміжки заголовка й вмісту та слоти помилки й навігації."
        }
        _ => return None,
    })
}
