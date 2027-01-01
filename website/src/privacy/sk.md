# Súkromie

Barre je e-mailový program, ktorý beží vo vašom počítači. Nemá používateľské účty, vaše e-maily nikdy neprechádzajú naším serverom a z aplikácie nedostávame nič, ak nesúhlasíte s anonymnými štatistikami. Táto stránka podrobne opisuje, čo aplikácia a tento web robia s údajmi, kto ďalší sa na tom podieľa a o čom môžete rozhodnúť sami.

Naposledy zmenené 1. januára 2027.

## Vaše e-maily

Barre sa pripája priamo k serverom vášho poskytovateľa e-mailu. E-maily prijíma cez IMAP a odosiela cez SMTP. Tieto pripojenia sú vždy šifrované, servery bez šifrovania Barre odmietne. Žiadny e-mail nikdy neprechádza cez náš server.

Barre ukladá kópiu vo vašom počítači, aby ste mohli rýchlo čítať a hľadať. Predvolene sú to e-maily za posledný rok. Toto obdobie môžete zmeniť pre každý účet. Databáza aj prílohy sú šifrované. Kto môže používať váš počítač, keď ste prihlásení, môže otvoriť aj Barre, pokiaľ nezapnete zámok aplikácie s heslom.

Vaše e-maily ukladá aj váš poskytovateľ. Na to sa vzťahujú jeho vlastné zásady ochrany osobných údajov. Čo urobíte v Barre, napríklad archivovanie, vymazanie alebo označenie ako prečítané, stane sa aj u poskytovateľa.

## Prílohy, tlač a uložené súbory

Obrázky, súbory PDF a textové súbory zobrazuje Barre sám, v oddelenom procese bez prístupu k sieti. Keď prílohu otvoríte v inom programe, Barre uloží nešifrovanú kópiu do svojho vlastného priečinka. Túto kópiu vymaže, keď sa zamkne, ukončí alebo znova spustí. Súbory, ktoré sami uložíte alebo vytlačíte do PDF, šifrované nie sú a zostanú, kým ich nevymažete.

## Heslá a prihlásenie

Heslá sú v šifrovanej databáze vo vašom počítači. Kľúč k nej je v úložisku hesiel vášho systému: vo Windows v Správcovi poverení, v macOS v Kľúčenke a v Linuxe v GNOME Keyring alebo KWallet. Barre poskytne heslo len poštovým serverom daného účtu.

Keď sa prihlasujete cez Google alebo Microsoft, deje sa to vo vašom prehliadači na ich stránke. Barre toto heslo nikdy nevidí. Dostane takzvané tokeny a používa ich len na čítanie, odosielanie a triedenie vašich e-mailov. Trvalý token je v šifrovanej databáze. Keď účet odstránite, Barre tokeny vymaže a oznámi Googlu, že už neplatia. Tým sa Barre odhlási aj na vašich ostatných počítačoch. Microsoft takú možnosť neponúka. Barre môžete odstrániť v nastaveniach svojho účtu Microsoft.

