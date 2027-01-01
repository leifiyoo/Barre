# Gizlilik

Barre, bilgisayarında çalışan bir e-posta programıdır. Kullanıcı hesabı yoktur, e-postaların hiçbir zaman bizim bir sunucumuzdan geçmez ve anonim istatistikleri kabul etmediğin sürece uygulamadan bize hiçbir şey gelmez. Bu sayfa, uygulamanın ve bu web sitesinin verilerle ne yaptığını, başka kimlerin işin içinde olduğunu ve senin neye karar verebileceğini ayrıntılı olarak anlatır.

Son değişiklik: 1 Ocak 2027.

## E-postaların

Barre doğrudan e-posta sağlayıcının sunucularına bağlanır. E-postaları IMAP ile alır, SMTP ile gönderir. Bu bağlantılar her zaman şifrelidir, Barre şifreleme sunmayan sunucuları reddeder. Hiçbir e-posta hiçbir zaman bizim bir sunucumuzdan geçmez.

Hızlı okuyup arayabilmen için Barre bilgisayarında bir kopya saklar. Varsayılan olarak son bir yılın e-postaları saklanır. Bu süreyi her hesap için değiştirebilirsin. Veritabanı ve ekler şifrelidir. Oturumun açıkken bilgisayarını kullanabilen biri Barre’ı da açabilir. Bunu önlemek için parola ile çalışan uygulama kilidini etkinleştirebilirsin.

Sağlayıcın da e-postalarını saklar. Bunun için onun kendi gizlilik politikası geçerlidir. Barre’da yaptığın şeyler, örneğin arşivlemek, silmek veya okundu olarak işaretlemek, sağlayıcında da gerçekleşir.

## Ekler, yazdırma ve kaydedilen dosyalar

Barre resimleri, PDF’leri ve metin dosyalarını kendisi gösterir. Bunu ağa erişimi olmayan ayrı bir işlemde yapar. Bir eki başka bir programda açarsan Barre kendi klasörüne şifrelenmemiş bir kopya koyar. Barre kilitlendiğinde, kapandığında veya yeniden başladığında bu kopyayı siler. Kendin kaydettiğin veya PDF olarak yazdırdığın dosyalar şifreli değildir ve sen silene kadar kalır.

## Parolalar ve giriş

Parolalar bilgisayarındaki şifreli veritabanında durur. Bu veritabanının anahtarı sisteminin parola deposundadır: Windows’ta Kimlik Bilgileri Yöneticisi’nde, macOS’te Anahtar Zinciri’nde, Linux’ta GNOME Keyring’de veya KWallet’ta. Barre bir parolayı yalnızca o hesabın e-posta sunucularına gösterir.

Google veya Microsoft ile giriş yaparsan bu, tarayıcında, onların sayfasında olur. Barre bu parolayı hiçbir zaman görmez. Belirteç (token) denen anahtarlar alır ve bunları yalnızca e-postalarını okumak, göndermek ve düzenlemek için kullanır. Kalıcı belirteç şifreli veritabanında durur. Hesabı kaldırırsan Barre belirteçleri siler ve Google’a artık geçerli olmadıklarını bildirir. Böylece Barre’ın diğer bilgisayarlarındaki oturumu da kapanır. Microsoft bunun için bir yol sunmuyor. Barre’ı Microsoft hesabının ayarlarından kaldırabilirsin.

