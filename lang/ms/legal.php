<?php

return [
  'translations' => [
    'title' => 'Kandungan Terjemahan',
    'text' => 'Projek ini mengandungi terjemahan oleh penterjemah sukarela dan ahli komuniti yang lainnya. Terjemahan ini disediakan untuk kemudahan pengguna, dan tidak semestinya dikemaskini sepenuhnya. Dalam segala urusan, <1>versi bahasa asal</1> halaman ini yang dikira dikuatkuasakan.',
  ],
  'lastUpdated' => 'Kemas kini terakhir: <1/>',
  'privacy' => [
    'heading' => 'Polisi Privasi',
    'operator' => '<0/> ("kami", atau "Pembangun") mengendalikan laman sesawang HammerTime ("Laman"), dan HammerTimeBot ("Bot", atau "Apl"), bersama-sama dipanggil Projek HammerTime ("Projek"). Halaman ini memberitahu anda polisi kami mengenai pengumpulan, penggunaan dan pendedahan Maklumat Peribadi yang kami terima daripada para pengguna Projek ini ("anda", "Pengguna", atau bersama-sama dipanggil "Para Pengguna").',
    'notAffiliated' => 'Walaupun nama "HammerTime" ("Nama Projek") diterbitkan daripada nama lama Discord, Inc. ("Discord") iaitu "Hammer & Chisel",<1/> Projek ini tidak mempunyai kaitan dalam sebarang cara, rupa, atau bentuk, dengan Discord, mahupun M.C. Hammer, yang mana lagunya<3/> menampilkan frasa ini dengan ulungnya. Pembangun tidak memegang tanda dagang atau hak cipta ke atas Nama Projek.',
    'infoCollection' => [
      'heading' => 'Pengumpulan dan Penggunaan Maklumat',
      'pii' => 'Ketika anda menggunakan Projek ini, kami tidak meminta mahupun menggalakkan anda untuk memberikan kami sebarang Maklumat Pengenalan Peribadi ("PII", "Maklumat Peribadi") yang boleh digunakan untuk mengenal pasti diri anda sebagai seorang individu. PII boleh termasuk, tetapi tidak terhad kepada: nama anda, tarikh lahir, nombor pengenalan kebangsaan, lokasi, nombor telefon.',
      'auth' => 'Log masuk disediakan menggunakan API OAuth 2 Discord ("API") yang disulitkan menggunakan HTTPS juga. Ketika proses pengesahan OAuth, Laman kami tidak menerima nama pengguna mahupun kata laluan, sebaliknya hanya suatu token yang boleh digunakan untuk mengesah betul identiti pengguna menggunakan API ini. Untuk tujuan prestasi kami menyimpan maklumat asas yang disediakan oleh API tersebut (ID pengguna, nama pengguna semasa, nama paparan, pautan avatar) secara tempatan.',
      'linkedAccounts' => [
        'heading' => 'Linked accounts.',
        'text' => 'You can link Crowdin and GitHub accounts to your HammerTime account. For a Crowdin account we store your user ID, username, full name, avatar link, and the access tokens Crowdin issues to us, which are encrypted. For a GitHub account we only read your public profile and store your user ID, username and display name, which we update daily. We do not keep a GitHub access token, and unlinking a GitHub account deletes this information.',
      ],
      'publicCredits' => [
        'heading' => 'Public credits.',
        'text' => 'The Site credits people who have contributed translations or code to the Project by showing their name, avatar and a link to their Crowdin or GitHub profile. Translators can change or hide their credit from their profile page. Code contributors can contact us to have theirs changed or removed, as unlinking a GitHub account does not remove them from the credits.',
      ],
      'avatars' => [
        'heading' => 'Avatars.',
        'text' => 'Profile pictures shown on the Site are loaded directly from the services that host them: Discord, Crowdin, GitHub, Gravatar and Libravatar. To display them your browser connects to those services, which receive your IP address and browser information and handle it under their own privacy policies.',
      ],
      'removal' => 'Maklumat ini tidak dikeluarkan daripada pangkalan data kami secara automatiknya sekiranya anda menyahaktifkan akaun Discord anda, jadi sila pastikan anda menghubungi kami sekiranya anda ingin data anda dikeluarkan.',
    ],
    'logData' => [
      'heading' => 'Data Log',
      'browserInfo' => 'Kami mengumpulkan maklumat yang pelayar anda hantar setiap kali anda melawati Laman kami ("Data Log"). Data Log ini boleh termasuk maklumat seperti alamat IP komputer anda, sistem pengoperasian, jenis pelayar, versi pelayar, halaman di Laman kami yang anda lawati, masa dan tarikh lawatan anda.',
      'thirdParty' => 'Data Log ini hanya disimpan di pelayan kami dan tidak dikongsikan dengan mana-mana pihak ketiga. Data Log digunakan untuk tujuan diagnostik, dan dikongsikan dengan agensi penguatkuasaan undang-undang sekiranya diminta secara eksplisit. Maklumat ini disimpan sehingga 14 hari dan dibuang selepas itu.',
      'debugging' => 'Bot boleh menerima interaksi daripada Para Pengguna melalui klien Discord, yang merangkumi perintah tanda miring dan perintah menu konteks ("Tindakan", "Perintah", atau bersama-sama dipanggil "Para Perintah"). Perintah tanda miring juga boleh dijalankan dengan pasangan kekunci-nilai berstruktur yang disediakan oleh Pengguna ("Pilihan"). Bot merekodkan penjalanan Perintah untuk tujuan nyahpepijat, yakni: nama pengguna Discord dan pengenal pasti Snowflake ("ID") bagi Pengguna yang menjalankan Perintah tersebut, nama Perintah berkenaan (termasuk kesemua Pilihan) dan juga ID bagi Pelayan di mana Perintah tersebut dijalankan. Data ini disimpan di pelayan Projek sehingga 30 hari, dan hanya boleh dicapai oleh Pembangun.',
      'noPii' => 'Apabila anda menjalankan Para Perintah anda patut mengelak daripada menyertakan sebarang Maklumat Peribadi. Sesetengah maklumat mungkin masih disimpan di Log Aplikasi kami, jadi sila hubungi kami menerusi kaedah yang dinyatakan di akhir dokumen ini untuk memberitahu kami sekiranya campur tangan kami diperlukan.',
    ],
    'performance' => [
      'heading' => 'Performance Monitoring',
      'intro' => 'To find errors and slow pages we record performance traces: short records of how a request to the Site was handled.',
      'serverTraces' => 'A trace of a request to the Site contains the address of the page requested (including its query string), the browser type (user agent), timings, the structure of the database queries involved (which can include identifiers of records) and whether the request was made by a logged in user (but not which one). The values of query parameters that look like credentials (such as codes, tokens and keys) are replaced before storage, and IP addresses are not included in traces.',
      'legalBasis' => 'We do this based on our legitimate interest in keeping the Site working and fast (<1>GDPR Article 6(1)(f)</1>).',
      'reporting' => 'When a request fails, the reference (trace ID) of its trace is shown in a message, so that you can include it when reporting the problem.',
      'retention' => 'Traces are kept for 14 days and then discarded automatically. They are stored only on our own server, can only be read by the Developer and are not shared with any third party. As individual traces cannot be deleted before they expire, a request to remove them is fulfilled by their expiry.',
    ],
    'optOut' => [
      'heading' => 'Opt Out of Performance Monitoring',
      'intro' => 'You can opt out of performance monitoring at any time using the form below. While you are opted out, no performance traces of your visits are recorded on our server.',
      'cookie' => 'Your choice is remembered in a cookie on your device. Its expiry is renewed each time you open a page of the Site while you are opted out, and clearing your cookies removes your choice.',
      'cookieLongest' => 'The cookie stays on this device for the longest time your browser allows.',
      'cookieExpiry' => 'The cookie stays on this device for the longest time your browser allows, which currently means it expires <1/>.',
      'label' => 'Do not record performance traces of my visits',
      'statusOptedOut' => 'You are currently opted out on this device.',
      'statusNotOptedOut' => 'You are currently not opted out on this device.',
      'saved' => 'Your choice was saved.',
    ],
    'telemetry' => [
      'heading' => 'Telemetri & Statistik',
      'statsCollection' => 'Untuk menaksir kegunaan Bot dan seterusnya memacu keputusan pembangunan (cth. penambahan/pengeluaran suatu ciri), suatu set data yang khusus mengenai Para Perintah dan kegunaannya boleh dikumpulkan ("Telemetri"). Maklumat Telemetri hanya terhad kepada perintah mana dan pilihan apa yang digunakan, dan bilakah penggunaanya, tanpa sebarang maklumat yang boleh mengenal pasti (oleh itu tidak pernah termasuknya ID pelayan atau pengguna, mahupun sebarang nilai yang disediakan pengguna, dan tanpa nama sepenuhnya). Telemetri disimpan selama-lamanya dan statistik yang diterbitkan daripadanya bertujuan untuk dipaparkan dan dikongsikan secara umum dalam bentuk agregat.',
      'telemetryOptOut' => 'Dengan menggunakan Projek, Para Pengguna bersetuju akan pengumpulan Telemetri secara lalainya. Sekiranya seorang Pengguna ingin memilih untuk tidak menyertai pengumpulan Telemetri, dia boleh menunjukkan keutamaannya melalui pilihan yang berkaitan di halaman <1/>.',
    ],
    'cookies' => [
      'heading' => 'Kuki',
      'intro' => 'Kuki ialah fail-fail dengan jumlah data yang kecil. Kuki dihantar ke pelayar anda dari suatu laman sesawang dan disimpan di pemacu keras komputer anda.',
      'disable' => 'Kami menggunakan "kuki" untuk menyimpan maklumat. Anda boleh mengarahkan pelayar anda untuk menolaj kesemua kuki atau untuk menunjukkan apabila suatu kuki sedang dihantar. Walau bagaimanapun, sekiranya anda tidak menerima kuki, anda mungkin tidak boleh menggunakan sesetengah bahagian Laman kami.',
      'optOut' => 'If you opt out of performance monitoring, a cookie remembering your choice is stored on your device for the longest time your browser allows, as its expiry is renewed each time you open a page of the Site.',
      'session' => 'Untuk para pengguna yang sudah log masuk, suatu kuki berterusan digunakan untuk mengingat status log masuk merentasi sesi pelayar selama 30 hari. Sekiranya anda ingin berhenti diingati, anda boleh sama ada log keluar atau pun kosongkan kuki yang ditetapkan oleh Laman kami.',
    ],
    'rights' => [
      'heading' => 'Your Rights',
      'intro' => 'You have the right to ask us for a copy of the personal data we hold about you, to have it corrected or erased, to restrict its processing and to receive it in a portable format. To use these rights, contact us using the methods described at the end of this document.',
      'complaint' => 'You also have the right to lodge a complaint with a data protection supervisory authority, for example in the country where you live or work. The <1>European Data Protection Board</1> lists the authorities of the EU member states.',
    ],
    'objection' => [
      'heading' => 'Right to Object',
      'text' => 'Where we process your personal data based on our legitimate interests, which includes performance monitoring, you have the right to object at any time on grounds relating to your particular situation. You can do so by opting out of performance monitoring (see above), or by contacting us.',
    ],
    'security' => [
      'heading' => 'Keselamatan',
      'noGuarantee' => 'Keselamatan Maklumat Peribadi anda amat penting buat kami, tetapi ingat bahawa tiada kaedah penghantaran melalui Internet, atau kaedah simpanan elektronik, itu selamat 100%. Walaupun kami berusaha untuk menggunakan kaedah boleh guna terima secara komersial untuk melindungi Maklumat Peribadi anda, kami tidak boleh menjamin keselamatan mutlaknya.',
      'httpsCloudFlare' => 'Laman ini mengguna pakai HTTPS menggunakan suit penyulitan TLS moden untuk melindungi kewibawaan dan menjamin pengangkutan data antara pelayar dan Laman kami. Walau bagaimanapun, kami mengguna pakai perkhidmatan Proksi Berbalik CloudFlare, maknanya sesetengah data yang dihantar ke Laman kami melalui pelayan mereka. CloudFlare dikendalikan di bawah <1>polisi privasi</1> mereka yang tersendiri.',
      'breachNotify' => 'Sekiranya berlaku pelanggaran keselamatan, kesemua pengguna akan diberitahu dalam masa 24 jam sejak dapat tahu melalui notis yang dihantar di laman sesawang ini, di balasan yang dihantar oleh Bot, dan melalui pengumuman di pelayan sokongan Discord milik Bot ini.',
    ],
  ],
  'terms' => [
    'heading' => 'Terma & Syarat',
    'license' => 'Kesemua kod sumber Projek disediakan di GitHub sebagaimana adanya, tanpa sebarang jaminan atau tanggungan. Untuk terma lesen yang penuh, sila lihat <1>lesen MIT</1>, yang mana salinannya boleh dijumpai di setiap repositori. Terma yang digariskan di bawah ini diguna pakai bagi versi Projek yang dihoskan oleh Pembangun ("Tika") dan pengehadan yang dikenakan di sini tidak patut diperlakukan sebagai sekatan pada penggunaan kod sumber Projek ini.',
    'noAbuse' => 'Anda tidak boleh menetapkan pengautomatan untuk menjalankan Para Perintah melalui Tika secara berulangan. Bot ini tidak bertujuan untuk digunakan oleh alatan automatik, seperti bot yang lain, atau sebarang perisian lain yang direka untuk meniru aktiviti pengguna betul. Berbanding anda bergantung pada output Bot kami untuk tujuan pengautomatan, lebih baik anda rujuk pendokumenan bahasa pengaturcaraan bot anda mengenai cara untuk menjana dan manipulasi cap masa UNIX.',
    'fuckWeb3' => 'Tika ini tidak patut digunakan untuk menolong proses melatih model AI generatif, mahupun untuk membantu memudahkan sebarang acara dan/atau urus niaga berkaitan token tidak sepiawai ("NFT") atau sebarang bentuk kriptowang (cth. Ethereum, Bitcoin).',
    'accessRevocation' => 'Capaian anda ke Tika ini boleh dibatalkan bagi sebarang sebab (termasuk tiada sebab) atas budi bicara Pembangun. Sebab boleh termasuk, tetapi tidak terhad kepada: pencabulan terma-terma ini, penyalahgunaan ciri-ciri Tika ini yang disengajakan, ancaman keganasan terhadap Pembangun atau mana-mana penyumbang Projek ini, kegunaan Tika bagi tujuan berniat jahat.',
  ],
  'changes' => [
    'heading' => 'Perubahan & Semakan',
    'effectiveFrom' => 'Terma & Syarat dan Polisi Privasi ini, bersama-sama dipanggil "Dokumen", berkuat kuasa mulai tarikh kemas kini terakhirnya dan kekal berkuat kuasa kecuali berhubung dengan sebarang perubahan dalam peruntukannya pada masa hadapan, yang akan berkuat kuasa secara serta merta setelah dimasukkan ke halaman ini.',
    'rightToChange' => 'Kami berhak untuk mengemas kini atau mengubah Dokumen ini pada bila-bila masa dan anda patut semak halaman ini secara berkala. Penggunaan anda secara berterusan pada Projek ini setelah kami memasukkan sebarang pengubahsuaian terhadap Dokumen di halaman ini membentuk perakuan anda mengenai pengubahsuaian tersebut dan persetujuan anda untuk mematuhi dan terikat pada Dokumen yang diubahsuai.',
    'willNotify' => 'If we make any material changes to these Documents, we will notify you by placing a prominent notice on our website, which is shown for up to two weeks after the update (unless you dismiss it earlier), as well as posting an announcement in the Bot\'s Discord support server.',
  ],
  'contact' => [
    'heading' => 'Hubungi Kami',
    'whereToContact' => 'Sekiranya anda mempunyai sebarang soalan mengenai Dokumen ini atau ingin meminta pengeluaran sebarang PII yang kami simpan, sila hubungi kami melalui <1>pelayan Discord milik Bot ini</1> atau menggunakan mana-mana kaedah yang disenaraikan di <3>laman sesawang Pembangun</3>.',
  ],
];
