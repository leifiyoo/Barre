# Personvern

Barre er et e-postprogram som kjører på datamaskinen din. Det har ingen brukerkontoer, e-postene dine går aldri gjennom en server hos oss, og vi får ingenting fra appen med mindre du sier ja til anonym statistikk. Denne siden beskriver utførlig hva appen og dette nettstedet gjør med data, hvem andre som er involvert, og hva du selv kan bestemme.

Sist endret 1. januar 2027.

## E-posten din

Barre kobler seg direkte til serverne til e-postleverandøren din. Det mottar e-post via IMAP og sender den via SMTP. Disse forbindelsene er alltid kryptert, og Barre avviser servere uten kryptering. Ingen e-post går noen gang via en server hos oss.

Barre lagrer en kopi på datamaskinen din, slik at du kan lese og søke raskt. Som standard er det e-postene fra det siste året. Denne perioden kan du endre for hver konto. Databasen og vedleggene er kryptert. Den som kan bruke datamaskinen din mens du er logget på, kan også åpne Barre, med mindre du slår på applåsen med en passfrase.

Leverandøren din lagrer også e-postene dine. For det gjelder leverandørens egen personvernerklæring. Det du gjør i Barre, for eksempel arkiverer, sletter eller merker som lest, skjer også hos leverandøren.

## Vedlegg, utskrift og lagrede filer

Bilder, PDF-filer og tekstfiler viser Barre selv, i en egen prosess uten tilgang til nettet. Når du åpner et vedlegg i et annet program, legger Barre en ukryptert kopi i sin egen mappe. Denne kopien sletter Barre når det låses, avsluttes eller startes på nytt. Filer som du selv lagrer eller skriver ut som PDF, er ikke kryptert og blir liggende til du sletter dem.

## Passord og pålogging

Passord ligger i den krypterte databasen på datamaskinen din. Nøkkelen til den ligger i passordlageret i systemet ditt: i Windows i Legitimasjonsbehandling, i macOS i Nøkkelring og i Linux i GNOME Keyring eller KWallet. Barre viser et passord bare til e-postserverne for kontoen det hører til.

Når du logger på med Google eller Microsoft, skjer det i nettleseren din på deres side. Barre ser aldri dette passordet. Det får såkalte tokener og bruker dem bare til å lese, sende og ordne e-postene dine. Det varige tokenet ligger i den krypterte databasen. Fjerner du kontoen, sletter Barre tokenene og gir Google beskjed om at de ikke lenger gjelder. Dermed blir Barre også logget av på de andre datamaskinene dine. Microsoft tilbyr ingen måte å gjøre dette på. Du kan fjerne Barre i innstillingene for Microsoft-kontoen din.

