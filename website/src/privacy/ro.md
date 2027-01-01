# Confidențialitate

Barre este un program de e-mail care rulează pe computerul tău. Nu are conturi de utilizator, e-mailurile tale nu trec niciodată printr-un server al nostru și nu primim nimic de la aplicație decât dacă accepți statisticile anonime. Această pagină descrie în detaliu ce fac aplicația și acest site cu datele, cine mai este implicat și ce poți hotărî tu.

Ultima modificare: 1 ianuarie 2027.

## E-mailurile tale

Barre se conectează direct la serverele furnizorului tău de e-mail. Primește e-mailuri prin IMAP și le trimite prin SMTP. Aceste conexiuni sunt întotdeauna criptate, iar Barre refuză serverele fără criptare. Niciun e-mail nu trece vreodată printr-un server de-al nostru.

Barre păstrează o copie pe computerul tău, ca să poți citi și căuta rapid. În mod implicit, sunt e-mailurile din ultimul an. Poți schimba această perioadă pentru fiecare cont. Baza de date și atașamentele sunt criptate. Cine îți poate folosi computerul cât timp ești conectat poate deschide și Barre, în afară de cazul în care activezi blocarea aplicației cu o frază de acces.

Și furnizorul tău îți păstrează e-mailurile. Pentru aceasta se aplică propria lui politică de confidențialitate. Ce faci în Barre, de exemplu când arhivezi, ștergi sau marchezi ca citit, se întâmplă și la furnizor.

## Atașamente, tipărire și fișiere salvate

Barre afișează singur imaginile, PDF-urile și fișierele text, într-un proces separat, fără acces la rețea. Dacă deschizi un atașament în alt program, Barre pune o copie necriptată în propriul folder. Barre șterge această copie când este blocat, închis sau repornit. Fișierele pe care le salvezi tu sau le tipărești ca PDF nu sunt criptate și rămân până când le ștergi.

## Parole și conectare

Parolele se află în baza de date criptată de pe computerul tău. Cheia ei se află în depozitul de parole al sistemului tău: în Windows, Manager acreditări, în macOS, Portchei, iar în Linux, GNOME Keyring sau KWallet. Barre arată o parolă doar serverelor de e-mail ale contului respectiv.

Dacă te conectezi cu Google sau Microsoft, acest lucru se întâmplă în browserul tău, pe pagina lor. Barre nu vede niciodată această parolă. Primește așa-numite tokenuri și le folosește doar pentru a-ți citi, trimite și organiza e-mailurile. Tokenul permanent se află în baza de date criptată. Dacă elimini contul, Barre șterge tokenurile și anunță Google că nu mai sunt valabile. Astfel, Barre este deconectat și pe celelalte computere ale tale. Microsoft nu oferă o cale pentru aceasta. Poți elimina Barre din setările contului tău Microsoft.

