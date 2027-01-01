# Zasebnost

Barre je e-poštni program, ki deluje v vašem računalniku. Nima uporabniških računov, vaša pošta nikoli ne gre prek našega strežnika in iz aplikacije ne dobimo ničesar, razen če privolite v anonimno statistiko. Ta stran podrobno opisuje, kaj aplikacija in to spletno mesto počneta s podatki, kdo je še udeležen in o čem lahko odločate sami.

Nazadnje spremenjeno 1. januarja 2027.

## Vaša pošta

Barre se poveže neposredno s strežniki vašega ponudnika e-pošte. Pošto prejema prek IMAP in jo pošilja prek SMTP. Te povezave so vedno šifrirane, strežnike brez šifriranja Barre zavrne. Nobeno sporočilo nikoli ne gre prek našega strežnika.

Barre hrani kopijo v vašem računalniku, da lahko hitro berete in iščete. Privzeto je to pošta zadnjega leta. To obdobje lahko spremenite za vsak račun. Zbirka podatkov in priloge so šifrirane. Kdor lahko uporablja vaš računalnik, medtem ko ste prijavljeni, lahko odpre tudi Barre, razen če vklopite zaklep aplikacije z geslom.

Tudi vaš ponudnik hrani vašo pošto. Za to velja njegov pravilnik o zasebnosti. Kar naredite v Barre, na primer arhiviranje, brisanje ali označevanje kot prebrano, se zgodi tudi pri ponudniku.

## Priloge, tiskanje in shranjene datoteke

Slike, datoteke PDF in besedilne datoteke Barre prikaže sam, v ločenem procesu brez dostopa do omrežja. Če prilogo odprete v drugem programu, Barre v svojo mapo shrani nešifrirano kopijo. To kopijo izbriše, ko se zaklene, konča ali znova zažene. Datoteke, ki jih shranite sami ali natisnete kot PDF, niso šifrirane in ostanejo, dokler jih ne izbrišete.

## Gesla in prijava

Gesla so v šifrirani zbirki podatkov v vašem računalniku. Ključ zanjo je v shrambi gesel vašega sistema: v sistemu Windows v Upravitelju poverilnic, v sistemu macOS v Keychain, v sistemu Linux pa v GNOME Keyring ali KWallet. Barre pokaže geslo samo poštnim strežnikom tega računa.

Če se prijavite z Google ali Microsoft, se to zgodi v vašem brskalniku, na njihovi strani. Barre tega gesla nikoli ne vidi. Dobi tako imenovane žetone in jih uporablja samo za branje, pošiljanje in urejanje vaše pošte. Trajni žeton je v šifrirani zbirki podatkov. Če račun odstranite, Barre žetone izbriše in Googlu sporoči, da ne veljajo več. S tem se Barre odjavi tudi v vaših drugih računalnikih. Microsoft za to ne ponuja nobene poti. Barre lahko odstranite v nastavitvah svojega računa Microsoft.

