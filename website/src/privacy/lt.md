# Privatumas

„Barre“ yra el. pašto programa, veikianti jūsų kompiuteryje. Ji neturi naudotojų paskyrų, jūsų laiškai niekada neina per mūsų serverį ir iš programos nieko negauname, nebent sutinkate su anonimine statistika. Šiame puslapyje išsamiai aprašyta, ką programa ir ši svetainė daro su duomenimis, kas dar dalyvauja ir ką galite nuspręsti patys.

Paskutinį kartą pakeista 2027 m. sausio 1 d.

## Jūsų paštas

„Barre“ jungiasi tiesiai prie jūsų el. pašto teikėjo serverių. Ji gauna laiškus per IMAP ir siunčia juos per SMTP. Šie ryšiai visada šifruojami, o serverius be šifravimo „Barre“ atmeta. Joks laiškas niekada nekeliauja per mūsų serverį.

„Barre“ saugo kopiją jūsų kompiuteryje, kad galėtumėte greitai skaityti ir ieškoti. Pagal numatytuosius nustatymus tai pastarųjų vienų metų laiškai. Šį laikotarpį galite pakeisti kiekvienai paskyrai. Duomenų bazė ir priedai yra užšifruoti. Kas gali naudotis jūsų kompiuteriu, kol esate prisijungę, gali atidaryti ir „Barre“, nebent įjungiate programos užraktą su slaptafraze.

Jūsų laiškus saugo ir jūsų teikėjas. Tam taikoma jo paties privatumo politika. Tai, ką darote programoje „Barre“, pavyzdžiui, archyvuojate, ištrinate ar pažymite kaip skaitytą, įvyksta ir pas teikėją.

## Priedai, spausdinimas ir įrašyti failai

Vaizdus, PDF ir tekstinius failus „Barre“ rodo pati, atskirame procese, neturinčiame prieigos prie tinklo. Kai atidarote priedą kita programa, „Barre“ įrašo neužšifruotą kopiją į savo aplanką. Šią kopiją „Barre“ ištrina, kai ji užrakinama, uždaroma arba paleidžiama iš naujo. Failai, kuriuos patys įrašote arba spausdinate kaip PDF, nėra užšifruoti ir lieka, kol juos ištrinate.

## Slaptažodžiai ir prisijungimas

Slaptažodžiai laikomi užšifruotoje duomenų bazėje jūsų kompiuteryje. Jos raktas laikomas jūsų sistemos slaptažodžių saugykloje: „Windows“ sistemoje kredencialų tvarkytuve, „macOS“ sistemoje „Keychain“, o „Linux“ sistemoje „GNOME Keyring“ arba „KWallet“. „Barre“ slaptažodį parodo tik atitinkamos paskyros pašto serveriams.

Kai prisijungiate su „Google“ arba „Microsoft“, tai vyksta jūsų naršyklėje, jų puslapyje. Šio slaptažodžio „Barre“ niekada nemato. Ji gauna vadinamuosius prieigos raktus (token) ir naudoja juos tik jūsų laiškams skaityti, siųsti ir tvarkyti. Nuolatinis prieigos raktas laikomas užšifruotoje duomenų bazėje. Jei pašalinate paskyrą, „Barre“ ištrina prieigos raktus ir praneša „Google“, kad jie nebegalioja. Taip „Barre“ atjungiama ir kituose jūsų kompiuteriuose. „Microsoft“ tokios galimybės nesiūlo. „Barre“ galite pašalinti savo „Microsoft“ paskyros nustatymuose.