Pentru datele din API-urile Google, Barre respectă [Google API Services User Data Policy](https://developers.google.com/terms/api-services-user-data-policy), inclusiv regulile de utilizare limitată („Limited Use”).

## Găsirea serverelor

Barre cunoaște serverele multor furnizori. Dacă nu cunoaște domeniul adresei tale, întreabă acel domeniu și lista publică Mozilla de la autoconfig.thunderbird.net. Ambele află domeniul și adresa ta IP, dar nu și adresa ta de e-mail sau parola ta.

## Imagini în e-mailuri

La deschiderea unui e-mail nu se încarcă nimic de pe internet. Multe e-mailuri conțin imagini aflate pe un server al expeditorului. Dacă sunt încărcate, expeditorul află adresa ta IP și faptul că ai deschis e-mailul. În cazul unui newsletter, află și cât de mare este fereastra ta și cât de clar este ecranul tău. De aceea Barre întreabă mai întâi. Poți permite imaginile pentru anumiți expeditori sau întotdeauna. La încărcarea lor, Barre nu trimite cookie-uri și nu dezvăluie de pe ce pagină vii.

Linkurile se deschid în browserul tău doar când dai clic. Înainte, Barre elimină adaosurile cunoscute care te urmăresc. Și dezabonarea de la un newsletter are loc doar când dai clic. Expeditorul află atunci că te-ai dezabonat.

## Siglele companiilor

Barre afișează sigle doar pentru expeditorii pe care furnizorul tău i-a verificat. Multe sigle vin odată cu Barre, iar pentru ele nu este întrebat nimeni. Pe celelalte, Barre le ia chiar de pe site-urile companiilor, cam o dată pe lună. În mod implicit, este vorba doar de companii cunoscute și de expeditori în care ai încredere. Site-ul vede adresa ta IP și faptul că întreabă un program de e-mail. Nu află ce e-mailuri ai și nici adresa ta.

Dacă alegi sigle pentru toate companiile, Barre întreabă imediat până la 200 de companii de la care ai e-mailuri. La „Privacy” poți și să dezactivezi complet siglele.

## IA

IA este oprită până când conectezi chiar tu un serviciu. Și după aceea, Barre trimite ceva doar când dai clic sau pentru rezumatele pe care le pornești tu:

- La rezumare, textul e-mailului, subiectul lui și numele expeditorului ajung la serviciu. O întrebare despre e-mail trimite din nou aceleași lucruri, împreună cu întrebarea ta și cu răspunsurile de până atunci.
- La scrierea cu IA, cererea ta, textul tău și e-mailul la care răspunzi ajung la serviciu.
- Rezumatele din listă sunt oprite până când le pornești. Atunci Barre trimite singur serviciului e-mailurile noi necitite din inbox și fără buletine informative: textul, subiectul și numele expeditorului. Tu alegi câte pe zi sau fără limită. Dacă alegi „Toate”, trimite fiecare e-mail din mesajele primite, și pe cele citite, vechi și buletinele. Dacă activezi rezumatele pentru e-mailurile deschise, fiecare e-mail pe care îl deschizi este trimis.

Datele merg direct de pe computerul tău la serviciul pe care l-ai ales: Anthropic, OpenAI, OpenRouter sau Google. Se aplică politica lui de confidențialitate și setările contului tău de acolo. Barre îi cere lui OpenAI să nu păstreze răspunsul. Lui OpenRouter îi cere să folosească doar companii care nu colectează ce primesc. Cu Ollama, totul rămâne pe computerul tău.

Pentru un abonament Claude, Barre pornește programul Claude Code instalat pe computerul tău. Acesta primește de la Barre doar textul și nu are voie să folosească instrumente. Din proprie inițiativă, îi comunică companiei Anthropic câteva lucruri despre computerul tău, de exemplu versiunea sistemului și numele folderului în care rulează.

Cheile și datele de conectare se află în baza de date criptată. Când deconectezi un serviciu, Barre le șterge și anunță ChatGPT că acea conectare nu mai este valabilă. ChatGPT recunoaște Barre pe acest computer după un număr aleatoriu. Numărul rămâne până când resetezi Barre.

## Actualizări

Barre caută o versiune nouă când pornește, când închizi sau redeschizi fereastra, când se oprește și la fiecare patru ore. Pentru aceasta întreabă GitHub sau serverul de actualizări al versiunii tale. În Windows, acest lucru îl poate face și o sarcină a programului de instalare, cât timp Barre este închis. În programul de instalare poți debifa opțiunea. Serverul vede adresa ta IP și faptul că întreabă Barre. Barre nu trimite nici numărul versiunii, nici vreun identificator al tău, nici ceva despre e-mailurile tale.

## Statistici anonime

Unele versiuni de Barre întreabă o dată dacă vrei să fii numărat. Nimic nu se trimite fără acordul tău și poți opri asta la Confidențialitate. Apoi Barre trimite cel mult o dată pe zi versiunea sa, sistemul tău, limba sa și dacă este primul tău raport, primul din săptămână sau din lună. Nu trimite identificator, adresă sau ceva despre e-mailurile tale.

Raportul ajunge la un mic contor al nostru la Cloudflare, în SUA. Cloudflare vede adresa ta IP și deduce din ea țara. Contorul păstrează doar sume, nu adresa și nici raportul. [Politica de confidențialitate Cloudflare](https://www.cloudflare.com/privacypolicy/).

## Notificări și ortografie

O notificare arată expeditorul, subiectul și începutul e-mailului. Sistemul tău o poate afișa pe ecranul de blocare. Poți limita sau dezactiva acest lucru în setările pentru notificări. Barre retrage notificările când este blocat sau închis.

Ortografia este verificată pe computerul tău: de Windows, de macOS sau, în Linux, chiar de Barre. Un cuvânt pe care îl adaugi ajunge în dicționarul sistemului tău, iar în Linux într-un fișier al lui Barre. Niciunul dintre ele nu este criptat.

## Jurnale și erori

Barre scrie un jurnal pe computerul tău. Acesta nu conține textul e-mailurilor, adrese sau parole. Barre nu trimite rapoarte de eroare.

## Acest site

Acest site nu folosește cookie-uri, nu numără vizitatorii și nu încarcă nimic de la alte companii. Fonturile și imaginile fac parte din site. Pe pagina de start, un mic script citește limba dispozitivului tău și deschide pagina potrivită. Nu salvează și nu trimite nimic.

Site-ul este găzduit de GitHub Pages, un serviciu al GitHub, Inc. din SUA. GitHub înregistrează adresa IP a vizitatorilor și o păstrează din motive de securitate. Și descărcările vin de pe GitHub. Noi nu vedem aceste adrese IP. Mai multe detalii găsești în [declarația de confidențialitate GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).

Dacă ne scrii pe GitHub, de exemplu într-un issue, mesajul este public. Te rugăm să nu publici acolo parole sau e-mailuri private.

## Ștergerea datelor tale

Dacă elimini un cont din Barre, e-mailurile și datele lui de conectare dispar de pe acest computer. Dacă resetezi Barre, sunt eliminate baza de date, toate fișierele, cheile și tokenurile. În ambele cazuri, e-mailurile tale rămân la furnizor. La dezinstalarea din Windows ești întrebat dacă trebuie șterse și e-mailurile.

Nu avem din aplicație niciun fel de date despre tine. De aceea nu există nimic ce am putea să îți furnizăm, să rectificăm sau să ștergem. Pentru datele aflate la furnizorul tău de e-mail, la GitHub sau la un serviciu de IA, te rugăm să te adresezi lor.

## Răspundere

Barre este un software gratuit, cu sursă deschisă. Îl primești așa cum este, fără nicio garanție, expresă sau implicită. Nimeni nu promite că este lipsit de erori sau sigur, că funcționează întotdeauna ori că se potrivește unui anumit scop. Niciun organism independent nu i-a verificat securitatea. Nu există niciun drept la asistență, la remedierea erorilor, la actualizări sau la existența în continuare a lui Barre ori a acestui site.

Folosești Barre și acest site exclusiv pe propriul risc. Doar tu răspunzi de copiile de rezervă ale e-mailurilor tale, de securitatea computerului și a parolelor tale și de a verifica dacă un e-mail important a fost într-adevăr trimis sau primit. Nu te baza doar pe Barre dacă o eroare ar putea provoca pagube.

În măsura permisă de lege, este exclusă orice răspundere a operatorului și a tuturor celor care lucrează la Barre, indiferent de temeiul juridic. Acest lucru este valabil în special pentru:

- e-mailuri pierdute, deteriorate, întârziate, trimise greșit sau netrimise și date pierdute,
- termene ratate, profit nerealizat, întreruperea activității și alte daune indirecte,
- atacuri, software rău intenționat, e-mailuri falsificate și accesul altor persoane,
- răspunsuri greșite sau incomplete ale unei IA și greșeli în ghiduri, traduceri și alte conținuturi,
- întreruperi, modificări, costuri și reguli ale furnizorilor de e-mail, ale GitHub, ale serviciilor de IA și ale altora,
- site-uri ale altora către care Barre sau acest site trimit ori la care se conectează.

Rămâne doar răspunderea pe care legea nu permite să fie exclusă, de exemplu în caz de intenție, culpă gravă sau vătămare a vieții, a integrității corporale ori a sănătății. Dacă o parte a acestei secțiuni nu este valabilă, celelalte părți se aplică în continuare. Condițiile complete se află în licențele [MIT](https://github.com/leifiyoo/Barre/blob/main/LICENSE-MIT) și [Apache-2.0](https://github.com/leifiyoo/Barre/blob/main/LICENSE-APACHE).

## Contact

Operatorul acestui site poate fi contactat prin e-mail, dar numai pentru chestiuni importante: confidențialitate, întrebări juridice și probleme de securitate. Solicitările privind confidențialitatea primesc răspuns. Niciun alt mesaj nu primește răspuns. Nu există asistență prin e-mail, nici ajutor la configurarea sau folosirea lui Barre și nici răspuns la reclame, oferte sau dorințe.

Dacă scrii, operatorul primește adresa ta și mesajul tău. Apple le transmite și le păstrează, pentru că adresa este la iCloud. Sunt folosite doar pentru a se ocupa de solicitarea ta. Adresa se află chiar la sfârșitul acestei pagini.

## Modificări și detalii tehnice

Dacă Barre se schimbă, se schimbă și această pagină. Toate versiunile anterioare sunt publice pe [GitHub](https://github.com/leifiyoo/Barre/commits/main/docs/privacy.md). Fiecare conexiune pe care o face Barre și modul în care este protejată sunt descrise, în engleză, în [security.md](https://github.com/leifiyoo/Barre/blob/main/docs/security.md). Codul sursă este deschis, oricine poate verifica acest lucru.
