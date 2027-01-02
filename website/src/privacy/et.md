# Privaatsus

Barre on meiliprogramm, mis töötab sinu arvutis. Sellel ei ole kasutajakontosid, sinu kirjad ei liigu kunagi läbi meie serveri ja me ei saa rakenduselt midagi, kui sa anonüümse statistikaga ei nõustu. See leht kirjeldab üksikasjalikult, mida rakendus ja see veebisait andmetega teevad, kes veel on asjaga seotud ja mida saad ise otsustada.

Viimati muudetud 1. jaanuaril 2027.

## Sinu e-post

Barre loob ühenduse otse sinu e-posti teenusepakkuja serveritega. See võtab kirju vastu IMAP-i kaudu ja saadab neid SMTP kaudu. Need ühendused on alati krüptitud, krüptimiseta serveritest Barre keeldub. Ükski kiri ei liigu kunagi läbi meie serveri.

Barre salvestab sinu arvutisse koopia, et saaksid kiiresti lugeda ja otsida. Vaikimisi on need viimase aasta kirjad. Seda ajavahemikku saad iga konto jaoks muuta. Andmebaas ja manused on krüptitud. Igaüks, kes saab sinu arvutit kasutada, kui oled sisse logitud, saab avada ka Barre, välja arvatud juhul, kui lülitad sisse paroolifraasiga rakenduseluku.

Ka sinu teenusepakkuja salvestab sinu kirju. Selle kohta kehtib tema enda privaatsuspoliitika. See, mida sa Barres teed, näiteks arhiveerid, kustutad või märgid loetuks, toimub ka teenusepakkuja juures.

## Manused, printimine ja salvestatud failid

Pilte, PDF-e ja tekstifaile näitab Barre ise, eraldi protsessis, millel puudub võrguühendus. Kui avad manuse mõnes teises programmis, paneb Barre krüptimata koopia oma kausta. Selle koopia kustutab Barre siis, kui see lukustatakse, suletakse või uuesti käivitatakse. Failid, mille sa ise salvestad või PDF-ina prindid, ei ole krüptitud ja jäävad alles, kuni sa need kustutad.

## Paroolid ja sisselogimine

Paroolid on sinu arvutis krüptitud andmebaasis. Selle võti on sinu süsteemi paroolihoidlas: Windowsis identimisteabe halduris, macOS-is Keychainis ja Linuxis GNOME Keyringis või KWalletis. Barre näitab parooli ainult selle konto meiliserveritele.

Kui logid sisse Google’i või Microsofti kaudu, toimub see sinu brauseris nende lehel. Barre ei näe seda parooli kunagi. See saab nn tõendid (token) ja kasutab neid ainult sinu kirjade lugemiseks, saatmiseks ja korrastamiseks. Püsiv tõend on krüptitud andmebaasis. Kui eemaldad konto, kustutab Barre tõendid ja teatab Google’ile, et need enam ei kehti. Sellega logitakse Barre välja ka sinu teistes arvutites. Microsoft selleks võimalust ei paku. Saad Barre eemaldada oma Microsofti konto seadetes.

