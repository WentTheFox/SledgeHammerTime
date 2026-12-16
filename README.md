<h1>HammerTime <a title="Crowdin" target="_blank" href="https://crowdin.com/project/sledgehammertime"><img src="https://badges.crowdin.net/sledgehammertime/localized.svg" alt=""></a></h1>

I discovered [DiscordTimeStamper] through [this Reddit post] and immediately knew this could be turned into a website,
so here it is.

[discordtimestamper]: https://github.com/TimeTravelPenguin/DiscordTimeStamper/

[this reddit post]: https://www.reddit.com/r/discordapp/comments/oiv86b/i_made_a_tool_to_make_timestamps_for_discord/

This project is not affiliated with Discord in any way shape or form.

Application logo based on [Hammer] by John Caserta from [Noun Project] (CC BY 3.0)

[Hammer]: https://dereferer.me/?https://thenounproject.com/icon/hammer-1306/
[Noun Project]: https://thenounproject.com/browse/icons/term/hammer/

## Translation

New language contributions are welcome! They are handled through [Crowdin]. If you don't see your language listed,
[join our Discord server] and ask for your language to be added to the project in the [#translator-signup] channel. You
will be given the Translator role and granted access to a language-specific channel for further discussion. This is
necessary so that when new translations are needed for any potential new site features, I have an easy way to reach
everyone at once.

[crowdin]: https://crowdin.com/project/sledgehammertime

[join our discord server]: https://hammertime.cyou/discord

[#translator-signup]: https://discord.com/channels/952258283882819595/952292965211074650

English and Hungarian translations have been included, so no translators will be needed for these two languages.

### Plurals

Crowdin doesn't give you a separate input box for each plural form. Text that changes with a number is one string, with
all of its forms written inside it using the [ICU message format]. An English string looks like this:

```
{count, plural, one {# day} other {# days}}
```

- `count` is the name of the number, and `plural` says that the text depends on it. Don't translate or rename either.
- `one` and `other` are plural categories. Don't translate these words, only the text inside the `{}` after each.
- `#` is replaced with the number itself. You can move it within a form to wherever it reads naturally.

**Your translation needs the categories your language uses, which may not be the ones English uses.** Look up your
language in the [CLDR plural rules] (the "cardinal" rows) to see which of `zero`, `one`, `two`, `few`, `many` and
`other` it has and which numbers fall into each, then add or remove forms to match. `other` is always required.
The same string in a few languages:

```
Japanese:  {count, plural, other {#日}}
Hungarian: {count, plural, one {# nap} other {# nap}}
Russian:   {count, plural, one {# день} few {# дня} many {# дней} other {# дней}}
```

A few things that are easy to miss:

- `one` doesn't always mean exactly 1. In Russian it also covers 21, 31, 101 and so on, so keep the `#` in it instead
  of writing out "1", even if the English text leaves the number out.
- In longer strings the whole sentence is often repeated in each form. Translate every copy, including any words
  outside of the number that have to agree with it.
- Every `{` needs a matching `}`. If you copy the source into the editor and change only the text inside the forms,
  the structure will stay intact.

If you're not sure about a string, leave a comment on it in Crowdin or ask in your language's Discord channel.

[icu message format]: https://unicode-org.github.io/icu/userguide/format_parse/messages/

[cldr plural rules]: https://www.unicode.org/cldr/charts/latest/supplemental/language_plural_rules.html

### Credits

- 🇸🇦 Arabic
  - [hello578205cd-ar](https://crowdin.com/profile/hello578205cd-ar)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
  - [yn](https://crowdin.com/profile/user99)
- 🇧🇬 Bulgarian
  - [Alexander](https://crowdin.com/profile/Mr.Shad)
  - [Rxshi](https://crowdin.com/profile/Rxshi)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
- Catalan
  - [Casper](https://crowdin.com/profile/JajarGG)
  - [Jordi.jeje](https://crowdin.com/profile/jordi.jeje)
  - [LAU Regi](https://crowdin.com/profile/Bala_de_plata)
  - [RGD](https://crowdin.com/profile/Rexitacio)
  - [Sr_Crix](https://crowdin.com/profile/Sr_Crix)
  - [sware](https://crowdin.com/profile/sware)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
  - [wid32xp wid](https://crowdin.com/profile/wind32xp)
- 🇨🇳 Chinese Simplified
  - [Chenyu Wang](https://crowdin.com/profile/w11039685)
  - [CPYW_7226](https://crowdin.com/profile/CPYW_7226)
  - [Faer Yili](https://crowdin.com/profile/yilifaer)
  - [FTVTC\_ Alex.`](https://crowdin.com/profile/htcqqcomm)
  - [Hoshub](https://crowdin.com/profile/Hoshub)
  - [Jack Batele](https://crowdin.com/profile/BateleJack)
  - [Toth.](https://crowdin.com/profile/Toth.)
  - [User670](https://crowdin.com/profile/User670)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
  - [xianxiaojiu](https://crowdin.com/profile/xianxiaojiu)
  - [姓甚名谁](https://crowdin.com/profile/febilly)
  - [正阳](https://crowdin.com/profile/zhengyang3552)
- 🇹🇼 Chinese Traditional
  - [I-Hsun Hsieh (Ian)](https://crowdin.com/profile/ianhsieh2008)
  - [ms.investigator](https://crowdin.com/profile/ms.)
  - [notlin4](https://crowdin.com/profile/notlin4)
  - [sfgbfdce](https://crowdin.com/profile/3582452209)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
  - [呂宥廷](https://crowdin.com/profile/avery11111102)
  - [煇煇](https://crowdin.com/profile/huihuila)
  - [神風神鵝 エホバ神魔狼](https://crowdin.com/profile/lalauya1122)
- 🇭🇷 Croatian
  - [Almost Sapro](https://crowdin.com/profile/notsapro)
  - [net-tech-](https://crowdin.com/profile/net-tech-)
  - [tovhov](https://crowdin.com/profile/tovhov)
  - [Volvone](https://github.com/volvone)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
- 🇨🇿 Czech
  - [Blurplix](https://crowdin.com/profile/Blurplix)
  - [Daniel5769](https://crowdin.com/profile/Daniel5769)
  - [itsradek](https://crowdin.com/profile/itsradek)
  - [Keša mot](https://crowdin.com/profile/kesamott.6534)
  - [klauny](https://crowdin.com/profile/klauny)
  - [O5](https://crowdin.com/profile/O5)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
  - [イーテルニティ ☄️](https://crowdin.com/profile/Ethxrnity)
- 🇩🇰 Danish
  - [James M. “Slippin jimmy” Mcgill](https://crowdin.com/profile/LargoEmbargo)
  - [jovictasor](https://crowdin.com/profile/jovictasor)
  - [Lennart Christiansen](https://crowdin.com/profile/LennartChristiansen)
  - [Lucas](https://crowdin.com/profile/LucasFromDK)
  - [MikeyDK](https://crowdin.com/profile/MikeyDK)
  - [Nicklas Plum](https://crowdin.com/profile/mastermustachejp)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
- 🇳🇱 Dutch
  - [🐧 Nico](https://crowdin.com/profile/nico_everywhere)
  - [1soldier1pro1](https://crowdin.com/profile/1soldier1pro1)
  - [daniël Groothuis](https://crowdin.com/profile/duscrafter)
  - [ejenenenenenenenen](https://crowdin.com/profile/ejenenenenenenenen)
  - [Eppes4](https://crowdin.com/profile/Eppes4)
  - [ft Wenn](https://crowdin.com/profile/ftwenn93)
  - [Headspike](https://crowdin.com/profile/Headspike)
  - [Jesse](https://github.com/Jessuhh)
  - [MadLad255](https://crowdin.com/profile/MadLad255)
  - [Michael Scott](https://crowdin.com/profile/michaelscottplayvalley)
  - [Naamloos_NL](https://crowdin.com/profile/Naamloos_NL)
  - [Riinku](https://crowdin.com/profile/Riinku)
  - [Rohan](https://crowdin.com/profile/SirRohan)
  - [Senna](https://crowdin.com/profile/Poseidon281)
  - [SixieP](https://crowdin.com/profile/SixieP)
  - [TheSatanicFlame](https://crowdin.com/profile/TheSatanicFlame)
  - [Thomanski](https://crowdin.com/profile/Thomanski)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
- 🇬🇧 English, United Kingdom: [WentTheFox](https://crowdin.com/profile/WentTheFox)
- Esperanto
  - [Rémi Simonnin](https://crowdin.com/profile/remsoff)
  - [Stela Verd](https://crowdin.com/profile/Verdstela)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
- 🇫🇮 Finnish
  - [Cookie](https://crowdin.com/profile/cookiethegamer33)
  - [dame da ne dame you dame dame yo](https://crowdin.com/profile/hibutima3)
  - [Deadly dead](https://crowdin.com/profile/cricribebe)
  - [John Wick](https://crowdin.com/profile/jw6942460)
  - [nicohele](https://crowdin.com/profile/nicohele)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
- 🇫🇷 French
  - [Alex6](https://crowdin.com/profile/Alex6_)
  - [Alexander](https://crowdin.com/profile/Mr.Shad)
  - [alexandre fergani](https://crowdin.com/profile/a.fergani91)
  - [Angel_bzh](https://crowdin.com/profile/Angel_bzh)
  - [Arthur LUCAS](https://crowdin.com/profile/ablasters1)
  - [Biscotte](https://crowdin.com/profile/Ilovelinux68)
  - [Charlie Quignion](https://crowdin.com/profile/j.h.pro)
  - [Cookie Kiro](https://crowdin.com/profile/Cookikui)
  - [Dylan Delobel](https://crowdin.com/profile/DylanDelobel)
  - [Hugo Castino](https://crowdin.com/profile/HugoCastino)
  - [HumainAbsurde](https://crowdin.com/profile/humain)
  - [ImTheSpyke](https://crowdin.com/profile/ImTheSpyke)
  - [Kyaz](https://crowdin.com/profile/09kyaz)
  - [Linconuto DewishVersionNul](https://crowdin.com/profile/Mermourde)
  - [M4gicalCat](https://crowdin.com/profile/M4gicalCat)
  - [Malalia Mimi](https://crowdin.com/profile/MialyMusic)
  - [mifi127 \_](https://crowdin.com/profile/mifi127)
  - [Narzaal](https://crowdin.com/profile/Narzaal)
  - [Nathan LAX](https://crowdin.com/profile/nathanfurry-neku)
  - [Ouiouibaguette](https://crowdin.com/profile/Ouiouibaguette)
  - [Quent12b0](https://crowdin.com/profile/Quent12b0)
  - [Rosaa Litaa](https://crowdin.com/profile/Rosaalita)
  - [sivelswhy](https://crowdin.com/profile/sivelswhy)
  - [Théo Navas](https://crowdin.com/profile/GrifGrif)
  - [ValouFCH](https://crowdin.com/profile/ValouFCH)
  - [Veivneorul](https://crowdin.com/profile/Veivneorul)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
  - [XXL Steve](https://crowdin.com/profile/XXL_Steve)
- 🇩🇪 German
  - [Ben](https://crowdin.com/profile/ben.0105)
  - [Carlos Diener](https://crowdin.com/profile/carlos.diener)
  - [Fabian](https://crowdin.com/profile/Fabi254)
  - [Fabian9799](https://crowdin.com/profile/Fabian9799)
  - [gsgsgdggfd](https://crowdin.com/profile/gsgsgdggfd)
  - [J. Ratiopharm](https://crowdin.com/profile/Ratiopharm)
  - [Julius Geiger](https://crowdin.com/profile/julix00)
  - [Leo](https://crowdin.com/profile/35klxo)
  - [lukas koeppe](https://crowdin.com/profile/Lukas_k)
  - [Martin Plewa](https://crowdin.com/profile/Nitram4392)
  - [Steallight](https://crowdin.com/profile/Steallight)
  - [TakeOffToLand](https://crowdin.com/profile/TakeOffToLand)
  - [The Robot](https://crowdin.com/profile/therobot)
  - [TheOnlyRAK](https://crowdin.com/profile/TheOnlyRAK)
  - [Tluxxa](https://crowdin.com/profile/Tluxxa)
  - [WennLenn](https://crowdin.com/profile/WennLenn)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
- 🇬🇷 Greek
  - [Belle Bernice](https://crowdin.com/profile/BelleBernice)
  - [dx4](https://crowdin.com/profile/dx4)
  - [MrCoookie](https://crowdin.com/profile/MrCoookie)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
- 🇮🇱 Hebrew
  - [Amit Cohen](https://crowdin.com/profile/ZeRealOne)
  - [Arthur](https://crowdin.com/profile/DuperKnight)
  - [didli789](https://crowdin.com/profile/didli789)
  - [Ipokin](https://crowdin.com/profile/Ipokin)
  - [LiadProtop](https://crowdin.com/profile/liadgreen1970)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
  - [Zeru](https://crowdin.com/profile/ZeruGames)
- 🇮🇳 Hindi
  - [Balajiasli](https://crowdin.com/profile/Balajiasli)
  - [Natzu](https://crowdin.com/profile/natieon)
  - [Premium Global](https://crowdin.com/profile/premium.global.co)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
- 🇭🇺 Hungarian: [WentTheFox](https://crowdin.com/profile/WentTheFox)
- 🇮🇩 Indonesian
  - [Jckcr](https://github.com/Jckcr)
  - [Nina](https://crowdin.com/profile/krasnova.nina27)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
- 🇮🇹 Italian
  - [Alessandro Tenace](https://crowdin.com/profile/alessandrotenace123)
  - [Claudiocli](https://crowdin.com/profile/Claudiocli)
  - [Jojo](https://crowdin.com/profile/Jojo936-creator)
  - [Lory Pelli](https://github.com/lorypelli)
  - [Spisp](https://crowdin.com/profile/Spisp)
  - [Tomi Adekoya](https://crowdin.com/profile/tomiadekoya23)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
- 🇯🇵 Japanese
  - [eai04191](https://crowdin.com/profile/eai04191)
  - [find](https://crowdin.com/profile/undefined9651)
  - [land Ghusy](https://crowdin.com/profile/ghusyland)
  - [ms.investigator](https://crowdin.com/profile/ms.)
  - [Müller857](https://crowdin.com/profile/Meuller857)
  - [Phrygia](https://github.com/sjkim04)
  - [sakana](https://crowdin.com/profile/sakana0580)
  - [Shiny4649](https://crowdin.com/profile/Shiny4649)
  - [TheOnlyRAK](https://crowdin.com/profile/TheOnlyRAK)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
  - [ちあたん](https://crowdin.com/profile/chiatan1006)
  - [ゆううゆ](https://crowdin.com/profile/yuuuyu)
- 🇰🇷 Korean
  - [@v1sion](https://crowdin.com/profile/YHS-Sec)
  - [Appie](https://crowdin.com/profile/Appie_0)
  - [AwayFrom-Keyboard](https://crowdin.com/profile/AwayFrom-Keyboard)
  - [Bin](https://crowdin.com/profile/cheesepickle12345678)
  - [Dicomu](https://crowdin.com/profile/Dicomu)
  - [Drawingpasu](https://crowdin.com/profile/Drawingpasu)
  - [haav](https://crowdin.com/profile/haav)
  - [Hweesang W.](https://crowdin.com/profile/hwswoo)
  - [Junny1219](https://crowdin.com/profile/Junny1219)
  - [Nomu Ako](https://crowdin.com/profile/irisfernwyn)
  - [Phrygia](https://github.com/sjkim04)
  - [pinedapple (pinedapple)](https://crowdin.com/profile/jayden0108lee)
  - [Sehoon Park](https://crowdin.com/profile/sehoon.sese)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
  - [zwxoz](https://crowdin.com/profile/zwxoz)
  - [공백](https://crowdin.com/profile/whiteblankzero)
  - [미르냥](https://crowdin.com/profile/Mirnyang)
  - [서민석](https://crowdin.com/profile/seominseok001)
  - [파인애플](https://crowdin.com/profile/pineapple10)
- 🇱🇻 Latvian
  - [Casper](https://crowdin.com/profile/JajarGG)
  - [Haralds R](https://crowdin.com/profile/haralds.re)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
- 🇱🇹 Lithuanian
  - [adome595](https://crowdin.com/profile/adome595)
  - [Seenoc](https://crowdin.com/profile/Seenoc)
  - [tayloryte](https://crowdin.com/profile/tayloryte)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
- 🇲🇾 Malay
  - [Nurul Azeera Hidayah Muhammad Nur Hidayat Yasuyoshi (MNH48)](https://crowdin.com/profile/mnh48)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
- Mongolian
  - [MerlinsBeard](https://crowdin.com/profile/MerlinsBeard)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
- 🇳🇴 Norwegian
  - [Hvalomi](https://crowdin.com/profile/hvalomi)
  - [Ivy Wilson](https://crowdin.com/profile/zach.lawnmower)
  - [Joakim Ødegaard](https://crowdin.com/profile/joakim.od)
  - [Marthine Maurlia](https://crowdin.com/profile/Angellonn)
  - [Phillip Rødseth](https://crowdin.com/profile/philliphatrod)
  - [Sverre Strømodden Jerstad](https://crowdin.com/profile/sverrejerstad)
  - [Thor](https://crowdin.com/profile/thorarne94)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
- 🇮🇷 Persian
  - [Mohammad Safa Gray](https://crowdin.com/profile/DeadMarco)
  - [Not so nice potato](https://crowdin.com/profile/regimanhj)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
- 🇵🇱 Polish
  - [770skiyt](https://crowdin.com/profile/770skiyt)
  - [A O](https://crowdin.com/profile/TendoHydro)
  - [Aenrot Guile](https://crowdin.com/profile/aenriot)
  - [Aleksandra](https://crowdin.com/profile/Alexyy05)
  - [AlpacaMan](https://crowdin.com/profile/Alpaca_Man)
  - [Bartek Koszutowski](https://crowdin.com/profile/koszutowski.bartek)
  - [kaczuszki są najlepsze!](https://crowdin.com/profile/ToMacMa)
  - [lord _filip](https://crowdin.com/profile/filipnedza2009)
  - [Luna A](https://crowdin.com/profile/LumiKitten)
  - [meeekos](https://crowdin.com/profile/meeekos)
  - [MinerPL](https://github.com/minerpl)
  - [Oskarinnio Games](https://crowdin.com/profile/oskarinnio)
  - [Pawe_\_](https://crowdin.com/profile/Pawe__)
  - [Piotr G.](https://crowdin.com/profile/ekidoxx)
  - [stha](https://crowdin.com/profile/sthakrk)
  - [sz3fxx](https://crowdin.com/profile/sz3fxx)
  - [Taki sobie Krzak Internetowy](https://crowdin.com/profile/krzak.bushowski)
  - [Versus](https://crowdin.com/profile/Versus41)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
  - [Wojciech Marzec](https://crowdin.com/profile/C.Ezra.M)
- 🇵🇹 Portuguese
  - [ً](https://crowdin.com/profile/buckshot-)
  - [Arthur](https://crowdin.com/profile/DuperKnight)
  - [Casper](https://crowdin.com/profile/JajarGG)
  - [Dino Poeta](https://crowdin.com/profile/ItsDino_593)
  - [Erik](https://crowdin.com/profile/eriktradutor)
  - [jessePKMNbr](https://crowdin.com/profile/jessePKMN)
  - [Marcos](https://crowdin.com/profile/marcos.pqueirozz)
  - [Samir Simoes](https://crowdin.com/profile/Kazenca)
  - [Tiago](https://crowdin.com/profile/DemiCool)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
- 🇧🇷 Portuguese, Brazilian
  - [Allan Poubel (The Poubel)](https://crowdin.com/profile/allanpoubel)
  - [Allef Adolpho Hawatt de Moraes](https://crowdin.com/profile/twofrags)
  - [Allef Moraes](https://crowdin.com/profile/allef.moraes)
  - [anxiety_y3](https://crowdin.com/profile/Diguu_0)
  - [Astro Ph_77](https://crowdin.com/profile/astroph.707)
  - [Chris](https://crowdin.com/profile/Chrisdbhr)
  - [Eduardo](https://crowdin.com/profile/Nirewen)
  - [Erik](https://crowdin.com/profile/eriktradutor)
  - [Felipe Augusto](https://crowdin.com/profile/Oyaku)
  - [Flavio Bonacordi](https://crowdin.com/profile/CrazySpy)
  - [glitcheus.maximus](https://crowdin.com/profile/glitcheus.maximus)
  - [Henrique Wallace Novais Silva](https://crowdin.com/profile/henriquewgamer)
  - [leo0six](https://crowdin.com/profile/leo0six)
  - [nochitis](https://crowdin.com/profile/nochitis)
  - [ShadowG](https://crowdin.com/profile/ShadowG)
  - [StudentApcaustsy](https://crowdin.com/profile/StudentApcaustsy)
  - [Tiago dos Santos Belluci](https://crowdin.com/profile/Belluci)
  - [Vinny7x](https://crowdin.com/profile/vinny7x)
  - [Wellery](https://crowdin.com/profile/Wellery)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
  - [ynpz](https://crowdin.com/profile/ynpz)
- 🇷🇴 Romanian
  - [mihai](https://crowdin.com/profile/mihaiofficialRO)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
- 🇷🇺 Russian
  - [9900gvf4](https://crowdin.com/profile/AndruhaLoshorXyesosik)
  - [aerial](https://crowdin.com/profile/aerial)
  - [Alexander](https://crowdin.com/profile/Mr.Shad)
  - [Alexandr Bugaev](https://crowdin.com/profile/sasha_rpvv62pf)
  - [Aligatoor](https://crowdin.com/profile/Aligatoor)
  - [Arantir Reinhold](https://crowdin.com/profile/arantirrein)
  - [byblie](https://crowdin.com/profile/byblie)
  - [cfif126](https://crowdin.com/profile/cfif126)
  - [Dayz Channel](https://crowdin.com/profile/panicattack)
  - [Dead3XD](https://crowdin.com/profile/Dead3XD)
  - [Dev Core](https://crowdin.com/profile/Dev-Cored)
  - [DJ Ishak](https://crowdin.com/profile/dj.rave)
  - [Emil](https://crowdin.com/profile/pomorgite)
  - [Feor](https://crowdin.com/profile/EL0nMusk)
  - [ff rgg](https://crowdin.com/profile/rggff246)
  - [GameHacker](https://crowdin.com/profile/GameHacker)
  - [Guw1a](https://crowdin.com/profile/maxim2010kor)
  - [JudDayLum Official](https://crowdin.com/profile/JudDayLum)
  - [JudeDM](https://crowdin.com/profile/JudeDM)
  - [Kvant](https://crowdin.com/profile/kvant8)
  - [Livonski Homak](https://crowdin.com/profile/homaklivonski)
  - [Luna](https://crowdin.com/profile/NightyCloud)
  - [Melishy](https://crowdin.com/profile/melishy)
  - [SAYREX](https://crowdin.com/profile/sayrex9625)
  - [Sheva She](https://crowdin.com/profile/Sheva09)
  - [Sinner](https://crowdin.com/profile/Sinner_101)
  - [Skumen](https://crowdin.com/profile/Skumen)
  - [stolarchukboris](https://crowdin.com/profile/PleasedontslammykeyboarddfsdoijfwR)
  - [Timofey K.](https://crowdin.com/profile/timakimit)
  - [Vitaliy Kanev](https://crowdin.com/profile/vitalkanev)
  - [Vladimir](https://crowdin.com/profile/bill876)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
  - [work 17](https://crowdin.com/profile/w17_)
  - [Zeru](https://crowdin.com/profile/ZeruGames)
  - [ZloyKoshak](https://crowdin.com/profile/ZloyKoshak)
  - [Амир Юсупов (KNGames)](https://crowdin.com/profile/KNGames)
  - [Анатолий Быков](https://crowdin.com/profile/tolyar)
  - [Крутой Бо](https://crowdin.com/profile/arturfomenko8)
  - [Никита](https://crowdin.com/profile/fnaffffera)
  - [Рейт](https://crowdin.com/profile/helppriklreyta)
  - [Сергей Блохнов](https://crowdin.com/profile/servey22)
  - [Українский Лучший](https://crowdin.com/profile/kot2154)
- 🇷🇸 Serbian (Latin)
  - [net-tech-#7475](https://nettech.dev/)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
- 🇪🇸 Spanish
  - [?????](https://crowdin.com/profile/elpapuvanegas)
  - [Abraham Morales](https://crowdin.com/profile/ionizadorplasmico)
  - [Alejandro Venancio Calviño](https://crowdin.com/profile/The-Pro-141106)
  - [Anomen77](https://crowdin.com/profile/Anomen77)
  - [ByDraXx 4K](https://crowdin.com/profile/bydraxx4k129)
  - [Daniel Víquez Delgado](https://crowdin.com/profile/Daniel12321)
  - [David Azañedo](https://crowdin.com/profile/davidazanedo)
  - [DearReux](https://crowdin.com/profile/DearReux)
  - [Dino Poeta](https://crowdin.com/profile/ItsDino_593)
  - [DrakeZero](https://crowdin.com/profile/DrakeZero)
  - [Its Me Lol](https://crowdin.com/profile/ServiceAide)
  - [Jatniel Torres Rivera](https://crowdin.com/profile/Jatnielo)
  - [juan cruz maldonado](https://crowdin.com/profile/fanofthediscord)
  - [Longsword](https://crowdin.com/profile/longsword)
  - [Luis Diaz](https://crowdin.com/profile/ldrfhjygghjj5556677)
  - [MrCRACK](https://crowdin.com/profile/MrCRACK)
  - [RGD](https://crowdin.com/profile/Rexitacio)
  - [Sr_Crix](https://crowdin.com/profile/Sr_Crix)
  - [Street Dog](https://crowdin.com/profile/streetdog.arg)
  - [TT-Docs](https://crowdin.com/profile/TT-Docs)
  - [vAdrien](https://crowdin.com/profile/vAdrien)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
  - [xledesma](https://crowdin.com/profile/SpyroTodile_)
  - [Yareaj](https://github.com/Yareaj/)
  - [zubzerozD](https://crowdin.com/profile/zubzerozD)
- 🇸🇪 Swedish
  - [joll05](https://crowdin.com/profile/joll05)
  - [Kristoffer Minya](https://crowdin.com/profile/phenonymous)
  - [Liggliluff](https://github.com/Liggliluff)
  - [Ludwig Lannebro](https://crowdin.com/profile/lannebroludwig)
  - [Luna A](https://crowdin.com/profile/LumiKitten)
  - [Noveak](https://crowdin.com/profile/Noveak-Prime)
  - [Patrick Tobias](https://crowdin.com/profile/patricktobias)
  - [Stryxen](https://crowdin.com/profile/Stryxen)
  - [swerocker gaming](https://crowdin.com/profile/swerocker1993)
  - [tunket](https://crowdin.com/profile/tunket)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
- 🇹🇭 Thai
  - [Suthipong Masopmao](https://crowdin.com/profile/Windsor_911)
  - [timelessnesses](https://timelessnesses.me)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
- 🇹🇷 Turkish
  - [Baran Mordoğan](https://crowdin.com/profile/okunamayanad)
  - [Dovg](https://crowdin.com/profile/tututuana)
  - [korayharman](https://crowdin.com/profile/korayharman)
  - [Nelfense](https://crowdin.com/profile/Nelfense)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
  - [x0jony](https://crowdin.com/profile/x0jony)
- 🇺🇦 Ukrainian
  - [adri.kh06](https://crowdin.com/profile/adri.kh06)
  - [Alexander](https://crowdin.com/profile/Mr.Shad)
  - [Bohdan Buchko](https://crowdin.com/profile/Indi_Mops)
  - [GameHacker](https://crowdin.com/profile/GameHacker)
  - [i](https://crowdin.com/profile/enky)
  - [Mykhailo Yaremenko](https://crowdin.com/profile/WhiteBear60)
  - [O5](https://crowdin.com/profile/O5)
  - [Sheva She](https://crowdin.com/profile/Sheva09)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
  - [Артем](https://crowdin.com/profile/artenovis9020)
  - [Кухарчук Ярослав](https://crowdin.com/profile/Gamer_Yaroslaw)
  - [Сергій Коваленко](https://crowdin.com/profile/Serhii0659)
- 🇵🇰 Urdu (Pakistan)
  - [Muhammad Dawood](https://crowdin.com/profile/Developer_X)
  - [muharslan](https://crowdin.com/profile/muharslan)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
- 🇻🇳 Vietnamese
  - [Đức N5_Trịnh Hoài](https://crowdin.com/profile/anhduc08768)
  - [Minh Huy Hồ](https://crowdin.com/profile/minhhuyho15)
  - [Nguyễn Hoàng Long](https://crowdin.com/profile/fangcognosphere)
  - [Quan](https://crowdin.com/profile/quanonthecob)
  - [Tranhungdao A12](https://crowdin.com/profile/AKTVNTONYRBL7L)
  - [WentTheFox](https://crowdin.com/profile/WentTheFox)
