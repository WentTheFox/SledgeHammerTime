<?php

return [
  'seoDescription' => 'Generálj időpont jelölőket a Discord üzeneteidhez',
  'changeLanguage' => 'Nyelv változtatás',
  "notFound" => [
    "heading" => "Oldal Nem Található",
    "content" => "Nincs itt semmi látnivaló.",
    "suggestions" => [
      "heading" => "Keresel valamit?",
      "description" => "Itt van néhány oldal, amely segíthet:",
      "picker" => "Időbélyeg kiválasztó",
      "botInfoDescription" => "Információk a Discord alkalmazásról és az elérhető parancsokról",
      "discordCta" => "Úgy gondolod, hiányzik valami? Csatlakozz a Discord szerverhez, és jelezd nekünk.",
      "discordButton" => "Csatlakozz a Discord szerverhez",
    ],
  ],
  "maintenanceMode" => [
    "heading" => "Karbantartás Mód",
    "content" => [
      'pleaseWait' => "Az alkalmazás épp frissül, kérlek próbálkozz újra pár másodperc múlva.",
      'joinSupportServer' => "Ha a probléma pár perc után is fennáll, kérlek csatlakozz a Discord támogatási szerverhez és jelezd felénk.",
      'contactDeveloper' => "Ha a probléma pár perc után is fennáll, kérlek vedd fel a kapcsolatot a fejlesztővel és jelezd felé.",
    ],
    'autoReload' => 'Az oldal <1/> automatikusan újra fog tölteni',
    'reloadButton' => 'Kézi újratöltés',
    "supportServerButton" => "Támogatási Szerver",
    "contactDeveloperButton" => "Kapcsolatfelvétel a fejlesztővel",
    "statusPageButton" => "Állapotoldal",
  ],
  'incompleteTranslations' => 'A fordítások hiányosak',
  'contributeTranslations' => 'Közreműködés',
  'timezoneBadge' => [
    'currently' => 'Jelenleg használatban',
    'atPickedDate' => 'A kiválasztott időpontban használt',
    'currentlyAndAtPickedDate' => 'Jelenleg és a kiválasztott időpontban használt',
  ],
  'copyToClipboard' => 'Vágólapra másolás',
  'copiedToClipboard' => 'Vágólapra másolva!',
  'jsDisabled' => [
    'title' => 'JavaScript szükséges',
    'body' => "A böngésződ vagy nem támogatja a JavaScript-et vagy jelenleg ki van kapcsolva. Egyes böngészők biztonsági okokból alapértelmezetten kikapcsolják, viszont ennek az alkalmazásnak szüksége van rá. Kérlek engedélyezd és töltsd újra az oldalt, vagy használj egy másik böngészőt.",
  ],
  'privacyUpdated' => [
    'title' => 'Az Adatvédelmi irányelvek frissültek.',
    'body' => 'Mostantól teljesítménymérést végzünk a hibák és a lassú oldalak megtalálásához. Ezt az <1>Adatvédelmi irányelvekben</1> kikapcsolhatja.',
  ],
  'requestFailed' => [
    'title' => 'Valami hiba történt.',
    'body' => 'Ha a hiba ismétlődik, a probléma jelentésekor adja meg ezt a hivatkozási azonosítót:',
  ],
  'readOnly' => [
    'title' => 'Csak olvasható mód.',
    'body' => 'Minden továbbra is megtekinthető, de a módosítások, például a beállítások mentése vagy a bejelentkezés jelenleg nem lehetségesek.',
  ],
  'nav' => [
    'menu' => 'Menü',
    'botSettings' => 'App Beálítások',
    'profile' => 'Profil',
    'api' => 'API',
    'legal' => 'Jogi Információk',
    'analytics' => 'Statisztikák',
  ],
  'sidebar' => [
    'inputSettings' => [
      'title' => 'Beviteli beállítások',
      'naturalLanguageInput' => [
        'label' => '@time beviteli mező',
        'description' => 'Lehetővé teszi a kiválasztott időbélyeg változtatását természetes nyelven (pl. „5 óra múlva”) egy külön szabadszöveges beviteli mező segítségével. Hasonlóan működik az új Discord @time jelölőhöz. Csak korlátozott számú nyelvek támogatottak.',
      ],
      'customDateInput' => [
        'label' => 'Egyéni dátum beviteli mező',
        'description' => "Lecseréli a böngésző alapértelmezett dátum beviteli mezőjét egy egyénire.",
      ],
      'customTimeInput' => [
        'label' => 'Egyéni idő beviteli mező',
        'description' => "Lecseréli a böngésző alapértelmezett idő beviteli mezőjét egy egyénire. Ez kifejezetten hasznos, ha gondot okoz az idő kiválasztása mobil böngészőkben.",
      ],
      'separateInputs' => [
        'label' => 'Külön beviteli mezők',
        'description' => "Két különböző mezőt jelenít meg a dátumnak és az időnek egy összevont helyett (ami néhány böngészőben nem támogatott)",
      ],
      'flatUi' => [
        'label' => 'Felület kilapítása',
        'description' => "Kikapcsolja az árnyék és magasság hatásokat a beviteli mezőkön és gombokon",
      ],
      'timezoneStickyHeaders' => [
        'label' => 'Időzóna csoport fejlécek',
        'description' => 'Ragadós csoport gejlécek (pl. America, Europe) megjelenítése az időzóna kiválasztó legördülő listában.',
      ],
      'hourCycle' => [
        'label' => 'Időformátum',
        'description' => 'Megváltoztatja az idő megejelenítését, beleértve az egyéni idő bevitelt és az előnézeteket.',
        'options' => [
          'default' => 'Nyelvi alapértelmezés',
          'h12' => '12 órás',
          'h24' => '24 órás',
        ],
      ],
      'firstDayOfWeek' => [
        'label' => 'Hét első napja',
        'description' => 'Megváltoztatja, hogy a hét melyik napja lesz elsőként kezelve az egyéni dátum beviteli mező naptárjában.',
        'options' => [
          'default' => 'Nyelvi alapértelmezés',
        ],
      ],
      'advancedSettings' => 'Haladó beviteli beállítások',
    ],
    'timeSync' => [
      'title' => 'Idő Szinkronizáció',
      'status' => [
        'syncing' => 'A rendszeridőt épp szinkronizáljuk a szerveridővel, kérlek várj.',
        'accurate' => 'A rendszeridőd pontos.',
        'potentiallyWrong' => 'A rendszeridőd lehet, hogy pontatlan.',
        'value' => 'A rendszer és a szerver idő közötti különbség :offset.',
      ],
      'details' => 'Részletek',
      'syncButtonLabel' => 'Szinkronizálás',
      'roundTripDuration' => 'Oda-vissza útidő',
      't0' => 'Az kliens időbélyege a kérés küldésekor',
      't1' => 'Az szerver időbélyege a kérés érkezésekor',
      't2' => 'Az szerver időbélyege a válasz küldésekor',
      't3' => 'Az kliens időbélyege a válasz érkezésekor',
      'timestampValue' => ':value mp.',
      'offsetAmount' => ':offset ezred mp.',
      'networkOffsetCell' => 'Érzékelt eltolás (hálózat alapján)',
    ],
    'localSettings' => [
      'title' => 'Helyi Beállítások',
    ],
    'credits' => [
      'title' => 'Névjegy',
      'developedBy' => 'Fejlesztette: <1></1>',
      'using' => 'Ezek felhasználásával: <1></1>',
      'fontAwesomeFree' => 'Font Awesome Free',
      'laravel' => 'Laravel',
      'vueJs' => 'Vue.js',
      'dateFns' => 'date-fns',
      'vueTippy' => 'VueTippy',
      'chrono' => 'chrono',
      'hammerTimeCss' => 'HammerTimeCSS',
      'translatedBy' => 'Fordítók: <1></1>',
      'contributionsBy' => '<1></1> közreműködésével',
      'openSourceSoftware' => 'Nyílt forráskódú szoftver',
      'viewSourceCode' => 'Forráskód megtekintése',
      'notAffiliated' => 'A projektnek semmilyen kapcsolata nincs a Discord-al.',
      'status' => 'Szolgáltatás állapota',
    ],
    'themeButton' => [
      'dark' => 'Sötét Téma',
      'light' => 'Világos Téma',
      'system' => 'Rendszertéma Használata',
    ],
  ],
  'designEditor' => [
    'title' => 'Arculattervező',
    'description' => 'Az alábbi táblázatban levő beviteli mezőkkel befolyásolhatod az oldal kinézetét. A változók nevei a kódban szereplő azonostókból vannak származtatva, így nincsenek lefordítva sem. A változtatások az oldal újratöltésekor elvesznek.',
    'designPageLink' => 'Arculat Oldal',
    'exportInfo' => 'Kiexportálhatod a módosításaidat egy UserStyle fájlba, amivel a <1>Stylus</1> vagy hasonló bővítmént használva az alkalmazás kinézete maradandóan módosítható. Fontos viszont, hogy ezek a változók bármikor megváltozhatnak, ami miatt kézi frissítésre lehet szükség.',
    'export' => 'Exportálás UserStyle-ként',
    'variableColumnHeader' => 'CSS Változó',
    'valueColumnHeader' => 'Érték',
  ],
];
