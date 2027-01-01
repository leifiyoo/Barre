# Privacy

Barre è un programma email che funziona sul tuo computer. Non ha account utente, le tue e-mail non passano mai da un nostro server e dall’app non riceviamo nulla, a meno che tu non accetti le statistiche anonime. Questa pagina descrive in dettaglio che cosa fanno con i dati l’app e questo sito web, chi altro è coinvolto e che cosa puoi decidere tu.

Ultima modifica: 1 gennaio 2027.

## Le tue e-mail

Barre si collega direttamente ai server del tuo provider di posta. Riceve le e-mail tramite IMAP e le invia tramite SMTP. Queste connessioni sono sempre cifrate, e Barre rifiuta i server senza cifratura. Nessuna e-mail passa mai da un nostro server.

Barre conserva una copia sul tuo computer, così puoi leggere e cercare rapidamente. L’impostazione predefinita comprende le e-mail dell’ultimo anno. Puoi cambiare questo periodo per ogni account. Il database e gli allegati sono cifrati. Chi può usare il tuo computer mentre hai effettuato l’accesso può aprire anche Barre, a meno che tu non attivi il blocco dell’app con una passphrase.

Anche il tuo provider conserva le tue e-mail. Per questo vale la sua informativa sulla privacy. Ciò che fai in Barre, per esempio archiviare, eliminare o segnare come letto, avviene anche presso il provider.

## Allegati, stampa e file salvati

Barre mostra da solo immagini, PDF e file di testo, in un processo separato senza accesso alla rete. Se apri un allegato in un altro programma, Barre ne mette una copia non cifrata nella propria cartella. Barre elimina questa copia quando viene bloccato, chiuso o riavviato. I file che salvi tu o che stampi come PDF non sono cifrati e restano finché non li elimini.

## Password e accesso

Le password si trovano nel database cifrato sul tuo computer. La chiave del database si trova nell’archivio delle password del tuo sistema: in Gestione credenziali su Windows, nel Portachiavi su macOS e in GNOME Keyring o KWallet su Linux. Barre mostra una password solo ai server di posta dell’account corrispondente.

Se accedi con Google o Microsoft, lo fai nel tuo browser, sulla loro pagina. Barre non vede mai quella password. Riceve i cosiddetti token e li usa solo per leggere, inviare e organizzare le tue e-mail. Il token permanente si trova nel database cifrato. Se rimuovi l’account, Barre elimina i token e comunica a Google che non sono più validi. In questo modo Barre viene disconnesso anche sugli altri tuoi computer. Microsoft non offre un modo per farlo. Puoi rimuovere Barre nelle impostazioni del tuo account Microsoft.

