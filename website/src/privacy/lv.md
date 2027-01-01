# Privātums

Barre ir e-pasta programma, kas darbojas jūsu datorā. Tai nav lietotāju kontu, jūsu vēstules nekad neiet caur mūsu serveri, un mēs no lietotnes nesaņemam neko, ja vien nepiekrītat anonīmai statistikai. Šajā lapā sīki aprakstīts, ko lietotne un šī vietne dara ar datiem, kas vēl ir iesaistīts un ko varat izlemt jūs paši.

Pēdējoreiz mainīts 2027. gada 1. janvārī.

## Jūsu pasts

Barre savienojas tieši ar jūsu e-pasta pakalpojuma serveriem. Tā saņem pastu, izmantojot IMAP, un sūta to, izmantojot SMTP. Šie savienojumi vienmēr ir šifrēti, un serverus bez šifrēšanas Barre noraida. Neviena vēstule nekad neiet caur mūsu serveri.

Barre glabā kopiju jūsu datorā, lai jūs varētu ātri lasīt un meklēt. Pēc noklusējuma tās ir pēdējā gada vēstules. Šo laika posmu varat mainīt katram kontam. Datubāze un pielikumi ir šifrēti. Tas, kurš var lietot jūsu datoru, kamēr esat pierakstījies, var atvērt arī Barre, ja vien neieslēdzat lietotnes bloķēšanu ar paroles frāzi.

Arī jūsu e-pasta pakalpojums glabā jūsu pastu. Uz to attiecas tā paša privātuma politika. Tas, ko darāt programmā Barre, piemēram, arhivējat, dzēšat vai atzīmējat kā izlasītu, notiek arī pakalpojuma serverī.

## Pielikumi, drukāšana un saglabātie faili

Attēlus, PDF un teksta failus Barre parāda pati, atsevišķā procesā bez piekļuves tīklam. Ja atverat pielikumu citā programmā, Barre ievieto nešifrētu kopiju savā mapē. Šo kopiju Barre izdzēš, kad to bloķē, aizver vai palaiž no jauna. Faili, kurus saglabājat paši vai drukājat kā PDF, nav šifrēti un paliek, līdz tos izdzēšat.

## Paroles un pierakstīšanās

Paroles atrodas šifrētajā datubāzē jūsu datorā. Tās atslēga atrodas jūsu sistēmas paroļu krātuvē: Windows sistēmā akreditācijas datu pārvaldniekā, macOS sistēmā Keychain un Linux sistēmā GNOME Keyring vai KWallet. Barre paroli parāda tikai attiecīgā konta pasta serveriem.

Ja pierakstāties ar Google vai Microsoft, tas notiek jūsu pārlūkā viņu lapā. Barre šo paroli nekad neredz. Tā saņem tā sauktos marķierus (token) un izmanto tos tikai, lai lasītu, sūtītu un kārtotu jūsu pastu. Pastāvīgais marķieris atrodas šifrētajā datubāzē. Ja noņemat kontu, Barre izdzēš marķierus un paziņo Google, ka tie vairs nav derīgi. Līdz ar to Barre tiek izrakstīta arī jūsu citos datoros. Microsoft šādu iespēju nepiedāvā. Varat noņemt Barre sava Microsoft konta iestatījumos.

