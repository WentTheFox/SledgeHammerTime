<?php

return [
  'heading' => 'Analiza vizualizărilor paginilor',
  'description' => 'This page contains basic analytics (both stored and displayed without any personally identifiable details) for aggregate total page views in the app over the last day.|This page contains basic analytics (both stored and displayed without any personally identifiable details) for aggregate total page views in the app over the last :count days.',
  'collectionMethod' => 'Datele sunt colectate la nivelul serverului, pe baza răspunsurilor trimise către un set limitat de pagini. Vizualizările paginilor sunt înregistrate individual, dar agregate zilnic printr-un proces care rulează în fundal.',
  'lastUpdated' => 'The information on this page is cached for a short period to reduce server load. The data you see was last updated <1/>.',
  'charts' => [
    'dailyTotal' => 'Numărul total de vizualizări de pagini pe zi',
    'breakdown' => 'Defalcarea vizualizărilor de pagină',
    'byPage' => 'După pagini',
    'byLanguage' => 'După limbă',
  ],
  'values' => [
    'unknown' => 'Necunoscut',
  ],
];
