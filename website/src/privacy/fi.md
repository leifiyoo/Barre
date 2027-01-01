# Tietosuoja

Barre on sähköpostiohjelma, joka toimii tietokoneellasi. Sillä ei ole käyttäjätilejä, viestisi eivät koskaan kulje meidän palvelimemme kautta, emmekä saa sovelluksesta mitään, ellet hyväksy nimettömiä tilastoja. Tällä sivulla kerrotaan tarkasti, mitä sovellus ja tämä sivusto tekevät tiedoilla, keitä muita asiaan liittyy ja mistä voit itse päättää.

Muutettu viimeksi 1. tammikuuta 2027.

## Sähköpostisi

Barre ottaa yhteyden suoraan sähköpostipalvelusi palvelimiin. Se vastaanottaa sähköpostin IMAP-yhteydellä ja lähettää sen SMTP-yhteydellä. Nämä yhteydet ovat aina salattuja, ja Barre hylkää palvelimet, joissa ei ole salausta. Yksikään viesti ei koskaan kulje meidän palvelimemme kautta.

Barre tallentaa kopion tietokoneellesi, jotta voit lukea ja hakea nopeasti. Oletuksena tallennetaan viimeisen vuoden viestit. Voit muuttaa tätä ajanjaksoa tilikohtaisesti. Tietokanta ja liitteet on salattu. Jos joku voi käyttää tietokonettasi, kun olet kirjautuneena, hän voi avata myös Barren, ellet ota käyttöön sovelluksen lukitusta tunnuslauseella.

Myös palveluntarjoajasi tallentaa sähköpostisi. Siihen sovelletaan palveluntarjoajan omaa tietosuojaselostetta. Se, mitä teet Barressa, esimerkiksi arkistointi, poistaminen tai luetuksi merkitseminen, tapahtuu myös palveluntarjoajalla.

## Liitteet, tulostaminen ja tallennetut tiedostot

Kuvat, PDF-tiedostot ja tekstitiedostot Barre näyttää itse erillisessä prosessissa, jolla ei ole pääsyä verkkoon. Kun avaat liitteen toisessa ohjelmassa, Barre tallentaa salaamattoman kopion omaan kansioonsa. Barre poistaa tämän kopion, kun se lukitaan, suljetaan tai käynnistetään uudelleen. Tiedostot, jotka tallennat itse tai tulostat PDF-muotoon, eivät ole salattuja, ja ne säilyvät, kunnes poistat ne.

## Salasanat ja kirjautuminen

Salasanat ovat tietokoneellasi salatussa tietokannassa. Sen avain on järjestelmäsi salasanavarastossa: Windowsissa Tunnistetietojen hallinnassa, macOS-järjestelmässä Avainnipussa ja Linuxissa GNOME Keyringissä tai KWalletissa. Barre näyttää salasanan vain kyseisen tilin sähköpostipalvelimille.

Kun kirjaudut Google- tai Microsoft-tilillä, se tapahtuu selaimessasi yrityksen omalla sivulla. Barre ei koskaan näe tätä salasanaa. Se saa niin sanottuja tunnuksia (token) ja käyttää niitä vain sähköpostisi lukemiseen, lähettämiseen ja järjestämiseen. Pysyvä tunnus on salatussa tietokannassa. Jos poistat tilin, Barre poistaa tunnukset ja ilmoittaa Googlelle, etteivät ne ole enää voimassa. Samalla Barre kirjataan ulos myös muilla tietokoneillasi. Microsoft ei tarjoa tähän keinoa. Voit poistaa Barren Microsoft-tilisi asetuksissa.