Barre pri podatkih iz Googlovih vmesnikov upošteva [pravilnik o uporabniških podatkih za storitve Google API](https://developers.google.com/terms/api-services-user-data-policy), vključno s pravili o omejeni uporabi (»Limited Use«).

## Iskanje strežnikov

Barre pozna strežnike številnih ponudnikov. Če ne pozna domene vašega naslova, vpraša to domeno in javni seznam organizacije Mozilla na autoconfig.thunderbird.net. Oba izvesta domeno in vaš naslov IP, ne pa vašega e-poštnega naslova in gesla.

## Slike v sporočilih

Ko odprete sporočilo, se iz interneta ne naloži nič. Številna sporočila vsebujejo slike, ki so na strežniku pošiljatelja. Če se naložijo, pošiljatelj izve vaš naslov IP in da ste sporočilo odprli. Pri e-novicah izve tudi, kako veliko je vaše okno in kako oster je vaš zaslon. Zato Barre najprej vpraša. Slike lahko dovolite za posamezne pošiljatelje ali vedno. Barre pri tem ne pošilja piškotkov in ne razkrije, s katere strani prihajate.

Povezave se v vašem brskalniku odprejo samo, ko kliknete. Barre prej odstrani znane dodatke, ki vam sledijo. Tudi odjava od e-novic se zgodi samo, ko kliknete. Pošiljatelj takrat izve, da ste se odjavili.

## Logotipi podjetij

Barre prikaže logotipe samo pri pošiljateljih, ki jih je preveril vaš ponudnik. Veliko logotipov je že v Barre, zanje ne vpraša nikogar. Druge prenese s spletnih mest samih podjetij, približno enkrat na mesec. Privzeto so to samo znana podjetja in pošiljatelji, ki jim zaupate. Spletno mesto vidi vaš naslov IP in da sprašuje e-poštni program. Ne izve, katero pošto imate, in tudi ne vašega naslova.

Če izberete logotipe za vsa podjetja, Barre takoj vpraša do 200 podjetij, od katerih imate pošto. V razdelku »Privacy« lahko logotipe tudi povsem izklopite.

## UI

UI je izklopljena, dokler sam ne povežeš storitve. Tudi potem Barre kaj pošlje le, ko klikneš, ali za povzetke, ki jih sam vklopiš:

- Pri povzemanju storitev dobi besedilo sporočila, zadevo in ime pošiljatelja. Vprašanje o tem pošlje isto še enkrat, skupaj z vašim vprašanjem in dosedanjimi odgovori.
- Pri pisanju z UI storitev dobi vašo željo, vaše besedilo in sporočilo, na katero odgovarjate.
- Povzetki na seznamu so izklopljeni, dokler jih ne vklopiš. Takrat Barre sam pošilja storitvi nova neprebrana sporočila iz prejete pošte in brez e-novic: besedilo, zadevo in ime pošiljatelja. Koliko na dan ali brez omejitve, izbereš sam. Če izberete »Vse«, pošlje vsako sporočilo iz prejete pošte, tudi prebrana, stara in novičnike. Če vklopite povzetke odprtih sporočil, se pošlje vsako sporočilo, ki ga odprete.

Podatki gredo neposredno iz vašega računalnika k storitvi, ki ste jo izbrali: Anthropic, OpenAI, OpenRouter ali Google. Veljajo njen pravilnik o zasebnosti in nastavitve vašega računa tam. Barre naroči OpenAI, naj odgovora ne shrani. OpenRouter naroči, naj uporablja samo podjetja, ki ne zbirajo tega, kar dobijo. Z Ollama vse ostane v vašem računalniku.

Za naročnino na Claude Barre zažene Claude Code, ki je nameščen v vašem računalniku. Ta od Barre dobi samo besedilo in ne sme uporabljati nobenih orodij. Sam od sebe pa Anthropic sporoči nekaj stvari o vašem računalniku, na primer različico sistema in ime mape, v kateri teče.

Ključi in prijave so v šifrirani zbirki podatkov. Ko prekinete povezavo, jih Barre izbriše in ChatGPT sporoči, da prijava ne velja več. ChatGPT prepozna Barre v tem računalniku po naključni številki. Ta ostane, dokler Barre ne ponastavite.

## Posodobitve

Barre išče novo različico ob zagonu, ko okno zaprete ali znova odprete, ob koncu in vsake štiri ure. Za to vpraša GitHub ali strežnik za posodobitve vaše različice. V sistemu Windows lahko to naredi tudi opravilo namestitvenega programa, medtem ko je Barre zaprt. V namestitvenem programu lahko to kljukico odstranite. Strežnik vidi vaš naslov IP in da sprašuje Barre. Barre ne pošlje številke različice, vašega identifikatorja in ničesar o vaši pošti.

## Anonimna statistika

Nekatere različice Barre enkrat vprašajo, ali želite biti šteti. Brez vaše privolitve se nič ne pošlje, to pa lahko izklopite pod Zasebnost. Barre nato največ enkrat na dan pošlje svojo različico, vaš sistem, svoj jezik in ali je to vaše prvo poročilo sploh, ta teden ali ta mesec. Ne pošlje identifikatorja, naslova ali česar koli o vaši pošti.

Poročilo gre v naš majhen števec pri Cloudflare v ZDA. Cloudflare vidi vaš naslov IP in iz njega določi državo. Števec hrani le vsote, ne naslova ne poročila. [Pravilnik o zasebnosti Cloudflare](https://www.cloudflare.com/privacypolicy/).

## Obvestila in črkovanje

Obvestilo prikaže pošiljatelja, zadevo in začetek sporočila. Vaš sistem ga lahko prikaže na zaklenjenem zaslonu. V nastavitvah obvestil lahko to omejite ali izklopite. Barre obvestila umakne, ko se zaklene ali konča.

Črkovanje se preverja v vašem računalniku: preverja ga Windows, macOS ali v sistemu Linux Barre sam. Beseda, ki jo dodate, se shrani v slovar vašega sistema, v sistemu Linux pa v datoteko programa Barre. Nobeno od obojega ni šifrirano.

## Dnevniki in sesutja

Barre piše dnevnik v vašem računalniku. V njem ni vsebine sporočil, naslovov in gesel. Barre ne pošilja poročil o sesutjih.

## To spletno mesto

To spletno mesto ne nastavlja piškotkov, ne šteje obiskovalcev in ne nalaga ničesar od drugih podjetij. Pisave in slike ima svoje. Na začetni strani majhen skript prebere jezik vaše naprave in odpre ustrezno stran. Ničesar ne shrani in ne pošlje.

Spletno mesto gostuje pri GitHub Pages, storitvi podjetja GitHub, Inc. v ZDA. GitHub beleži naslov IP obiskovalcev in ga hrani iz varnostnih razlogov. Tudi prenosi prihajajo z GitHuba. Mi teh naslovov IP ne vidimo. Več o tem piše v [izjavi o zasebnosti podjetja GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).

Če nam pišete na GitHubu, na primer v zadevi (issue), je to javno. Prosimo, da tam ne objavljate gesel in zasebne pošte.

## Brisanje vaših podatkov

Če v Barre odstranite račun, njegova pošta in prijava izgineta iz tega računalnika. Če Barre ponastavite, se odstranijo zbirka podatkov, vse datoteke, ključi in žetoni. V obeh primerih vaša pošta ostane pri ponudniku. Pri odstranitvi programa v sistemu Windows ste vprašani, ali naj se izbriše tudi pošta.

Iz aplikacije nimamo nobenih podatkov o vas. Zato ni ničesar, kar bi vam lahko izročili, popravili ali izbrisali. Glede podatkov, ki jih ima vaš ponudnik e-pošte, GitHub ali storitev UI, se obrnite nanje.

## Odgovornost

Barre je brezplačna programska oprema odprte kode. Dobite jo takšno, kakršna je, brez kakršnega koli izrecnega ali implicitnega jamstva. Nihče ne obljublja, da je brez napak ali varna, da vedno deluje ali da ustreza določenemu namenu. Njene varnosti ni preveril noben neodvisen organ. Nihče nima pravice do podpore, odpravljanja napak, posodobitev ali do tega, da bosta Barre ali to spletno mesto obstajala še naprej.

Barre in to spletno mesto uporabljate izključno na lastno odgovornost. Samo vi ste odgovorni za varnostne kopije svoje pošte, za varnost svojega računalnika in gesel ter za to, da preverite, ali je bilo pomembno sporočilo res poslano ali prejeto. Ne zanašajte se samo na Barre, če bi napaka lahko povzročila škodo.

V obsegu, ki ga dovoljuje zakon, je vsa odgovornost upravljavca in vseh, ki sodelujejo pri Barre, izključena, ne glede na pravno podlago. To velja zlasti za:

- izgubljena, poškodovana, zapoznela, napačno poslana ali neposlana sporočila in izgubljene podatke,
- zamujene roke, izgubljeni dobiček, izpad dela in drugo posredno škodo,
- napade, zlonamerno programsko opremo, ponarejena sporočila in dostop drugih,
- napačne ali nepopolne odgovore UI ter napake v vodnikih, prevodih in drugih vsebinah,
- izpade, spremembe, stroške in pravila ponudnikov e-pošte, GitHuba, storitev UI in drugih,
- spletna mesta drugih, na katera Barre ali to spletno mesto vsebuje povezave ali s katerimi se poveže.

Ostane samo odgovornost, ki je po zakonu ni mogoče izključiti, na primer pri naklepu, hudi malomarnosti ali škodi za življenje, telo ali zdravje. Če je del tega razdelka neveljaven, drugi deli kljub temu veljajo. Celotni pogoji so v licencah [MIT](https://github.com/leifiyoo/Barre/blob/main/LICENSE-MIT) in [Apache-2.0](https://github.com/leifiyoo/Barre/blob/main/LICENSE-APACHE).

## Stik

Upravljavec tega spletnega mesta je dosegljiv po e-pošti, vendar samo za pomembne zadeve: zasebnost, pravna vprašanja in varnostne težave. Na zahteve v zvezi z zasebnostjo odgovarjamo. Na vsa druga sporočila ne odgovarjamo. Po e-pošti ni podpore, ni pomoči pri nastavitvi ali uporabi Barre in ni odgovorov na oglase, ponudbe ali želje.

Če pišete, upravljavec dobi vaš naslov in vaše sporočilo. Apple ju prenese in shrani, ker je naslov pri iCloud. Uporabita se samo za obravnavo vaše zadeve. Naslov je čisto na koncu te strani.

## Spremembe in tehnične podrobnosti

Če se Barre spremeni, se spremeni tudi ta stran. Vse prejšnje različice so javno na voljo na [GitHubu](https://github.com/leifiyoo/Barre/commits/main/docs/privacy.md). Vsaka povezava, ki jo Barre vzpostavi, in njena zaščita sta v angleščini opisani v [security.md](https://github.com/leifiyoo/Barre/blob/main/docs/security.md). Izvorna koda je odprta, to lahko preveri vsak.