Per i dati provenienti dalle API di Google, Barre rispetta la [Google API Services User Data Policy](https://developers.google.com/terms/api-services-user-data-policy), comprese le regole sull’uso limitato («Limited Use»).

## Trovare i server

Barre conosce i server di molti provider. Se non conosce il dominio del tuo indirizzo, interroga quel dominio e l’elenco pubblico di Mozilla su autoconfig.thunderbird.net. Entrambi vengono a conoscenza del dominio e del tuo indirizzo IP, ma non del tuo indirizzo e-mail né della tua password.

## Immagini nelle e-mail

Quando apri un’e-mail, non viene caricato nulla da Internet. Molte e-mail contengono immagini che si trovano su un server del mittente. Se vengono caricate, il mittente scopre il tuo indirizzo IP e che hai aperto l’e-mail. Nel caso di una newsletter scopre anche quanto è grande la tua finestra e quanto è nitido il tuo schermo. Per questo Barre chiede prima. Puoi consentire le immagini per singoli mittenti o sempre. Nel caricarle, Barre non invia cookie e non rivela da quale pagina arrivi.

I link si aprono nel tuo browser solo se fai clic. Prima Barre rimuove gli elementi noti che servono a tracciarti. Anche la disiscrizione da una newsletter avviene solo se fai clic. Il mittente viene allora a sapere che hai annullato l’iscrizione.

## Loghi delle aziende

Barre mostra i loghi solo per i mittenti che il tuo provider ha verificato. Molti loghi sono già inclusi in Barre e per questi non viene interrogato nessuno. Gli altri Barre li prende dai siti web delle aziende stesse, circa una volta al mese. L’impostazione predefinita comprende solo aziende note e mittenti di cui ti fidi. Il sito web vede il tuo indirizzo IP e che la richiesta arriva da un programma email. Non viene a sapere quali e-mail hai, e nemmeno il tuo indirizzo.

Se scegli i loghi per tutte le aziende, Barre interroga subito fino a 200 aziende di cui hai e-mail. In «Privacy» puoi anche disattivare del tutto i loghi.

## IA

L’IA è spenta finché non colleghi tu un servizio. Anche dopo, Barre invia qualcosa solo quando fai clic, o per i riassunti che attivi tu:

- Per un riassunto vengono inviati al servizio il testo dell’e-mail, il suo oggetto e il nome del mittente. Una domanda sull’e-mail invia di nuovo le stesse cose, insieme alla tua domanda e alle risposte precedenti.
- Per scrivere con l’IA vengono inviati al servizio la tua richiesta, il tuo testo e l’e-mail a cui rispondi.
- I riassunti nell’elenco sono spenti finché non li attivi. Allora Barre invia da solo al servizio le nuove email non lette della posta in arrivo e senza newsletter: il testo, l’oggetto e il nome del mittente. Scegli tu quante al giorno, o nessun limite. Se scegli «Tutti», invia tutte le email della posta in arrivo, anche quelle lette, vecchie e le newsletter. Se attivi i riassunti delle email aperte, ogni email che apri viene inviata.

I dati vanno direttamente dal tuo computer al servizio che hai scelto: Anthropic, OpenAI, OpenRouter o Google. Valgono la sua informativa sulla privacy e le impostazioni del tuo account presso quel servizio. Barre indica a OpenAI di non conservare la risposta. A OpenRouter indica di usare solo aziende che non raccolgono ciò che ricevono. Con Ollama tutto resta sul tuo computer.

Per un abbonamento a Claude, Barre avvia il Claude Code installato sul tuo computer. Da Barre riceve solo il testo e non può usare strumenti. Di propria iniziativa comunica ad Anthropic alcune cose sul tuo computer, per esempio la versione del sistema e il nome della cartella in cui viene eseguito.

Le chiavi e gli accessi si trovano nel database cifrato. Quando scolleghi un servizio, Barre li elimina e comunica a ChatGPT che l’accesso non è più valido. ChatGPT riconosce Barre su questo computer da un numero casuale. Il numero resta finché non ripristini Barre.

## Aggiornamenti

Barre cerca una nuova versione quando si avvia, quando chiudi o riapri la finestra, quando termina e ogni quattro ore. Per farlo interroga GitHub o il server di aggiornamento della tua versione. Su Windows può farlo anche un’attività del programma di installazione mentre Barre è chiuso. Nel programma di installazione puoi togliere il segno di spunta. Il server vede il tuo indirizzo IP e che la richiesta arriva da Barre. Barre non invia alcun numero di versione, alcun identificativo che ti riguardi né nulla sulle tue e-mail.

## Statistiche anonime

Alcune versioni di Barre chiedono una volta se vuoi essere contato. Senza il tuo sì non viene inviato nulla, e puoi disattivarlo in Privacy. Barre invia allora al massimo una volta al giorno la sua versione, il tuo sistema, la sua lingua e se è la tua prima segnalazione in assoluto, della settimana o del mese. Non invia identificativi, indirizzi né nulla sulla tua posta.

La segnalazione arriva a un nostro piccolo contatore presso Cloudflare, negli USA. Cloudflare vede il tuo indirizzo IP e ne ricava il paese. Il contatore conserva solo somme, né l’indirizzo né la segnalazione. [Informativa sulla privacy di Cloudflare](https://www.cloudflare.com/privacypolicy/).

## Notifiche e ortografia

Una notifica mostra il mittente, l’oggetto e l’inizio dell’e-mail. Il tuo sistema può mostrarla nella schermata di blocco. Puoi limitare o disattivare questa funzione nelle impostazioni delle notifiche. Barre ritira le notifiche quando viene bloccato o chiuso.

L’ortografia viene controllata sul tuo computer: da Windows, da macOS o, su Linux, da Barre stesso. Una parola che aggiungi viene salvata nel dizionario del tuo sistema e, su Linux, in un file di Barre. Nessuno dei due è cifrato.

## Registri e arresti anomali

Barre scrive un registro sul tuo computer. Non contiene il contenuto delle e-mail, né indirizzi, né password. Barre non invia segnalazioni di arresti anomali.

## Questo sito web

Questo sito web non usa cookie, non conta i visitatori e non carica nulla da altre aziende. Caratteri e immagini fanno parte del sito. Nella pagina iniziale un piccolo script legge la lingua del tuo dispositivo e apre la pagina corrispondente. Non salva e non invia nulla.

Il sito web è ospitato da GitHub Pages, un servizio di GitHub, Inc. negli Stati Uniti. GitHub registra l’indirizzo IP dei visitatori e lo conserva per motivi di sicurezza. Anche i download arrivano da GitHub. Noi non vediamo questi indirizzi IP. Maggiori informazioni si trovano nell’[informativa sulla privacy di GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).

Se ci scrivi su GitHub, per esempio in una issue, ciò che scrivi è pubblico. Ti preghiamo di non pubblicare lì password o e-mail private.

## Eliminare i tuoi dati

Se rimuovi un account da Barre, le sue e-mail e il suo accesso spariscono da questo computer. Se ripristini Barre, vengono rimossi il database, tutti i file, le chiavi e i token. In entrambi i casi le tue e-mail restano presso il provider. Durante la disinstallazione su Windows ti viene chiesto se eliminare anche le e-mail.

Non abbiamo alcun dato su di te proveniente dall’app. Per questo non c’è nulla che potremmo fornirti, rettificare o cancellare. Per i dati in possesso del tuo provider di posta, di GitHub o di un servizio di IA, rivolgiti a loro.

## Responsabilità

Barre è un software gratuito e open source. Lo ricevi così com’è, senza alcuna garanzia, né espressa né implicita. Nessuno promette che sia privo di errori o sicuro, che funzioni sempre o che sia adatto a un determinato scopo. Nessun ente indipendente ha verificato la sua sicurezza. Non esiste alcun diritto ad assistenza, correzione di errori o aggiornamenti, né a che Barre o questo sito web continuino a esistere.

Usi Barre e questo sito web esclusivamente a tuo rischio. Solo tu sei responsabile delle copie di backup delle tue e-mail, della sicurezza del tuo computer e delle tue password, e di controllare se un’e-mail importante è stata davvero inviata o ricevuta. Non affidarti solo a Barre se un errore potrebbe causare danni.

Nei limiti consentiti dalla legge, è esclusa ogni responsabilità del gestore e di tutte le persone che collaborano a Barre, qualunque ne sia il fondamento giuridico. Questo vale in particolare per:

- e-mail perse, danneggiate, in ritardo, inviate in modo errato o non inviate, e dati persi,
- scadenze mancate, mancato guadagno, interruzione del lavoro e altri danni indiretti,
- attacchi, software dannoso, e-mail contraffatte e accessi da parte di terzi,
- risposte errate o incomplete di un’IA ed errori in guide, traduzioni e altri contenuti,
- interruzioni, modifiche, costi e regole di provider di posta, GitHub, servizi di IA e altri,
- siti web di terzi a cui Barre o questo sito web rimandano o si collegano.

Resta solo la responsabilità che per legge non si può escludere, per esempio in caso di dolo, colpa grave o danni alla vita, all’integrità fisica o alla salute. Se una parte di questa sezione non è valida, le altre parti restano comunque valide. Le condizioni complete si trovano nelle licenze [MIT](https://github.com/leifiyoo/Barre/blob/main/LICENSE-MIT) e [Apache-2.0](https://github.com/leifiyoo/Barre/blob/main/LICENSE-APACHE).

## Contatto

Il gestore di questo sito web è raggiungibile via e-mail, ma solo per questioni importanti: privacy, questioni legali e problemi di sicurezza. Le richieste sulla privacy ricevono risposta. Nessun altro messaggio riceve risposta. Non c’è assistenza via e-mail, né aiuto per configurare o usare Barre, né risposta a pubblicità, offerte o desideri.

Se scrivi, il gestore riceve il tuo indirizzo e il tuo messaggio. Apple li trasmette e li conserva, perché l’indirizzo è su iCloud. Vengono usati solo per gestire la tua richiesta. L’indirizzo si trova in fondo a questa pagina.

## Modifiche e dettagli tecnici

Se Barre cambia, cambia anche questa pagina. Tutte le versioni precedenti sono pubbliche su [GitHub](https://github.com/leifiyoo/Barre/commits/main/docs/privacy.md). Ogni connessione stabilita da Barre e il modo in cui è protetta sono descritti, in inglese, in [security.md](https://github.com/leifiyoo/Barre/blob/main/docs/security.md). Il codice sorgente è aperto, quindi chiunque può verificarlo.
