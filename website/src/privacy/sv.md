# Integritet

Barre är ett e-postprogram som körs på din dator. Det har inga användarkonton, dina mejl går aldrig via någon server hos oss och vi får ingenting från appen om du inte säger ja till anonym statistik. Den här sidan beskriver utförligt vad appen och den här webbplatsen gör med data, vilka andra som är inblandade och vad du själv kan bestämma.

Senast ändrad den 1 januari 2027.

## Din e-post

Barre ansluter direkt till din e-postleverantörs servrar. Det tar emot e-post via IMAP och skickar den via SMTP. Anslutningarna är alltid krypterade, och servrar utan kryptering avvisas av Barre. Inget mejl går någonsin via en server som är vår.

Barre sparar en kopia på din dator så att du kan läsa och söka snabbt. Som standard är det mejlen från det senaste året. Du kan ändra perioden för varje konto. Databasen och bilagorna är krypterade. Den som kan använda din dator medan du är inloggad kan också öppna Barre, om du inte slår på applåset med en lösenfras.

Även din leverantör lagrar din e-post. För det gäller leverantörens egen integritetspolicy. Det du gör i Barre, till exempel arkiverar, raderar eller markerar som läst, sker också hos leverantören.

## Bilagor, utskrifter och sparade filer

Bilder, PDF-filer och textfiler visar Barre självt, i en separat process utan tillgång till nätverket. När du öppnar en bilaga i ett annat program lägger Barre en okrypterad kopia i sin egen mapp. Den kopian raderar Barre när det låses, avslutas eller startas om. Filer som du själv sparar eller skriver ut som PDF är inte krypterade och finns kvar tills du raderar dem.

## Lösenord och inloggning

Lösenorden ligger i den krypterade databasen på din dator. Nyckeln till den ligger i systemets lösenordslager: i Windows i Autentiseringshanteraren, i macOS i Nyckelringen och i Linux i GNOME Keyring eller KWallet. Barre visar ett lösenord bara för e-postservrarna till det konto som det hör till.

När du loggar in med Google eller Microsoft sker det i din webbläsare på deras sida. Barre ser aldrig det lösenordet. Det får så kallade token och använder dem bara för att läsa, skicka och ordna din e-post. Den varaktiga token ligger i den krypterade databasen. Tar du bort kontot raderar Barre dessa token och meddelar Google att de inte längre gäller. Då loggas Barre ut även på dina andra datorer. Microsoft erbjuder inget sätt att göra det. Du kan ta bort Barre i inställningarna för ditt Microsoft-konto.