Google’i liidestest saadud andmete puhul järgib Barre dokumenti [Google API Services User Data Policy](https://developers.google.com/terms/api-services-user-data-policy), sealhulgas piiratud kasutuse reegleid („Limited Use“).

## Serverite leidmine

Barre tunneb paljude teenusepakkujate servereid. Kui see ei tunne sinu aadressi domeeni, küsib see andmeid sellelt domeenilt ja Mozilla avalikust loendist aadressil autoconfig.thunderbird.net. Mõlemad saavad teada domeeni ja sinu IP-aadressi, kuid mitte sinu e-posti aadressi ega parooli.

## Pildid kirjades

Kirja avamisel ei laadita internetist midagi. Paljud kirjad sisaldavad pilte, mis asuvad saatja serveris. Kui need laaditakse, saab saatja teada sinu IP-aadressi ja selle, et oled kirja avanud. Uudiskirja puhul saab ta teada ka seda, kui suur on sinu aken ja kui terav on sinu ekraan. Seepärast küsib Barre enne. Saad lubada pildid üksikutele saatjatele või alati. Barre ei saada seejuures küpsiseid ega avalda, milliselt lehelt sa tuled.

Lingid avanevad sinu brauseris ainult siis, kui klõpsad. Barre eemaldab enne teadaolevad lingilisandid, millega sind jälgitakse. Ka uudiskirjast loobumine toimub ainult siis, kui klõpsad. Saatja saab siis teada, et oled sellest loobunud.

## Ettevõtete logod

Barre näitab logosid ainult saatjatel, keda sinu teenusepakkuja on kontrollinud. Paljud logod on Barrega kaasas, nende jaoks ei küsita kelleltki midagi. Ülejäänud toob Barre ettevõtete endi veebisaitidelt, umbes kord kuus. Vaikimisi on need ainult tuntud ettevõtted ja saatjad, keda sa usaldad. Veebisait näeb sinu IP-aadressi ja seda, et küsijaks on meiliprogramm. See ei saa teada, millised kirjad sul on, ega ka sinu aadressi.

Kui valid logod kõigi ettevõtete jaoks, küsib Barre neid kohe kuni 200 ettevõttelt, kellelt sul on kirju. Jaotises „Privacy“ saad logod ka täielikult välja lülitada.

## TI

TI on väljas, kuni ühendad ise teenuse. Ka pärast seda saadab Barre midagi ainult siis, kui sa klõpsad, või kokkuvõtete jaoks, mille ise sisse lülitad:

- Kokkuvõtte tegemisel saadetakse teenusele kirja tekst, selle teema ja saatja nimi. Kui küsid selle kohta midagi, saadetakse sama veel kord koos sinu küsimuse ja seniste vastustega.
- TI-ga kirjutamisel saadetakse teenusele sinu soov, sinu tekst ja kiri, millele vastad.
- Kokkuvõtted loendis on väljas, kuni need sisse lülitad. Siis saadab Barre ise teenusele postkasti uued lugemata kirjad ja ilma uudiskirjadeta: teksti, teema ja saatja nime. Sina valid, mitu päevas, või ilma piiranguta. Kui valid „Kõik“, saadab Barre iga postkasti kirja, ka loetud, vanad ja uudiskirjad. Kui lülitad sisse avatud kirjade kokkuvõtted, saadetakse iga kiri, mille avad.

Andmed liiguvad sinu arvutist otse teenusesse, mille oled valinud: Anthropic, OpenAI, OpenRouter või Google. Kehtivad selle teenuse privaatsuspoliitika ja sinu sealse konto seaded. Barre annab OpenAI-le korralduse vastust mitte salvestada. OpenRouterile annab see korralduse kasutada ainult ettevõtteid, kes ei kogu seda, mida nad saavad. Ollamaga jääb kõik sinu arvutisse.

Claude’i tellimuse jaoks käivitab Barre sinu arvutisse installitud Claude Code’i. See saab Barrelt ainult teksti ega tohi kasutada tööriistu. Omalt poolt edastab see Anthropicule mõned andmed sinu arvuti kohta, näiteks süsteemi versiooni ja selle kausta nime, milles see töötab.

Võtmed ja sisselogimised on krüptitud andmebaasis. Ühenduse katkestamisel kustutab Barre need ja teatab ChatGPT-le, et sisselogimine enam ei kehti. ChatGPT tunneb selle arvuti Barre ära juhusliku numbri järgi. See jääb alles, kuni sa Barre lähtestad.

## Uuendused

Barre otsib uut versiooni, kui see käivitub, kui sulged akna või avad selle uuesti, kui see lõpetab töö ja iga nelja tunni järel. Selleks küsib see GitHubilt või sinu versiooni uuendusserverilt. Windowsis võib seda teha ka installiprogrammi loodud toiming, kui Barre on suletud. Installiprogrammis saad selle linnukese eemaldada. Server näeb sinu IP-aadressi ja seda, et Barre küsib. Barre ei saada versiooninumbrit, sinu tunnust ega midagi sinu kirjade kohta.

## Anonüümne statistika

Mõned Barre versioonid küsivad ühe korra, kas soovid, et sind loendataks. Ilma sinu nõusolekuta ei saadeta midagi ja selle saab privaatsuse all välja lülitada. Siis saadab Barre kõige rohkem kord päevas oma versiooni, sinu süsteemi, oma keele ja selle, kas see on sinu esimene teade üldse, sel nädalal või kuul. Ta ei saada tunnust, aadressi ega midagi sinu kirjade kohta.

Teade läheb meie väikesele loendurile Cloudflare’is USA-s. Cloudflare näeb sinu IP-aadressi ja tuletab sellest riigi. Loendur hoiab ainult summasid, mitte aadressi ega teadet. [Cloudflare’i privaatsuspoliitika](https://www.cloudflare.com/privacypolicy/).

## Teavitused ja õigekiri

Teavitus näitab saatjat, teemat ja kirja algust. Sinu süsteem võib seda näidata lukustuskuval. Teavituste seadetes saad seda piirata või selle välja lülitada. Barre võtab teavitused tagasi, kui see lukustatakse või suletakse.

Õigekirja kontrollitakse sinu arvutis: seda teeb Windows, macOS või Linuxis Barre ise. Sõna, mille sa lisad, läheb sinu süsteemi sõnastikku, Linuxis Barre faili. Kumbki ei ole krüptitud.

## Logid ja krahhid

Barre kirjutab sinu arvutisse logi. Selles ei ole kirjade sisu, aadresse ega paroole. Barre ei saada krahhiaruandeid.

## See veebisait

See veebisait ei kasuta küpsiseid, ei loenda külastajaid ega laadi midagi teistelt ettevõtetelt. Fondid ja pildid on veebisaidil endal kaasas. Avalehel loeb väike skript sinu seadme keelt ja avab sobiva lehe. See ei salvesta ega saada midagi.

Veebisait asub GitHub Pagesis, mis on USA ettevõtte GitHub, Inc. teenus. GitHub logib külastajate IP-aadressid ja säilitab neid turvakaalutlustel. Ka allalaaditavad failid tulevad GitHubist. Meie neid IP-aadresse ei näe. Lähemalt saad selle kohta lugeda [GitHubi privaatsusavaldusest](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).

Kui kirjutad meile GitHubis, näiteks teemas (issue), on see avalik. Palun ära avalda seal paroole ega erakirju.

## Sinu andmete kustutamine

Kui eemaldad Barres konto, kaovad selle kirjad ja sisselogimine sellest arvutist. Kui lähtestad Barre, eemaldatakse andmebaas ning kõik failid, võtmed ja tõendid. Mõlemal juhul jäävad sinu kirjad teenusepakkuja juurde alles. Windowsis desinstallimisel küsitakse sinult, kas kustutada ka kirjad.

Meil ei ole rakendusest sinu kohta mingeid andmeid. Seepärast ei ole meil midagi, mida saaksime sulle väljastada, parandada või kustutada. Kui küsimus puudutab andmeid, mis on sinu e-posti teenusepakkujal, GitHubil või TI-teenusel, pöördu palun nende poole.

## Vastutus

Barre on tasuta avatud lähtekoodiga tarkvara. Saad selle sellisena, nagu see on, ilma igasuguse otsese või kaudse garantiita. Keegi ei luba, et see on veatu või turvaline, töötab alati või sobib kindlaks otstarbeks. Ükski sõltumatu asutus ei ole selle turvalisust kontrollinud. Kellelgi ei ole õigust nõuda tuge, vigade parandamist, uuendusi ega seda, et Barre või see veebisait ka edaspidi olemas oleks.

Kasutad Barret ja seda veebisaiti üksnes omal vastutusel. Ainult sina vastutad oma kirjade varukoopiate, oma arvuti ja paroolide turvalisuse ning selle kontrollimise eest, kas oluline kiri on tõesti saadetud või kätte saadud. Ära looda ainult Barrele, kui viga võiks tekitada kahju.

Seadusega lubatud ulatuses on haldaja ja kõigi Barre kallal töötavate inimeste igasugune vastutus välistatud, olenemata õiguslikust alusest. Eelkõige kehtib see järgmise kohta:

- kadunud, kahjustatud, hilinenud, valesti saadetud või saatmata kirjad ja kadunud andmed,
- möödalastud tähtajad, saamata jäänud tulu, töökatkestused ja muu kaudne kahju,
- ründed, pahavara, võltsitud kirjad ja teiste ligipääs,
- TI valed või puudulikud vastused ning vead juhendites, tõlgetes ja muus sisus,
- e-posti teenusepakkujate, GitHubi, TI-teenuste ja teiste katkestused, muudatused, kulud ja reeglid,
- teiste veebisaidid, millele Barre või see veebisait viitab või millega need ühenduse loovad.

Alles jääb ainult vastutus, mida seaduse järgi välistada ei saa, näiteks tahtluse, raske hooletuse või elu, keha või tervise kahjustamise korral. Kui mõni selle jaotise osa on kehtetu, kehtivad ülejäänud osad sellegipoolest. Täielikud tingimused on litsentsides [MIT](https://github.com/leifiyoo/Barre/blob/main/LICENSE-MIT) ja [Apache-2.0](https://github.com/leifiyoo/Barre/blob/main/LICENSE-APACHE).

## Kontakt

Selle veebisaidi haldajaga saab ühendust võtta e-posti teel, kuid ainult olulistes asjades: privaatsus, õigusküsimused ja turvaprobleemid. Privaatsust puudutavatele pöördumistele vastatakse. Muudele kirjadele ei vastata. E-posti teel ei pakuta tuge ega abi Barre seadistamisel või kasutamisel ning reklaamile, pakkumistele ja soovidele ei vastata.

Kui kirjutad, saab haldaja sinu aadressi ja kirja. Apple edastab ja salvestab need, sest aadress on iCloudis. Neid kasutatakse ainult sinu pöördumise käsitlemiseks. Aadress on päris selle lehe lõpus.

## Muudatused ja tehnilised üksikasjad

Kui Barre muutub, muutub ka see leht. Kõik varasemad versioonid on avalikult [GitHubis](https://github.com/leifiyoo/Barre/commits/main/docs/privacy.md). Kõik ühendused, mida Barre loob, ja nende kaitse on inglise keeles kirjas failis [security.md](https://github.com/leifiyoo/Barre/blob/main/docs/security.md). Lähtekood on avatud, igaüks saab seda kontrollida.
