# Privatliv

Barre er et mailprogram, der kører på din computer. Det har ingen brugerkonti, dine mails går aldrig gennem en server hos os, og vi får intet fra appen, medmindre du siger ja til anonym statistik. Denne side beskriver udførligt, hvad appen og dette websted gør med data, hvem der ellers er involveret, og hvad du selv kan bestemme.

Sidst ændret den 1. januar 2027.

## Din mail

Barre opretter forbindelse direkte til din mailudbyders servere. Det modtager mails via IMAP og sender dem via SMTP. Disse forbindelser er altid krypterede, og Barre afviser servere uden kryptering. Ingen mail går nogensinde gennem en server hos os.

Barre gemmer en kopi på din computer, så du hurtigt kan læse og søge. Som standard er det mails fra det seneste år. Den periode kan du ændre for hver konto. Databasen og de vedhæftede filer er krypterede. Den, der kan bruge din computer, mens du er logget ind, kan også åbne Barre, medmindre du slår applåsen til med en adgangssætning.

Din udbyder gemmer også dine mails. For det gælder udbyderens egen privatlivspolitik. Det, du gør i Barre, for eksempel arkiverer, sletter eller markerer som læst, sker også hos udbyderen.

## Vedhæftede filer, udskrivning og gemte filer

Barre viser selv billeder, PDF-filer og tekstfiler, i en adskilt proces uden adgang til netværket. Når du åbner en vedhæftet fil i et andet program, lægger Barre en ukrypteret kopi i sin egen mappe. Den kopi sletter Barre, når det bliver låst, afsluttet eller startet igen. Filer, som du selv gemmer eller udskriver som PDF, er ikke krypterede og bliver liggende, indtil du sletter dem.

## Adgangskoder og login

Adgangskoder ligger i den krypterede database på din computer. Nøglen til den ligger i systemets lager til adgangskoder: i Windows i Legitimationsstyring, i macOS i Nøglering og i Linux i GNOME Keyring eller KWallet. Barre viser kun en adgangskode til mailserverne for den konto, den hører til.

Når du logger ind med Google eller Microsoft, sker det i din browser på deres side. Barre ser aldrig den adgangskode. Det får såkaldte tokens og bruger dem kun til at læse, sende og ordne dine mails. Det varige token ligger i den krypterede database. Fjerner du kontoen, sletter Barre disse tokens og giver Google besked om, at de ikke længere gælder. Dermed bliver Barre også logget ud på dine andre computere. Microsoft tilbyder ingen måde at gøre det på. Du kan fjerne Barre i indstillingerne for din Microsoft-konto.

