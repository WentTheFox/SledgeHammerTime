<?php

return [
  'translations' => [
    'title' => 'Fordított Tartalom',
    'text' => 'Ez a projekt önkéntes fordítók és a közösség más tagjai által készített fordításokat tartalmaz. Ezek a fordítások a felhasználók kényelmét szolgálják, és nem mindig teljesen naprakészek. Minden esetben az oldal <1>eredeti nyelvi változata</1> tekintendő hatályosnak.',
  ],
  'lastUpdated' => 'Utóljára frissítve: <1/>',
  'privacy' => [
    'heading' => 'Adatvédelmi irányelvek',
    'operator' => '<0/> (továbbiakban "mi", "miénk" vagy "Fejlesztő") üzemelteti a HammerTime weboldalt (továbbiakban "Webhely") és a HammerTimeBotot (továbbiakban "Bot" vagy "Alkalmazás"), együttesen a HammerTime Projektet (továbbiakban "Projekt"). Ez az oldal tájékoztatja Önt a Projekt felhasználóitól ("Ön", "Felhasználó", vagy együttesen "Felhasználók") kapott Személyes Adatok gyűjtésére, felhasználására és közzétételére vonatkozó irányelveinkről.',
    'notAffiliated' => 'Bár a "HammerTime" név ("Projektnév") a Discord, Inc. ("Discord")<1/> korábbi "Hammer & Chisel" nevéből származik, a Projekt semmilyen módon vagy formában nem kötődik a Discordhoz, sem M.C. Hammerhez, akinek a dalában<3/> ez a kifejezés kiemelkedően szerepel. A Fejlesztő nem rendelkezik a Projektnévre vonatkozó védjeggyel vagy szerzői joggal.',
    'infoCollection' => [
      'heading' => 'Információgyűjtés és -felhasználás',
      'pii' => 'A Projekt használata során nem kérjük és nem is ösztönözzük Önt arra, hogy olyan személyazonosításra alkalmas információkat ("PII", "Személyes adatok") adjon meg nekünk, amelyek alapján Önt, mint személyt, azonosítani lehetne. A személyes adatok közé tartozhatnak többek között: az Ön neve, születési dátuma, személyazonosító okmány száma, tartózkodási helye, telefonszáma.',
      'auth' => 'A bejelentkezés a Discord OAuth 2 API ("API") segítségével történik, amely szintén HTTPS használatával biztosított. Az OAuth-hitelesítési folyamat során a Webhely nem kapja meg a felhasználónevet vagy jelszót, csak egy tokent, amely az API segítségével a felhasználó személyazonosságának ellenőrzésére használható. Gyorsasági okokból az API által biztosított alapvető információkat (felhasználói azonosító, aktuális felhasználónév, megjelenített név, avatár link) helyben tároljuk.',
      'linkedAccounts' => [
        'heading' => 'Összekapcsolt fiókok.',
        'text' => 'Crowdin és GitHub fiókokat is összekapcsolhatsz a HammerTime fiókoddal. Crowdin fiók esetén tároljuk a felhasználói azonosítódat, a felhasználónevedet, a teljes nevedet, a profilképed linkjét, valamint a Crowdin által részünkre kiadott hozzáférési tokeneket titkosítva. GitHub fiók esetén csak a nyilvános profilodat olvassuk, és a felhasználói azonosítódat, a felhasználónevedet és a megjelenített nevedet tároljuk, amelyeket naponta frissítünk. GitHub hozzáférési tokent nem őrzünk meg, a GitHub fiók leválasztásakor pedig ezeket az adatokat töröljük.',
      ],
      'publicCredits' => [
        'heading' => 'Nyilvános elismerések.',
        'text' => 'Az Oldal feltünteti azokat, akik fordítással vagy kóddal járultak hozzá a Projekthez, megjelenítve a nevüket, a profilképüket és a Crowdin vagy GitHub profiljukra mutató linket. A fordítók a profiloldalukon módosíthatják vagy elrejthetik, ahogyan szerepelnek. A kóddal közreműködők velünk kapcsolatba lépve kérhetik a megjelenésük módosítását vagy eltávolítását, mivel a GitHub fiók leválasztása nem távolítja el őket a listából.',
      ],
      'avatars' => [
        'heading' => 'Profilképek.',
        'text' => 'Az Oldalon megjelenő profilképek közvetlenül az őket tároló szolgáltatásoktól töltődnek be: Discord, Crowdin, GitHub, Gravatar és Libravatar. A megjelenítésükhöz a böngésződ csatlakozik ezekhez a szolgáltatásokhoz, amelyek így megkapják az IP-címedet és a böngésződ adatait, és azokat a saját adatvédelmi szabályzatuk szerint kezelik.',
      ],
      'removal' => 'Ezek az információk nem kerülnek automatikusan eltávolításra az adatbázisunkból amikor Ön deaktiválja a Discord fiókját, ezért mindenképpen vegye fel velünk a kapcsolatot, ha szeretné, hogy az adataidat eltávolítsuk.',
    ],
    'logData' => [
      'heading' => 'Naplóadatok',
      'browserInfo' => 'Gyűjtjük azokat az információkat, amelyeket az Ön böngészője küld, amikor meglátogatja a Webhelyünket ("Naplóadatok"). Ezek a Naplóadatok olyan információkat tartalmazhatnak, mint a számítógép IP-címe, operációs rendszere, böngésző típusa, böngésző verziója, a Webhelyünk meglátogatott oldalai, a látogatás időpontja és dátuma.',
      'thirdParty' => 'Ezeket a naplóadatokat csak a szerverünkön tároljuk, és nem osztjuk meg harmadik féllel. A naplóadatokat diagnosztikai célokra használjuk, és kifejezett kérés esetén megosztjuk a hatósági szervekkel. Az adatokat legfeljebb 14 napig tároljuk, mielőtt megsemmisítjük.',
      'debugging' => 'A Bot a Discord kliensen keresztül interakciókat fogadhat a Felhasználóktól, amelyek magukban foglalják a slash parancsokat és a környezeti menü parancsaokat (továbbiakban "Művelet", "Parancs", vagy együttesen "Parancsok"). A slash parancsok ezen felül a Felhasználó által megadott strukturált kulcs-érték párokkal (továbbiakban "Paraméterek") is végrehajthatók. A Bot hibakeresési célokra rögzíti a Parancsok végrehajtását, nevezetesen: a Parancsot végrehajtó Felhasználó Discord felhasználónevét és Snowflake azonosítóját (továbbiakban "ID"), a Parancs nevét (beleértve az összes Paramétert) és annak a szervernek az ID-ját, amelyen a Parancsot végrehajtották. Ezeket az adatokat a Projekt szerverén legfeljebb 30 napig tároljuk, és csak a Fejlesztő számára hozzáférhetőek.',
      'noPii' => 'A parancsok végrehajtásakor kerülje a személyes adatok megadását. Egyes információk továbbra is megmaradhatnak az Alkalmazás naplójában, ezért kérjük, ha beavatkozásunkra van szükség, értesítsen minket a jelen dokumentum végén leírt módszerek egyikén.',
    ],
    'performance' => [
      'heading' => 'Teljesítményfigyelés',
      'intro' => 'A hibák és a lassú oldalak megtalálása érdekében teljesítménynyomokat rögzítünk: rövid feljegyzéseket arról, hogyan lett kezelve egy, a Webhelyre irányuló kérés.',
      'serverTraces' => 'A Webhelyre irányuló kérés nyoma tartalmazza a lekért oldal címét (a lekérdezési karakterlánccal együtt), a böngésző típusát (user agent), az időzítéseket, az érintett adatbázis-lekérdezések szerkezetét (amely rekordazonosítókat is tartalmazhat), valamint azt, hogy a kérést bejelentkezett felhasználó küldte-e (de azt nem, hogy melyik). A hitelesítő adatokra emlékeztető lekérdezési paraméterek értékei (például kódok, tokenek és kulcsok) tárolás előtt le lesznek cserélve, az IP-címek pedig nem szerepelnek a nyomokban.',
      'legalBasis' => 'Ezt a Webhely működésének és gyorsaságának fenntartásához fűződő jogos érdekünk alapján tesszük (<1>GDPR 6. cikk (1) bekezdés f) pont</1>).',
      'reporting' => 'Ha egy kérés sikertelen, a nyomának hivatkozási azonosítója (trace ID) megjelenik egy üzenetben, hogy a probléma jelentésekor megadhassa.',
      'retention' => 'A nyomokat 14 napig őrizzük, majd automatikusan töröljük. Kizárólag a saját szerverünkön tároljuk őket, csak a Fejlesztő olvashatja őket, és nem osztjuk meg harmadik féllel. Mivel az egyes nyomok a lejáratuk előtt nem törölhetők, a törlésükre irányuló kérést a nyomok lejárata teljesíti.',
    ],
    'optOut' => [
      'heading' => 'A teljesítményfigyelés kikapcsolása',
      'intro' => 'A teljesítményfigyelést bármikor kikapcsolhatja az alábbi űrlap segítségével. Amíg a figyelés ki van kapcsolva, a látogatásairól nem rögzítünk teljesítménynyomokat a szerverünkön.',
      'cookie' => 'A választását egy süti őrzi az eszközén. A süti lejárata minden alkalommal megújul, amikor a Webhely egy oldalát megnyitja, miközben a figyelés ki van kapcsolva, a sütik törlése pedig törli a választását.',
      'cookieLongest' => 'A süti a böngészője által engedélyezett leghosszabb ideig marad ezen az eszközön.',
      'cookieExpiry' => 'A süti a böngészője által engedélyezett leghosszabb ideig marad ezen az eszközön, ami jelenleg azt jelenti, hogy <1/> jár le.',
      'label' => 'Ne rögzítsenek teljesítménynyomokat a látogatásaimról',
      'statusOptedOut' => 'Ezen az eszközön jelenleg ki van kapcsolva a teljesítményfigyelés.',
      'statusNotOptedOut' => 'Ezen az eszközön jelenleg be van kapcsolva a teljesítményfigyelés.',
      'saved' => 'A választása el lett mentve.',
    ],
    'telemetry' => [
      'heading' => 'Telemetria és statisztikák',
      'statsCollection' => 'A bot használatának felmérése és ezáltal a fejlesztési döntések (pl. a funkciók hozzáadása/eltávolítása) segítése érdekében a parancsokról és azok használatáról meghatározott adatok kerülhetnek gyűjtésre ("Telemetria"). A Telemetriai információk arra korlátozódnak, hogy melyik parancsot és opciót használták, illetve mikor használták, bármiféle azonosító információ nélkül (ezért soha nem tartalmaznak szerver- vagy felhasználói ID-t, sem a felhasználó által megadott értékeket, és teljesen anonimak). A telemetriát korlátlan ideig tároljuk, és a belőle származó statisztikákat összesített formában kívánjuk megjeleníteni és nyilvánosan megosztani.',
      'telemetryOptOut' => 'A Projekt használatával a Felhasználók alapértelmezetten beleegyeznek a Telemetria gyűjtésébe. Ha a Felhasználó nem kíván hozzájárnulni a Telemetria gyűjtéséhez, akkor a <1/> oldalon található megfelelő opcióval jelezheti ezt.',
    ],
    'cookies' => [
      'heading' => 'Sütik',
      'intro' => 'A sütik kis mennyiségű adatot tartalmazó fájlok. A sütiket egy weboldal küldi el az Ön böngészőjének, és a számítógépe merevlemezén vanna tárolva.',
      'disable' => 'A "sütiket" információ megőrzésére használjuk. Ön utasíthatja böngészőjét, hogy utasítsa el az összes sütit, vagy jelezze, ha mi sütit küldünk. Viszont, ha nem fogadja el a sütiket, előfordulhat, hogy nem tudja használni Webhely egyes részeit.',
      'optOut' => 'Ha kikapcsolja a teljesítményfigyelést, a választását megjegyző sütit a böngészője által engedélyezett leghosszabb ideig tároljuk az eszközén, mivel a lejárata megújul, valahányszor megnyitja a Webhely egy oldalát.',
      'session' => 'Bejelentkezett felhasználók számára egy maradandó süti segítségével 30 napig megjegyzésre kerül a bejelentkezett státusz a böngésző munkamenetek között. Ha nem szeretne bejeletkezve maradni, akkor kijelentkezhet, vagy törölheti a Webhelyünk által beállított sütiket.',
    ],
    'rights' => [
      'heading' => 'Az Ön jogai',
      'intro' => 'Jogában áll tőlünk másolatot kérni az Önről tárolt személyes adatokról, kérni azok helyesbítését vagy törlését, korlátozni azok kezelését, és hordozható formátumban megkapni azokat. Ezen jogai gyakorlásához vegye fel velünk a kapcsolatot a jelen dokumentum végén leírt módokon.',
      'complaint' => 'Jogában áll továbbá panaszt benyújtani egy adatvédelmi felügyeleti hatósághoz, például a lakóhelye vagy munkahelye szerinti országban. Az <1>Európai Adatvédelmi Testület</1> felsorolja az uniós tagállamok hatóságait.',
    ],
    'objection' => [
      'heading' => 'Tiltakozáshoz való jog',
      'text' => 'Ha a személyes adatait jogos érdekeink alapján kezeljük, amelybe a teljesítményfigyelés is beletartozik, Önnek joga van bármikor tiltakozni a saját helyzetével kapcsolatos okokból. Ezt a teljesítményfigyelés kikapcsolásával (lásd fent) vagy velünk való kapcsolatfelvétellel teheti meg.',
    ],
    'security' => [
      'heading' => 'Biztonság',
      'noGuarantee' => 'Személyes adatainak biztonsága fontos számunkra, de ne feledje, hogy egyetlen, az interneten keresztül történő továbbítási vagy elektronikus tárolási módszer sem 100%-ig biztonságos. Bár törekszünk arra, hogy kereskedelmi szempontból elfogadható eszközöket alkalmazzunk az Ön Személyes adatainak védelme érdekében, nem tudjuk garantálni azok abszolút biztonságát.',
      'httpsCloudFlare' => 'A Webhely HTTPS-t használ, amely modern TLS titkosítással védi a böngésző és a Webhely közötti adatátvitel integritását és biztonságos szállítását. Ugyanakkor a CloudFlare fordított proxy szolgáltatását használjuk, ami azt jelenti, hogy a Webhelyünkre küldött adatok egy része az ő szervereiken halad át. A CloudFlare saját <1>adatvédelmi irányelvek</1> alapján működik.',
      'breachNotify' => 'Biztonsági incidens esetén minden felhasználó a felfedezéstől számított 24 órán belül értesítést kap a weboldalon közzétett értesítésben, a Bot által közzétett válaszokban és a Bot Discord támogatási szerverén közzétett bejelentésen keresztül.',
    ],
  ],
  'terms' => [
    'heading' => 'Általános Szerződési Feltételek',
    'license' => 'A Projekt teljes forráskódja a GitHubon található, ahogy van, mindenféle garancia vagy felelősség nélkül. A teljes licencfeltételekér lásd az <1>MIT licencet</1>, amelynek egy példánya megtalálható az egyes repository-kban. Az alábbiakban ismertetett feltételek a Projektnek a Fejlesztő által üzemeltetett változatára ("Példány") vonatkoznak, és az abban foglalt korlátozások nem tekinthetők a Projekt forráskódjának felhasználására vonatkozó korlátozásoknak.',
    'noAbuse' => 'Nem állíthat be automatizálásokat a Parancsok ismételt futtatására a Példányon keresztül. Ez a Bot nem arra szolgál, hogy automatizált eszközök, például más botok vagy más, a valós felhasználói tevékenység utánzására szolgáló szoftverek használják. Ahelyett, hogy automatizálási célokból a Botunk kimenetére hagyatkozna, kérjük, hivatkozzon a botja által használt programozási nyelv dokumentációjára a UNIX időbélyegek generálását és manipulálását illetően.',
    'fuckWeb3' => 'Ez a Példány nem használható a generatív mesterséges intelligencia (AI) modellek képzési folyamatának támogatására, sem pedig a nem-fungible tokenekkel ("NFT-k") vagy a kriptovaluták bármely formájával (pl. Ethereum, Bitcoin) kapcsolatos események és/vagy tranzakciók elősegítésére.',
    'accessRevocation' => 'Az Ön hozzáférése a Példányhoz a Fejlesztő belátása szerint bármilyen okból (vagy akár ok nélküli is) visszavonható. A lehetésges okok közé tartozhat többek között: a jelen feltételek megsértése, a Példány funkcióival való szándékos visszaélés, a Fejlesztő vagy a Projekt bármely közreműködője elleni erőszakos fenyegetés, a Példány rosszindulatú célokra való használata.',
  ],
  'changes' => [
    'heading' => 'Változások és újabb verziók',
    'effectiveFrom' => 'Az Általános Szerződési Feltételek és az Adatvédelmi irányelvek, együttesen "Dokumentumok", az utolsó frissítésük időpontjától érvényesek, és továbbra is hatályban maradnak, kivéve a rendelkezések jövőbeni módosításait, amelyek az ezen az oldalon történő közzétételt követően azonnal hatályba lépnek.',
    'rightToChange' => 'Fenntartjuk a jogot, hogy ezeket a Dokumentumokat bármikor frissítsük vagy módosítsuk, ezért rendszeresen ellenőrizze ezt az oldalt. A Projekt további használata azt követően, hogy a Dokumentumok bármely módosítását közzétesszük ezen az oldalon, a módosítások tudomásul vételének, valamint a módosított Dokumentumok betartásához való hozzájárulásának minősül.',
    'willNotify' => 'Ha a jelen Dokumentumokat érdemben módosítjuk, erről a weboldalunkon elhelyezett jól látható értesítéssel tájékoztatjuk Önt, amely a frissítés után legfeljebb két hétig látható (hacsak korábban el nem tünteti), valamint a Bot Discord támogatói szerverén közzétett bejelentéssel.',
  ],
  'contact' => [
    'heading' => 'Kapcsolatfelvétel',
    'whereToContact' => 'Ha bármilyen kérdése van ezekkel a Dokumentumokkal kapcsolatban, vagy kérni szeretné az általunk tárolt PII eltávolítását, kérjük, lépjen kapcsolatba velünk <1>a Bot Discord szerverén</1> keresztül vagy a <3>Fejlesztő weboldalán</3> felsorolt módszerek bármelyikén.',
  ],
];