Pri údajoch z rozhraní Google sa Barre riadi zásadami [Google API Services User Data Policy](https://developers.google.com/terms/api-services-user-data-policy) vrátane pravidiel obmedzeného použitia („Limited Use“).

## Hľadanie serverov

Barre pozná servery mnohých poskytovateľov. Ak nepozná doménu vašej adresy, opýta sa tejto domény a verejného zoznamu organizácie Mozilla na autoconfig.thunderbird.net. Obe strany sa dozvedia doménu a vašu IP adresu, ale nie vašu e-mailovú adresu ani vaše heslo.

## Obrázky v e-mailoch

Pri otvorení e-mailu sa z internetu nič nenačítava. Mnohé e-maily obsahujú obrázky, ktoré ležia na serveri odosielateľa. Keď sa načítajú, odosielateľ sa dozvie vašu IP adresu a to, že ste e-mail otvorili. Pri newsletteri sa dozvie aj to, aké veľké máte okno a akú ostrú obrazovku. Preto sa Barre najprv opýta. Obrázky môžete povoliť pre jednotlivých odosielateľov alebo vždy. Barre pritom neposiela žiadne súbory cookie a neprezradí, z akej stránky prichádzate.

Odkazy sa otvoria v prehliadači, len keď kliknete. Barre z nich predtým odstráni známe parametre, ktoré vás sledujú. Aj odhlásenie newslettera prebehne, len keď kliknete. Odosielateľ sa potom dozvie, že ste sa odhlásili.

## Logá firiem

Barre zobrazuje logá len pri odosielateľoch, ktorých overil váš poskytovateľ. Mnohé logá sú priamo súčasťou Barre a kvôli nim sa nikoho nepýta. Ostatné Barre sťahuje z webov samotných firiem, približne raz za mesiac. Predvolene sú to len známe firmy a odosielatelia, ktorým dôverujete. Web vidí vašu IP adresu a to, že sa pýta e-mailový program. Nedozvie sa, aké máte e-maily, ani vašu adresu.

Ak si vyberiete logá pre všetky firmy, Barre sa hneď opýta až 200 firiem, od ktorých máte e-maily. V časti „Privacy“ môžete logá aj úplne vypnúť.

## AI

AI je vypnutá, kým sám nepripojíš službu. Aj potom Barre niečo odosiela len vtedy, keď klikneš, alebo pre zhrnutia, ktoré si sám zapneš:

- Pri zhrnutí dostane služba text e-mailu, jeho predmet a meno odosielateľa. Otázka k e-mailu odošle to isté ešte raz, spolu s vašou otázkou a doterajšími odpoveďami.
- Pri písaní s AI dostane služba vaše zadanie, váš text a e-mail, na ktorý odpovedáte.
- Zhrnutia v zozname sú vypnuté, kým ich nezapneš. Potom Barre sám posiela službe nové neprečítané e-maily z doručenej pošty a bez newsletterov: text, predmet a meno odosielateľa. Koľko denne, alebo bez obmedzenia, si vyberáš ty. Keď zvolíte „Všetko“, Barre odosiela každý e-mail z doručenej pošty, aj prečítané, staré a newslettery. Keď zapnete súhrny otvorených e-mailov, odošle sa každý e-mail, ktorý otvoríte.

Údaje idú priamo z vášho počítača službe, ktorú ste si vybrali: Anthropic, OpenAI, OpenRouter alebo Google. Platia jej zásady ochrany osobných údajov a nastavenia vášho účtu v nej. Barre dáva OpenAI pokyn, aby odpoveď neukladala. OpenRouteru dáva pokyn, aby používal len firmy, ktoré nezhromažďujú, čo dostanú. S programom Ollama zostáva všetko vo vašom počítači.

Pri predplatnom Claude spustí Barre program Claude Code, ktorý je nainštalovaný vo vašom počítači. Od Barre dostane len text a nesmie používať žiadne nástroje. Sám od seba oznamuje spoločnosti Anthropic niektoré veci o vašom počítači, napríklad verziu systému a názov priečinka, v ktorom beží.

Kľúče a prihlásenia sú v šifrovanej databáze. Pri odpojení ich Barre vymaže a oznámi ChatGPT, že prihlásenie už neplatí. ChatGPT rozpoznáva Barre v tomto počítači podľa náhodného čísla. To zostane, kým Barre neresetujete.

## Aktualizácie

Barre hľadá novú verziu, keď sa spustí, keď zavriete alebo znova otvoríte okno, keď sa ukončí a každé štyri hodiny. Pýta sa pritom GitHubu alebo aktualizačného servera vašej verzie. Vo Windows to môže robiť aj úloha inštalačného programu, keď je Barre zatvorený. V inštalačnom programe môžete zrušiť začiarknutie tejto možnosti. Server vidí vašu IP adresu a to, že sa pýta Barre. Barre neposiela číslo verzie, žiadny váš identifikátor ani nič o vašich e-mailoch.

## Anonymné štatistiky

Niektoré verzie Barre sa raz spýtajú, či chcete byť započítaní. Bez vášho súhlasu sa nič neposiela a v časti Súkromie to môžete vypnúť. Barre potom najviac raz denne pošle svoju verziu, váš systém, svoj jazyk a či je to vaše prvé hlásenie vôbec, v tomto týždni alebo mesiaci. Neposiela žiadny identifikátor, adresu ani nič o vašej pošte.

Hlásenie ide do nášho malého počítadla v Cloudflare v USA. Cloudflare vidí vašu IP adresu a odvodí z nej krajinu. Počítadlo ukladá len súčty, nie adresu ani hlásenie. [Zásady ochrany súkromia Cloudflare](https://www.cloudflare.com/privacypolicy/).

## Oznámenia a pravopis

Oznámenie ukazuje odosielateľa, predmet a začiatok e-mailu. Váš systém ho môže zobraziť na zamknutej obrazovke. V nastaveniach oznámení to môžete obmedziť alebo vypnúť. Barre oznámenia stiahne, keď sa zamkne alebo ukončí.

Pravopis sa kontroluje vo vašom počítači: kontroluje ho Windows, macOS alebo v Linuxe sám Barre. Slovo, ktoré pridáte, sa uloží do slovníka vášho systému, v Linuxe do súboru Barre. Slovník ani súbor nie sú šifrované.

## Protokoly a pády

Barre zapisuje protokol vo vašom počítači. Neobsahuje obsah e-mailov, adresy ani heslá. Barre neposiela hlásenia o pádoch.

## Tento web

Tento web neukladá súbory cookie, nepočíta návštevníkov a nenačítava nič od iných firiem. Písma a obrázky sú jeho súčasťou. Na úvodnej stránke malý skript prečíta jazyk vášho zariadenia a otvorí príslušnú stránku. Nič neukladá ani neposiela.

Web beží na GitHub Pages, službe spoločnosti GitHub, Inc. v USA. GitHub zaznamenáva IP adresy návštevníkov a ukladá ich z bezpečnostných dôvodov. Aj súbory na stiahnutie pochádzajú z GitHubu. My tieto IP adresy nevidíme. Viac nájdete vo [vyhlásení GitHubu o ochrane osobných údajov](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).

Keď nám napíšete na GitHube, napríklad v issue, je to verejné. Nezverejňujte tam, prosím, žiadne heslá ani súkromné e-maily.

## Vymazanie vašich údajov

Keď v Barre odstránite účet, zmiznú z tohto počítača jeho e-maily aj jeho prihlásenie. Keď Barre resetujete, odstráni sa databáza, všetky súbory, kľúče a tokeny. V oboch prípadoch zostanú vaše e-maily u poskytovateľa. Pri odinštalovaní vo Windows sa vás program opýta, či sa majú vymazať aj e-maily.

Z aplikácie o vás nemáme žiadne údaje. Preto nie je nič, čo by sme vám mohli vydať, opraviť alebo vymazať. V prípade údajov, ktoré má váš poskytovateľ e-mailu, GitHub alebo služba AI, sa, prosím, obráťte priamo na nich.

## Zodpovednosť

Barre je bezplatný softvér s otvoreným kódom. Dostávate ho taký, aký je, bez akejkoľvek výslovnej alebo implicitnej záruky. Nikto nesľubuje, že je bez chýb alebo bezpečný, že vždy funguje alebo že sa hodí na určitý účel. Žiadna nezávislá inštitúcia jeho bezpečnosť nepreverila. Neexistuje nárok na podporu, opravy chýb, aktualizácie ani na to, že Barre alebo tento web budú existovať aj naďalej.

Barre a tento web používate výhradne na vlastné riziko. Len vy zodpovedáte za zálohy svojich e-mailov, za bezpečnosť svojho počítača a svojich hesiel a za overenie, či bol dôležitý e-mail naozaj odoslaný alebo prijatý. Nespoliehajte sa len na Barre tam, kde by chyba mohla spôsobiť škodu.

V rozsahu povolenom zákonom je vylúčená akákoľvek zodpovednosť prevádzkovateľa a všetkých, ktorí na Barre pracujú, bez ohľadu na právny dôvod. Platí to najmä pre:

- stratené, poškodené, oneskorené, nesprávne odoslané alebo neodoslané e-maily a stratené údaje,
- zmeškané lehoty, ušlý zisk, výpadky práce a iné nepriame škody,
- útoky, škodlivý softvér, sfalšované e-maily a prístup iných osôb,
- nesprávne alebo neúplné odpovede AI a chyby v návodoch, prekladoch a inom obsahu,
- výpadky, zmeny, náklady a pravidlá poskytovateľov e-mailu, GitHubu, služieb AI a iných,
- cudzie weby, na ktoré Barre alebo tento web odkazujú alebo ku ktorým sa pripájajú.

Zostáva len zodpovednosť, ktorú podľa zákona nemožno vylúčiť, napríklad za úmysel, hrubú nedbanlivosť alebo ujmu na živote, tele či zdraví. Ak je niektorá časť tohto oddielu neplatná, ostatné časti platia aj naďalej. Úplné podmienky sú v licenciách [MIT](https://github.com/leifiyoo/Barre/blob/main/LICENSE-MIT) a [Apache-2.0](https://github.com/leifiyoo/Barre/blob/main/LICENSE-APACHE).

## Kontakt

Prevádzkovateľa tohto webu môžete kontaktovať e-mailom, ale len v dôležitých veciach: súkromie, právne otázky a bezpečnostné problémy. Na otázky týkajúce sa súkromia odpovedáme. Na žiadne iné správy neodpovedáme. Neposkytujeme podporu e-mailom ani pomoc s nastavením alebo používaním Barre a neodpovedáme na reklamu, ponuky alebo želania.

Keď napíšete, prevádzkovateľ dostane vašu adresu a vašu správu. Apple ich prenáša a ukladá, pretože adresa je na iCloude. Použijú sa len na vybavenie vašej záležitosti. Adresa je úplne na konci tejto stránky.

## Zmeny a technické podrobnosti

Keď sa zmení Barre, zmení sa aj táto stránka. Všetky predchádzajúce verzie sú verejné na [GitHube](https://github.com/leifiyoo/Barre/commits/main/docs/privacy.md). Každé pripojenie, ktoré Barre nadväzuje, a spôsob jeho ochrany opisuje po anglicky [security.md](https://github.com/leifiyoo/Barre/blob/main/docs/security.md). Zdrojový kód je otvorený, každý si to môže overiť.
