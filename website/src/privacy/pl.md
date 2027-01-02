# Prywatność

Barre to program pocztowy, który działa na Twoim komputerze. Nie ma kont użytkowników, Twoje wiadomości nigdy nie przechodzą przez nasz serwer i nie dostajemy z aplikacji niczego, chyba że zgodzisz się na anonimowe statystyki. Ta strona opisuje szczegółowo, co aplikacja i ta witryna robią z danymi, kto jeszcze bierze w tym udział i o czym możesz decydować samodzielnie.

Ostatnia zmiana: 1 stycznia 2027 r.

## Twoja poczta

Barre łączy się bezpośrednio z serwerami Twojego dostawcy poczty. Odbiera wiadomości przez IMAP, a wysyła je przez SMTP. Te połączenia są zawsze szyfrowane, a serwery bez szyfrowania Barre odrzuca. Żadna wiadomość nigdy nie przechodzi przez nasz serwer.

Barre przechowuje kopię poczty na Twoim komputerze, żeby można było szybko czytać i wyszukiwać. Domyślnie są to wiadomości z ostatniego roku. Ten okres możesz zmienić dla każdego konta. Baza danych i załączniki są zaszyfrowane. Kto może korzystać z Twojego komputera, gdy Twoja sesja jest otwarta, może też otworzyć Barre, chyba że włączysz blokadę aplikacji hasłem.

Twój dostawca również przechowuje Twoją pocztę. Obowiązuje przy tym jego własna polityka prywatności. To, co robisz w Barre, na przykład archiwizowanie, usuwanie albo oznaczanie jako przeczytane, dzieje się także u dostawcy.

## Załączniki, drukowanie i zapisane pliki

Obrazy, pliki PDF i pliki tekstowe Barre pokazuje sam, w osobnym procesie bez dostępu do sieci. Gdy otwierasz załącznik w innym programie, Barre zapisuje niezaszyfrowaną kopię we własnym folderze. Usuwa tę kopię, gdy zostaje zablokowany, zamknięty lub ponownie uruchomiony. Pliki, które zapisujesz lub drukujesz do PDF, nie są zaszyfrowane i pozostają, dopóki ich nie usuniesz.

## Hasła i logowanie

Hasła znajdują się w zaszyfrowanej bazie danych na Twoim komputerze. Klucz do niej leży w magazynie haseł Twojego systemu: w Windows w Menedżerze poświadczeń, w macOS w Pęku kluczy, a w systemie Linux w GNOME Keyring lub KWallet. Barre podaje hasło tylko serwerom poczty danego konta.

Jeśli logujesz się przez Google lub Microsoft, odbywa się to w Twojej przeglądarce, na ich stronie. Barre nigdy nie widzi tego hasła. Dostaje tak zwane tokeny i używa ich tylko do czytania, wysyłania i porządkowania Twojej poczty. Trwały token znajduje się w zaszyfrowanej bazie danych. Gdy usuniesz konto, Barre kasuje tokeny i informuje Google, że nie są już ważne. Barre zostaje wtedy wylogowany także na Twoich innych komputerach. Microsoft nie daje takiej możliwości. Możesz usunąć Barre w ustawieniach swojego konta Microsoft.

