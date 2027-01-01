# Privatnost

Barre je program za e-poštu koji radi na vašem računalu. Nema korisničke račune, vaše poruke nikad ne prolaze kroz naš poslužitelj i od aplikacije ne dobivamo ništa ako ne pristanete na anonimnu statistiku. Ova stranica detaljno opisuje što aplikacija i ovo web-mjesto rade s podacima, tko još u tome sudjeluje i o čemu možete sami odlučiti.

Zadnja izmjena 1. siječnja 2027.

## Vaša e-pošta

Barre se izravno povezuje s poslužiteljima vašeg pružatelja e-pošte. Poruke prima putem IMAP-a, a šalje ih putem SMTP-a. Te su veze uvijek šifrirane, a poslužitelje bez šifriranja Barre odbija. Nijedna poruka nikad ne prolazi kroz naš poslužitelj.

Barre sprema kopiju na vaše računalo kako biste mogli brzo čitati i pretraživati. Prema zadanim postavkama to su poruke iz posljednjih godinu dana. To razdoblje možete promijeniti za svaki račun. Baza podataka i privici su šifrirani. Tko može koristiti vaše računalo dok ste prijavljeni, može otvoriti i Barre, osim ako uključite zaključavanje aplikacije lozinkom.

I vaš pružatelj sprema vašu e-poštu. Za to vrijede njegova vlastita pravila o privatnosti. Ono što radite u Barreu, primjerice arhiviranje, brisanje ili označavanje kao pročitano, događa se i kod pružatelja.

## Privici, ispis i spremljene datoteke

Slike, PDF-ove i tekstualne datoteke Barre prikazuje sam, u odvojenom procesu bez pristupa mreži. Kad privitak otvorite u drugom programu, Barre sprema nešifriranu kopiju u vlastitu mapu. Tu kopiju briše kad se zaključa, zatvori ili ponovno pokrene. Datoteke koje sami spremite ili ispišete u PDF nisu šifrirane i ostaju dok ih ne izbrišete.

## Lozinke i prijava

Lozinke se nalaze u šifriranoj bazi podataka na vašem računalu. Ključ za nju nalazi se u spremištu lozinki vašeg sustava: u Windowsima u Upravitelju vjerodajnica, u macOS-u u Privjesku ključeva, a u Linuxu u GNOME Keyringu ili KWalletu. Barre lozinku daje samo poslužiteljima e-pošte tog računa.

Kad se prijavljujete putem Googlea ili Microsofta, to se odvija u vašem pregledniku, na njihovoj stranici. Barre tu lozinku nikad ne vidi. Dobiva takozvane tokene i koristi ih samo za čitanje, slanje i razvrstavanje vaše pošte. Trajni token nalazi se u šifriranoj bazi podataka. Ako uklonite račun, Barre briše tokene i javlja Googleu da više ne vrijede. Time se Barre odjavljuje i na vašim drugim računalima. Microsoft ne nudi takvu mogućnost. Barre možete ukloniti u postavkama svojeg Microsoft računa.

