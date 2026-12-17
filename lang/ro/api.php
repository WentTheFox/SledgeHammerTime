<?php

return [
  'heading' => 'Acces la API',
  'description' => 'Generează timestamp-uri și modifică setările aplicației din propriile tale programe. Fiecare punct de acces corespunde unei comenzi a aplicației, iar solicitările respectă setările contului Discord pentru care a fost creată cheia.',
  'overview' => [
    'baseUrl' => 'URL de bază',
    'reference' => 'Referință interactivă',
    'spec' => 'Specificația OpenAPI',
  ],
  'keys' => [
    'loginPrompt' => 'Autentifică-te pentru a crea chei API. Aceste chei funcționează ca unul dintre conturile Discord asociate profilului tău.',
  ],
  'usage' => [
    'heading' => 'Utilizarea API-ului',
    'authentication' => 'Trimiteți cheia dumneavoastră sub forma unui token la purtător în antetul „Authorization” al fiecărei solicitări.',
    'example' => 'Aceasta returnează marca temporală corespunzătoare orei 18:30 de astăzi, în fusul orar pe care l-ai setat. Cheia din exemple este fictivă; folosește-o pe a ta:',
    'limits' => 'Solicitările sunt limitate ca frecvență pentru fiecare cheie. Anteturile RateLimit din fiecare răspuns îți indică starea actuală, iar un răspuns 429 include un antet Retry-After.',
    'statistics' => 'Execuțiile sunt numărate la fel ca comenzile aplicației, iar răspunsul precizează despre ce execuție este vorba, cu excepția cazului în care ai dezactivat telemetria din setările aplicației.',
  ],
  'permissions' => [
    'heading' => 'Permisiuni',
    'description' => 'O cheie dispune de permisiunile cu care a fost creată, iar restul acestei pagini se referă la acestea folosind aceste coduri.',
    'me' => 'Fiecare cheie poate apela <1/>, indiferent de permisiunile sale, pentru a afla ce permisiuni are.',
    'columns' => [
      'permission' => 'Permisiune',
      'allows' => 'Permite',
    ],
    'scopes' => [
      'timestamps:create' => 'Generarea de timestamp-uri cu ajutorul punctelor de acces pentru timestamp-uri și al instrumentelor MCP, având contul Discord ca sursă a cheii.',
      'settings:read' => 'Citirea setărilor aplicației pentru contul respectiv.',
      'settings:write' => 'Modificarea setărilor aplicației pentru contul respectiv afectează doar câmpurile care sunt transmise.',
    ],
  ],
  'reference' => [
    'heading' => 'Referință pentru punctul final',
    'description' => 'Fiecare punct final, cu câmpurile pe care le acceptă și răspunsurile pe care le oferă. Aceste informații sunt preluate din specificația OpenAPI a serverului API, astfel încât corespund întotdeauna versiunii care rulează.',
    'errors' => 'Erori',
    'errorsDescription' => 'Fiecare răspuns de eroare conține acest corp. Codul de stare indică tipul de eroare, iar „error.code” precizează motivul exact.',
    'optional' => 'opțional',
    'unavailable' => 'Referința nu a putut fi încărcată în acest moment. Referința interactivă conține aceleași informații.',
    'permission' => 'Permisiune',
    'anyKey' => 'Orice cheie validă',
    'noKey' => 'Nu este nevoie de cheie',
    'requestBody' => 'Corpul cererii (JSON)',
    'responses' => 'Răspunsuri',
    'nullable' => 'Can be null',
  ],
  'mcp' => [
    'heading' => 'Utilizarea serverului MCP',
    'description' => 'Serverul MCP utilizează protocolul de transport HTTP Streamable și aceleași chei. Acesta oferă câte un instrument pentru fiecare comandă, precum și setări, și numai instrumentele permise de permisiunile cheii tale.',
    'url' => 'URL-ul serverului',
    'placeholderKey' => 'Cheia din exemplele de mai jos este fictivă și nu va funcționa. Înlocuiți-o cu una dintre cheile dvs.',
    'claudeCode' => 'Adaugă-l în Claude Code folosind:',
    'otherClients' => 'Alți clienți utilizează o configurație similară, cu adresa URL și un antet de autorizare:',
  ],
];
