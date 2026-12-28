<?php

return [
  'howTo' => 'Alegeți o dată, copiați marca temporală dorită din coloana :syntaxColName, apoi lipiți-o oriunde într-un mesaj de chat. Rezultatul va fi o marcă temporală dinamică care se afișează diferit pentru fiecare utilizator, în funcție de fusul orar propriu.',
  'picker' => [
    'label' => [
      'date' => 'Data',
      'time' => 'Timpu',
      'dateAndTime' => 'Data și timpu',
      'timezone' => 'Fus orar',
      'naturalLanguageInput' => 'Introducere @time',
      'modeOffset' => 'Offset absolut',
      'modeZoneName' => 'Numele zonei',
    ],
    'button' => [
      'jumpToToday' => 'Salt la luna curentă',
      'contextRange' => '<0/>-<2/>',
    ],
    'tooltip' => [
      'setToCurrent' => 'Setat la ora curentă',
      'lock' => 'Blocare timestamp prin URL',
      'unlock' => 'Deblocare timestamp',
      'previousYear' => 'Anul precedent',
      'previousMonth' => 'Luna precedentă',
      'previousDecade' => 'Deceniul precedent',
      'nextMonth' => 'Luna viitoare',
      'nextYear' => 'Anul următor',
      'nextDecade' => 'Următorul deceniu',
    ],
    'validation' => [
      'naturalLanguageParseError' => 'Nu s-a putut analiza intrarea în limbaj natural'
    ]
  ],
  'table' => [
    'syntaxColumn' => 'Sintaxa chat-ului',
    'resultColumn' => 'Exemplu de rezultat',
    'editFormats' => 'Personalizarea formatelor',
    'resetFormats' => 'Resetare la valori implicite',
    'hideFormat' => 'Ascunde acest format',
    'showFormat' => 'Arată acest format',
    'unhideInProfile' => 'Afișează în setările profilului',
  ],
  'faq' => [
    'title' => 'Întrebări frecvente',
    'description' => 'Deocamdată, această secțiune este disponibilă doar în limba engleză și se bazează în mare măsură pe conținutul de pe <1>serverul nostru Discord</1>. Este posibil ca unele linkuri să nu funcționeze așa cum te-ai aștepta, dacă nu ești membru.',
  ],
  'usefulLinks' => [
    'lead' => 'S-ar putea să vă fie utile și acestea:',
    'server' => [
      'header' => 'Server oficial HammerTime',
      'p' => 'Discutați site-ul web, testați sintaxa și sugerați caracteristici',
    ],
    'bot' => [
      'header' => 'Aplicația HammerTime',
      'p' => 'Generați timestamp-uri din cadrul Discord folosind comenzi slash',
    ],
    'oldSite' => [
      'header' => 'Vechiul site web HammerTime',
      'p' => 'Vechiul site web al proiectului, disponibil în continuare până la noi instrucțiuni',
    ],
    'textColor' => [
      'header' => 'Generatorul de text <1>colorat</1> al lui Rebane',
      'p' => 'O aplicație simplă care creează mesaje Discord colorate folosind coduri de culoare ANSI',
    ],
    "subreddit" => [
      "p" => "Comunitatea care organizează provocări săptămânale pentru un joc de curse subestimat care a inspirat crearea acestui proiect",
    ],
    'competitors' => [
      'lead' => [
        'p1' => 'Știați că HammerTime nu este singurul instrument pentru generarea de timestamp-uri?',
        'p2' => 'Poate doriți să aruncați o privire și la aceste alte generatoare de timestamp-uri pentru Discord, pentru a găsi unul care să vi se potrivească cel mai bine:',
      ],
    ],
  ],
];
