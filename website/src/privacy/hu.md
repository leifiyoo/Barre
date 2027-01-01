# Adatvédelem

A Barre egy levelezőprogram, amely az Ön számítógépén fut. Nincsenek felhasználói fiókjai, a levelei soha nem mennek át a mi szerverünkön, és az alkalmazásból semmit sem kapunk, hacsak nem járul hozzá a névtelen statisztikához. Ez az oldal részletesen leírja, mit tesz az alkalmazás és ez a webhely az adatokkal, ki vesz még részt ebben, és miről dönthet Ön.

Utolsó módosítás: 2027. január 1.

## A levelei

A Barre közvetlenül az Ön levelezési szolgáltatójának szervereihez kapcsolódik. A leveleket IMAP-on fogadja, és SMTP-n küldi. Ezek a kapcsolatok mindig titkosítottak, a titkosítás nélküli szervereket a Barre elutasítja. Egyetlen levél sem halad át soha a mi szerverünkön.

A Barre másolatot tárol a számítógépén, hogy gyorsan olvashasson és kereshessen. Alapbeállításban ezek az elmúlt egy év levelei. Ezt az időszakot minden fiókhoz külön módosíthatja. Az adatbázis és a mellékletek titkosítva vannak. Aki használni tudja a számítógépét, amíg Ön be van jelentkezve, az a Barre-t is meg tudja nyitni, kivéve, ha Ön bekapcsolja a jelmondatos alkalmazászárat.

A szolgáltatója is tárolja a leveleit. Erre a szolgáltató saját adatvédelmi nyilatkozata érvényes. Amit a Barre-ban tesz, például archivál, töröl vagy olvasottnak jelöl, az a szolgáltatónál is megtörténik.

## Mellékletek, nyomtatás és mentett fájlok

A képeket, PDF-eket és szövegfájlokat a Barre maga jeleníti meg, egy külön folyamatban, amely nem fér hozzá a hálózathoz. Ha egy mellékletet másik programban nyit meg, a Barre titkosítatlan másolatot helyez el a saját mappájában. Ezt a másolatot törli, amikor zárolódik, kilép vagy újraindul. Azok a fájlok, amelyeket Ön ment el vagy PDF-be nyomtat, nincsenek titkosítva, és megmaradnak, amíg nem törli őket.

## Jelszavak és bejelentkezés

A jelszavak a számítógépén, a titkosított adatbázisban vannak. Az adatbázis kulcsa a rendszere jelszótárolójában van: Windowson a Hitelesítőadat-kezelőben, macOS-en a Kulcskarikában, Linuxon a GNOME Keyringben vagy a KWalletben. A Barre egy jelszót csak az adott fiók levelezőszervereinek mutat meg.

Ha Google- vagy Microsoft-fiókkal jelentkezik be, ez a böngészőjében, az ő oldalukon történik. A Barre ezt a jelszót soha nem látja. Úgynevezett tokeneket kap, és csak arra használja őket, hogy az Ön leveleit olvassa, küldje és rendezze. A tartós token a titkosított adatbázisban van. Ha eltávolítja a fiókot, a Barre törli a tokeneket, és közli a Google-lal, hogy már nem érvényesek. Ezzel a Barre az Ön többi számítógépén is kijelentkezik. A Microsoft erre nem kínál módot. A Barre-t a Microsoft-fiókja beállításaiban távolíthatja el.