For data fra Googles grænseflader følger Barre [Google API Services User Data Policy](https://developers.google.com/terms/api-services-user-data-policy), herunder reglerne om begrænset brug ("Limited Use").

## At finde serverne

Barre kender serverne hos mange udbydere. Hvis det ikke kender domænet i din adresse, spørger det dette domæne og Mozillas offentlige liste på autoconfig.thunderbird.net. Begge får domænet og din IP-adresse at vide, men ikke din mailadresse og ikke din adgangskode.

## Billeder i mails

Når du åbner en mail, bliver der ikke hentet noget fra internettet. Mange mails indeholder billeder, der ligger på en server hos afsenderen. Hvis de bliver hentet, får afsenderen din IP-adresse at vide, og at du har åbnet mailen. Ved et nyhedsbrev får afsenderen også at vide, hvor stort dit vindue er, og hvor skarp din skærm er. Derfor spørger Barre først. Du kan tillade billeder for enkelte afsendere eller altid. Barre sender ingen cookies med og røber ikke, hvilken side du kommer fra.

Links bliver først åbnet i din browser, når du klikker. Barre fjerner først kendte tilføjelser, der sporer dig. Du bliver også kun afmeldt et nyhedsbrev, når du klikker. Afsenderen får så at vide, at du har afmeldt det.

## Virksomheders logoer

Barre viser kun logoer for afsendere, som din udbyder har kontrolleret. Mange logoer følger med Barre, og for dem bliver ingen spurgt. De andre henter Barre fra virksomhedernes egne websteder, cirka en gang om måneden. Som standard er det kun kendte virksomheder og afsendere, som du stoler på. Webstedet ser din IP-adresse, og at et mailprogram spørger. Det får ikke at vide, hvilke mails du har, og heller ikke din adresse.

Vælger du logoer for alle virksomheder, spørger Barre med det samme hos op til 200 virksomheder, som du har mails fra. Under "Privacy" kan du også slå logoerne helt fra.

## AI

AI er slået fra, indtil du selv forbinder en tjeneste. Også derefter sender Barre kun noget, når du klikker, eller til de resuméer, du selv slår til:

- Når du laver et resumé, bliver mailens tekst, dens emne og afsenderens navn sendt til tjenesten. Et spørgsmål til det sender det samme igen sammen med dit spørgsmål og de hidtidige svar.
- Når du skriver med AI, bliver dit ønske, din tekst og den mail, du svarer på, sendt til tjenesten.
- Resuméer i listen er slået fra, indtil du slår dem til. Så sender Barre selv nye ulæste mails fra indbakken til tjenesten, uden nyhedsbreve: teksten, emnet og afsenderens navn. Du vælger selv, hvor mange om dagen, eller ingen grænse. Vælger du »Alle«, sender Barre alle mails i indbakken, også læste, gamle og nyhedsbreve. Slår du resuméer af åbnede mails til, sendes hver mail, du åbner.

Dataene går direkte fra din computer til den tjeneste, du har valgt: Anthropic, OpenAI, OpenRouter eller Google. Her gælder tjenestens privatlivspolitik og indstillingerne for din konto der. Barre giver OpenAI besked på ikke at gemme svaret. OpenRouter får besked på kun at bruge virksomheder, der ikke indsamler det, de får. Med Ollama bliver alt på din computer.

Til et Claude-abonnement starter Barre det Claude Code, der er installeret på din computer. Det får kun teksten fra Barre og må ikke bruge værktøjer. Af sig selv giver det Anthropic nogle oplysninger om din computer, for eksempel systemets version og navnet på den mappe, det kører i.

Nøgler og logins ligger i den krypterede database. Når du afbryder forbindelsen, sletter Barre dem og giver ChatGPT besked om, at loginnet ikke længere gælder. ChatGPT genkender Barre på denne computer på et tilfældigt nummer. Det bliver, indtil du nulstiller Barre.

## Opdateringer

Barre søger efter en ny version, når det starter, når du lukker vinduet eller åbner det igen, når det afsluttes, og hver fjerde time. Til det spørger det GitHub eller opdateringsserveren for din version. I Windows kan en opgave fra installationsprogrammet også gøre det, mens Barre er lukket. Der kan du fjerne fluebenet. Serveren ser din IP-adresse, og at Barre spørger. Barre sender intet versionsnummer, intet, der identificerer dig, og intet om dine mails.

## Anonym statistik

Nogle versioner af Barre spørger én gang, om du vil tælles med. Intet sendes, medmindre du siger ja, og du kan slå det fra under Privatliv. Så sender Barre højst én gang om dagen sin version, dit system, sit sprog, og om det er din første melding overhovedet, i denne uge eller måned. Det sender intet id, ingen adresse og intet om dine mails.

Meldingen går til en lille tæller, vi har hos Cloudflare i USA. Cloudflare ser din IP-adresse og udleder landet af den. Tælleren gemmer kun summer, hverken adressen eller meldingen. [Cloudflares privatlivspolitik](https://www.cloudflare.com/privacypolicy/).

## Notifikationer og stavning

En notifikation viser afsenderen, emnet og begyndelsen af mailen. Dit system kan vise den på låseskærmen. I indstillingerne for notifikationer kan du begrænse det eller slå det fra. Barre trækker notifikationer tilbage, når det bliver låst eller afsluttet.

Stavningen bliver kontrolleret på din computer: af Windows, af macOS eller i Linux af Barre selv. Et ord, du tilføjer, kommer i systemets ordbog, i Linux i en fil, der hører til Barre. Ingen af delene er krypteret.

## Logfiler og nedbrud

Barre skriver en log på din computer. I den står intet indhold fra mails, ingen adresser og ingen adgangskoder. Barre sender ingen nedbrudsrapporter.

## Dette websted

Dette websted sætter ingen cookies, tæller ingen besøgende og henter intet fra andre virksomheder. Skrifttyper og billeder har det selv med. På forsiden læser et lille script sproget på din enhed og åbner den side, der passer. Det gemmer og sender intet.

Webstedet ligger hos GitHub Pages, en tjeneste fra GitHub, Inc. i USA. GitHub logger de besøgendes IP-adresser og gemmer dem af sikkerhedsgrunde. Også downloads kommer fra GitHub. Vi får ikke disse IP-adresser at se. Du kan læse mere om det i [GitHubs privatlivserklæring](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).

Hvis du skriver til os på GitHub, for eksempel i et issue, er det offentligt. Del venligst ingen adgangskoder og ingen private mails der.

## Slet dine data

Fjerner du en konto i Barre, forsvinder dens mails og dens login fra denne computer. Nulstiller du Barre, bliver databasen, alle filer, nøgler og tokens fjernet. I begge tilfælde bliver dine mails hos udbyderen. Når du afinstallerer i Windows, bliver du spurgt, om mailene også skal slettes.

Vi har ingen data om dig fra appen. Derfor er der intet, vi kunne udlevere, rette eller slette. Drejer det sig om data, som din mailudbyder, GitHub eller en AI-tjeneste har, så henvend dig venligst dér.

## Ansvar

Barre er gratis software med åben kildekode. Du får den, som den er, uden nogen form for udtrykkelig eller stiltiende garanti. Ingen lover, at den er fejlfri eller sikker, altid virker eller passer til et bestemt formål. Ingen uafhængig instans har kontrolleret dens sikkerhed. Der er intet krav på support, fejlrettelser, opdateringer eller på, at Barre eller dette websted fortsat findes.

Du bruger Barre og dette websted udelukkende på egen risiko. Du alene er ansvarlig for sikkerhedskopier af dine mails, for sikkerheden af din computer og dine adgangskoder og for at kontrollere, om en vigtig mail virkelig er blevet sendt eller modtaget. Stol ikke alene på Barre, hvis en fejl kan forårsage skade.

Så vidt loven tillader det, er ethvert ansvar for den, der driver webstedet, og for alle, der arbejder på Barre, udelukket, uanset retsgrundlaget. Det gælder især for:

- tabte, beskadigede, forsinkede, forkert sendte eller ikke sendte mails og tabte data,
- overskredne frister, tabt fortjeneste, afbrudt arbejde og andre indirekte skader,
- angreb, skadelig software, forfalskede mails og andres adgang,
- forkerte eller ufuldstændige svar fra en AI og fejl i vejledninger, oversættelser og andet indhold,
- nedbrud, ændringer, omkostninger og regler hos mailudbydere, GitHub, AI-tjenester og andre,
- andres websteder, som Barre eller dette websted linker til eller opretter forbindelse til.

Kun det ansvar, der ifølge loven ikke kan udelukkes, består, for eksempel ved forsæt, grov uagtsomhed eller skader på liv, legeme eller helbred. Hvis en del af dette afsnit er ugyldig, gælder de andre dele alligevel. De fuldstændige vilkår står i licenserne [MIT](https://github.com/leifiyoo/Barre/blob/main/LICENSE-MIT) og [Apache-2.0](https://github.com/leifiyoo/Barre/blob/main/LICENSE-APACHE).

## Kontakt

Den, der driver dette websted, kan kontaktes via mail, men kun i vigtige sager: privatliv, juridiske spørgsmål og sikkerhedsproblemer. Henvendelser om privatliv bliver besvaret. Ingen andre beskeder bliver besvaret. Der er ingen support via mail, ingen hjælp til at konfigurere eller bruge Barre og intet svar på reklame, tilbud eller ønsker.

Når du skriver, får den, der driver webstedet, din adresse og din besked. Apple overfører og gemmer dem, fordi adressen ligger hos iCloud. De bliver kun brugt til at behandle din henvendelse. Adressen står helt nederst på denne side.

## Ændringer og tekniske detaljer

Når Barre ændrer sig, ændrer denne side sig også. Alle tidligere versioner er offentlige på [GitHub](https://github.com/leifiyoo/Barre/commits/main/docs/privacy.md). Hver forbindelse, som Barre opretter, og hvordan den er beskyttet, står på engelsk i [security.md](https://github.com/leifiyoo/Barre/blob/main/docs/security.md). Kildekoden er åben, så alle kan kontrollere det.
