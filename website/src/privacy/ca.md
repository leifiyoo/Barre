# Privadesa

Barre és un programa de correu que funciona al teu ordinador. No té comptes d’usuari, els teus correus no passen mai per un servidor nostre i no rebem res de l’aplicació si no acceptes les estadístiques anònimes. Aquesta pàgina descriu amb detall què fan amb les dades l’aplicació i aquest lloc web, qui més hi intervé i què pots decidir tu.

Última modificació: 1 de gener de 2027.

## Els teus correus

Barre es connecta directament als servidors del teu proveïdor de correu. Rep els correus per IMAP i els envia per SMTP. Aquestes connexions sempre estan xifrades, i Barre rebutja els servidors sense xifratge. Cap correu no passa mai per un servidor nostre.

Barre desa una còpia al teu ordinador perquè puguis llegir i cercar de pressa. Per defecte, són els correus de l’últim any. Pots canviar aquest període a cada compte. La base de dades i els fitxers adjunts estan xifrats. Qui pugui fer servir el teu ordinador mentre tens la sessió iniciada també pot obrir Barre, tret que activis el bloqueig de l’aplicació amb una frase de contrasenya.

El teu proveïdor també desa els teus correus. Per a això s’aplica la seva pròpia política de privadesa. El que fas a Barre, per exemple arxivar, suprimir o marcar com a llegit, també passa al proveïdor.

## Adjunts, impressió i fitxers desats

Barre mostra ell mateix les imatges, els PDF i els fitxers de text, en un procés separat sense accés a la xarxa. Si obres un adjunt en un altre programa, Barre en deixa una còpia sense xifrar a la seva pròpia carpeta. Barre suprimeix aquesta còpia quan es bloqueja, es tanca o es torna a iniciar. Els fitxers que deses tu o que imprimeixes com a PDF no estan xifrats i es conserven fins que els suprimeixis.

## Contrasenyes i inici de sessió

Les contrasenyes són a la base de dades xifrada del teu ordinador. La clau per obrir-la és al magatzem de contrasenyes del teu sistema: a Windows, l’Administrador de credencials; a macOS, el Clauer; i a Linux, GNOME Keyring o KWallet. Barre només mostra una contrasenya als servidors de correu del compte corresponent.

Si inicies la sessió amb Google o Microsoft, ho fas al teu navegador, a la seva pàgina. Barre no veu mai aquesta contrasenya. Rep els anomenats tokens i només els fa servir per llegir, enviar i organitzar els teus correus. El token permanent és a la base de dades xifrada. Si treus el compte, Barre suprimeix els tokens i avisa Google que ja no són vàlids. Així també es tanca la sessió de Barre als teus altres ordinadors. Microsoft no ofereix cap manera de fer-ho. Pots treure Barre a la configuració del teu compte de Microsoft.