Tvarkydama duomenis iš „Google“ sąsajų, „Barre“ laikosi [Google API Services User Data Policy](https://developers.google.com/terms/api-services-user-data-policy), įskaitant riboto naudojimo taisykles („Limited Use“).

## Kaip randami serveriai

„Barre“ žino daugelio teikėjų serverius. Jei ji nežino jūsų adreso domeno, ji kreipiasi į tą domeną ir į viešą „Mozilla“ sąrašą adresu autoconfig.thunderbird.net. Abu sužino domeną ir jūsų IP adresą, bet ne jūsų el. pašto adresą ir ne slaptažodį.

## Vaizdai laiškuose

Atidarant laišką iš interneto nieko neįkeliama. Daugelyje laiškų yra vaizdų, esančių siuntėjo serveryje. Jei jie įkeliami, siuntėjas sužino jūsų IP adresą ir tai, kad atidarėte laišką. Naujienlaiškio atveju jis sužino ir tai, kokio dydžio jūsų langas ir kokia jūsų ekrano raiška. Todėl „Barre“ pirmiausia paklausia. Galite leisti vaizdus atskiriems siuntėjams arba visada. „Barre“ tuomet nesiunčia slapukų ir neatskleidžia, iš kurio puslapio ateinate.

Nuorodos jūsų naršyklėje atsidaro tik tada, kai spustelite. „Barre“ prieš tai pašalina žinomas papildomas nuorodų dalis, kuriomis esate sekami. Naujienlaiškio prenumeratos taip pat atsisakoma tik tada, kai spustelite. Siuntėjas tada sužino, kad jos atsisakėte.

## Įmonių logotipai

„Barre“ logotipus rodo tik prie siuntėjų, kuriuos patikrino jūsų teikėjas. Daug logotipų jau yra pačioje „Barre“, dėl jų į nieką nesikreipiama. Kitus „Barre“ gauna iš pačių įmonių svetainių, maždaug kartą per mėnesį. Pagal numatytuosius nustatymus tai tik žinomos įmonės ir siuntėjai, kuriais pasitikite. Svetainė mato jūsų IP adresą ir tai, kad kreipiasi el. pašto programa. Ji nesužino, kokių laiškų turite, ir nesužino jūsų adreso.

Jei pasirenkate visų įmonių logotipus, „Barre“ iš karto kreipiasi į ne daugiau kaip 200 įmonių, iš kurių turite laiškų. Skiltyje „Privacy“ logotipus galite ir visai išjungti.

## DI

DI išjungtas, kol pats neprijungi paslaugos. Ir po to Barre ką nors siunčia tik tada, kai spusteli, arba santraukoms, kurias pats įjungi:

- Kuriant santrauką, paslaugai siunčiamas laiško tekstas, jo tema ir siuntėjo vardas. Uždavus klausimą apie laišką, tas pats siunčiama dar kartą kartu su jūsų klausimu ir ankstesniais atsakymais.
- Rašant su DI, paslaugai siunčiamas jūsų pageidavimas, jūsų tekstas ir laiškas, į kurį atsakote.
- Santraukos sąraše išjungtos, kol jų neįjungi. Tada Barre pats siunčia paslaugai naujus neskaitytus gautus laiškus ir be naujienlaiškių: tekstą, temą ir siuntėjo vardą. Kiek per dieną arba be ribos, pasirenki pats. Jei pasirinksite „Visi“, Barre siunčia kiekvieną gautų laiškų aplanko laišką, taip pat perskaitytus, senus ir naujienlaiškius. Įjungus atvertų laiškų santraukas, siunčiamas kiekvienas jūsų atveriamas laiškas.

Duomenys iš jūsų kompiuterio keliauja tiesiai į jūsų pasirinktą paslaugą: „Anthropic“, „OpenAI“, „OpenRouter“ arba „Google“. Taikoma jos privatumo politika ir jūsų paskyros joje nustatymai. „Barre“ nurodo „OpenAI“ atsakymo nesaugoti. „OpenRouter“ ji nurodo naudoti tik tas įmones, kurios nerenka to, ką gauna. Su „Ollama“ viskas lieka jūsų kompiuteryje.

„Claude“ prenumeratai „Barre“ paleidžia jūsų kompiuteryje įdiegtą „Claude Code“. Ši programa iš „Barre“ gauna tik tekstą ir negali naudoti jokių įrankių. Pati ji praneša „Anthropic“ kai ką apie jūsų kompiuterį, pavyzdžiui, sistemos versiją ir aplanko, kuriame ji veikia, pavadinimą.

Raktai ir prisijungimai laikomi užšifruotoje duomenų bazėje. Atjungiant paslaugą, „Barre“ juos ištrina ir praneša „ChatGPT“, kad prisijungimas nebegalioja. „ChatGPT“ atpažįsta „Barre“ šiame kompiuteryje pagal atsitiktinį numerį. Jis lieka, kol iš naujo nustatote „Barre“.

## Naujiniai

„Barre“ ieško naujos versijos, kai ji paleidžiama, kai uždarote langą arba vėl jį atidarote, kai ji baigia darbą ir kas keturias valandas. Tam ji kreipiasi į „GitHub“ arba jūsų versijos naujinių serverį. „Windows“ sistemoje tai gali daryti ir diegimo programos sukurta užduotis, kol „Barre“ uždaryta. Diegimo programoje galite nuimti šią varnelę. Serveris mato jūsų IP adresą ir tai, kad kreipiasi „Barre“. „Barre“ nesiunčia nei versijos numerio, nei jūsų identifikatoriaus, nei nieko apie jūsų laiškus.

## Anoniminė statistika

Kai kurios „Barre“ versijos kartą paklausia, ar norite būti suskaičiuoti. Be jūsų sutikimo niekas nesiunčiama, o tai galima išjungti skiltyje „Privatumas“. Tada „Barre“ ne dažniau kaip kartą per dieną siunčia savo versiją, jūsų sistemą, savo kalbą ir ar tai pirmasis jūsų pranešimas apskritai, šią savaitę ar šį mėnesį. Ji nesiunčia identifikatoriaus, adreso ir nieko apie jūsų paštą.

Pranešimas keliauja į mūsų mažą skaitiklį „Cloudflare“ paslaugoje JAV. „Cloudflare“ mato jūsų IP adresą ir pagal jį nustato šalį. Skaitiklis saugo tik sumas, ne adresą ir ne pranešimą. [„Cloudflare“ privatumo politika](https://www.cloudflare.com/privacypolicy/).

## Pranešimai ir rašyba

Pranešime rodomas siuntėjas, tema ir laiško pradžia. Jūsų sistema gali jį rodyti užrakinimo ekrane. Pranešimų nustatymuose galite tai apriboti arba išjungti. „Barre“ pašalina pranešimus, kai ji užrakinama arba uždaroma.

Rašyba tikrinama jūsų kompiuteryje: ją tikrina „Windows“, „macOS“ arba „Linux“ sistemoje pati „Barre“. Jūsų pridėtas žodis patenka į jūsų sistemos žodyną, o „Linux“ sistemoje į „Barre“ failą. Nei vienas, nei kitas nėra užšifruotas.

## Žurnalai ir strigtys

„Barre“ rašo žurnalą jūsų kompiuteryje. Jame nėra laiškų turinio, adresų ir slaptažodžių. „Barre“ nesiunčia strigčių ataskaitų.

## Ši svetainė

Ši svetainė nenaudoja slapukų, neskaičiuoja lankytojų ir nieko neįkelia iš kitų įmonių. Šriftai ir vaizdai yra pačioje svetainėje. Pradžios puslapyje mažas scenarijus nuskaito jūsų įrenginio kalbą ir atidaro tinkamą puslapį. Jis nieko nesaugo ir nesiunčia.

Svetainė yra „GitHub Pages“, tai JAV įmonės „GitHub, Inc.“ paslauga. „GitHub“ registruoja lankytojų IP adresus ir saugo juos saugumo sumetimais. Atsisiunčiami failai taip pat ateina iš „GitHub“. Mes šių IP adresų nematome. Daugiau apie tai rašoma [„GitHub“ privatumo pareiškime](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).

Jei rašote mums „GitHub“ svetainėje, pavyzdžiui, problemos pranešime (issue), tai yra vieša. Neskelbkite ten slaptažodžių ir privačių laiškų.

## Jūsų duomenų ištrynimas

Jei pašalinate paskyrą iš „Barre“, jos laiškai ir prisijungimas iš šio kompiuterio dingsta. Jei iš naujo nustatote „Barre“, pašalinama duomenų bazė, visi failai, raktai ir prieigos raktai. Abiem atvejais jūsų laiškai lieka pas teikėją. Šalinant programą iš „Windows“ jūsų paklausiama, ar ištrinti ir laiškus.

Iš programos neturime jokių duomenų apie jus. Todėl nėra nieko, ką galėtume jums pateikti, ištaisyti ar ištrinti. Dėl duomenų, kuriuos turi jūsų el. pašto teikėjas, „GitHub“ arba DI paslauga, kreipkitės į juos.

## Atsakomybė

„Barre“ yra nemokama atvirojo kodo programinė įranga. Gaunate ją tokią, kokia ji yra, be jokios aiškiai išreikštos ar numanomos garantijos. Niekas nežada, kad ji yra be klaidų ar saugi, visada veikia arba tinka konkrečiam tikslui. Jokia nepriklausoma įstaiga nepatikrino jos saugumo. Niekas neturi teisės reikalauti pagalbos, klaidų taisymo, naujinių ar to, kad „Barre“ arba ši svetainė ir toliau egzistuotų.

„Barre“ ir šia svetaine naudojatės tik savo rizika. Tik jūs patys atsakote už savo laiškų atsargines kopijas, už savo kompiuterio ir slaptažodžių saugumą ir už tai, kad patikrintumėte, ar svarbus laiškas tikrai išsiųstas arba gautas. Nepasikliaukite vien „Barre“, jei klaida galėtų padaryti žalos.

Kiek leidžia įstatymai, valdytojas ir visi prie „Barre“ dirbantys asmenys atleidžiami nuo bet kokios atsakomybės, nesvarbu, koks jos teisinis pagrindas. Tai ypač taikoma:

- prarastiems, sugadintiems, pavėluotiems, neteisingai išsiųstiems ar neišsiųstiems laiškams ir prarastiems duomenims,
- praleistiems terminams, negautam pelnui, darbo pertrūkiams ir kitai netiesioginei žalai,
- atakoms, kenkėjiškoms programoms, suklastotiems laiškams ir kitų asmenų prieigai,
- neteisingiems ar neišsamiems DI atsakymams ir klaidoms vadovuose, vertimuose ir kitame turinyje,
- el. pašto teikėjų, „GitHub“, DI paslaugų ir kitų sutrikimams, pakeitimams, išlaidoms ir taisyklėms,
- kitų svetainėms, į kurias „Barre“ arba ši svetainė pateikia nuorodas arba prie kurių jos jungiasi.

Lieka tik ta atsakomybė, nuo kurios pagal įstatymus atleisti negalima, pavyzdžiui, dėl tyčios, didelio neatsargumo arba žalos gyvybei, kūnui ar sveikatai. Jei kuri nors šio skyriaus dalis negalioja, kitos dalys vis tiek galioja. Visos sąlygos pateiktos licencijose [MIT](https://github.com/leifiyoo/Barre/blob/main/LICENSE-MIT) ir [Apache-2.0](https://github.com/leifiyoo/Barre/blob/main/LICENSE-APACHE).

## Kontaktai

Su šios svetainės valdytoju galima susisiekti el. paštu, bet tik svarbiais atvejais: dėl privatumo, teisinių klausimų ir saugumo problemų. Į užklausas dėl privatumo atsakoma. Į visus kitus laiškus neatsakoma. El. paštu neteikiamas palaikymas ir nepadedama nustatyti ar naudoti „Barre“, o į reklamą, pasiūlymus ar pageidavimus neatsakoma.

Jei parašote, valdytojas gauna jūsų adresą ir laišką. „Apple“ juos perduoda ir saugo, nes adresas yra „iCloud“. Jie naudojami tik jūsų klausimui nagrinėti. Adresas nurodytas pačioje šio puslapio pabaigoje.

## Pakeitimai ir techninė informacija

Keičiantis „Barre“, keičiasi ir šis puslapis. Visos ankstesnės versijos viešai prieinamos [„GitHub“](https://github.com/leifiyoo/Barre/commits/main/docs/privacy.md). Kiekvienas ryšys, kurį užmezga „Barre“, ir jo apsauga anglų kalba aprašyti faile [security.md](https://github.com/leifiyoo/Barre/blob/main/docs/security.md). Pirminis kodas atviras, kiekvienas gali tai patikrinti.