W przypadku danych z interfejsów Google Barre przestrzega zasad [Google API Services User Data Policy](https://developers.google.com/terms/api-services-user-data-policy) wraz z wymogami ograniczonego użycia („Limited Use”).

## Wyszukiwanie serwerów

Barre zna serwery wielu dostawców. Jeśli nie zna domeny Twojego adresu, pyta tę domenę i publiczną listę organizacji Mozilla pod adresem autoconfig.thunderbird.net. Obie strony poznają domenę i Twój adres IP, ale nie Twój adres e-mail ani hasło.

## Obrazy w wiadomościach

Przy otwieraniu wiadomości nic nie jest pobierane z internetu. Wiele wiadomości zawiera obrazy, które leżą na serwerze nadawcy. Jeśli zostaną pobrane, nadawca pozna Twój adres IP i dowie się, że wiadomość została otwarta. W przypadku newslettera dowie się też, jak duże jest Twoje okno i jak ostry jest Twój ekran. Dlatego Barre najpierw pyta. Możesz zezwolić na obrazy od wybranych nadawców albo zawsze. Barre nie wysyła przy tym plików cookie i nie zdradza, z jakiej strony przychodzisz.

Linki otwierają się w przeglądarce tylko wtedy, gdy klikniesz. Barre usuwa z nich wcześniej znane parametry, które Cię śledzą. Także wypisanie się z newslettera następuje tylko wtedy, gdy klikniesz. Nadawca dowiaduje się wtedy, że już go nie chcesz.

## Logo firm

Barre pokazuje logo tylko przy nadawcach, których sprawdził Twój dostawca. Wiele logo jest już w Barre i do ich pokazania nikogo nie trzeba pytać. Pozostałe Barre pobiera ze stron samych firm, mniej więcej raz w miesiącu. Domyślnie dotyczy to tylko znanych firm i nadawców, którym ufasz. Strona firmy widzi Twój adres IP i to, że pyta program pocztowy. Nie dowiaduje się, jakie masz wiadomości, ani nie poznaje Twojego adresu.

Jeśli wybierzesz logo dla wszystkich firm, Barre od razu zapyta nawet 200 firm, od których masz wiadomości. W sekcji „Prywatność” możesz też całkiem wyłączyć logo.

## AI

AI jest wyłączona, dopóki samodzielnie nie podłączysz usługi. Także potem Barre wysyła coś tylko wtedy, gdy klikasz, albo na potrzeby streszczeń, które sam włączysz:

- Przy streszczaniu do usługi trafiają tekst wiadomości, jej temat i nazwa nadawcy. Pytanie o wiadomość wysyła to samo jeszcze raz, razem z tym pytaniem i dotychczasowymi odpowiedziami.
- Przy pisaniu z AI do usługi trafiają Twoje polecenie, Twój tekst i wiadomość, na którą odpowiadasz.
- Streszczenia na liście są wyłączone, dopóki ich nie włączysz. Wtedy Barre sam wysyła do usługi nowe nieprzeczytane wiadomości ze skrzynki odbiorczej i bez newsletterów: treść, temat i nazwę nadawcy. Ile dziennie, albo bez limitu, wybierasz sam. Gdy wybierzesz „Wszystkie”, Barre wysyła każdą wiadomość ze skrzynki odbiorczej, także przeczytane, stare i newslettery. Gdy włączysz streszczenia otwieranych wiadomości, wysyłana jest każda wiadomość, którą otworzysz.

Dane idą bezpośrednio z Twojego komputera do wybranej przez Ciebie usługi: Anthropic, OpenAI, OpenRouter lub Google. Obowiązują jej polityka prywatności i ustawienia Twojego konta w tej usłudze. Barre nakazuje OpenAI, żeby nie zapisywała odpowiedzi. OpenRouter dostaje polecenie, żeby korzystać tylko z firm, które nie gromadzą tego, co otrzymują. Z programem Ollama wszystko zostaje na Twoim komputerze.

W przypadku subskrypcji Claude Barre uruchamia program Claude Code zainstalowany na Twoim komputerze. Dostaje on od Barre tylko tekst i nie może używać żadnych narzędzi. Sam z siebie przekazuje Anthropic kilka informacji o Twoim komputerze, na przykład wersję systemu i nazwę folderu, w którym działa.

Klucze i dane logowania znajdują się w zaszyfrowanej bazie danych. Przy rozłączaniu Barre usuwa je i informuje ChatGPT, że logowanie nie jest już ważne. ChatGPT rozpoznaje Barre na tym komputerze po losowym numerze. Numer ten pozostaje, dopóki nie zresetujesz Barre.

## Aktualizacje

Barre szuka nowej wersji, gdy się uruchamia, gdy zamykasz lub ponownie otwierasz okno, gdy kończy działanie oraz co cztery godziny. Pyta wtedy GitHub albo serwer aktualizacji Twojej wersji. W Windows może to robić także zadanie instalatora, gdy Barre jest zamknięty. Możesz odznaczyć tę opcję w instalatorze. Serwer widzi Twój adres IP i to, że pyta Barre. Barre nie wysyła numeru wersji, żadnego Twojego identyfikatora ani niczego o Twojej poczcie.

## Anonimowe statystyki

Niektóre wersje Barre pytają raz, czy chcesz być liczony. Bez Twojej zgody nic nie jest wysyłane, a w sekcji Prywatność możesz to wyłączyć. Barre wysyła wtedy najwyżej raz dziennie swoją wersję, Twój system, swój język i to, czy to Twoje pierwsze zgłoszenie w ogóle, w tym tygodniu lub miesiącu. Nie wysyła identyfikatora, adresu ani niczego o Twojej poczcie.

Zgłoszenie trafia do naszego małego licznika w Cloudflare w USA. Cloudflare widzi Twój adres IP i na jego podstawie określa kraj. Licznik przechowuje tylko sumy, nie adres ani zgłoszenie. [Polityka prywatności Cloudflare](https://www.cloudflare.com/privacypolicy/).

## Powiadomienia i pisownia

Powiadomienie pokazuje nadawcę, temat i początek wiadomości. Twój system może je wyświetlić na ekranie blokady. W ustawieniach powiadomień możesz to ograniczyć lub wyłączyć. Barre wycofuje powiadomienia, gdy zostaje zablokowany lub zamknięty.

Pisownia jest sprawdzana na Twoim komputerze: przez Windows, przez macOS albo, w systemie Linux, przez sam Barre. Słowo, które dodasz, trafia do słownika Twojego systemu, a w systemie Linux do pliku Barre. Ani słownik, ani plik nie są zaszyfrowane.

## Dzienniki i awarie

Barre zapisuje dziennik na Twoim komputerze. Nie ma w nim treści wiadomości, adresów ani haseł. Barre nie wysyła raportów o awariach.

## Ta witryna

Ta witryna nie używa plików cookie, nie liczy odwiedzających i nie pobiera niczego od innych firm. Czcionki i obrazy są jej częścią. Na stronie głównej mały skrypt odczytuje język Twojego urządzenia i otwiera odpowiednią stronę. Niczego nie zapisuje ani nie wysyła.

Witryna działa w GitHub Pages, usłudze firmy GitHub, Inc. w USA. GitHub zapisuje w dzienniku adres IP odwiedzających i przechowuje go ze względów bezpieczeństwa. Także pliki do pobrania pochodzą z GitHuba. My tych adresów IP nie widzimy. Więcej na ten temat zawiera [oświadczenie GitHuba o ochronie prywatności](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).

Jeśli piszesz do nas na GitHubie, na przykład w zgłoszeniu, jest to publiczne. Nie publikuj tam haseł ani prywatnych wiadomości.

## Usuwanie Twoich danych

Gdy usuniesz konto w Barre, jego poczta i dane logowania znikną z tego komputera. Gdy zresetujesz Barre, usunięte zostaną baza danych, wszystkie pliki, klucze i tokeny. W obu przypadkach Twoja poczta zostaje u dostawcy. Przy odinstalowywaniu w Windows pojawia się pytanie, czy usunąć także wiadomości.

Nie mamy żadnych danych o Tobie z aplikacji. Dlatego nie ma niczego, co moglibyśmy Ci wydać, poprawić lub usunąć. W sprawie danych, które ma Twój dostawca poczty, GitHub lub usługa AI, zwróć się bezpośrednio do nich.

## Odpowiedzialność

Barre to bezpłatne oprogramowanie o otwartym kodzie. Otrzymujesz je takim, jakie jest, bez jakiejkolwiek gwarancji, wyraźnej ani dorozumianej. Nikt nie obiecuje, że jest wolne od błędów lub bezpieczne, że zawsze działa ani że nadaje się do określonego celu. Żadna niezależna instytucja nie sprawdziła jego bezpieczeństwa. Nikomu nie przysługuje prawo do wsparcia, usuwania błędów, aktualizacji ani do tego, że Barre lub ta witryna będą nadal istnieć.

Korzystasz z Barre i z tej witryny wyłącznie na własne ryzyko. Tylko Ty odpowiadasz za kopie zapasowe swojej poczty, za bezpieczeństwo swojego komputera i haseł oraz za sprawdzenie, czy ważna wiadomość rzeczywiście została wysłana lub odebrana. Nie polegaj wyłącznie na Barre tam, gdzie błąd mógłby wyrządzić szkodę.

W zakresie dozwolonym przez prawo wyłączona jest wszelka odpowiedzialność operatora i wszystkich osób, które współtworzą Barre, niezależnie od podstawy prawnej. Dotyczy to w szczególności:

- utraconych, uszkodzonych, opóźnionych, błędnie wysłanych lub niewysłanych wiadomości oraz utraconych danych,
- przekroczonych terminów, utraconych korzyści, przestojów w pracy i innych szkód pośrednich,
- ataków, złośliwego oprogramowania, sfałszowanych wiadomości i dostępu innych osób,
- błędnych lub niepełnych odpowiedzi AI oraz błędów w poradnikach, tłumaczeniach i innych treściach,
- awarii, zmian, kosztów i zasad dostawców poczty, GitHuba, usług AI i innych podmiotów,
- obcych stron, do których prowadzą linki w Barre lub w tej witrynie albo z którymi się one łączą.

Pozostaje tylko odpowiedzialność, której zgodnie z prawem nie można wyłączyć, na przykład za winę umyślną, rażące niedbalstwo albo szkody na życiu, ciele lub zdrowiu. Jeśli część tego rozdziału jest nieważna, pozostałe części nadal obowiązują. Pełne warunki znajdują się w licencjach [MIT](https://github.com/leifiyoo/Barre/blob/main/LICENSE-MIT) i [Apache-2.0](https://github.com/leifiyoo/Barre/blob/main/LICENSE-APACHE).

## Kontakt

Z operatorem tej witryny można skontaktować się e-mailem, ale tylko w ważnych sprawach: prywatność, kwestie prawne i problemy z bezpieczeństwem. Na zapytania dotyczące prywatności odpowiadamy. Na wszystkie inne wiadomości nie odpowiadamy. Nie ma wsparcia przez e-mail, pomocy w konfiguracji ani w korzystaniu z Barre, ani odpowiedzi na reklamy, oferty czy życzenia.

Jeśli napiszesz, operator otrzyma Twój adres i Twoją wiadomość. Apple przesyła je i przechowuje, ponieważ adres jest w iCloud. Są używane tylko do załatwienia Twojej sprawy. Adres znajduje się na samym końcu tej strony.

## Zmiany i szczegóły techniczne

Gdy zmienia się Barre, zmienia się też ta strona. Wszystkie wcześniejsze wersje są publicznie dostępne na [GitHubie](https://github.com/leifiyoo/Barre/commits/main/docs/privacy.md). Każde połączenie, które nawiązuje Barre, i sposób jego ochrony opisuje po angielsku [security.md](https://github.com/leifiyoo/Barre/blob/main/docs/security.md). Kod źródłowy jest otwarty, każdy może to sprawdzić.
