# Datenschutz

Barre ist ein E-Mail-Programm, das auf deinem Computer läuft. Es hat keine Benutzerkonten, deine E-Mails laufen nie über einen Server von uns, und wir bekommen von der App nichts, außer du stimmst der anonymen Statistik zu. Diese Seite beschreibt ausführlich, was die App und diese Website mit Daten machen, wer sonst noch beteiligt ist und was du selbst entscheiden kannst.

Zuletzt geändert am 1. Januar 2027.

## Deine E-Mails

Barre verbindet sich direkt mit den Servern deines E-Mail-Anbieters. Es empfängt E-Mails über IMAP und sendet sie über SMTP. Diese Verbindungen sind immer verschlüsselt, Server ohne Verschlüsselung lehnt Barre ab. Keine E-Mail läuft jemals über einen Server von uns.

Barre speichert eine Kopie auf deinem Computer, damit du schnell lesen und suchen kannst. Voreingestellt sind die E-Mails des letzten Jahres. Diesen Zeitraum kannst du für jedes Konto ändern. Die Datenbank und die Anhänge sind verschlüsselt. Wer deinen Computer benutzen kann, während du angemeldet bist, kann auch Barre öffnen, außer du schaltest die App-Sperre mit einer Passphrase ein.

Auch dein Anbieter speichert deine E-Mails. Dafür gilt seine eigene Datenschutzerklärung. Was du in Barre machst, zum Beispiel archivieren, löschen oder als gelesen markieren, passiert auch beim Anbieter.

## Anhänge, Drucken und gespeicherte Dateien

Bilder, PDFs und Textdateien zeigt Barre selbst an, in einem getrennten Prozess ohne Zugang zum Netz. Wenn du einen Anhang in einem anderen Programm öffnest, legt Barre eine unverschlüsselte Kopie in seinem eigenen Ordner ab. Diese Kopie löscht Barre, wenn es gesperrt, beendet oder neu gestartet wird. Dateien, die du selbst speicherst oder als PDF druckst, sind nicht verschlüsselt und bleiben, bis du sie löschst.

## Passwörter und Anmeldung

Passwörter liegen in der verschlüsselten Datenbank auf deinem Computer. Der Schlüssel dazu liegt im Passwortspeicher deines Systems: unter Windows in der Anmeldeinformationsverwaltung, unter macOS im Schlüsselbund und unter Linux in GNOME Keyring oder KWallet. Barre zeigt ein Passwort nur den Mailservern des jeweiligen Kontos.

Wenn du dich mit Google oder Microsoft anmeldest, passiert das in deinem Browser auf deren Seite. Barre sieht dieses Passwort nie. Es bekommt sogenannte Tokens und benutzt sie nur, um deine E-Mails zu lesen, zu senden und zu ordnen. Das dauerhafte Token liegt in der verschlüsselten Datenbank. Entfernst du das Konto, löscht Barre die Tokens und teilt Google mit, dass sie nicht mehr gelten. Damit wird Barre auch auf deinen anderen Computern abgemeldet. Microsoft bietet dafür keinen Weg an. Du kannst Barre in den Einstellungen deines Microsoft-Kontos entfernen.