A Google felületeiről származó adatoknál a Barre betartja a [Google API-szolgáltatások felhasználói adatokra vonatkozó irányelveit](https://developers.google.com/terms/api-services-user-data-policy), a korlátozott felhasználás („Limited Use”) szabályaival együtt.

## A szerverek megkeresése

A Barre sok szolgáltató szervereit ismeri. Ha nem ismeri a címe domainjét, megkérdezi ezt a domaint és a Mozilla nyilvános listáját az autoconfig.thunderbird.net címen. Mindkettő megtudja a domaint és az Ön IP-címét, de az e-mail-címét és a jelszavát nem.

## Képek a levelekben

Egy levél megnyitásakor semmi sem töltődik be az internetről. Sok levélben olyan képek vannak, amelyek a feladó szerverén találhatók. Ha ezek betöltődnek, a feladó megtudja az Ön IP-címét és azt, hogy megnyitotta a levelet. Hírlevélnél azt is megtudja, mekkora az ablaka és milyen éles a képernyője. Ezért a Barre előbb megkérdezi. A képeket engedélyezheti egyes feladóknak vagy mindig. A Barre közben nem küld sütiket, és nem árulja el, melyik oldalról érkezik.

A hivatkozások csak akkor nyílnak meg a böngészőjében, ha rájuk kattint. A Barre előbb eltávolítja belőlük az ismert követő részeket. A hírlevelekről való leiratkozás is csak akkor történik meg, ha Ön kattint. A feladó ekkor megtudja, hogy leiratkozott.

## Cégek logói

A Barre csak azoknál a feladóknál mutat logót, akiket a szolgáltatója ellenőrzött. Sok logó a Barre része, ezekhez senkit sem kérdez meg. A többit a Barre maguknak a cégeknek a webhelyéről tölti le, nagyjából havonta egyszer. Alapbeállításban ezek csak ismert cégek és olyan feladók, akikben Ön megbízik. A webhely látja az IP-címét és azt, hogy egy levelezőprogram kérdez. Azt nem tudja meg, milyen levelei vannak, és a címét sem.

Ha minden céghez kér logót, a Barre azonnal megkérdez legfeljebb 200 céget, amelytől levele van. A logókat a „Privacy” alatt teljesen ki is kapcsolhatja.

## MI

Az MI ki van kapcsolva, amíg magad nem csatlakoztatsz egy szolgáltatást. Utána is csak akkor küld a Barre bármit, ha kattintasz, vagy azokhoz az összefoglalókhoz, amelyeket te kapcsolsz be:

- Összefoglaláskor a levél szövege, tárgya és a feladó neve kerül a szolgáltatáshoz. Ha kérdez róla, a Barre ugyanezt még egyszer elküldi, a kérdésével és az addigi válaszokkal együtt.
- Az MI-vel való íráskor a kérése, a szövege és az a levél kerül a szolgáltatáshoz, amelyre válaszol.
- A lista összefoglalói ki vannak kapcsolva, amíg be nem kapcsolod őket. Ekkor a Barre magától elküldi a szolgáltatásnak a beérkezett új, olvasatlan leveleket, hírlevelek nélkül: a szöveget, a tárgyat és a feladó nevét. Te választod ki, naponta mennyit, vagy korlát nélkül. Ha az „Összes” lehetőséget választja, a Barre a beérkezett üzenetek mindegyikét elküldi, az olvasottakat, a régieket és a hírleveleket is. Ha bekapcsolja a megnyitott levelek összefoglalását, minden megnyitott levél elküldésre kerül.

Az adatok közvetlenül a számítógépéről jutnak az Ön által választott szolgáltatáshoz: Anthropic, OpenAI, OpenRouter vagy Google. Ennek adatvédelmi nyilatkozata és az ottani fiókjának beállításai érvényesek. A Barre arra utasítja az OpenAI-t, hogy ne tárolja a választ. Az OpenRoutert arra utasítja, hogy csak olyan cégeket használjon, amelyek nem gyűjtik, amit kapnak. Az Ollama használatakor minden a számítógépén marad.

Claude-előfizetéshez a Barre a számítógépére telepített Claude Code-ot indítja el. Ez a Barre-tól csak a szöveget kapja meg, és nem használhat eszközöket. Magától közöl az Anthropickal néhány dolgot a számítógépéről, például a rendszer verzióját és annak a mappának a nevét, amelyben fut.

A kulcsok és a bejelentkezések a titkosított adatbázisban vannak. A leválasztáskor a Barre törli őket, és közli a ChatGPT-vel, hogy a bejelentkezés már nem érvényes. A ChatGPT egy véletlenszerű számról ismeri fel a Barre-t ezen a számítógépen. Ez addig marad meg, amíg alaphelyzetbe nem állítja a Barre-t.

## Frissítések

A Barre új verziót keres, amikor elindul, amikor Ön bezárja vagy újra megnyitja az ablakot, amikor kilép, valamint négyóránként. Ehhez a GitHubot vagy az Ön verziójának frissítési szerverét kérdezi meg. Windowson ezt a telepítőprogram egy feladata is megteheti, amíg a Barre be van zárva. A telepítőben kiveheti ennek a jelölését. A szerver látja az IP-címét és azt, hogy a Barre kérdez. A Barre nem küld sem verziószámot, sem Önt azonosító adatot, sem bármit a leveleiről.

## Névtelen statisztika

A Barre egyes verziói egyszer megkérdezik, hogy szeretné-e, hogy megszámoljuk. Az Ön igenje nélkül semmi sem megy ki, és az Adatvédelem alatt kikapcsolhatja. Ezután a Barre naponta legfeljebb egyszer elküldi a verzióját, az Ön rendszerét, a saját nyelvét, és hogy ez-e a legelső, a heti vagy a havi első jelentése. Nem küld azonosítót, címet, sem semmit a leveleiről.

A jelentés a Cloudflare-nél, az USA-ban lévő kis számlálónkhoz megy. A Cloudflare látja az IP-címét, és ebből állapítja meg az országot. A számláló csak összegeket tárol, sem a címet, sem a jelentést. [A Cloudflare adatvédelmi szabályzata](https://www.cloudflare.com/privacypolicy/).

## Értesítések és helyesírás

Egy értesítés a feladót, a tárgyat és a levél elejét mutatja. A rendszere ezt a zárolási képernyőn is megjelenítheti. Az értesítések beállításaiban ezt korlátozhatja vagy kikapcsolhatja. A Barre visszavonja az értesítéseket, amikor zárolódik vagy kilép.

A helyesírás ellenőrzése a számítógépén történik: a Windows, a macOS, illetve Linuxon maga a Barre végzi. A hozzáadott szavak a rendszere szótárába kerülnek, Linuxon a Barre egyik fájljába. Egyik sincs titkosítva.

## Naplók és összeomlások

A Barre naplót ír a számítógépén. Ebben nincs levéltartalom, nincsenek címek és nincsenek jelszavak. A Barre nem küld összeomlási jelentéseket.

## Ez a webhely

Ez a webhely nem használ sütiket, nem számolja a látogatókat, és semmit sem tölt be más cégektől. A betűtípusok és a képek a webhely részei. A kezdőlapon egy kis szkript kiolvassa az eszköze nyelvét, és megnyitja a megfelelő oldalt. Semmit sem tárol és semmit sem küld.

A webhely a GitHub Pagesen található, amely az egyesült államokbeli GitHub, Inc. szolgáltatása. A GitHub naplózza a látogatók IP-címét, és biztonsági okokból tárolja. A letöltések is a GitHubról jönnek. Mi ezeket az IP-címeket nem látjuk. Erről többet a [GitHub adatvédelmi nyilatkozatában](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) olvashat.

Ha a GitHubon ír nekünk, például egy issue-ban, az nyilvános. Kérjük, ne tegyen közzé ott jelszavakat és magánleveleket.

## Az adatai törlése

Ha eltávolít egy fiókot a Barre-ból, a levelei és a bejelentkezése eltűnnek erről a számítógépről. Ha alaphelyzetbe állítja a Barre-t, törlődik az adatbázis, minden fájl, kulcs és token. A levelei mindkét esetben megmaradnak a szolgáltatónál. Windowson az eltávolításkor a program megkérdezi, hogy a leveleket is törölje-e.

Az alkalmazásból nincs semmilyen adatunk Önről. Ezért nincs semmi, amit kiadhatnánk, helyesbíthetnénk vagy törölhetnénk. Azokkal az adatokkal kapcsolatban, amelyek a levelezési szolgáltatójánál, a GitHubnál vagy egy MI-szolgáltatásnál vannak, kérjük, forduljon hozzájuk.

## Felelősség

A Barre ingyenes, nyílt forráskódú szoftver. Olyan állapotban kapja meg, amilyen, mindenféle kifejezett vagy hallgatólagos szavatosság és garancia nélkül. Senki sem ígéri, hogy hibátlan vagy biztonságos, hogy mindig működik, vagy hogy egy adott célra megfelel. A biztonságát semmilyen független szervezet nem ellenőrizte. Senkinek nincs joga támogatásra, hibajavításra, frissítésekre vagy arra, hogy a Barre vagy ez a webhely a jövőben is létezzen.

A Barre-t és ezt a webhelyet kizárólag a saját felelősségére használja. Egyedül Ön felel a levelei biztonsági mentéséért, a számítógépe és a jelszavai biztonságáért, valamint annak ellenőrzéséért, hogy egy fontos levél elküldése vagy fogadása valóban megtörtént-e. Ne hagyatkozzon kizárólag a Barre-ra, ha egy hiba kárt okozhatna.

A törvény által megengedett mértékig az üzemeltetőnek és a Barre valamennyi közreműködőjének minden felelőssége ki van zárva, a jogalaptól függetlenül. Ez különösen a következőkre érvényes:

- elveszett, sérült, késve érkezett, tévesen elküldött vagy el nem küldött levelek és elveszett adatok,
- elmulasztott határidők, elmaradt haszon, munkakiesés és más közvetett károk,
- támadások, kártevők, hamisított levelek és mások hozzáférése,
- egy MI téves vagy hiányos válaszai, valamint az útmutatók, fordítások és más tartalmak hibái,
- a levelezési szolgáltatók, a GitHub, az MI-szolgáltatások és mások kiesései, változásai, költségei és szabályai,
- mások webhelyei, amelyekre a Barre vagy ez a webhely hivatkozik, vagy amelyekhez kapcsolódik.

Csak az a felelősség marad fenn, amelyet a törvény szerint nem lehet kizárni, például szándékosság, súlyos gondatlanság, illetve az élet, a testi épség vagy az egészség megkárosítása esetén. Ha ennek a szakasznak egy része érvénytelen, a többi része akkor is érvényes. A teljes feltételek az [MIT](https://github.com/leifiyoo/Barre/blob/main/LICENSE-MIT) és az [Apache-2.0](https://github.com/leifiyoo/Barre/blob/main/LICENSE-APACHE) licencben olvashatók.

## Kapcsolat

A webhely üzemeltetője e-mailben elérhető, de csak fontos ügyekben: adatvédelem, jogi kérdések és biztonsági problémák. Az adatvédelmi megkeresésekre választ adunk. Minden más üzenet megválaszolatlan marad. E-mailben nincs támogatás, nincs segítség a Barre beállításához vagy használatához, és nincs válasz reklámokra, ajánlatokra vagy kívánságokra.

Ha ír, az üzemeltető megkapja a címét és az üzenetét. Ezeket az Apple továbbítja és tárolja, mert a cím az iCloudnál van. Csak az ügye intézésére használjuk őket. A cím ennek az oldalnak a legvégén található.

## Változások és műszaki részletek

Ha a Barre változik, ez az oldal is változik. Minden korábbi változat nyilvános a [GitHubon](https://github.com/leifiyoo/Barre/commits/main/docs/privacy.md). A Barre által létesített összes kapcsolat és azok védelme angolul a [security.md](https://github.com/leifiyoo/Barre/blob/main/docs/security.md) fájlban olvasható. A forráskód nyílt, ezt bárki ellenőrizheti.