Barre, Google arayüzlerinden gelen verilerde, sınırlı kullanım kuralları (“Limited Use”) dahil olmak üzere [Google API Hizmetleri Kullanıcı Verileri Politikası](https://developers.google.com/terms/api-services-user-data-policy)’na uyar.

## Sunucuları bulma

Barre birçok sağlayıcının sunucularını bilir. Adresinin alan adını tanımıyorsa bu alan adına ve Mozilla’nın autoconfig.thunderbird.net adresindeki herkese açık listesine sorar. İkisi de alan adını ve IP adresini öğrenir, ama e-posta adresini ve parolanı öğrenmez.

## E-postalardaki görseller

Bir e-postayı açtığında internetten hiçbir şey yüklenmez. Birçok e-postada, gönderenin sunucusunda duran görseller vardır. Bunlar yüklenirse gönderen IP adresini ve e-postayı açtığını öğrenir. Bültenlerde ayrıca pencerenin ne kadar büyük, ekranının ne kadar keskin olduğunu da öğrenir. Bu yüzden Barre önce sorar. Görsellere tek tek gönderenler için veya her zaman izin verebilirsin. Barre bunu yaparken çerez göndermez ve hangi sayfadan geldiğini söylemez.

Bağlantılar yalnızca tıkladığında tarayıcında açılır. Barre önce seni takip etmeye yarayan bilinen ekleri bağlantıdan çıkarır. Bülten aboneliğinden çıkma da yalnızca tıkladığında gerçekleşir. O zaman gönderen, abonelikten çıktığını öğrenir.

## Şirket logoları

Barre logoları yalnızca sağlayıcının doğruladığı gönderenlerde gösterir. Birçok logo Barre ile birlikte gelir, bunlar için kimseye sorulmaz. Diğerlerini Barre, yaklaşık ayda bir, şirketlerin kendi web sitelerinden alır. Varsayılan olarak bunlar yalnızca tanınmış şirketler ve güvendiğin gönderenlerdir. Web sitesi IP adresini ve bir e-posta programının sorduğunu görür. Hangi e-postaların olduğunu ve adresini öğrenmez.

Bütün şirketler için logo seçersen Barre, sana e-posta göndermiş en fazla 200 şirkete hemen sorar. Logoları “Gizlilik” altında tamamen de kapatabilirsin.

## Yapay zekâ

Yapay zekâ, sen kendin bir hizmet bağlayana kadar kapalıdır. Bundan sonra da Barre yalnızca sen tıkladığında ya da kendin açtığın özetler için bir şey gönderir:

- Özetlerken e-postanın metni, konusu ve gönderenin adı hizmete gider. Bununla ilgili bir soru, aynı şeyleri sorunla ve o ana kadarki yanıtlarla birlikte bir kez daha gönderir.
- Yapay zekâ ile yazarken isteğin, metnin ve yanıtladığın e-posta hizmete gider.
- Listedeki özetler sen açana kadar kapalıdır. Açınca Barre, gelen kutusundaki yeni okunmamış e-postaları hizmete kendiliğinden gönderir; bültenler hariç: metni, konuyu ve gönderenin adını. Günde kaç tane olacağını ya da sınırsız olmasını sen seçersin. “Tümü”nü seçerseniz, okunmuş, eski ve bülten e-postaları dahil gelen kutusundaki her e-posta gönderilir. Açılan e-postaların özetlerini açarsanız, açtığınız her e-posta gönderilir.

Veriler bilgisayarından doğrudan seçtiğin hizmete gider: Anthropic, OpenAI, OpenRouter veya Google. O hizmetin gizlilik politikası ve oradaki hesabının ayarları geçerlidir. Barre, OpenAI’dan yanıtı saklamamasını ister. OpenRouter’dan da yalnızca aldıklarını toplamayan şirketleri kullanmasını ister. Ollama ile her şey bilgisayarında kalır.

Claude aboneliği için Barre, bilgisayarında kurulu olan Claude Code’u başlatır. Claude Code, Barre’dan yalnızca metni alır ve hiçbir araç kullanamaz. Kendiliğinden Anthropic’e bilgisayarın hakkında bazı şeyler bildirir, örneğin sistemin sürümünü ve çalıştığı klasörün adını.

Anahtarlar ve oturum bilgileri şifreli veritabanında durur. Bağlantıyı kestiğinde Barre bunları siler ve ChatGPT’ye oturumun artık geçerli olmadığını bildirir. ChatGPT, bu bilgisayardaki Barre’ı rastgele bir numaradan tanır. Bu numara, Barre’ı sıfırlayana kadar kalır.

## Güncellemeler

Barre başladığında, pencereyi kapattığında veya yeniden açtığında, kapanırken ve dört saatte bir yeni sürüm arar. Bunun için GitHub’a veya sürümünün güncelleme sunucusuna sorar. Windows’ta bunu, Barre kapalıyken kurulum programının bir görevi de yapabilir. Kurulum programında bunun işaretini kaldırabilirsin. Sunucu IP adresini ve Barre’ın sorduğunu görür. Barre sürüm numarası, seni tanıtan bir kimlik veya e-postaların hakkında bir şey göndermez.

## Anonim istatistikler

Barre’nin bazı sürümleri, sayılmak isteyip istemediğini bir kez sorar. Sen evet demeden hiçbir şey gönderilmez ve bunu Gizlilik bölümünden kapatabilirsin. Barre o zaman günde en fazla bir kez sürümünü, sistemini, dilini ve bunun ilk bildirimin mi, bu haftanın ya da bu ayın ilk bildirimi mi olduğunu gönderir. Kimlik, adres veya e-postalarınla ilgili hiçbir şey göndermez.

Bildirim, ABD’de Cloudflare’deki küçük sayacımıza gider. Cloudflare IP adresini görür ve ülkeyi ondan çıkarır. Sayaç yalnızca toplamları saklar; adresi de bildirimi de saklamaz. [Cloudflare gizlilik politikası](https://www.cloudflare.com/privacypolicy/).

## Bildirimler ve yazım denetimi

Bir bildirim göndereni, konuyu ve e-postanın başını gösterir. Sistemin bunu kilit ekranında gösterebilir. Bunu bildirim ayarlarında sınırlayabilir veya kapatabilirsin. Barre kilitlendiğinde veya kapandığında bildirimlerini geri çeker.

Yazım, bilgisayarında denetlenir: Windows’ta Windows, macOS’te macOS, Linux’ta ise Barre’ın kendisi tarafından. Eklediğin bir sözcük sisteminin sözlüğüne, Linux’ta Barre’ın bir dosyasına yazılır. İkisi de şifreli değildir.

## Günlük kayıtları ve çökmeler

Barre bilgisayarında bir günlük dosyası tutar. Bu dosyada e-posta içeriği, adres veya parola bulunmaz. Barre çökme raporu göndermez.

## Bu web sitesi

Bu web sitesi çerez kullanmaz, ziyaretçi saymaz ve başka şirketlerden hiçbir şey yüklemez. Yazı tipleri ve görseller sitenin kendisinden gelir. Ana sayfada küçük bir betik cihazının dilini okur ve uygun sayfayı açar. Hiçbir şey saklamaz ve göndermez.

Web sitesi, ABD’deki GitHub, Inc. şirketinin bir hizmeti olan GitHub Pages’te barınır. GitHub ziyaretçilerin IP adresini kaydeder ve güvenlik nedeniyle saklar. İndirmeler de GitHub’dan gelir. Biz bu IP adreslerini görmeyiz. Bununla ilgili daha fazla bilgi [GitHub’ın gizlilik bildiriminde](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) yer alır.

Bize GitHub’da yazarsan, örneğin bir Issue’da, yazdığın herkese açıktır. Lütfen orada parola veya özel e-posta yayımlama.

## Verilerini silme

Barre’da bir hesabı kaldırırsan o hesabın e-postaları ve oturum bilgileri bu bilgisayardan silinir. Barre’ı sıfırlarsan veritabanı, bütün dosyalar, anahtarlar ve belirteçler kaldırılır. İki durumda da e-postaların sağlayıcında kalır. Windows’ta Barre’ı kaldırırken e-postaların da silinip silinmeyeceği sorulur.

Uygulamadan sana ait hiçbir veri elimize geçmez. Bu yüzden sana verebileceğimiz, düzeltebileceğimiz veya silebileceğimiz bir şey yoktur. E-posta sağlayıcındaki, GitHub’daki veya bir yapay zekâ hizmetindeki veriler için lütfen onlara başvur.

## Sorumluluk

Barre ücretsiz, açık kaynaklı bir yazılımdır. Onu olduğu gibi, açık veya zımni hiçbir garanti olmadan alırsın. Kimse hatasız veya güvenli olduğuna, her zaman çalışacağına veya belirli bir amaca uygun olduğuna söz vermez. Güvenliğini bağımsız bir kurum denetlememiştir. Destek, hata düzeltme, güncelleme veya Barre’ın ya da bu web sitesinin var olmaya devam etmesi konusunda bir hak doğmaz.

Barre’ı ve bu web sitesini kullanmanın riski tamamen sana aittir. E-postalarının yedeklerinden, bilgisayarının ve parolalarının güvenliğinden ve önemli bir e-postanın gerçekten gönderilip gönderilmediğini veya alınıp alınmadığını kontrol etmekten yalnızca sen sorumlusun. Bir hata zarara yol açabilecekse yalnızca Barre’a güvenme.

Yasaların izin verdiği ölçüde, işletmecinin ve Barre üzerinde çalışan herkesin her türlü sorumluluğu, hukuki sebebi ne olursa olsun, hariç tutulmuştur. Bu özellikle şunlar için geçerlidir:

- kaybolan, bozulan, geciken, yanlış gönderilen veya gönderilmeyen e-postalar ve kaybolan veriler,
- kaçırılan süreler, kâr kaybı, iş kesintisi ve diğer dolaylı zararlar,
- saldırılar, kötü amaçlı yazılımlar, sahte e-postalar ve başkalarının erişimi,
- bir yapay zekânın yanlış veya eksik yanıtları ile rehberlerdeki, çevirilerdeki ve diğer içeriklerdeki hatalar,
- e-posta sağlayıcılarının, GitHub’ın, yapay zekâ hizmetlerinin ve başkalarının kesintileri, değişiklikleri, ücretleri ve kuralları,
- Barre’ın veya bu web sitesinin bağlantı verdiği ya da bağlandığı, başkalarına ait web siteleri.

Yalnızca yasa gereği hariç tutulamayan sorumluluk devam eder, örneğin kasıt, ağır ihmal veya yaşama, bedene ya da sağlığa gelen zararlarda. Bu bölümün bir kısmı geçersizse diğer kısımları yine de geçerlidir. Koşulların tamamı [MIT](https://github.com/leifiyoo/Barre/blob/main/LICENSE-MIT) ve [Apache-2.0](https://github.com/leifiyoo/Barre/blob/main/LICENSE-APACHE) lisanslarında yer alır.

## İletişim

Bu web sitesinin işletmecisine e-posta ile ulaşılabilir, ama yalnızca önemli konular için: gizlilik, hukuki sorular ve güvenlik sorunları. Gizlilikle ilgili başvurular yanıtlanır. Diğer bütün mesajlar yanıtsız kalır. E-posta ile destek, Barre’ın kurulumu veya kullanımı için yardım ve reklam, teklif veya isteklere yanıt verilmez.

Yazarsan işletmeci adresini ve mesajını alır. Adres iCloud’da olduğu için bunları Apple iletir ve saklar. Yalnızca başvurunla ilgilenmek için kullanılırlar. Adres bu sayfanın en sonundadır.

## Değişiklikler ve teknik ayrıntılar

Barre değişirse bu sayfa da değişir. Önceki bütün sürümler [GitHub](https://github.com/leifiyoo/Barre/commits/main/docs/privacy.md)’da herkese açıktır. Barre’ın kurduğu her bağlantı ve bunun nasıl korunduğu, İngilizce olarak [security.md](https://github.com/leifiyoo/Barre/blob/main/docs/security.md) dosyasında yazılıdır. Kaynak kodu açıktır, herkes bunu kontrol edebilir.