For data fra Googles grensesnitt følger Barre [Google API Services User Data Policy](https://developers.google.com/terms/api-services-user-data-policy), inkludert reglene om begrenset bruk («Limited Use»).

## Finne serverne

Barre kjenner serverne til mange leverandører. Hvis det ikke kjenner domenet i adressen din, spør det dette domenet og den offentlige listen til Mozilla på autoconfig.thunderbird.net. Begge får vite domenet og IP-adressen din, men ikke e-postadressen din og ikke passordet ditt.

## Bilder i e-poster

Når du åpner en e-post, lastes ingenting fra internett. Mange e-poster inneholder bilder som ligger på en server hos avsenderen. Hvis de lastes, får avsenderen vite IP-adressen din og at du har åpnet e-posten. Ved et nyhetsbrev får avsenderen også vite hvor stort vinduet ditt er, og hvor skarp skjermen din er. Derfor spør Barre først. Du kan tillate bilder for enkelte avsendere eller alltid. Barre sender ingen informasjonskapsler og røper ikke hvilken side du kommer fra.

Lenker åpnes i nettleseren din bare når du klikker. Barre fjerner først kjente tillegg som sporer deg. Du blir også bare meldt av et nyhetsbrev når du klikker. Avsenderen får da vite at du har meldt deg av.

## Logoer fra selskaper

Barre viser bare logoer for avsendere som leverandøren din har kontrollert. Mange logoer følger med Barre, og for dem blir ingen spurt. De andre henter Barre fra selskapenes egne nettsteder, omtrent en gang i måneden. Som standard er det bare kjente selskaper og avsendere du stoler på. Nettstedet ser IP-adressen din og at et e-postprogram spør. Det får ikke vite hvilke e-poster du har, og heller ikke adressen din.

Velger du logoer for alle selskaper, spør Barre med en gang hos opptil 200 selskaper som du har e-post fra. Under «Privacy» kan du også slå av logoene helt.

## KI

KI er av til du selv kobler til en tjeneste. Også etterpå sender Barre bare noe når du klikker, eller til sammendragene du selv slår på:

- Når du lager et sammendrag, sendes teksten i e-posten, emnet og navnet på avsenderen til tjenesten. Et spørsmål om den sender det samme en gang til, sammen med spørsmålet ditt og svarene så langt.
- Når du skriver med KI, sendes ønsket ditt, teksten din og e-posten du svarer på, til tjenesten.
- Sammendrag i listen er av til du slår dem på. Da sender Barre selv nye uleste e-poster fra innboksen til tjenesten og uten nyhetsbrev: teksten, emnet og navnet til avsenderen. Du velger selv hvor mange om dagen, eller ingen grense. Velger du «Alle», sender Barre all e-post i innboksen, også lest, gammel og nyhetsbrev. Slår du på sammendrag av åpnet e-post, sendes hver e-post du åpner.

Dataene går direkte fra datamaskinen din til tjenesten du har valgt: Anthropic, OpenAI, OpenRouter eller Google. Da gjelder personvernerklæringen til tjenesten og innstillingene for kontoen din der. Barre gir OpenAI beskjed om ikke å lagre svaret. OpenRouter får beskjed om bare å bruke selskaper som ikke samler inn det de får. Med Ollama blir alt på datamaskinen din.

For et Claude-abonnement starter Barre det Claude Code som er installert på datamaskinen din. Det får bare teksten fra Barre og har ikke lov til å bruke verktøy. På egen hånd gir det Anthropic noen opplysninger om datamaskinen din, for eksempel versjonen av systemet og navnet på mappen det kjører i.

Nøkler og pålogginger ligger i den krypterte databasen. Når du kobler fra, sletter Barre dem og gir ChatGPT beskjed om at påloggingen ikke lenger gjelder. ChatGPT kjenner igjen Barre på denne datamaskinen på et tilfeldig nummer. Det blir værende til du tilbakestiller Barre.

## Oppdateringer

Barre ser etter en ny versjon når det starter, når du lukker vinduet eller åpner det igjen, når det avsluttes, og hver fjerde time. Da spør det GitHub eller oppdateringsserveren for versjonen din. I Windows kan også en oppgave fra installasjonsprogrammet gjøre dette mens Barre er lukket. Der kan du fjerne haken. Serveren ser IP-adressen din og at Barre spør. Barre sender ikke noe versjonsnummer, ikke noe som identifiserer deg, og ingenting om e-postene dine.

## Anonym statistikk

Noen versjoner av Barre spør én gang om du vil bli telt med. Ingenting sendes uten at du sier ja, og du kan slå det av under Personvern. Da sender Barre høyst én gang om dagen sin versjon, systemet ditt, språket sitt og om dette er din første melding noensinne, denne uken eller måneden. Det sender ingen ID, ingen adresse og ingenting om e-posten din.

Meldingen går til en liten teller vi har hos Cloudflare i USA. Cloudflare ser IP-adressen din og finner landet ut fra den. Telleren lagrer bare summer, verken adressen eller meldingen. [Cloudflares personvernerklæring](https://www.cloudflare.com/privacypolicy/).

## Varsler og stavekontroll

Et varsel viser avsenderen, emnet og begynnelsen av e-posten. Systemet ditt kan vise det på låseskjermen. I innstillingene for varsler kan du begrense dette eller slå det av. Barre trekker tilbake varsler når det låses eller avsluttes.

Rettskrivingen kontrolleres på datamaskinen din: av Windows, av macOS eller i Linux av Barre selv. Et ord du legger til, havner i ordlisten i systemet ditt, i Linux i en fil som hører til Barre. Ingen av delene er kryptert.

## Logger og krasj

Barre skriver en logg på datamaskinen din. I den står ikke noe av innholdet i e-postene, ingen adresser og ingen passord. Barre sender ingen krasjrapporter.

## Dette nettstedet

Dette nettstedet setter ingen informasjonskapsler, teller ingen besøkende og laster ingenting fra andre selskaper. Skrifter og bilder har det med selv. På forsiden leser et lite skript språket på enheten din og åpner siden som passer. Det lagrer og sender ingenting.

Nettstedet ligger hos GitHub Pages, en tjeneste fra GitHub, Inc. i USA. GitHub logger IP-adressene til de besøkende og lagrer dem av sikkerhetsgrunner. Også nedlastingene kommer fra GitHub. Vi får ikke se disse IP-adressene. Mer om dette står i [personvernerklæringen til GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).

Hvis du skriver til oss på GitHub, for eksempel i en issue, er det offentlig. Ikke legg ut passord eller private e-poster der.

## Slette dataene dine

Fjerner du en konto i Barre, forsvinner e-postene og påloggingen til kontoen fra denne datamaskinen. Tilbakestiller du Barre, fjernes databasen, alle filer, nøkler og tokener. I begge tilfeller blir e-postene dine værende hos leverandøren. Når du avinstallerer i Windows, blir du spurt om e-postene også skal slettes.

Vi har ingen data om deg fra appen. Derfor er det ingenting vi kunne ha utlevert, rettet eller slettet. Gjelder det data som e-postleverandøren din, GitHub eller en KI-tjeneste har, ber vi deg henvende deg dit.

## Ansvar

Barre er gratis programvare med åpen kildekode. Du får den som den er, uten noen form for uttrykkelig eller underforstått garanti. Ingen lover at den er feilfri eller sikker, alltid fungerer eller passer til et bestemt formål. Ingen uavhengig instans har kontrollert sikkerheten. Du har ikke krav på støtte, feilretting, oppdateringer eller på at Barre eller dette nettstedet fortsatt skal finnes.

Du bruker Barre og dette nettstedet utelukkende på egen risiko. Du alene er ansvarlig for sikkerhetskopier av e-postene dine, for sikkerheten til datamaskinen og passordene dine og for å kontrollere om en viktig e-post virkelig er sendt eller mottatt. Ikke stol på Barre alene hvis en feil kan føre til skade.

Så langt loven tillater det, er ethvert ansvar for den som driver nettstedet, og for alle som arbeider med Barre, utelukket, uansett rettslig grunnlag. Det gjelder særlig for:

- tapte, skadede, forsinkede, feilsendte eller ikke sendte e-poster og tapte data,
- oversittede frister, tapt fortjeneste, avbrutt arbeid og andre indirekte tap,
- angrep, skadelig programvare, forfalskede e-poster og andres tilgang,
- feil eller ufullstendige svar fra en KI og feil i veiledninger, oversettelser og annet innhold,
- driftsavbrudd, endringer, kostnader og regler hos e-postleverandører, GitHub, KI-tjenester og andre,
- andres nettsteder som Barre eller dette nettstedet lenker til eller kobler seg til.

Bare det ansvaret som etter loven ikke kan utelukkes, blir stående, for eksempel ved forsett, grov uaktsomhet eller skade på liv, kropp eller helse. Hvis en del av dette avsnittet er ugyldig, gjelder de andre delene likevel. De fullstendige vilkårene står i lisensene [MIT](https://github.com/leifiyoo/Barre/blob/main/LICENSE-MIT) og [Apache-2.0](https://github.com/leifiyoo/Barre/blob/main/LICENSE-APACHE).

## Kontakt

Den som driver dette nettstedet, kan nås på e-post, men bare i viktige saker: personvern, juridiske spørsmål og sikkerhetsproblemer. Henvendelser om personvern blir besvart. Ingen andre meldinger blir besvart. Det finnes ingen støtte på e-post, ingen hjelp til å sette opp eller bruke Barre og ikke noe svar på reklame, tilbud eller ønsker.

Når du skriver, får den som driver nettstedet, adressen din og meldingen din. Apple overfører og lagrer dem, fordi adressen ligger hos iCloud. De brukes bare til å behandle henvendelsen din. Adressen står helt nederst på denne siden.

## Endringer og tekniske detaljer

Når Barre endrer seg, endres også denne siden. Alle tidligere versjoner er offentlige på [GitHub](https://github.com/leifiyoo/Barre/commits/main/docs/privacy.md). Hver forbindelse som Barre oppretter, og hvordan den er beskyttet, står på engelsk i [security.md](https://github.com/leifiyoo/Barre/blob/main/docs/security.md). Kildekoden er åpen, så alle kan kontrollere dette.