Barre hält sich bei Daten aus Google-Schnittstellen an die [Google API Services User Data Policy](https://developers.google.com/terms/api-services-user-data-policy) samt den Regeln zur eingeschränkten Nutzung („Limited Use“).

## Die Server finden

Barre kennt die Server vieler Anbieter. Kennt es die Domain deiner Adresse nicht, fragt es diese Domain und die öffentliche Liste von Mozilla unter autoconfig.thunderbird.net. Beide erfahren die Domain und deine IP-Adresse, aber nicht deine E-Mail-Adresse und nicht dein Passwort.

## Bilder in E-Mails

Beim Öffnen einer E-Mail wird nichts aus dem Internet geladen. Viele E-Mails enthalten Bilder, die auf einem Server des Absenders liegen. Werden sie geladen, erfährt der Absender deine IP-Adresse und dass du die E-Mail geöffnet hast. Bei einem Newsletter erfährt er auch, wie groß dein Fenster und wie scharf dein Bildschirm ist. Deshalb fragt Barre vorher. Du kannst Bilder für einzelne Absender oder immer erlauben. Barre sendet dabei keine Cookies und verrät nicht, von welcher Seite du kommst.

Links öffnen sich nur in deinem Browser, wenn du klickst. Barre entfernt vorher bekannte Zusätze, die dich verfolgen. Auch das Abbestellen eines Newsletters passiert nur, wenn du klickst. Der Absender erfährt dann, dass du ihn abbestellt hast.

## Logos von Firmen

Barre zeigt Logos nur bei Absendern, die dein Anbieter geprüft hat. Viele Logos bringt Barre mit, für sie wird niemand gefragt. Die anderen holt Barre von den Websites der Firmen selbst, etwa einmal im Monat. Voreingestellt sind das nur bekannte Firmen und Absender, denen du vertraust. Die Website sieht deine IP-Adresse und dass ein E-Mail-Programm fragt. Sie erfährt nicht, welche E-Mails du hast, und auch nicht deine Adresse.

Wählst du Logos für alle Firmen, fragt Barre sofort bei bis zu 200 Firmen nach, von denen du E-Mails hast. Unter „Datenschutz“ kannst du die Logos auch ganz abschalten.

## KI

KI ist aus, bis du selbst einen Dienst verbindest. Auch danach sendet Barre nur dann etwas, wenn du klickst, oder für die Zusammenfassungen, die du selbst einschaltest:

- Beim Zusammenfassen gehen der Text der E-Mail, ihr Betreff und der Name des Absenders an den Dienst. Eine Frage dazu sendet dasselbe noch einmal, zusammen mit deiner Frage und den bisherigen Antworten.
- Beim Schreiben mit KI gehen dein Wunsch, dein Text und die E-Mail, auf die du antwortest, an den Dienst.
- Zusammenfassungen in der Liste sind aus, bis du sie einschaltest. Dann sendet Barre neue ungelesene E-Mails aus dem Posteingang von selbst an den Dienst und ohne Newsletter: den Text, den Betreff und den Namen des Absenders. Wie viele am Tag, wählst du selbst, auch ohne Limit. Wählst du „Alle“, sendet es jede E-Mail des Posteingangs, auch gelesene, alte und Newsletter. Schaltest du Zusammenfassungen für geöffnete E-Mails ein, wird jede E-Mail gesendet, die du öffnest.

Die Daten gehen direkt von deinem Computer an den Dienst, den du gewählt hast: Anthropic, OpenAI, OpenRouter oder Google. Es gelten dessen Datenschutzerklärung und die Einstellungen deines Kontos dort. Barre weist OpenAI an, die Antwort nicht zu speichern. OpenRouter weist es an, nur Firmen zu benutzen, die nicht sammeln, was sie bekommen. Mit Ollama bleibt alles auf deinem Computer.

Für ein Claude-Abo startet Barre das Claude Code, das auf deinem Computer installiert ist. Es bekommt von Barre nur den Text und darf keine Werkzeuge benutzen. Von sich aus teilt es Anthropic einige Dinge über deinen Computer mit, zum Beispiel die Version des Systems und den Namen des Ordners, in dem es läuft.

Schlüssel und Anmeldungen liegen in der verschlüsselten Datenbank. Beim Trennen löscht Barre sie und teilt ChatGPT mit, dass die Anmeldung nicht mehr gilt. ChatGPT erkennt Barre auf diesem Computer an einer zufälligen Nummer. Sie bleibt, bis du Barre zurücksetzt.

## Updates

Barre sucht nach einer neuen Version, wenn es startet, wenn du das Fenster schließt oder wieder öffnest, wenn es endet und alle vier Stunden. Dafür fragt es GitHub oder den Update-Server deiner Version. Unter Windows kann das auch eine Aufgabe des Installationsprogramms machen, während Barre geschlossen ist. Dort kannst du das Häkchen entfernen. Der Server sieht deine IP-Adresse und dass Barre fragt. Barre sendet keine Versionsnummer, keine Kennung von dir und nichts über deine E-Mails.

## Anonyme Statistik

Manche Versionen von Barre fragen einmal, ob du mitgezählt werden willst. Ohne dein Ja wird nichts gesendet, und unter „Datenschutz“ kannst du es abschalten. Dann sendet Barre höchstens einmal am Tag seine Version, dein System, seine Sprache und ob es deine erste Meldung überhaupt, in dieser Woche oder in diesem Monat ist. Es sendet keine Kennung, keine Adresse und nichts über deine E-Mails.

Die Meldung geht an einen kleinen Zähler von uns bei Cloudflare in den USA. Cloudflare sieht deine IP-Adresse und leitet daraus das Land ab. Der Zähler speichert nur Summen, weder die Adresse noch die Meldung. [Datenschutzerklärung von Cloudflare](https://www.cloudflare.com/privacypolicy/).

## Mitteilungen und Rechtschreibung

Eine Mitteilung zeigt den Absender, den Betreff und den Anfang der E-Mail. Dein System kann sie auf dem Sperrbildschirm zeigen. In den Einstellungen für Mitteilungen kannst du das einschränken oder abschalten. Barre nimmt Mitteilungen zurück, wenn es gesperrt oder beendet wird.

Die Rechtschreibung wird auf deinem Computer geprüft: von Windows, von macOS oder unter Linux von Barre selbst. Ein Wort, das du hinzufügst, kommt in das Wörterbuch deines Systems, unter Linux in eine Datei von Barre. Beides ist nicht verschlüsselt.

## Protokolle und Abstürze

Barre schreibt ein Protokoll auf deinem Computer. Es enthält keine Inhalte von E-Mails, keine Adressen und keine Passwörter. Barre sendet keine Absturzberichte.

## Diese Website

Diese Website setzt keine Cookies, zählt keine Besucher und lädt nichts von anderen Firmen. Schriften und Bilder bringt sie selbst mit. Auf der Startseite liest ein kleines Skript die Sprache deines Geräts und öffnet die passende Seite. Es speichert und sendet nichts.

Die Website liegt bei GitHub Pages, einem Dienst von GitHub, Inc. in den USA. GitHub protokolliert die IP-Adresse der Besucher und speichert sie aus Sicherheitsgründen. Auch die Downloads kommen von GitHub. Wir bekommen diese IP-Adressen nicht zu sehen. Mehr dazu steht in der [Datenschutzerklärung von GitHub](https://docs.github.com/de/site-policy/privacy-policies/github-general-privacy-statement).

Wenn du uns auf GitHub schreibst, zum Beispiel in einem Issue, ist das öffentlich. Bitte veröffentliche dort keine Passwörter und keine privaten E-Mails.

## Deine Daten löschen

Entfernst du ein Konto in Barre, verschwinden seine E-Mails und seine Anmeldung von diesem Computer. Setzt du Barre zurück, werden die Datenbank, alle Dateien, Schlüssel und Tokens entfernt. In beiden Fällen bleiben deine E-Mails beim Anbieter. Bei der Deinstallation unter Windows wirst du gefragt, ob auch die E-Mails gelöscht werden sollen.

Wir haben aus der App keine Daten über dich. Deshalb gibt es nichts, was wir dir herausgeben, berichtigen oder löschen könnten. Bei Daten, die dein E-Mail-Anbieter, GitHub oder ein KI-Dienst hat, wende dich bitte dorthin.

## Haftung

Barre ist kostenlose, quelloffene Software. Du bekommst sie so, wie sie ist, ohne jede ausdrückliche oder stillschweigende Gewähr. Niemand verspricht, dass sie fehlerfrei oder sicher ist, immer funktioniert oder für einen bestimmten Zweck passt. Keine unabhängige Stelle hat ihre Sicherheit geprüft. Es gibt keinen Anspruch auf Support, Fehlerbehebung, Updates oder darauf, dass es Barre oder diese Website weiterhin gibt.

Du benutzt Barre und diese Website ausschließlich auf eigene Gefahr. Du allein bist verantwortlich für Sicherungskopien deiner E-Mails, für die Sicherheit deines Computers und deiner Passwörter und dafür, zu prüfen, ob eine wichtige E-Mail wirklich gesendet oder empfangen wurde. Verlass dich nicht allein auf Barre, wenn ein Fehler Schaden anrichten könnte.

Soweit das Gesetz es erlaubt, ist jede Haftung des Betreibers und aller, die an Barre mitarbeiten, ausgeschlossen, egal aus welchem Rechtsgrund. Das gilt insbesondere für:

- verlorene, beschädigte, verspätete, falsch gesendete oder nicht gesendete E-Mails und verlorene Daten,
- verpasste Fristen, entgangenen Gewinn, Arbeitsausfall und andere mittelbare Schäden,
- Angriffe, Schadsoftware, gefälschte E-Mails und Zugriffe durch andere,
- falsche oder unvollständige Antworten einer KI und Fehler in Anleitungen, Übersetzungen und anderen Inhalten,
- Ausfälle, Änderungen, Kosten und Regeln von E-Mail-Anbietern, GitHub, KI-Diensten und anderen,
- fremde Websites, auf die Barre oder diese Website verlinkt oder mit denen sie sich verbinden.

Bestehen bleibt nur die Haftung, die sich gesetzlich nicht ausschließen lässt, zum Beispiel bei Vorsatz, grober Fahrlässigkeit oder Schäden an Leben, Körper oder Gesundheit. Ist ein Teil dieses Abschnitts unwirksam, gelten die anderen Teile trotzdem. Die vollständigen Bedingungen stehen in den Lizenzen [MIT](https://github.com/leifiyoo/Barre/blob/main/LICENSE-MIT) und [Apache-2.0](https://github.com/leifiyoo/Barre/blob/main/LICENSE-APACHE).

## Kontakt

Der Betreiber dieser Website ist per E-Mail erreichbar, aber nur für wichtige Anliegen: Datenschutz, rechtliche Fragen und Sicherheitsprobleme. Anfragen zum Datenschutz werden beantwortet. Alle anderen Nachrichten werden nicht beantwortet. Es gibt keinen Support per E-Mail, keine Hilfe beim Einrichten oder Benutzen von Barre und keine Antwort auf Werbung, Angebote oder Wünsche.

Wenn du schreibst, bekommt der Betreiber deine Adresse und deine Nachricht. Apple überträgt und speichert sie, weil die Adresse bei iCloud liegt. Sie werden nur benutzt, um dein Anliegen zu bearbeiten. Die Adresse steht ganz am Ende dieser Seite.

## Änderungen und technische Details

Wenn sich Barre ändert, ändert sich auch diese Seite. Alle früheren Fassungen sind auf [GitHub](https://github.com/leifiyoo/Barre/commits/main/docs/privacy.md) öffentlich. Jede Verbindung, die Barre aufbaut, und wie sie geschützt ist, steht auf Englisch in [security.md](https://github.com/leifiyoo/Barre/blob/main/docs/security.md). Der Quellcode ist offen, jeder kann das nachprüfen.
