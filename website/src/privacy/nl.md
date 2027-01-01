# Privacy

Barre is een e-mailprogramma dat op je computer draait. Het heeft geen gebruikersaccounts, je mails gaan nooit via een server van ons en wij krijgen niets van de app, tenzij je instemt met anonieme statistieken. Deze pagina beschrijft uitgebreid wat de app en deze website met gegevens doen, wie er verder nog bij betrokken is en wat je zelf kunt beslissen.

Laatst gewijzigd op 1 januari 2027.

## Je mail

Barre maakt rechtstreeks verbinding met de servers van je mailprovider. Het ontvangt mail via IMAP en verstuurt die via SMTP. Deze verbindingen zijn altijd versleuteld, servers zonder versleuteling weigert Barre. Geen enkele mail gaat ooit via een server van ons.

Barre bewaart een kopie op je computer, zodat je snel kunt lezen en zoeken. Standaard zijn dat de mails van het afgelopen jaar. Die periode kun je per account wijzigen. De database en de bijlagen zijn versleuteld. Wie je computer kan gebruiken terwijl jij bent ingelogd, kan ook Barre openen, tenzij je de app-vergrendeling met een wachtwoordzin inschakelt.

Ook je provider bewaart je mail. Daarvoor geldt zijn eigen privacyverklaring. Wat je in Barre doet, bijvoorbeeld archiveren, verwijderen of als gelezen markeren, gebeurt ook bij de provider.

## Bijlagen, afdrukken en opgeslagen bestanden

Afbeeldingen, PDF’s en tekstbestanden toont Barre zelf, in een apart proces zonder toegang tot het netwerk. Als je een bijlage in een ander programma opent, zet Barre een onversleutelde kopie in zijn eigen map. Die kopie verwijdert Barre wanneer het wordt vergrendeld, afgesloten of opnieuw gestart. Bestanden die je zelf opslaat of als PDF afdrukt, zijn niet versleuteld en blijven staan tot je ze verwijdert.

## Wachtwoorden en inloggen

Wachtwoorden staan in de versleutelde database op je computer. De sleutel daarvan staat in de wachtwoordopslag van je systeem: op Windows in Referentiebeheer, op macOS in Sleutelhanger en op Linux in GNOME Keyring of KWallet. Barre toont een wachtwoord alleen aan de mailservers van het account waar het bij hoort.

Als je inlogt met Google of Microsoft, gebeurt dat in je browser op hun pagina. Barre ziet dat wachtwoord nooit. Het krijgt zogenoemde tokens en gebruikt die alleen om je mail te lezen, te versturen en te ordenen. Het blijvende token staat in de versleutelde database. Verwijder je het account, dan verwijdert Barre de tokens en meldt het Google dat ze niet meer geldig zijn. Daarmee wordt Barre ook op je andere computers uitgelogd. Microsoft biedt daar geen mogelijkheid voor. Je kunt Barre verwijderen in de instellingen van je Microsoft-account.

