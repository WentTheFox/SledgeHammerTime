<?php

return [
  'seoDescription' => 'Створення індикаторів часових позначок для повідомлень чату Discord',
  'changeLanguage' => 'Змінити мову',
  "notFound" => [
    "heading" => "Сторінку не знайдено",
    "content" => "Тут нічого не видно.",
    "suggestions" => [
      "heading" => "Шукаєте щось?",
      "description" => "Ось декілька сторінок, які можуть допомогти:",
      "picker" => "Вибірник часових міток",
      "botInfoDescription" => "Інформація про застосунок Discord та доступні команди",
      "discordCta" => "Вам здається, що чогось не вистачає? Приєднуйтесь до сервера Discord і повідомте нам про це.",
      "discordButton" => "Приєднатися до сервера Discord",
    ],
  ],
  "maintenanceMode" => [
    "heading" => "Режим тех. обслуговування",
    "content" => [
      'pleaseWait' => "Додаток зараз оновлюється, будь ласка, спробуйте ще раз через кілька секунд.",
      'joinSupportServer' => "Якщо проблема не зникає більше кількох хвилин, будь ласка, приєднайтеся до сервера підтримки Discord і повідомте нам про це.",
      'contactDeveloper' => "Якщо проблема не вирішується протягом кількох хвилин, будь ласка, зверніться до розробника та повідомте йому про це.",
    ],
    'autoReload' => 'Сторінка оновиться автоматично <1/>',
    'reloadButton' => 'Оновити вручну',
    "supportServerButton" => "Сервер підтримки",
    "contactDeveloperButton" => "Звʼязатися із розробником",
    "statusPageButton" => "Статус серверів",
  ],
  'incompleteTranslations' => 'Переклади неповні',
  'contributeTranslations' => 'Зробити внесок',
  'timezoneBadge' => [
    'currently' => 'Observed currently',
    'atPickedDate' => 'Observed at picked time',
    'currentlyAndAtPickedDate' => 'Observed currently & at picked time',
  ],
  'copyToClipboard' => 'Копіювати в буфер обміну',
  'copiedToClipboard' => 'Скопійовано!',
  'jsDisabled' => [
    'title' => 'JavaScript необхідний',
    'body' => "Ваш браузер або не підтримує JavaScript, або він наразі вимкнений. Деякі браузери вимикають JavaScript за умовчанням з міркувань безпеки, але це необхідно для цієї програми. Увімкніть його та оновіть сторінку або скористайтеся іншим браузером.",
  ],
  'privacyUpdated' => [
    'title' => 'Privacy Policy updated.',
    'body' => 'We now measure performance to find errors and slow pages. You can opt out in the <1>Privacy Policy</1>.',
  ],
  'requestFailed' => [
    'title' => 'Щось пішло не так.',
    'body' => 'Якщо це продовжуватиметься, вкажіть це посилання під час повідомлення про проблему:',
  ],
  'readOnly' => [
    'title' => 'Режим «тільки для читання».',
    'body' => 'Наразі можна переглядати всю інформацію, але такі дії, як збереження налаштувань або вхід у систему, наразі неможливі.',
  ],
  'nav' => [
    'menu' => 'Меню',
    'botSettings' => 'Налаштування',
    'profile' => 'Профіль',
    'api' => 'API',
    'legal' => 'Юридична інформація',
    'analytics' => 'Аналітика',
  ],
  'sidebar' => [
    'inputSettings' => [
      'title' => 'Налаштування введення',
      'naturalLanguageInput' => [
        'label' => 'Поле введення @time',
        'description' => 'Дозволити керувати вибраним часовим позначенням за допомогою природної мови (наприклад, «через 5 годин») через додаткове поле для введення вільного тексту. Аналогічно до нового тегу @time у Discord. Підтримується лише обмежена кількість мов.',
      ],
      'customDateInput' => [
        'label' => 'Custom date input',
        'description' => "Replace the browser default date input with a custom one.",
      ],
      'customTimeInput' => [
        'label' => 'Custom time input',
        'description' => "Замініть час за замовчуванням у браузері на власний. Це особливо корисно, якщо у вас виникають проблеми з вибором часу в мобільних браузерах.",
      ],
      'separateInputs' => [
        'label' => 'Окремі введення',
        'description' => "Відображення двох різних введень для дати та часу замість комбінованого (це не підтримується в деяких браузерах)",
      ],
      'flatUi' => [
        'label' => 'Flatten interface',
        'description' => "Вимкнути ефекти тіні та висоти для полів введення та кнопок",
      ],
      'timezoneStickyHeaders' => [
        'label' => 'Заголовки груп часових поясів',
        'description' => 'Show sticky group headers (e.g. America, Europe) in the timezone selector dropdown.',
      ],
      'hourCycle' => [
        'label' => 'Формат часу',
        'description' => 'Змінити спосіб відображення часу в усьому додатку, включаючи поле введення часу за власним форматом та попередній перегляд.',
        'options' => [
          'default' => 'Мова за замовчуванням',
          'h12' => '12-hour',
          'h24' => '24-hour',
        ],
      ],
      'firstDayOfWeek' => [
        'label' => 'Перший день тижня',
        'description' => 'Змінити день, який слід вважати першим днем тижня в календарі для введення власного формату дати.',
        'options' => [
          'default' => 'Мова за замовчуванням',
        ],
      ],
      'advancedSettings' => 'Розширені налаштування введення',
    ],
    'timeSync' => [
      'title' => 'Синхронізація часу',
      'status' => [
        'syncing' => 'Зараз відбувається синхронізація системного годинника з нашими серверами. Будь ласка, зачекайте.',
        'accurate' => 'Системний годинник працює точно.',
        'potentiallyWrong' => 'Можливо, системний годинник налаштований неправильно.',
        'value' => 'Різниця між місцевим часом і часом сервера становить :offset.',
      ],
      'details' => 'Подробиці',
      'syncButtonLabel' => 'Синхронізувати',
      'roundTripDuration' => 'Round-trip duration',
      't0' => 'Часовий штамп передачі запиту клієнтом',
      't1' => 'Часовий штамп сервера, що фіксує момент отримання запиту',
      't2' => 'Часовий штамп сервера, зафіксований під час передачі відповіді',
      't3' => 'Часовий штамп отримання відповіді, вказаний клієнтом',
      'timestampValue' => ':value s',
      'offsetAmount' => ':offset мс',
      'networkOffsetCell' => 'Виявлене зміщення (через мережу)',
    ],
    'localSettings' => [
      'title' => 'Локальні налаштування',
    ],
    'credits' => [
      'title' => 'Автори',
      'developedBy' => 'Розробивши <1></1>',
      'using' => 'Використовувати <1></1>',
      'fontAwesomeFree' => 'Font Awesome Free',
      'laravel' => 'Laravel',
      'vueJs' => 'Vue.js',
      'dateFns' => 'date-fns',
      'vueTippy' => 'VueTippy',
      'chrono' => 'chrono',
      'hammerTimeCss' => 'HammerTimeCSS',
      'translatedBy' => 'Перекладено <1></1>',
      'openSourceSoftware' => 'Програмне забезпечення з відкритим кодом',
      'viewSourceCode' => 'Переглянути початковий код',
      'notAffiliated' => 'Цей проєкт не пов’язаний з Discord.',
      'status' => 'Статус серверів',
    ],
    'themeButton' => [
      'dark' => 'Темна тема',
      'light' => 'Світла тема',
      'system' => 'Використовувати системну тему',
    ],
  ],
  'designEditor' => [
    'title' => 'Редактор дизайну',
    'description' => 'Ви можете налаштувати багато аспектів зовнішнього вигляду веб-сайту за допомогою полів у таблиці нижче. Назви змінних базуються на ідентифікаторах у коді, тому їх неможливо перекласти. При оновленні сторінки значення будуть скинуті.',
    'designPageLink' => 'Сторінка дизайну',
    'exportInfo' => 'Ви можете експортувати свої зміни у файл UserStyle, який можна використовувати разом із розширенням, наприклад <1>Stylus</1>, щоб назавжди налаштувати зовнішній вигляд програми. Однак зверніть увагу, що ці змінні можуть змінитися в будь-який момент, що вимагатиме від вас ручного оновлення власних стилів.',
    'export' => 'Експортувати як UserStyle',
    'variableColumnHeader' => 'Змінна CSS',
    'valueColumnHeader' => 'Значення',
  ],
];