Attiecībā uz datiem no Google saskarnēm Barre ievēro [Google API Services User Data Policy](https://developers.google.com/terms/api-services-user-data-policy), tostarp ierobežotas izmantošanas noteikumus (“Limited Use”).

## Serveru atrašana

Barre pazīst daudzu pakalpojumu serverus. Ja tā nepazīst jūsu adreses domēnu, tā jautā šim domēnam un Mozilla publiskajam sarakstam vietnē autoconfig.thunderbird.net. Abi uzzina domēnu un jūsu IP adresi, bet ne jūsu e-pasta adresi un ne jūsu paroli.

## Attēli vēstulēs

Atverot vēstuli, no interneta nekas netiek ielādēts. Daudzās vēstulēs ir attēli, kas atrodas sūtītāja serverī. Ja tos ielādē, sūtītājs uzzina jūsu IP adresi un to, ka esat atvēris vēstuli. Jaunumu vēstules gadījumā viņš uzzina arī to, cik liels ir jūsu logs un cik ass ir jūsu ekrāns. Tāpēc Barre vispirms pajautā. Varat atļaut attēlus atsevišķiem sūtītājiem vai vienmēr. To darot, Barre nesūta sīkfailus un neatklāj, no kuras lapas jūs nākat.

Saites atveras jūsu pārlūkā tikai tad, kad noklikšķināt. Barre pirms tam noņem zināmus saišu papildinājumus, ar kuriem jums seko. Arī atteikšanās no jaunumu vēstulēm notiek tikai tad, kad noklikšķināt. Sūtītājs tad uzzina, ka esat no tām atteicies.

## Uzņēmumu logotipi

Barre rāda logotipus tikai sūtītājiem, kurus jūsu e-pasta pakalpojums ir pārbaudījis. Daudzi logotipi jau ir iekļauti Barre, un to dēļ nevienam nekas netiek jautāts. Pārējos Barre iegūst no pašu uzņēmumu vietnēm, aptuveni reizi mēnesī. Pēc noklusējuma tie ir tikai pazīstami uzņēmumi un sūtītāji, kuriem uzticaties. Vietne redz jūsu IP adresi un to, ka jautā e-pasta programma. Tā neuzzina, kādas vēstules jums ir, un neuzzina arī jūsu adresi.

Ja izvēlaties logotipus visiem uzņēmumiem, Barre tos uzreiz pieprasa līdz pat 200 uzņēmumiem, no kuriem jums ir vēstules. Sadaļā “Privacy” logotipus varat arī pilnībā izslēgt.

## MI

MI ir izslēgts, līdz pats pievieno kādu pakalpojumu. Arī pēc tam Barre kaut ko sūta tikai tad, kad noklikšķini, vai kopsavilkumiem, ko pats ieslēdz:

- Veidojot kopsavilkumu, pakalpojumam tiek nosūtīts vēstules teksts, tās temats un sūtītāja vārds. Uzdodot par to jautājumu, tas pats tiek nosūtīts vēlreiz kopā ar jūsu jautājumu un līdzšinējām atbildēm.
- Rakstot ar MI, pakalpojumam tiek nosūtīta jūsu vēlme, jūsu teksts un vēstule, uz kuru atbildat.
- Kopsavilkumi sarakstā ir izslēgti, līdz tos ieslēdz. Tad Barre pats sūta pakalpojumam jaunās neizlasītās saņemtās vēstules un bez biļeteniem: tekstu, tematu un sūtītāja vārdu. Cik dienā vai bez ierobežojuma, izvēlies pats. Ja izvēlaties “Visi”, Barre sūta katru iesūtnes vēstuli, arī izlasītās, vecās un jaunumu vēstules. Ja ieslēdzat atvērto vēstuļu kopsavilkumus, tiek nosūtīta katra vēstule, ko atverat.

Dati no jūsu datora nonāk tieši jūsu izvēlētajā pakalpojumā: Anthropic, OpenAI, OpenRouter vai Google. Ir spēkā šī pakalpojuma privātuma politika un jūsu tur esošā konta iestatījumi. Barre dod OpenAI norādījumu atbildi neglabāt. OpenRouter tā dod norādījumu izmantot tikai uzņēmumus, kas nevāc to, ko saņem. Ar Ollama viss paliek jūsu datorā.

Claude abonementam Barre palaiž jūsu datorā instalēto Claude Code. Tas no Barre saņem tikai tekstu un nedrīkst izmantot rīkus. Pats no sevis tas paziņo Anthropic dažas ziņas par jūsu datoru, piemēram, sistēmas versiju un tās mapes nosaukumu, kurā tas darbojas.

Atslēgas un pierakstīšanās dati atrodas šifrētajā datubāzē. Atvienojot pakalpojumu, Barre tos izdzēš un paziņo ChatGPT, ka pierakstīšanās vairs nav derīga. ChatGPT atpazīst Barre šajā datorā pēc nejauša numura. Tas paliek, līdz atiestatāt Barre.

## Atjauninājumi

Barre meklē jaunu versiju, kad tā tiek palaista, kad aizverat logu vai atverat to no jauna, kad tā beidz darbu un ik pēc četrām stundām. Šim nolūkam tā jautā GitHub vai jūsu versijas atjauninājumu serverim. Windows sistēmā to var darīt arī instalēšanas programmas izveidots uzdevums, kamēr Barre ir aizvērta. Instalēšanas programmā varat noņemt šo ķeksīti. Serveris redz jūsu IP adresi un to, ka jautā Barre. Barre nesūta ne versijas numuru, ne jūsu identifikatoru, ne kaut ko par jūsu pastu.

## Anonīma statistika

Dažas Barre versijas vienreiz pajautā, vai vēlaties tikt saskaitīts. Bez jūsu piekrišanas nekas netiek sūtīts, un to var izslēgt sadaļā Privātums. Tad Barre ne biežāk kā reizi dienā nosūta savu versiju, jūsu sistēmu, savu valodu un to, vai šis ir jūsu pirmais ziņojums vispār, šonedēļ vai šomēnes. Tā nesūta identifikatoru, adresi vai ko par jūsu pastu.

Ziņojums nonāk mūsu nelielā skaitītājā pie Cloudflare ASV. Cloudflare redz jūsu IP adresi un no tās nosaka valsti. Skaitītājs glabā tikai summas, ne adresi un ne ziņojumu. [Cloudflare privātuma politika](https://www.cloudflare.com/privacypolicy/).

## Paziņojumi un pareizrakstība

Paziņojums rāda sūtītāju, tematu un vēstules sākumu. Jūsu sistēma to var rādīt bloķēšanas ekrānā. Paziņojumu iestatījumos varat to ierobežot vai izslēgt. Barre noņem paziņojumus, kad to bloķē vai aizver.

Pareizrakstība tiek pārbaudīta jūsu datorā: to dara Windows, macOS vai Linux sistēmā pati Barre. Vārds, ko pievienojat, nonāk jūsu sistēmas vārdnīcā, bet Linux sistēmā Barre failā. Neviens no tiem nav šifrēts.

## Žurnāli un avārijas

Barre raksta žurnālu jūsu datorā. Tajā nav vēstuļu satura, adrešu un paroļu. Barre nesūta avāriju ziņojumus.

## Šī vietne

Šī vietne neizmanto sīkfailus, neskaita apmeklētājus un neielādē neko no citiem uzņēmumiem. Fonti un attēli ir iekļauti pašā vietnē. Sākumlapā neliels skripts nolasa jūsu ierīces valodu un atver atbilstošo lapu. Tas neko neglabā un nesūta.

Vietne atrodas GitHub Pages, ko nodrošina GitHub, Inc. ASV. GitHub reģistrē apmeklētāju IP adreses un glabā tās drošības nolūkos. Arī lejupielādes nāk no GitHub. Mēs šīs IP adreses neredzam. Vairāk par to lasiet [GitHub privātuma paziņojumā](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).

Ja rakstāt mums vietnē GitHub, piemēram, problēmas pieteikumā (issue), tas ir publiski redzams. Lūdzu, nepublicējiet tur paroles un privātas vēstules.

## Jūsu datu dzēšana

Ja noņemat kontu programmā Barre, tā vēstules un pierakstīšanās dati no šī datora pazūd. Ja atiestatāt Barre, tiek noņemta datubāze, visi faili, atslēgas un marķieri. Abos gadījumos jūsu pasts paliek e-pasta pakalpojumā. Atinstalējot Windows sistēmā, jums jautā, vai dzēst arī vēstules.

Mums no lietotnes nav nekādu datu par jums. Tāpēc nav nekā, ko mēs varētu jums izsniegt, labot vai dzēst. Ja jautājums ir par datiem, kas ir jūsu e-pasta pakalpojumam, GitHub vai MI pakalpojumam, lūdzu, vērsieties tur.

## Atbildība

Barre ir bezmaksas atvērtā koda programmatūra. Jūs to saņemat tādu, kāda tā ir, bez jebkādas tiešas vai netiešas garantijas. Neviens nesola, ka tā ir bez kļūdām vai droša, vienmēr darbojas vai ir piemērota noteiktam mērķim. Neviena neatkarīga iestāde nav pārbaudījusi tās drošību. Nevienam nav tiesību prasīt atbalstu, kļūdu labošanu, atjauninājumus vai to, lai Barre vai šī vietne pastāvētu arī turpmāk.

Jūs lietojat Barre un šo vietni tikai uz savu risku. Tikai jūs paši atbildat par sava pasta rezerves kopijām, par sava datora un paroļu drošību un par to, lai pārbaudītu, vai svarīga vēstule tiešām ir nosūtīta vai saņemta. Nepaļaujieties tikai uz Barre, ja kļūda varētu radīt kaitējumu.

Ciktāl to atļauj likums, uzturētāja un visu to personu, kuras strādā pie Barre, jebkāda atbildība ir izslēgta neatkarīgi no tiesiskā pamata. Tas jo īpaši attiecas uz:

- pazaudētām, bojātām, novēlotām, nepareizi nosūtītām vai nenosūtītām vēstulēm un zaudētiem datiem,
- nokavētiem termiņiem, negūtu peļņu, darba pārtraukumiem un citiem netiešiem zaudējumiem,
- uzbrukumiem, ļaunprogrammatūru, viltotām vēstulēm un citu personu piekļuvi,
- nepareizām vai nepilnīgām MI atbildēm un kļūdām pamācībās, tulkojumos un citā saturā,
- e-pasta pakalpojumu, GitHub, MI pakalpojumu un citu darbības traucējumiem, izmaiņām, izmaksām un noteikumiem,
- citu personu vietnēm, uz kurām Barre vai šī vietne norāda vai ar kurām tās savienojas.

Spēkā paliek tikai tā atbildība, kuru saskaņā ar likumu nevar izslēgt, piemēram, par tīšu rīcību, rupju neuzmanību vai kaitējumu dzīvībai, ķermenim vai veselībai. Ja kāda šīs sadaļas daļa nav spēkā, pārējās daļas tik un tā ir spēkā. Pilnie noteikumi ir licencēs [MIT](https://github.com/leifiyoo/Barre/blob/main/LICENSE-MIT) un [Apache-2.0](https://github.com/leifiyoo/Barre/blob/main/LICENSE-APACHE).

## Saziņa

Ar šīs vietnes uzturētāju var sazināties pa e-pastu, bet tikai svarīgos jautājumos: privātums, juridiski jautājumi un drošības problēmas. Uz pieprasījumiem par privātumu tiek atbildēts. Uz visām citām vēstulēm netiek atbildēts. Pa e-pastu netiek sniegts atbalsts un palīdzība Barre iestatīšanā vai lietošanā, un uz reklāmu, piedāvājumiem vai vēlmēm netiek atbildēts.

Ja rakstāt, uzturētājs saņem jūsu adresi un vēstuli. Apple tās pārsūta un glabā, jo adrese atrodas iCloud. Tās tiek izmantotas tikai jūsu jautājuma izskatīšanai. Adrese ir norādīta pašās šīs lapas beigās.

## Izmaiņas un tehniskā informācija

Ja mainās Barre, mainās arī šī lapa. Visas iepriekšējās versijas ir publiski pieejamas vietnē [GitHub](https://github.com/leifiyoo/Barre/commits/main/docs/privacy.md). Katrs savienojums, ko Barre izveido, un tā aizsardzība ir aprakstīta angļu valodā failā [security.md](https://github.com/leifiyoo/Barre/blob/main/docs/security.md). Pirmkods ir atvērts, ikviens to var pārbaudīt.