När det gäller data från Googles gränssnitt följer Barre [Google API Services User Data Policy](https://developers.google.com/terms/api-services-user-data-policy), inklusive reglerna om begränsad användning (”Limited Use”).

## Hitta servrarna

Barre känner till servrarna hos många leverantörer. Om det inte känner till domänen i din adress frågar det den domänen och Mozillas offentliga lista på autoconfig.thunderbird.net. Båda får veta domänen och din IP-adress, men inte din e-postadress och inte ditt lösenord.

## Bilder i mejl

När du öppnar ett mejl laddas ingenting från internet. Många mejl innehåller bilder som ligger på en server hos avsändaren. Om de laddas får avsändaren veta din IP-adress och att du har öppnat mejlet. När det gäller ett nyhetsbrev får avsändaren också veta hur stort ditt fönster är och hur skarp din skärm är. Därför frågar Barre först. Du kan tillåta bilder för enskilda avsändare eller alltid. Barre skickar då inga kakor och avslöjar inte vilken sida du kommer från.

Länkar öppnas i din webbläsare bara när du klickar. Barre tar först bort kända tillägg som spårar dig. Att avprenumerera på ett nyhetsbrev sker också bara när du klickar. Avsändaren får då veta att du har avslutat prenumerationen.

## Företagens logotyper

Barre visar bara logotyper för avsändare som din leverantör har kontrollerat. Många logotyper följer med Barre, och för dem tillfrågas ingen. De andra hämtar Barre från företagens egna webbplatser, ungefär en gång i månaden. Som standard gäller det bara kända företag och avsändare som du litar på. Webbplatsen ser din IP-adress och att ett e-postprogram frågar. Den får inte veta vilka mejl du har, och inte heller din adress.

Om du väljer logotyper för alla företag frågar Barre genast hos upp till 200 företag som du har mejl från. Under ”Integritet” kan du också stänga av logotyperna helt.

## AI

AI är avstängd tills du själv ansluter en tjänst. Även därefter skickar Barre något bara när du klickar, eller för sammanfattningarna som du själv slår på:

- När du sammanfattar skickas mejlets text, dess ämne och avsändarens namn till tjänsten. En fråga om det skickar samma sak en gång till, tillsammans med din fråga och svaren hittills.
- När du skriver med AI skickas din önskan, din text och mejlet du svarar på till tjänsten.
- Sammanfattningar i listan är avstängda tills du slår på dem. Då skickar Barre själv nya olästa mejl i inkorgen till tjänsten och utan nyhetsbrev: texten, ämnet och avsändarens namn. Du väljer hur många om dagen, eller ingen gräns. Väljer du ”Alla” skickar Barre all e-post i inkorgen, även läst, gammal och nyhetsbrev. Slår du på sammanfattningar av öppnad e-post skickas varje e-post du öppnar.

Uppgifterna går direkt från din dator till den tjänst du har valt: Anthropic, OpenAI, OpenRouter eller Google. Då gäller tjänstens integritetspolicy och inställningarna för ditt konto där. Barre instruerar OpenAI att inte spara svaret. OpenRouter instrueras att bara använda företag som inte samlar in det de får. Med Ollama stannar allt på din dator.

För en Claude-prenumeration startar Barre den Claude Code som är installerad på din dator. Den får bara texten från Barre och får inte använda några verktyg. På egen hand meddelar den Anthropic vissa saker om din dator, till exempel systemets version och namnet på mappen som den körs i.

Nycklar och inloggningar ligger i den krypterade databasen. När du kopplar från raderar Barre dem och meddelar ChatGPT att inloggningen inte längre gäller. ChatGPT känner igen Barre på den här datorn på ett slumpmässigt nummer. Det finns kvar tills du återställer Barre.

## Uppdateringar

Barre letar efter en ny version när det startar, när du stänger eller öppnar fönstret igen, när det avslutas och var fjärde timme. Då frågar det GitHub eller uppdateringsservern för din version. I Windows kan även en uppgift från installationsprogrammet göra det medan Barre är stängt. Där kan du ta bort bocken. Servern ser din IP-adress och att Barre frågar. Barre skickar inget versionsnummer, inget som identifierar dig och inget om din e-post.

## Anonym statistik

Vissa versioner av Barre frågar en gång om du vill räknas. Inget skickas utan att du säger ja, och du kan stänga av det under Integritet. Då skickar Barre högst en gång om dagen sin version, ditt system, sitt språk och om det är din allra första rapport, veckans eller månadens. Det skickar inget id, ingen adress och inget om din e-post.

Rapporten går till en liten räknare vi har hos Cloudflare i USA. Cloudflare ser din IP-adress och härleder landet från den. Räknaren sparar bara summor, varken adressen eller rapporten. [Cloudflares integritetspolicy](https://www.cloudflare.com/privacypolicy/).

## Aviseringar och stavning

En avisering visar avsändaren, ämnet och början av mejlet. Ditt system kan visa den på låsskärmen. I inställningarna för aviseringar kan du begränsa eller stänga av det. Barre tar tillbaka aviseringar när det låses eller avslutas.

Stavningen kontrolleras på din dator: av Windows, av macOS eller i Linux av Barre självt. Ett ord som du lägger till hamnar i systemets ordlista, i Linux i en fil som hör till Barre. Inget av detta är krypterat.

## Loggar och krascher

Barre skriver en logg på din dator. I den finns inget innehåll från mejl, inga adresser och inga lösenord. Barre skickar inga kraschrapporter.

## Den här webbplatsen

Den här webbplatsen sätter inga kakor, räknar inga besökare och laddar ingenting från andra företag. Typsnitt och bilder har den med sig själv. På startsidan läser ett litet skript vilket språk din enhet har och öppnar rätt sida. Det sparar och skickar ingenting.

Webbplatsen ligger på GitHub Pages, en tjänst från GitHub, Inc. i USA. GitHub loggar besökarnas IP-adresser och lagrar dem av säkerhetsskäl. Även nedladdningarna kommer från GitHub. Vi får inte se de här IP-adresserna. Mer om detta står i [GitHubs integritetspolicy](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).

Om du skriver till oss på GitHub, till exempel i ett ärende (issue), är det offentligt. Publicera inga lösenord och inga privata mejl där.

## Radera dina data

Om du tar bort ett konto i Barre försvinner dess mejl och dess inloggning från den här datorn. Om du återställer Barre tas databasen, alla filer, nycklar och token bort. I båda fallen finns din e-post kvar hos leverantören. När du avinstallerar i Windows får du frågan om även mejlen ska raderas.

Vi har inga data om dig från appen. Därför finns det inget som vi skulle kunna lämna ut, rätta eller radera. När det gäller data som din e-postleverantör, GitHub eller en AI-tjänst har ber vi dig vända dig dit.

## Ansvar

Barre är gratis programvara med öppen källkod. Du får den i befintligt skick, utan någon som helst uttrycklig eller underförstådd garanti. Ingen lovar att den är felfri eller säker, alltid fungerar eller passar för ett visst ändamål. Ingen oberoende instans har granskat dess säkerhet. Det finns ingen rätt till support, felrättning, uppdateringar eller till att Barre eller den här webbplatsen ska finnas kvar.

Du använder Barre och den här webbplatsen helt på egen risk. Du ensam ansvarar för säkerhetskopior av din e-post, för säkerheten för din dator och dina lösenord och för att kontrollera om ett viktigt mejl verkligen har skickats eller tagits emot. Lita inte enbart på Barre om ett fel skulle kunna orsaka skada.

Så långt lagen tillåter är allt ansvar uteslutet för den som driver webbplatsen och för alla som arbetar med Barre, oavsett rättslig grund. Det gäller särskilt för:

- förlorade, skadade, försenade, felaktigt skickade eller inte skickade mejl och förlorade data,
- missade tidsfrister, utebliven vinst, arbetsavbrott och andra indirekta skador,
- attacker, skadlig programvara, förfalskade mejl och andras åtkomst,
- felaktiga eller ofullständiga svar från en AI och fel i guider, översättningar och annat innehåll,
- avbrott, ändringar, kostnader och regler hos e-postleverantörer, GitHub, AI-tjänster och andra,
- andras webbplatser som Barre eller den här webbplatsen länkar till eller ansluter till.

Det enda ansvar som kvarstår är det som enligt lag inte kan uteslutas, till exempel vid uppsåt, grov vårdslöshet eller skador på liv, kropp eller hälsa. Om en del av det här avsnittet är ogiltig gäller de andra delarna ändå. De fullständiga villkoren finns i licenserna [MIT](https://github.com/leifiyoo/Barre/blob/main/LICENSE-MIT) och [Apache-2.0](https://github.com/leifiyoo/Barre/blob/main/LICENSE-APACHE).

## Kontakt

Den som driver den här webbplatsen kan nås via e-post, men bara i viktiga ärenden: integritet, juridiska frågor och säkerhetsproblem. Förfrågningar om integritet besvaras. Inga andra meddelanden besvaras. Det finns ingen support via e-post, ingen hjälp med att ställa in eller använda Barre och inget svar på reklam, erbjudanden eller önskemål.

Om du skriver får den som driver webbplatsen din adress och ditt meddelande. Apple överför och lagrar dem, eftersom adressen finns hos iCloud. De används bara för att hantera ditt ärende. Adressen står längst ner på den här sidan.

## Ändringar och tekniska detaljer

När Barre ändras, ändras även den här sidan. Alla tidigare versioner är offentliga på [GitHub](https://github.com/leifiyoo/Barre/commits/main/docs/privacy.md). Varje anslutning som Barre gör och hur den är skyddad står på engelska i [security.md](https://github.com/leifiyoo/Barre/blob/main/docs/security.md). Källkoden är öppen, så vem som helst kan kontrollera detta.
