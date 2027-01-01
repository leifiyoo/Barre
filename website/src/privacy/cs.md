# Soukromí

Barre je e-mailový program, který běží ve vašem počítači. Nemá uživatelské účty, vaše e-maily nikdy neprocházejí naším serverem a z aplikace nedostáváme nic, pokud nesouhlasíte s anonymními statistikami. Tato stránka podrobně popisuje, co aplikace a tento web dělají s daty, kdo další se na tom podílí a o čem můžete rozhodnout sami.

Naposledy změněno 1. ledna 2027.

## Vaše e-maily

Barre se připojuje přímo k serverům vašeho poskytovatele e-mailu. E-maily přijímá přes IMAP a odesílá přes SMTP. Tato připojení jsou vždy šifrovaná, servery bez šifrování Barre odmítne. Žádný e-mail nikdy neprochází přes náš server.

Barre ukládá kopii ve vašem počítači, abyste mohli rychle číst a hledat. Ve výchozím nastavení jsou to e-maily za poslední rok. Toto období můžete změnit pro každý účet. Databáze i přílohy jsou šifrované. Kdo může používat váš počítač, když jste přihlášeni, může otevřít i Barre, ledaže zapnete zámek aplikace s heslem.

Vaše e-maily ukládá i váš poskytovatel. Pro to platí jeho vlastní zásady ochrany osobních údajů. Co uděláte v Barre, například archivace, smazání nebo označení jako přečtené, se stane i u poskytovatele.

## Přílohy, tisk a uložené soubory

Obrázky, soubory PDF a textové soubory zobrazuje Barre sám, v odděleném procesu bez přístupu k síti. Když přílohu otevřete v jiném programu, uloží Barre nešifrovanou kopii do své vlastní složky. Tuto kopii smaže, když se zamkne, ukončí nebo znovu spustí. Soubory, které sami uložíte nebo vytisknete do PDF, šifrované nejsou a zůstanou, dokud je nesmažete.

## Hesla a přihlášení

Hesla jsou v šifrované databázi ve vašem počítači. Klíč k ní je v úložišti hesel vašeho systému: ve Windows ve Správci přihlašovacích údajů, v macOS v Klíčence a v Linuxu v GNOME Keyring nebo KWallet. Barre předá heslo jen poštovním serverům daného účtu.

Když se přihlašujete přes Google nebo Microsoft, děje se to ve vašem prohlížeči na jejich stránce. Barre toto heslo nikdy nevidí. Dostane takzvané tokeny a používá je jen ke čtení, odesílání a třídění vašich e-mailů. Trvalý token je v šifrované databázi. Když účet odeberete, Barre tokeny smaže a oznámí Googlu, že už neplatí. Tím se Barre odhlásí i na vašich ostatních počítačích. Microsoft takovou možnost nenabízí. Barre můžete odebrat v nastavení svého účtu Microsoft.