Kod podataka iz Googleovih sučelja Barre se pridržava pravila [Google API Services User Data Policy](https://developers.google.com/terms/api-services-user-data-policy), uključujući pravila o ograničenoj upotrebi („Limited Use”).

## Pronalaženje poslužitelja

Barre poznaje poslužitelje mnogih pružatelja. Ako ne poznaje domenu vaše adrese, pita tu domenu i javni popis organizacije Mozilla na autoconfig.thunderbird.net. Obje strane doznaju domenu i vašu IP adresu, ali ne i vašu adresu e-pošte ni vašu lozinku.

## Slike u porukama

Pri otvaranju poruke ništa se ne učitava s interneta. Mnoge poruke sadrže slike koje se nalaze na poslužitelju pošiljatelja. Ako se učitaju, pošiljatelj doznaje vašu IP adresu i to da ste otvorili poruku. Kod newslettera doznaje i koliko je velik vaš prozor i koliko je oštar vaš zaslon. Zato Barre prvo pita. Slike možete dopustiti za pojedine pošiljatelje ili uvijek. Barre pritom ne šalje kolačiće i ne otkriva s koje stranice dolazite.

Poveznice se otvaraju u vašem pregledniku samo kad kliknete. Barre iz njih prije toga uklanja poznate parametre koji vas prate. I odjava s newslettera provodi se samo kad kliknete. Pošiljatelj tada doznaje da ste se odjavili.

## Logotipi tvrtki

Barre prikazuje logotipe samo za pošiljatelje koje je provjerio vaš pružatelj. Mnogi logotipi dolaze s Barreom i za njih se nikoga ne pita. Ostale Barre preuzima s web-stranica samih tvrtki, otprilike jednom mjesečno. Prema zadanim postavkama to su samo poznate tvrtke i pošiljatelji kojima vjerujete. Web-stranica vidi vašu IP adresu i to da pita program za e-poštu. Ne doznaje koje poruke imate ni vašu adresu.

Ako odaberete logotipe za sve tvrtke, Barre odmah pita do 200 tvrtki od kojih imate poruke. Pod „Privacy” možete logotipe i potpuno isključiti.

## AI

AI je isključen dok sam ne povežeš uslugu. I nakon toga Barre nešto šalje samo kada klikneš ili za sažetke koje sam uključiš:

- Pri sažimanju usluga dobiva tekst poruke, njezin predmet i ime pošiljatelja. Pitanje o poruci šalje isto još jednom, zajedno s vašim pitanjem i dosadašnjim odgovorima.
- Pri pisanju uz AI usluga dobiva vašu želju, vaš tekst i poruku na koju odgovarate.
- Sažeci na popisu isključeni su dok ih ne uključiš. Tada Barre sam šalje usluzi nove nepročitane poruke iz ulazne pošte i bez newslettera: tekst, predmet i ime pošiljatelja. Ti biraš koliko na dan ili bez ograničenja. Ako odaberete „Sve”, šalje svaku poruku iz pristigle pošte, i pročitane, stare i biltene. Ako uključite sažetke otvorenih poruka, šalje se svaka poruka koju otvorite.

Podaci idu izravno s vašeg računala usluzi koju ste odabrali: Anthropic, OpenAI, OpenRouter ili Google. Vrijede njezina pravila o privatnosti i postavke vašeg računa ondje. Barre nalaže OpenAI-ju da ne sprema odgovor. OpenRouteru nalaže da koristi samo tvrtke koje ne prikupljaju ono što dobiju. Uz program Ollama sve ostaje na vašem računalu.

Za pretplatu na Claude Barre pokreće Claude Code koji je instaliran na vašem računalu. Od Barrea dobiva samo tekst i ne smije koristiti nikakve alate. Sam od sebe javlja Anthropicu neke podatke o vašem računalu, primjerice verziju sustava i naziv mape u kojoj radi.

Ključevi i prijave nalaze se u šifriranoj bazi podataka. Pri prekidu veze Barre ih briše i javlja ChatGPT-ju da prijava više ne vrijedi. ChatGPT prepoznaje Barre na ovom računalu po nasumičnom broju. Taj broj ostaje dok ne resetirate Barre.

## Ažuriranja

Barre traži novu verziju kad se pokrene, kad zatvorite ili ponovno otvorite prozor, kad završava s radom i svaka četiri sata. Pritom pita GitHub ili poslužitelj za ažuriranja vaše verzije. U Windowsima to može raditi i zadatak instalacijskog programa dok je Barre zatvoren. Ondje možete ukloniti kvačicu. Poslužitelj vidi vašu IP adresu i to da pita Barre. Barre ne šalje broj verzije, nikakav vaš identifikator ni išta o vašoj pošti.

## Anonimna statistika

Neke verzije Barrea jednom pitaju želite li biti ubrojeni. Bez vašeg pristanka ništa se ne šalje, a to možete isključiti pod Privatnost. Barre tada najviše jednom dnevno šalje svoju verziju, vaš sustav, svoj jezik i je li to vaša prva prijava uopće, ovaj tjedan ili ovaj mjesec. Ne šalje identifikator, adresu ni išta o vašoj pošti.

Prijava ide u naš mali brojač kod Cloudflarea u SAD-u. Cloudflare vidi vašu IP adresu i iz nje određuje zemlju. Brojač čuva samo zbrojeve, ne adresu ni prijavu. [Pravila privatnosti tvrtke Cloudflare](https://www.cloudflare.com/privacypolicy/).

## Obavijesti i pravopis

Obavijest prikazuje pošiljatelja, predmet i početak poruke. Vaš je sustav može prikazati na zaključanom zaslonu. U postavkama obavijesti to možete ograničiti ili isključiti. Barre povlači obavijesti kad se zaključa ili zatvori.

Pravopis se provjerava na vašem računalu: provjeravaju ga Windowsi, macOS ili, u Linuxu, sam Barre. Riječ koju dodate ide u rječnik vašeg sustava, a u Linuxu u Barreovu datoteku. Ni rječnik ni datoteka nisu šifrirani.

## Zapisnici i rušenja

Barre vodi zapisnik na vašem računalu. U njemu nema sadržaja poruka, adresa ni lozinki. Barre ne šalje izvješća o rušenju.

## Ovo web-mjesto

Ovo web-mjesto ne postavlja kolačiće, ne broji posjetitelje i ne učitava ništa od drugih tvrtki. Fontovi i slike njegov su dio. Na početnoj stranici mala skripta čita jezik vašeg uređaja i otvara odgovarajuću stranicu. Ništa ne sprema i ne šalje.

Web-mjesto se nalazi na usluzi GitHub Pages tvrtke GitHub, Inc. u SAD-u. GitHub bilježi IP adrese posjetitelja i čuva ih iz sigurnosnih razloga. I preuzimanja dolaze s GitHuba. Mi te IP adrese ne vidimo. Više o tome piše u [GitHubovoj izjavi o privatnosti](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).

Ako nam pišete na GitHubu, primjerice u prijavi problema, to je javno. Molimo vas da ondje ne objavljujete lozinke ni privatne poruke.

## Brisanje vaših podataka

Ako u Barreu uklonite račun, njegove poruke i prijava nestaju s ovog računala. Ako resetirate Barre, uklanjaju se baza podataka, sve datoteke, ključevi i tokeni. U oba slučaja vaše poruke ostaju kod pružatelja. Pri deinstalaciji u Windowsima bit ćete upitani treba li izbrisati i poruke.

Iz aplikacije nemamo nikakvih podataka o vama. Zato nema ničega što bismo vam mogli dati, ispraviti ili izbrisati. Za podatke koje ima vaš pružatelj e-pošte, GitHub ili neka AI usluga obratite se izravno njima.

## Odgovornost

Barre je besplatan softver otvorenog koda. Dobivate ga takvog kakav jest, bez ikakvog izričitog ili prešutnog jamstva. Nitko ne obećava da nema pogrešaka ili da je siguran, da uvijek radi ili da odgovara određenoj svrsi. Nijedno neovisno tijelo nije provjerilo njegovu sigurnost. Ne postoji pravo na podršku, ispravljanje pogrešaka, ažuriranja ni na to da će Barre ili ovo web-mjesto i dalje postojati.

Barre i ovo web-mjesto koristite isključivo na vlastitu odgovornost. Samo ste vi odgovorni za sigurnosne kopije svoje pošte, za sigurnost svojeg računala i svojih lozinki te za provjeru je li važna poruka doista poslana ili primljena. Ne oslanjajte se samo na Barre ondje gdje bi pogreška mogla prouzročiti štetu.

U mjeri u kojoj to zakon dopušta, isključena je svaka odgovornost operatera i svih koji rade na Barreu, bez obzira na pravnu osnovu. To osobito vrijedi za:

- izgubljene, oštećene, zakašnjele, pogrešno poslane ili neposlane poruke i izgubljene podatke,
- propuštene rokove, izmaklu dobit, prekid rada i drugu neizravnu štetu,
- napade, zlonamjerni softver, krivotvorene poruke i pristup drugih osoba,
- netočne ili nepotpune odgovore AI-ja i pogreške u vodičima, prijevodima i drugom sadržaju,
- prekide, promjene, troškove i pravila pružatelja e-pošte, GitHuba, AI usluga i drugih,
- tuđe web-stranice na koje vode poveznice iz Barrea ili s ovog web-mjesta ili s kojima se oni povezuju.

Ostaje samo odgovornost koju zakon ne dopušta isključiti, primjerice za namjeru, krajnju nepažnju ili štetu za život, tijelo ili zdravlje. Ako je neki dio ovog odjeljka nevažeći, ostali dijelovi ipak vrijede. Potpuni uvjeti nalaze se u licencijama [MIT](https://github.com/leifiyoo/Barre/blob/main/LICENSE-MIT) i [Apache-2.0](https://github.com/leifiyoo/Barre/blob/main/LICENSE-APACHE).

## Kontakt

Operateru ovog web-mjesta možete se obratiti e-poštom, ali samo zbog važnih stvari: privatnosti, pravnih pitanja i sigurnosnih problema. Na upite o privatnosti odgovaramo. Na sve ostale poruke ne odgovaramo. Nema podrške e-poštom, nema pomoći pri postavljanju ili korištenju Barrea i nema odgovora na reklame, ponude ili želje.

Ako pišete, operater dobiva vašu adresu i vašu poruku. Apple ih prenosi i sprema jer je adresa na iCloudu. Koriste se samo za obradu vašeg upita. Adresa se nalazi na samom kraju ove stranice.

## Promjene i tehničke pojedinosti

Kad se Barre promijeni, mijenja se i ova stranica. Sve ranije verzije javno su dostupne na [GitHubu](https://github.com/leifiyoo/Barre/commits/main/docs/privacy.md). Svaku vezu koju Barre uspostavlja i način njezine zaštite opisuje na engleskom [security.md](https://github.com/leifiyoo/Barre/blob/main/docs/security.md). Izvorni je kod otvoren, svatko to može provjeriti.