Barre houdt zich bij gegevens uit Google-API’s aan de [Google API Services User Data Policy](https://developers.google.com/terms/api-services-user-data-policy), inclusief de regels voor beperkt gebruik (‘Limited Use’).

## De servers vinden

Barre kent de servers van veel providers. Als het domein van je adres onbekend is, vraagt het dat domein en de openbare lijst van Mozilla op autoconfig.thunderbird.net. Beide krijgen het domein en je IP-adres te zien, maar niet je mailadres en niet je wachtwoord.

## Afbeeldingen in mails

Bij het openen van een mail wordt niets van internet geladen. Veel mails bevatten afbeeldingen die op een server van de afzender staan. Worden die geladen, dan komt de afzender je IP-adres te weten en ook dat je de mail hebt geopend. Bij een nieuwsbrief komt hij ook te weten hoe groot je venster is en hoe scherp je scherm. Daarom vraagt Barre het eerst. Je kunt afbeeldingen voor afzonderlijke afzenders of altijd toestaan. Barre stuurt daarbij geen cookies mee en verraadt niet van welke pagina je komt.

Links gaan alleen open in je browser als je klikt. Barre haalt er eerst bekende toevoegingen uit die je volgen. Ook uitschrijven voor een nieuwsbrief gebeurt alleen als je klikt. De afzender weet dan dat je je hebt uitgeschreven.

## Logo’s van bedrijven

Barre toont alleen logo’s bij afzenders die je provider heeft gecontroleerd. Veel logo’s zitten al in Barre, daarvoor wordt niemand iets gevraagd. De andere haalt Barre van de websites van de bedrijven zelf, ongeveer één keer per maand. Standaard zijn dat alleen bekende bedrijven en afzenders die je vertrouwt. De website ziet je IP-adres en dat een mailprogramma erom vraagt. Ze komt niet te weten welke mails je hebt, en ook niet je adres.

Kies je logo’s voor alle bedrijven, dan vraagt Barre ze meteen op bij maximaal 200 bedrijven waarvan je mail hebt. Onder ‘Privacy’ kun je de logo’s ook helemaal uitzetten.

## AI

AI staat uit totdat je zelf een dienst verbindt. Ook daarna stuurt Barre alleen iets als je klikt, of voor de samenvattingen die je zelf aanzet:

- Bij het samenvatten gaan de tekst van de mail, het onderwerp en de naam van de afzender naar de dienst. Een vraag daarover verstuurt hetzelfde nog een keer, samen met je vraag en de antwoorden tot dan toe.
- Bij het schrijven met AI gaan je wens, je tekst en de mail die je beantwoordt naar de dienst.
- Samenvattingen in de lijst staan uit totdat je ze aanzet. Dan stuurt Barre nieuwe ongelezen e-mails uit je inbox vanzelf naar de dienst en zonder nieuwsbrieven: de tekst, het onderwerp en de naam van de afzender. Jij kiest hoeveel per dag, of geen limiet. Kies je ‘Alle’, dan stuurt het elke mail in de inbox, ook gelezen, oude en nieuwsbrieven. Zet je samenvattingen van geopende mails aan, dan wordt elke mail die je opent verstuurd.

De gegevens gaan rechtstreeks van je computer naar de dienst die je hebt gekozen: Anthropic, OpenAI, OpenRouter of Google. Daarvoor gelden de privacyverklaring van die dienst en de instellingen van je account daar. Barre draagt OpenAI op het antwoord niet te bewaren. OpenRouter draagt het op alleen bedrijven te gebruiken die niet verzamelen wat ze krijgen. Met Ollama blijft alles op je computer.

Voor een Claude-abonnement start Barre de Claude Code die op je computer is geïnstalleerd. Die krijgt van Barre alleen de tekst en mag geen hulpmiddelen gebruiken. Uit zichzelf meldt Claude Code een paar dingen over je computer aan Anthropic, bijvoorbeeld de versie van het systeem en de naam van de map waarin het draait.

Sleutels en aanmeldingen staan in de versleutelde database. Bij het ontkoppelen verwijdert Barre ze en meldt het ChatGPT dat de aanmelding niet meer geldig is. ChatGPT herkent Barre op deze computer aan een willekeurig nummer. Dat blijft bestaan tot je Barre reset.

## Updates

Barre zoekt naar een nieuwe versie als het start, als je het venster sluit of weer opent, als het stopt en elke vier uur. Daarvoor vraagt het GitHub of de updateserver van jouw versie. Op Windows kan ook een taak van het installatieprogramma dat doen terwijl Barre gesloten is. Daar kun je het vinkje weghalen. De server ziet je IP-adres en dat Barre erom vraagt. Barre stuurt geen versienummer, geen kenmerk van jou en niets over je mail.

## Anonieme statistieken

Sommige versies van Barre vragen één keer of je meegeteld wilt worden. Zonder jouw ja wordt er niets verzonden, en je kunt het uitzetten onder Privacy. Dan verstuurt Barre hoogstens eens per dag zijn versie, je systeem, zijn taal en of dit je allereerste melding is, die van deze week of van deze maand. Het verstuurt geen ID, geen adres en niets over je mail.

De melding gaat naar een kleine teller van ons bij Cloudflare in de VS. Cloudflare ziet je IP-adres en leidt daar het land uit af. De teller bewaart alleen totalen, niet het adres en niet de melding. [Privacybeleid van Cloudflare](https://www.cloudflare.com/privacypolicy/).

## Meldingen en spelling

Een melding toont de afzender, het onderwerp en het begin van de mail. Je systeem kan haar op het vergrendelscherm tonen. In de instellingen voor meldingen kun je dat beperken of uitzetten. Barre trekt meldingen in wanneer het wordt vergrendeld of afgesloten.

De spelling wordt op je computer gecontroleerd: door Windows, door macOS of op Linux door Barre zelf. Een woord dat je toevoegt, komt in het woordenboek van je systeem, op Linux in een bestand van Barre. Geen van beide is versleuteld.

## Logboeken en crashes

Barre schrijft een logboek op je computer. Daarin staan geen inhoud van mails, geen adressen en geen wachtwoorden. Barre verstuurt geen crashrapporten.

## Deze website

Deze website plaatst geen cookies, telt geen bezoekers en laadt niets van andere bedrijven. Lettertypen en afbeeldingen brengt ze zelf mee. Op de startpagina leest een klein script de taal van je apparaat en opent de passende pagina. Het bewaart en verstuurt niets.

De website staat bij GitHub Pages, een dienst van GitHub, Inc. in de VS. GitHub legt het IP-adres van bezoekers vast en bewaart het om veiligheidsredenen. Ook de downloads komen van GitHub. Wij krijgen deze IP-adressen niet te zien. Meer hierover staat in de [privacyverklaring van GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).

Als je ons op GitHub schrijft, bijvoorbeeld in een issue, is dat openbaar. Plaats daar alsjeblieft geen wachtwoorden en geen privémails.

## Je gegevens verwijderen

Verwijder je een account in Barre, dan verdwijnen de mails en de aanmelding ervan van deze computer. Reset je Barre, dan worden de database, alle bestanden, sleutels en tokens verwijderd. In beide gevallen blijft je mail bij de provider staan. Als je Barre op Windows verwijdert, wordt gevraagd of ook de mails moeten worden gewist.

Wij hebben uit de app geen gegevens over jou. Daarom is er niets wat we je zouden kunnen geven, corrigeren of verwijderen. Voor gegevens die je mailprovider, GitHub of een AI-dienst heeft, kun je bij hen terecht.

## Aansprakelijkheid

Barre is gratis opensourcesoftware. Je krijgt de software zoals ze is, zonder enige uitdrukkelijke of stilzwijgende garantie. Niemand belooft dat ze foutloos of veilig is, altijd werkt of geschikt is voor een bepaald doel. Geen onafhankelijke instantie heeft de veiligheid ervan gecontroleerd. Er bestaat geen recht op ondersteuning, het oplossen van fouten, updates of het voortbestaan van Barre of deze website.

Je gebruikt Barre en deze website uitsluitend op eigen risico. Alleen jij bent verantwoordelijk voor reservekopieën van je mail, voor de veiligheid van je computer en je wachtwoorden en voor het controleren of een belangrijke mail echt is verzonden of ontvangen. Vertrouw niet alleen op Barre als een fout schade zou kunnen veroorzaken.

Voor zover de wet het toestaat, is elke aansprakelijkheid van de beheerder en van iedereen die aan Barre meewerkt uitgesloten, ongeacht de rechtsgrond. Dat geldt in het bijzonder voor:

- verloren, beschadigde, vertraagde, verkeerd verzonden of niet verzonden mails en verloren gegevens,
- gemiste termijnen, gederfde winst, werkonderbreking en andere indirecte schade,
- aanvallen, schadelijke software, vervalste mails en toegang door anderen,
- onjuiste of onvolledige antwoorden van een AI en fouten in handleidingen, vertalingen en andere inhoud,
- storingen, wijzigingen, kosten en regels van mailproviders, GitHub, AI-diensten en anderen,
- websites van anderen waarnaar Barre of deze website linkt of waarmee ze verbinding maken.

Alleen de aansprakelijkheid die wettelijk niet kan worden uitgesloten blijft bestaan, bijvoorbeeld bij opzet, grove nalatigheid of schade aan leven, lichaam of gezondheid. Is een deel van deze paragraaf ongeldig, dan blijven de andere delen toch gelden. De volledige voorwaarden staan in de licenties [MIT](https://github.com/leifiyoo/Barre/blob/main/LICENSE-MIT) en [Apache-2.0](https://github.com/leifiyoo/Barre/blob/main/LICENSE-APACHE).

## Contact

De beheerder van deze website is per mail bereikbaar, maar alleen voor belangrijke zaken: privacy, juridische vragen en beveiligingsproblemen. Vragen en verzoeken over privacy worden beantwoord. Alle andere berichten worden niet beantwoord. Er is geen ondersteuning per mail, geen hulp bij het instellen of gebruiken van Barre en geen antwoord op reclame, aanbiedingen of wensen.

Als je schrijft, krijgt de beheerder je adres en je bericht. Apple verstuurt en bewaart die, omdat het adres bij iCloud hoort. Ze worden alleen gebruikt om je vraag te behandelen. Het adres staat helemaal onderaan deze pagina.

## Wijzigingen en technische details

Als Barre verandert, verandert deze pagina ook. Alle eerdere versies zijn openbaar op [GitHub](https://github.com/leifiyoo/Barre/commits/main/docs/privacy.md). Elke verbinding die Barre maakt en hoe die is beveiligd, staat in het Engels in [security.md](https://github.com/leifiyoo/Barre/blob/main/docs/security.md). De broncode is open, iedereen kan dit controleren.