U dat z rozhraní Google se Barre řídí zásadami [Google API Services User Data Policy](https://developers.google.com/terms/api-services-user-data-policy) včetně pravidel omezeného použití („Limited Use“).

## Hledání serverů

Barre zná servery mnoha poskytovatelů. Pokud nezná doménu vaší adresy, zeptá se této domény a veřejného seznamu organizace Mozilla na autoconfig.thunderbird.net. Obě strany se dozví doménu a vaši IP adresu, ale ne vaši e-mailovou adresu ani vaše heslo.

## Obrázky v e-mailech

Při otevření e-mailu se z internetu nic nenačítá. Mnoho e-mailů obsahuje obrázky, které leží na serveru odesílatele. Když se načtou, odesílatel se dozví vaši IP adresu a to, že jste e-mail otevřeli. U newsletteru se dozví také, jak velké máte okno a jak ostrou obrazovku. Proto se Barre nejdřív zeptá. Obrázky můžete povolit pro jednotlivé odesílatele nebo vždy. Barre při tom neposílá žádné soubory cookie a neprozradí, z jaké stránky přicházíte.

Odkazy se otevřou v prohlížeči, jen když kliknete. Barre z nich předtím odstraní známé parametry, které vás sledují. Také odhlášení newsletteru proběhne, jen když kliknete. Odesílatel se pak dozví, že jste se odhlásili.

## Loga firem

Barre zobrazuje loga jen u odesílatelů, které ověřil váš poskytovatel. Mnoho log je přímo součástí Barre a kvůli nim se nikoho neptá. Ostatní Barre stahuje z webů samotných firem, zhruba jednou za měsíc. Ve výchozím nastavení jsou to jen známé firmy a odesílatelé, kterým důvěřujete. Web vidí vaši IP adresu a to, že se ptá e-mailový program. Nedozví se, jaké máte e-maily, ani vaši adresu.

Pokud zvolíte loga pro všechny firmy, zeptá se Barre hned až 200 firem, od kterých máte e-maily. V části „Privacy“ můžete loga také úplně vypnout.

## AI

AI je vypnutá, dokud sám nepřipojíš službu. I potom Barre něco odesílá jen tehdy, když klikneš, nebo pro shrnutí, která si sám zapneš:

- Při shrnutí dostane služba text e-mailu, jeho předmět a jméno odesílatele. Dotaz k e-mailu odešle totéž ještě jednou, spolu s vaším dotazem a dosavadními odpověďmi.
- Při psaní s AI dostane služba vaše zadání, váš text a e-mail, na který odpovídáte.
- Shrnutí v seznamu jsou vypnutá, dokud je nezapneš. Pak Barre sám posílá službě nové nepřečtené e-maily z doručené pošty, bez newsletterů: text, předmět a jméno odesílatele. Kolik denně, nebo bez omezení, si vybíráš ty. Když zvolíte „Vše“, odesílá Barre každý e-mail z doručené pošty, i přečtené, staré a newslettery. Když zapnete shrnutí otevřených e-mailů, odešle se každý e-mail, který otevřete.

Data jdou přímo z vašeho počítače službě, kterou jste si vybrali: Anthropic, OpenAI, OpenRouter nebo Google. Platí její zásady ochrany osobních údajů a nastavení vašeho účtu u ní. Barre dává OpenAI pokyn, aby odpověď neukládala. OpenRouteru dává pokyn, aby používal jen firmy, které neshromažďují, co dostanou. S programem Ollama zůstává všechno ve vašem počítači.

Pro předplatné Claude spustí Barre program Claude Code, který je nainstalovaný ve vašem počítači. Od Barre dostane jen text a nesmí používat žádné nástroje. Sám od sebe sděluje společnosti Anthropic některé věci o vašem počítači, například verzi systému a název složky, ve které běží.

Klíče a přihlášení jsou v šifrované databázi. Při odpojení je Barre smaže a oznámí ChatGPT, že přihlášení už neplatí. ChatGPT poznává Barre v tomto počítači podle náhodného čísla. To zůstane, dokud Barre neresetujete.

## Aktualizace

Barre hledá novou verzi, když se spustí, když zavřete nebo znovu otevřete okno, když se ukončí a každé čtyři hodiny. Ptá se přitom GitHubu nebo aktualizačního serveru vaší verze. Ve Windows to může dělat i úloha instalačního programu, když je Barre zavřený. V instalačním programu můžete toto políčko odškrtnout. Server vidí vaši IP adresu a to, že se ptá Barre. Barre neposílá číslo verze, žádný váš identifikátor ani nic o vašich e-mailech.

## Anonymní statistiky

Některé verze Barre se jednou zeptají, zda chcete být započítáni. Bez vašeho souhlasu se nic neodesílá a v části Soukromí to můžete vypnout. Barre pak nejvýše jednou denně odešle svou verzi, váš systém, svůj jazyk a to, zda jde o vaše první hlášení vůbec, v tomto týdnu nebo měsíci. Neodesílá žádný identifikátor, adresu ani nic o vaší poště.

Hlášení putuje do našeho malého počítadla u Cloudflare v USA. Cloudflare vidí vaši IP adresu a odvodí z ní zemi. Počítadlo ukládá jen součty, ne adresu ani hlášení. [Zásady ochrany soukromí Cloudflare](https://www.cloudflare.com/privacypolicy/).

## Oznámení a pravopis

Oznámení ukazuje odesílatele, předmět a začátek e-mailu. Váš systém ho může zobrazit na zamykací obrazovce. V nastavení oznámení to můžete omezit nebo vypnout. Barre oznámení stáhne, když se zamkne nebo ukončí.

Pravopis se kontroluje ve vašem počítači: kontroluje ho Windows, macOS nebo v Linuxu sám Barre. Slovo, které přidáte, se uloží do slovníku vašeho systému, v Linuxu do souboru Barre. Slovník ani soubor nejsou šifrované.

## Protokoly a pády

Barre zapisuje protokol ve vašem počítači. Neobsahuje obsah e-mailů, adresy ani hesla. Barre neposílá hlášení o pádech.

## Tento web

Tento web neukládá soubory cookie, nepočítá návštěvníky a nenačítá nic od jiných firem. Písma a obrázky jsou jeho součástí. Na úvodní stránce malý skript přečte jazyk vašeho zařízení a otevře odpovídající stránku. Nic neukládá ani neposílá.

Web běží na GitHub Pages, službě společnosti GitHub, Inc. v USA. GitHub zaznamenává IP adresy návštěvníků a ukládá je z bezpečnostních důvodů. Také soubory ke stažení pocházejí z GitHubu. My tyto IP adresy nevidíme. Více najdete v [prohlášení GitHubu o ochraně osobních údajů](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).

Když nám napíšete na GitHubu, například v issue, je to veřejné. Nezveřejňujte tam prosím žádná hesla ani soukromé e-maily.

## Smazání vašich dat

Když v Barre odeberete účet, zmizí z tohoto počítače jeho e-maily i jeho přihlášení. Když Barre resetujete, odstraní se databáze, všechny soubory, klíče a tokeny. V obou případech zůstanou vaše e-maily u poskytovatele. Při odinstalaci ve Windows se vás program zeptá, zda se mají smazat i e-maily.

Z aplikace o vás nemáme žádná data. Proto není nic, co bychom vám mohli vydat, opravit nebo smazat. Ohledně dat, která má váš poskytovatel e-mailu, GitHub nebo služba AI, se prosím obraťte přímo na ně.

## Odpovědnost

Barre je bezplatný software s otevřeným kódem. Dostáváte ho takový, jaký je, bez jakékoli výslovné nebo mlčky předpokládané záruky. Nikdo neslibuje, že je bez chyb nebo bezpečný, že vždy funguje nebo že se hodí pro určitý účel. Žádná nezávislá instituce jeho bezpečnost neprověřila. Neexistuje nárok na podporu, opravy chyb, aktualizace ani na to, že Barre nebo tento web budou existovat i nadále.

Barre a tento web používáte výhradně na vlastní nebezpečí. Jen vy odpovídáte za zálohy svých e-mailů, za bezpečnost svého počítače a svých hesel a za ověření, zda byl důležitý e-mail opravdu odeslán nebo přijat. Nespoléhejte se jen na Barre tam, kde by chyba mohla způsobit škodu.

V rozsahu povoleném zákonem je vyloučena veškerá odpovědnost provozovatele a všech, kdo na Barre pracují, bez ohledu na právní důvod. To platí zejména pro:

- ztracené, poškozené, opožděné, chybně odeslané nebo neodeslané e-maily a ztracená data,
- zmeškané lhůty, ušlý zisk, výpadky práce a jiné nepřímé škody,
- útoky, škodlivý software, podvržené e-maily a přístup jiných osob,
- nesprávné nebo neúplné odpovědi AI a chyby v návodech, překladech a dalším obsahu,
- výpadky, změny, náklady a pravidla poskytovatelů e-mailu, GitHubu, služeb AI a dalších,
- cizí weby, na které Barre nebo tento web odkazují nebo ke kterým se připojují.

Zůstává jen odpovědnost, kterou podle zákona nelze vyloučit, například za úmysl, hrubou nedbalost nebo újmu na životě, těle či zdraví. Je-li některá část tohoto oddílu neplatná, ostatní části platí i nadále. Úplné podmínky jsou v licencích [MIT](https://github.com/leifiyoo/Barre/blob/main/LICENSE-MIT) a [Apache-2.0](https://github.com/leifiyoo/Barre/blob/main/LICENSE-APACHE).

## Kontakt

Provozovatele tohoto webu můžete kontaktovat e-mailem, ale jen v důležitých věcech: soukromí, právní otázky a bezpečnostní problémy. Na dotazy týkající se soukromí odpovídáme. Na žádné jiné zprávy neodpovídáme. Neposkytujeme podporu e-mailem ani pomoc s nastavením nebo používáním Barre a neodpovídáme na reklamu, nabídky nebo přání.

Když napíšete, dostane provozovatel vaši adresu a vaši zprávu. Apple je přenáší a ukládá, protože adresa je na iCloudu. Použijí se jen k vyřízení vaší záležitosti. Adresa je úplně na konci této stránky.

## Změny a technické podrobnosti

Když se změní Barre, změní se i tato stránka. Všechny dřívější verze jsou veřejné na [GitHubu](https://github.com/leifiyoo/Barre/commits/main/docs/privacy.md). Každé připojení, které Barre navazuje, a způsob jeho ochrany popisuje anglicky [security.md](https://github.com/leifiyoo/Barre/blob/main/docs/security.md). Zdrojový kód je otevřený, každý si to může ověřit.