Googlen rajapinnoista saatujen tietojen käytössä Barre noudattaa [Google API Services User Data Policy](https://developers.google.com/terms/api-services-user-data-policy) -käytäntöä, myös sen rajoitettua käyttöä koskevia sääntöjä (”Limited Use”).

## Palvelinten löytäminen

Barre tuntee monien palveluntarjoajien palvelimet. Jos se ei tunne osoitteesi verkkotunnusta, se kysyy tietoja kyseisestä verkkotunnuksesta ja Mozillan julkisesta luettelosta osoitteessa autoconfig.thunderbird.net. Molemmat saavat tietää verkkotunnuksen ja IP-osoitteesi, mutta eivät sähköpostiosoitettasi eivätkä salasanaasi.

## Viestien kuvat

Kun avaat viestin, internetistä ei ladata mitään. Monissa viesteissä on kuvia, jotka ovat lähettäjän palvelimella. Jos ne ladataan, lähettäjä saa tietää IP-osoitteesi ja sen, että olet avannut viestin. Uutiskirjeen lähettäjä saa tietää myös, miten suuri ikkunasi on ja miten tarkka näyttösi on. Siksi Barre kysyy ensin. Voit sallia kuvat yksittäisille lähettäjille tai aina. Barre ei tällöin lähetä evästeitä eikä paljasta, miltä sivulta tulet.

Linkit avautuvat selaimessasi vain, kun napsautat niitä. Barre poistaa niistä ensin tunnetut lisäykset, joilla sinua seurataan. Myös uutiskirjeen tilaus perutaan vain, kun napsautat. Lähettäjä saa silloin tietää, että olet perunut tilauksen.

## Yritysten logot

Barre näyttää logot vain lähettäjille, jotka palveluntarjoajasi on tarkistanut. Monet logot tulevat Barren mukana, eikä niitä kysytä keneltäkään. Muut Barre hakee yritysten omilta sivustoilta, suunnilleen kerran kuussa. Oletuksena tämä koskee vain tunnettuja yrityksiä ja lähettäjiä, joihin luotat. Sivusto näkee IP-osoitteesi ja sen, että kysyjä on sähköpostiohjelma. Se ei saa tietää, mitä viestejä sinulla on, eikä myöskään osoitettasi.

Jos valitset logot kaikille yrityksille, Barre kysyy niitä heti enintään 200 yritykseltä, joilta sinulla on viestejä. Kohdassa ”Privacy” voit myös poistaa logot kokonaan käytöstä.

## Tekoäly

Tekoäly on pois päältä, kunnes itse yhdistät palvelun. Senkin jälkeen Barre lähettää jotain vain, kun napsautat, tai tiivistelmiä varten, jotka itse otat käyttöön:

- Kun teet yhteenvedon, palveluun lähetetään viestin teksti, sen aihe ja lähettäjän nimi. Jos kysyt siitä jotain, samat tiedot lähetetään uudelleen yhdessä kysymyksesi ja aiempien vastausten kanssa.
- Kun kirjoitat tekoälyn avulla, palveluun lähetetään toiveesi, tekstisi ja viesti, johon vastaat.
- Tiivistelmät luettelossa ovat pois päältä, kunnes otat ne käyttöön. Silloin Barre lähettää saapuneiden uudet lukemattomat viestit palveluun itsestään ja ilman uutiskirjeitä: tekstin, aiheen ja lähettäjän nimen. Itse valitset, montako päivässä, tai ei rajaa. Jos valitset ”Kaikki”, Barre lähettää jokaisen saapuneiden viestin, myös luetut, vanhat ja uutiskirjeet. Jos otat avattujen viestien tiivistelmät käyttöön, jokainen avaamasi viesti lähetetään.

Tiedot kulkevat suoraan tietokoneeltasi valitsemaasi palveluun: Anthropic, OpenAI, OpenRouter tai Google. Niihin sovelletaan kyseisen palvelun tietosuojaselostetta ja siellä olevan tilisi asetuksia. Barre ohjeistaa OpenAI:ta olemaan tallentamatta vastausta. OpenRouteria se ohjeistaa käyttämään vain yrityksiä, jotka eivät kerää saamiaan tietoja. Ollamaa käytettäessä kaikki pysyy tietokoneellasi.

Claude-tilausta varten Barre käynnistää Claude Code -ohjelman, joka on asennettu tietokoneellesi. Se saa Barrelta vain tekstin eikä saa käyttää työkaluja. Se kertoo itse Anthropicille joitakin tietoja tietokoneestasi, esimerkiksi järjestelmän version ja sen kansion nimen, jossa se toimii.

Avaimet ja kirjautumistiedot ovat salatussa tietokannassa. Kun katkaiset yhteyden, Barre poistaa ne ja ilmoittaa ChatGPT:lle, ettei kirjautuminen ole enää voimassa. ChatGPT tunnistaa tämän tietokoneen Barren satunnaisesta numerosta. Se säilyy, kunnes palautat Barren alkutilaan.

## Päivitykset

Barre etsii uutta versiota, kun se käynnistyy, kun suljet ikkunan tai avaat sen uudelleen, kun ohjelma suljetaan ja neljän tunnin välein. Se kysyy asiaa GitHubilta tai oman versiosi päivityspalvelimelta. Windowsissa sen voi tehdä myös asennusohjelman luoma tehtävä, kun Barre on suljettuna. Voit poistaa tämän valinnan asennusohjelmassa. Palvelin näkee IP-osoitteesi ja sen, että Barre kysyy. Barre ei lähetä versionumeroa, sinut yksilöivää tunnistetta eikä mitään sähköpostistasi.

## Nimettömät tilastot

Jotkin Barren versiot kysyvät kerran, haluatko tulla lasketuksi mukaan. Mitään ei lähetetä ilman suostumustasi, ja voit poistaa sen käytöstä kohdassa Tietosuoja. Sitten Barre lähettää enintään kerran päivässä versionsa, järjestelmäsi, kielensä ja tiedon, onko tämä ensimmäinen ilmoituksesi koskaan, tällä viikolla tai tässä kuussa. Se ei lähetä tunnistetta, osoitetta eikä mitään viesteistäsi.

Ilmoitus menee pieneen laskuriimme Cloudflaren palvelussa Yhdysvalloissa. Cloudflare näkee IP-osoitteesi ja päättelee siitä maan. Laskuri säilyttää vain summat, ei osoitetta eikä ilmoitusta. [Cloudflaren tietosuojakäytäntö](https://www.cloudflare.com/privacypolicy/).

## Ilmoitukset ja oikeinkirjoitus

Ilmoituksessa näkyvät lähettäjä, aihe ja viestin alku. Järjestelmäsi voi näyttää sen lukitusnäytöllä. Voit rajoittaa tätä tai poistaa sen käytöstä ilmoitusten asetuksissa. Barre poistaa ilmoitukset näkyvistä, kun se lukitaan tai suljetaan.

Oikeinkirjoitus tarkistetaan tietokoneellasi: sen tekee Windows, macOS tai Linuxissa Barre itse. Lisäämäsi sana tallennetaan järjestelmäsi sanakirjaan, Linuxissa Barren tiedostoon. Kumpikaan ei ole salattu.

## Lokit ja kaatumiset

Barre kirjoittaa lokia tietokoneellesi. Siinä ei ole viestien sisältöä, osoitteita eikä salasanoja. Barre ei lähetä kaatumisraportteja.

## Tämä sivusto

Tämä sivusto ei aseta evästeitä, ei laske kävijöitä eikä lataa mitään muilta yrityksiltä. Fontit ja kuvat tulevat sivuston mukana. Etusivulla pieni skripti lukee laitteesi kielen ja avaa sopivan sivun. Se ei tallenna eikä lähetä mitään.

Sivusto on GitHub Pagesissa, joka on yhdysvaltalaisen GitHub, Inc. -yhtiön palvelu. GitHub kirjaa kävijöiden IP-osoitteet ja säilyttää niitä turvallisuussyistä. Myös ladattavat tiedostot tulevat GitHubista. Me emme näe näitä IP-osoitteita. Lisätietoja on [GitHubin tietosuojaselosteessa](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).

Jos kirjoitat meille GitHubissa, esimerkiksi issue-keskustelussa, viestisi on julkinen. Älä julkaise siellä salasanoja äläkä yksityisiä viestejä.

## Tietojesi poistaminen

Jos poistat tilin Barresta, sen viestit ja kirjautumistiedot katoavat tältä tietokoneelta. Jos palautat Barren alkutilaan, tietokanta, kaikki tiedostot, avaimet ja tunnukset poistetaan. Kummassakin tapauksessa sähköpostisi säilyy palveluntarjoajalla. Kun poistat ohjelman Windowsista, sinulta kysytään, poistetaanko myös viestit.

Meillä ei ole sovelluksesta mitään tietoja sinusta. Siksi meillä ei ole mitään, minkä voisimme luovuttaa sinulle, oikaista tai poistaa. Jos asia koskee tietoja, jotka ovat sähköpostipalvelullasi, GitHubilla tai tekoälypalvelulla, ota yhteyttä sinne.

## Vastuu

Barre on ilmainen avoimen lähdekoodin ohjelmisto. Saat sen sellaisena kuin se on, ilman minkäänlaista nimenomaista tai hiljaista takuuta. Kukaan ei lupaa, että se on virheetön tai turvallinen, toimii aina tai sopii tiettyyn tarkoitukseen. Mikään riippumaton taho ei ole tarkastanut sen turvallisuutta. Kenelläkään ei ole oikeutta tukeen, virheiden korjaamiseen, päivityksiin tai siihen, että Barre tai tämä sivusto on olemassa jatkossakin.

Käytät Barrea ja tätä sivustoa yksinomaan omalla vastuullasi. Vain sinä vastaat sähköpostisi varmuuskopioista, tietokoneesi ja salasanojesi turvallisuudesta ja sen tarkistamisesta, onko tärkeä viesti todella lähetetty tai vastaanotettu. Älä luota pelkästään Barreen, jos virhe voisi aiheuttaa vahinkoa.

Siltä osin kuin laki sen sallii, ylläpitäjän ja kaikkien Barren parissa työskentelevien vastuu on suljettu kokonaan pois oikeusperusteesta riippumatta. Tämä koskee erityisesti seuraavia:

- kadonneet, vahingoittuneet, myöhästyneet, väärin lähetetyt tai lähettämättä jääneet viestit ja kadonneet tiedot,
- ylittyneet määräajat, saamatta jäänyt voitto, työn keskeytyminen ja muut välilliset vahingot,
- hyökkäykset, haittaohjelmat, väärennetyt viestit ja muiden pääsy tietoihin,
- tekoälyn väärät tai puutteelliset vastaukset sekä virheet ohjeissa, käännöksissä ja muussa sisällössä,
- sähköpostipalvelujen, GitHubin, tekoälypalvelujen ja muiden katkokset, muutokset, kustannukset ja säännöt,
- muiden sivustot, joihin Barre tai tämä sivusto linkittää tai ottaa yhteyden.

Voimaan jää vain vastuu, jota ei lain mukaan voi sulkea pois, esimerkiksi tahallisuuden, törkeän huolimattomuuden tai hengelle, ruumiille tai terveydelle aiheutuneen vahingon perusteella. Jos jokin tämän osion kohta on pätemätön, muut kohdat ovat silti voimassa. Täydelliset ehdot ovat lisensseissä [MIT](https://github.com/leifiyoo/Barre/blob/main/LICENSE-MIT) ja [Apache-2.0](https://github.com/leifiyoo/Barre/blob/main/LICENSE-APACHE).

## Yhteystiedot

Tämän sivuston ylläpitäjään voi ottaa yhteyttä sähköpostitse, mutta vain tärkeissä asioissa: tietosuoja, oikeudelliset kysymykset ja turvallisuusongelmat. Tietosuojaa koskeviin pyyntöihin vastataan. Muihin viesteihin ei vastata. Sähköpostitse ei anneta tukea eikä apua Barren käyttöönotossa tai käytössä, eikä mainoksiin, tarjouksiin tai toiveisiin vastata.

Jos kirjoitat, ylläpitäjä saa osoitteesi ja viestisi. Apple välittää ja tallentaa ne, koska osoite on iCloudissa. Niitä käytetään vain asiasi käsittelyyn. Osoite on aivan tämän sivun lopussa.

## Muutokset ja tekniset tiedot

Kun Barre muuttuu, myös tämä sivu muuttuu. Kaikki aiemmat versiot ovat julkisesti saatavilla [GitHubissa](https://github.com/leifiyoo/Barre/commits/main/docs/privacy.md). Kaikki Barren muodostamat yhteydet ja niiden suojaus on kuvattu englanniksi tiedostossa [security.md](https://github.com/leifiyoo/Barre/blob/main/docs/security.md). Lähdekoodi on avointa, joten kuka tahansa voi tarkistaa tämän.