Amb les dades obtingudes de les API de Google, Barre compleix la [Google API Services User Data Policy](https://developers.google.com/terms/api-services-user-data-policy), incloses les normes d’ús limitat («Limited Use»).

## Trobar els servidors

Barre coneix els servidors de molts proveïdors. Si no coneix el domini de la teva adreça, pregunta a aquest domini i a la llista pública de Mozilla a autoconfig.thunderbird.net. Tots dos saben així el domini i la teva adreça IP, però no la teva adreça de correu ni la teva contrasenya.

## Imatges als correus

En obrir un correu no es carrega res d’internet. Molts correus contenen imatges que són en un servidor del remitent. Si es carreguen, el remitent sap la teva adreça IP i que has obert el correu. En el cas d’un butlletí, també sap com és de gran la teva finestra i com és de nítida la teva pantalla. Per això Barre pregunta abans. Pots permetre les imatges de remitents concrets o permetre-les sempre. En carregar-les, Barre no envia galetes ni revela de quina pàgina vens.

Els enllaços només s’obren al teu navegador si hi fas clic. Abans, Barre en treu els afegits coneguts que serveixen per rastrejar-te. La baixa d’un butlletí també es fa només si hi fas clic. Llavors el remitent sap que t’has donat de baixa.

## Logotips d’empreses

Barre només mostra logotips de remitents que el teu proveïdor ha verificat. Molts logotips ja venen amb Barre, i per a aquests no es pregunta a ningú. Els altres, Barre els obté dels llocs web de les mateixes empreses, més o menys un cop al mes. Per defecte, només són empreses conegudes i remitents en qui confies. El lloc web veu la teva adreça IP i que pregunta un programa de correu. No sap quins correus tens ni quina és la teva adreça.

Si tries logotips per a totes les empreses, Barre pregunta de seguida a un màxim de 200 empreses de les quals tens correus. A «Privacy» també pots desactivar del tot els logotips.

## IA

La IA està desactivada fins que tu mateix connectes un servei. També després, Barre només envia alguna cosa quan fas clic, o per als resums que actives tu:

- En resumir, s’envien al servei el text del correu, l’assumpte i el nom del remitent. Una pregunta sobre el correu torna a enviar el mateix, juntament amb la teva pregunta i les respostes anteriors.
- En escriure amb IA, s’envien al servei el que demanes, el teu text i el correu que respons.
- Els resums a la llista estan desactivats fins que els actives. Llavors Barre envia tot sol al servei els correus nous no llegits de la safata d’entrada, sense butlletins: el text, l’assumpte i el nom del remitent. Tu tries quants al dia, o cap límit. Si tries «Tot», envia tots els correus de la safata d'entrada, també els llegits, els antics i els butlletins. Si actives els resums dels correus oberts, cada correu que obres s'envia.

Les dades van directament del teu ordinador al servei que has triat: Anthropic, OpenAI, OpenRouter o Google. S’hi apliquen la seva política de privadesa i la configuració del teu compte en aquell servei. Barre indica a OpenAI que no desi la resposta. A OpenRouter li indica que només faci servir empreses que no recopilin el que reben. Amb Ollama, tot es queda al teu ordinador.

Per a una subscripció a Claude, Barre inicia el Claude Code que hi ha instal·lat al teu ordinador. De Barre només rep el text i no pot fer servir eines. Pel seu compte, comunica a Anthropic algunes coses sobre el teu ordinador, per exemple la versió del sistema i el nom de la carpeta on s’executa.

Les claus i els inicis de sessió són a la base de dades xifrada. Quan desconnectes un servei, Barre els suprimeix i avisa ChatGPT que l’inici de sessió ja no és vàlid. ChatGPT reconeix Barre en aquest ordinador per un número aleatori. Aquest número es conserva fins que restableixis Barre.

## Actualitzacions

Barre busca una versió nova quan s’inicia, quan tanques la finestra o la tornes a obrir, quan s’acaba i cada quatre hores. Per fer-ho pregunta a GitHub o al servidor d’actualitzacions de la teva versió. A Windows també ho pot fer una tasca de l’instal·lador mentre Barre està tancat. A l’instal·lador pots desmarcar aquesta casella. El servidor veu la teva adreça IP i que Barre pregunta. Barre no envia cap número de versió, cap identificador teu ni res sobre els teus correus.

## Estadístiques anònimes

Algunes versions de Barre pregunten una vegada si vols que et comptem. No s’envia res si no dius que sí, i ho pots desactivar a Privacitat. Llavors Barre envia com a màxim un cop al dia la seva versió, el teu sistema, el seu idioma i si és el teu primer informe de tots, d’aquesta setmana o d’aquest mes. No envia cap identificador, cap adreça ni res del teu correu.

L’informe va a un petit comptador nostre a Cloudflare, als EUA. Cloudflare veu la teva adreça IP i en dedueix el país. El comptador només desa sumes, ni l’adreça ni l’informe. [Política de privadesa de Cloudflare](https://www.cloudflare.com/privacypolicy/).

## Notificacions i ortografia

Una notificació mostra el remitent, l’assumpte i el començament del correu. El teu sistema la pot mostrar a la pantalla de bloqueig. Ho pots limitar o desactivar a la configuració de notificacions. Barre retira les notificacions quan es bloqueja o es tanca.

L’ortografia es revisa al teu ordinador: ho fa Windows, macOS o, a Linux, el mateix Barre. Una paraula que afegeixes es desa al diccionari del teu sistema i, a Linux, en un fitxer de Barre. Cap dels dos no està xifrat.

## Registres i errors

Barre escriu un registre al teu ordinador. No conté el contingut dels correus, ni adreces, ni contrasenyes. Barre no envia informes d’error.

## Aquest lloc web

Aquest lloc web no fa servir galetes, no compta visitants i no carrega res d’altres empreses. Els tipus de lletra i les imatges formen part del mateix lloc. A la pàgina d’inici, un petit script llegeix la llengua del teu dispositiu i obre la pàgina corresponent. No desa ni envia res.

El lloc web està allotjat a GitHub Pages, un servei de GitHub, Inc. als Estats Units. GitHub registra l’adreça IP dels visitants i la desa per motius de seguretat. Les baixades també venen de GitHub. Nosaltres no veiem aquestes adreces IP. En trobaràs més informació a la [declaració de privadesa de GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).

Si ens escrius a GitHub, per exemple en un issue, el que escrius és públic. Si us plau, no hi publiquis contrasenyes ni correus privats.

## Suprimir les teves dades

Si treus un compte de Barre, els seus correus i el seu inici de sessió desapareixen d’aquest ordinador. Si restableixes Barre, se suprimeixen la base de dades, tots els fitxers, les claus i els tokens. En tots dos casos, els teus correus continuen al proveïdor. En desinstal·lar Barre a Windows, se’t pregunta si també vols suprimir els correus.

No tenim cap dada sobre tu procedent de l’aplicació. Per això no hi ha res que et puguem lliurar, rectificar o suprimir. Per a les dades que tinguin el teu proveïdor de correu, GitHub o un servei d’IA, adreça’t a ells.

## Responsabilitat

Barre és programari gratuït i de codi obert. El reps tal com és, sense cap garantia, ni expressa ni implícita. Ningú no promet que no tingui errors, que sigui segur, que funcioni sempre o que serveixi per a una finalitat determinada. Cap organisme independent no n’ha comprovat la seguretat. No hi ha dret a rebre suport, correccions d’errors o actualitzacions, ni al fet que Barre o aquest lloc web continuïn existint.

Fas servir Barre i aquest lloc web exclusivament pel teu compte i risc. Només tu ets responsable de les còpies de seguretat dels teus correus, de la seguretat del teu ordinador i de les teves contrasenyes, i de comprovar si un correu important s’ha enviat o rebut de debò. No confiïs només en Barre si un error pogués causar danys.

En la mesura que la llei ho permeti, queda exclosa tota responsabilitat del titular del lloc web i de totes les persones que col·laboren en Barre, sigui quin sigui el fonament jurídic. Això s’aplica en particular a:

- correus perduts, malmesos, endarrerits, mal enviats o no enviats, i dades perdudes,
- terminis incomplerts, lucre cessant, interrupció de la feina i altres danys indirectes,
- atacs, programari maliciós, correus falsificats i accessos de tercers,
- respostes incorrectes o incompletes d’una IA i errors en guies, traduccions i altres continguts,
- fallades, canvis, costos i normes de proveïdors de correu, GitHub, serveis d’IA i altres,
- llocs web de tercers als quals Barre o aquest lloc web enllacen o es connecten.

Només subsisteix la responsabilitat que la llei no permet excloure, per exemple en cas de dol, negligència greu o danys a la vida, la integritat física o la salut. Si una part d’aquesta secció no és vàlida, les altres continuen sent aplicables. Les condicions completes són a les llicències [MIT](https://github.com/leifiyoo/Barre/blob/main/LICENSE-MIT) i [Apache-2.0](https://github.com/leifiyoo/Barre/blob/main/LICENSE-APACHE).

## Contacte

Pots contactar per correu amb el titular d’aquest lloc web, però només per a assumptes importants: privadesa, qüestions legals i problemes de seguretat. Les sol·licituds sobre privadesa reben resposta. Cap altre missatge no rep resposta. No hi ha suport per correu, ni ajuda per configurar o fer servir Barre, ni resposta a publicitat, ofertes o peticions.

Si escrius, el titular rep la teva adreça i el teu missatge. Apple els transmet i els desa, perquè l’adreça és d’iCloud. Només es fan servir per tramitar la teva sol·licitud. L’adreça és al final d’aquesta pàgina.

## Canvis i detalls tècnics

Si Barre canvia, aquesta pàgina també canvia. Totes les versions anteriors són públiques a [GitHub](https://github.com/leifiyoo/Barre/commits/main/docs/privacy.md). Cada connexió que estableix Barre i com està protegida es descriu, en anglès, a [security.md](https://github.com/leifiyoo/Barre/blob/main/docs/security.md). El codi font és obert, de manera que tothom ho pot comprovar.
