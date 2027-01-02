# Privasi

Barre ialah aplikasi e-mel yang berjalan pada komputer anda. Barre tidak mempunyai akaun pengguna, e-mel anda tidak pernah melalui pelayan kami, dan kami tidak menerima apa-apa daripada aplikasi ini melainkan anda bersetuju dengan statistik tanpa nama. Halaman ini menerangkan dengan terperinci apa yang dilakukan oleh aplikasi dan laman web ini dengan data, siapa lagi yang terlibat dan apa yang boleh anda putuskan sendiri.

Kali terakhir diubah pada 1 Januari 2027.

## E-mel anda

Barre bersambung terus ke pelayan penyedia e-mel anda. Barre menerima e-mel melalui IMAP dan menghantarnya melalui SMTP. Sambungan ini sentiasa disulitkan, dan Barre menolak pelayan tanpa penyulitan. Tiada e-mel yang pernah melalui pelayan kami.

Barre menyimpan satu salinan pada komputer anda supaya anda boleh membaca dan mencari dengan cepat. Secara lalai, yang disimpan ialah e-mel bagi setahun yang lalu. Anda boleh mengubah tempoh ini untuk setiap akaun. Pangkalan data dan lampiran disulitkan. Sesiapa yang boleh menggunakan komputer anda semasa anda log masuk juga boleh membuka Barre, kecuali anda menghidupkan kunci aplikasi dengan frasa laluan.

Penyedia anda juga menyimpan e-mel anda. Untuk itu, dasar privasi mereka sendiri terpakai. Apa yang anda lakukan dalam Barre, misalnya mengarkibkan, memadam atau menandakan sebagai sudah dibaca, turut berlaku di pihak penyedia.

## Lampiran, cetakan dan fail yang disimpan

Barre memaparkan sendiri gambar, PDF dan fail teks, dalam proses berasingan tanpa akses rangkaian. Jika anda membuka lampiran dalam program lain, Barre meletakkan salinan yang tidak disulitkan dalam foldernya sendiri. Barre memadam salinan ini apabila ia dikunci, ditutup atau dimulakan semula. Fail yang anda simpan sendiri atau cetak sebagai PDF tidak disulitkan dan kekal sehingga anda memadamnya.

## Kata laluan dan log masuk

Kata laluan berada dalam pangkalan data yang disulitkan pada komputer anda. Kuncinya berada dalam storan kata laluan sistem anda: Pengurus Kelayakan pada Windows, Rantai Kunci pada macOS, dan GNOME Keyring atau KWallet pada Linux. Barre hanya memberikan kata laluan kepada pelayan e-mel akaun yang berkenaan.

Jika anda log masuk dengan Google atau Microsoft, prosesnya berlaku dalam pelayar anda, di halaman mereka. Barre tidak pernah melihat kata laluan itu. Barre menerima apa yang dipanggil token dan hanya menggunakannya untuk membaca, menghantar dan menyusun e-mel anda. Token jangka panjang berada dalam pangkalan data yang disulitkan. Jika anda mengalih keluar akaun itu, Barre memadam token dan memberitahu Google bahawa token itu tidak lagi sah. Dengan itu, Barre pada komputer anda yang lain juga dilog keluar. Microsoft tidak menyediakan cara untuk ini. Anda boleh mengalih keluar Barre dalam tetapan akaun Microsoft anda.

Bagi data daripada API Google, Barre mematuhi [Google API Services User Data Policy](https://developers.google.com/terms/api-services-user-data-policy), termasuk peraturan penggunaan terhad (“Limited Use”).

## Mencari pelayan

Barre mengenali pelayan banyak penyedia. Jika tidak mengenali domain alamat anda, Barre bertanya kepada domain itu dan senarai awam Mozilla di autoconfig.thunderbird.net. Kedua-duanya mengetahui domain itu dan alamat IP anda, tetapi tidak mengetahui alamat e-mel atau kata laluan anda.

## Imej dalam e-mel

Apabila anda membuka e-mel, tiada apa-apa dimuatkan dari internet. Banyak e-mel mengandungi imej yang terletak pada pelayan pengirim. Jika imej itu dimuatkan, pengirim mengetahui alamat IP anda dan bahawa anda telah membuka e-mel itu. Bagi surat berita, pengirim juga mengetahui sebesar mana tetingkap anda dan setajam mana skrin anda. Oleh itu, Barre bertanya dahulu. Anda boleh membenarkan imej untuk pengirim tertentu atau sentiasa. Semasa memuatkannya, Barre tidak menghantar kuki dan tidak mendedahkan dari halaman mana anda datang.

Pautan hanya dibuka dalam pelayar apabila anda klik. Sebelum itu, Barre membuang parameter penjejakan yang diketahui. Berhenti melanggan surat berita juga hanya berlaku apabila anda klik. Pengirim kemudian mengetahui bahawa anda telah berhenti melanggan.

## Logo syarikat

Barre hanya memaparkan logo bagi pengirim yang telah disemak oleh penyedia anda. Banyak logo sudah disertakan dalam Barre, dan untuk memaparkannya tiada sesiapa yang ditanya. Logo yang lain diambil oleh Barre dari laman web syarikat itu sendiri, kira-kira sebulan sekali. Secara lalai, ini hanya melibatkan syarikat terkenal dan pengirim yang anda percayai. Laman web itu melihat alamat IP anda dan bahawa sebuah aplikasi e-mel sedang bertanya. Laman itu tidak mengetahui e-mel yang anda miliki, dan juga tidak mengetahui alamat anda.

Jika anda memilih logo untuk semua syarikat, Barre terus bertanya kepada sehingga 200 syarikat yang e-melnya ada pada anda. Di bawah “Privacy”, anda juga boleh mematikan logo sepenuhnya.

## AI

AI dimatikan sehingga anda sendiri menyambungkan perkhidmatan. Selepas itu pun Barre hanya menghantar sesuatu apabila anda mengklik, atau untuk ringkasan yang anda hidupkan sendiri:

- Semasa meringkaskan, teks e-mel, subjeknya dan nama pengirim dihantar kepada perkhidmatan itu. Soalan tentang e-mel itu menghantar perkara yang sama sekali lagi, bersama soalan anda dan jawapan yang terdahulu.
- Semasa menulis dengan AI, permintaan anda, teks anda dan e-mel yang anda balas dihantar kepada perkhidmatan itu.
- Ringkasan dalam senarai dimatikan sehingga anda menghidupkannya. Kemudian Barre menghantar sendiri e-mel baharu yang belum dibaca dalam peti masuk kepada perkhidmatan dan tanpa surat berita: teks, subjek dan nama penghantar. Anda memilih berapa banyak sehari, atau tanpa had. Jika anda memilih “Semua”, Barre menghantar setiap mel dalam peti masuk, termasuk yang sudah dibaca, yang lama dan surat berita. Jika anda menghidupkan ringkasan untuk mel yang dibuka, setiap mel yang anda buka dihantar.

Data dihantar terus dari komputer anda kepada perkhidmatan yang anda pilih: Anthropic, OpenAI, OpenRouter atau Google. Dasar privasi perkhidmatan itu dan tetapan akaun anda di sana terpakai. Barre mengarahkan OpenAI supaya tidak menyimpan jawapan. Barre mengarahkan OpenRouter supaya hanya menggunakan syarikat yang tidak mengumpul apa yang diterima. Dengan Ollama, semuanya kekal pada komputer anda.

Untuk langganan Claude, Barre memulakan Claude Code yang dipasang pada komputer anda. Claude Code hanya menerima teks daripada Barre dan tidak dibenarkan menggunakan sebarang alat. Dengan sendirinya, Claude Code memberitahu Anthropic beberapa perkara tentang komputer anda, misalnya versi sistem dan nama folder tempat ia berjalan.

Kunci dan maklumat log masuk berada dalam pangkalan data yang disulitkan. Apabila anda memutuskan sambungan, Barre memadamnya dan memberitahu ChatGPT bahawa log masuk itu tidak lagi sah. ChatGPT mengenali Barre pada komputer ini melalui nombor rawak. Nombor itu kekal sehingga anda menetapkan semula Barre.

## Kemas kini

Barre mencari versi baharu apabila dimulakan, apabila anda menutup atau membuka semula tetingkapnya, apabila ditutup dan setiap empat jam. Untuk itu, Barre bertanya kepada GitHub atau pelayan kemas kini bagi versi anda. Pada Windows, tugas yang dibuat oleh pemasang juga boleh melakukannya semasa Barre ditutup. Anda boleh membuang tanda pilihannya dalam pemasang. Pelayan melihat alamat IP anda dan bahawa Barre sedang bertanya. Barre tidak menghantar nombor versi, pengecam diri anda atau apa-apa tentang e-mel anda.

## Statistik tanpa nama

Sesetengah versi Barre bertanya sekali sama ada anda mahu dikira. Tiada apa yang dihantar tanpa persetujuan anda, dan anda boleh mematikannya di bawah Privasi. Kemudian Barre menghantar paling banyak sekali sehari versinya, sistem anda, bahasanya dan sama ada ini laporan pertama anda, pertama minggu ini atau pertama bulan ini. Ia tidak menghantar pengecam, alamat atau apa-apa tentang e-mel anda.

Laporan itu pergi ke pembilang kecil kami di Cloudflare di Amerika Syarikat. Cloudflare melihat alamat IP anda dan menentukan negara daripadanya. Pembilang hanya menyimpan jumlah, bukan alamat atau laporan. [Dasar privasi Cloudflare](https://www.cloudflare.com/privacypolicy/).

## Pemberitahuan dan semakan ejaan

Pemberitahuan memaparkan pengirim, subjek dan permulaan e-mel. Sistem anda boleh memaparkannya pada skrin kunci. Dalam tetapan pemberitahuan, anda boleh mengehadkan atau mematikannya. Barre menarik balik pemberitahuan apabila ia dikunci atau ditutup.

Ejaan disemak pada komputer anda: oleh Windows, oleh macOS, atau oleh Barre sendiri pada Linux. Perkataan yang anda tambah masuk ke dalam kamus sistem anda, atau ke dalam fail Barre pada Linux. Kedua-duanya tidak disulitkan.

## Log dan ranap

Barre menulis log pada komputer anda. Log itu tidak mengandungi isi e-mel, alamat atau kata laluan. Barre tidak menghantar laporan ranap.

## Laman web ini

Laman web ini tidak menetapkan kuki, tidak mengira pelawat dan tidak memuatkan apa-apa daripada syarikat lain. Fon dan imej disediakan oleh laman ini sendiri. Di halaman utama, sebuah skrip kecil membaca bahasa peranti anda dan membuka halaman yang sesuai. Skrip itu tidak menyimpan dan tidak menghantar apa-apa.

Laman web ini berada di GitHub Pages, perkhidmatan GitHub, Inc. di Amerika Syarikat. GitHub merekodkan alamat IP pelawat dan menyimpannya atas sebab keselamatan. Muat turun juga datang dari GitHub. Kami tidak dapat melihat alamat IP ini. Maklumat lanjut ada dalam [penyata privasi GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).

Jika anda menulis kepada kami di GitHub, misalnya dalam sebuah issue, tulisan itu terbuka kepada umum. Sila jangan siarkan kata laluan atau e-mel peribadi di sana.

## Memadam data anda

Jika anda mengalih keluar akaun daripada Barre, e-mel dan maklumat log masuknya hilang dari komputer ini. Jika anda menetapkan semula Barre, pangkalan data, semua fail, kunci dan token akan dibuang. Dalam kedua-dua keadaan, e-mel anda kekal pada penyedia. Semasa menyahpasang pada Windows, anda akan ditanya sama ada e-mel juga perlu dipadam.

Kami tidak mempunyai data tentang anda daripada aplikasi ini. Oleh itu, tiada apa-apa yang boleh kami serahkan, betulkan atau padam untuk anda. Bagi data yang ada pada penyedia e-mel anda, GitHub atau perkhidmatan AI, sila hubungi mereka.

## Liabiliti

Barre ialah perisian percuma dan sumber terbuka. Anda menerimanya seadanya, tanpa sebarang waranti, sama ada nyata atau tersirat. Tiada sesiapa menjanjikan bahawa Barre bebas daripada ralat, selamat, sentiasa berfungsi atau sesuai untuk tujuan tertentu. Tiada badan bebas yang telah memeriksa keselamatannya. Tiada hak untuk menuntut sokongan, pembaikan ralat, kemas kini atau kewujudan berterusan Barre mahupun laman web ini.

Anda menggunakan Barre dan laman web ini atas risiko anda sendiri sepenuhnya. Anda seorang yang bertanggungjawab terhadap sandaran e-mel anda, keselamatan komputer dan kata laluan anda, serta untuk memeriksa sama ada e-mel penting benar-benar telah dihantar atau diterima. Jangan bergantung pada Barre sahaja jika sesuatu ralat boleh menyebabkan kerugian.

Setakat yang dibenarkan undang-undang, semua liabiliti pengendali dan semua orang yang mengusahakan Barre dikecualikan, tanpa mengira asas undang-undangnya. Ini terpakai khususnya bagi:

- e-mel yang hilang, rosak, lewat, tersalah hantar atau tidak dihantar, serta data yang hilang,
- tarikh akhir yang terlepas, kehilangan keuntungan, gangguan kerja dan kerugian tidak langsung yang lain,
- serangan, perisian hasad, e-mel palsu dan akses oleh orang lain,
- jawapan AI yang salah atau tidak lengkap, serta ralat dalam panduan, terjemahan dan kandungan lain,
- gangguan, perubahan, kos dan peraturan penyedia e-mel, GitHub, perkhidmatan AI dan pihak lain,
- laman web pihak lain yang dipautkan atau disambungkan oleh Barre atau laman web ini.

Yang kekal hanyalah liabiliti yang tidak boleh dikecualikan di sisi undang-undang, misalnya bagi perbuatan sengaja, kecuaian melampau atau kemudaratan kepada nyawa, tubuh badan atau kesihatan. Jika sebahagian daripada bahagian ini tidak sah, bahagian yang lain tetap terpakai. Terma penuh terdapat dalam lesen [MIT](https://github.com/leifiyoo/Barre/blob/main/LICENSE-MIT) dan [Apache-2.0](https://github.com/leifiyoo/Barre/blob/main/LICENSE-APACHE).

## Hubungi

Pengendali laman web ini boleh dihubungi melalui e-mel, tetapi hanya untuk perkara penting: privasi, hal undang-undang dan masalah keselamatan. Permintaan tentang privasi akan dijawab. Semua mesej lain tidak akan dijawab. Tiada sokongan melalui e-mel, tiada bantuan untuk menyediakan atau menggunakan Barre, dan tiada jawapan kepada iklan, tawaran atau cadangan.

Jika anda menulis, pengendali menerima alamat dan mesej anda. Apple menghantar dan menyimpannya, kerana alamat untuk dihubungi itu berada di iCloud. Maklumat itu hanya digunakan untuk mengendalikan urusan anda. Alamat itu terdapat di bahagian paling akhir halaman ini.

## Perubahan dan butiran teknikal

Jika Barre berubah, halaman ini juga berubah. Semua versi terdahulu terbuka kepada umum di [GitHub](https://github.com/leifiyoo/Barre/commits/main/docs/privacy.md). Setiap sambungan yang dibuat oleh Barre dan cara ia dilindungi disenaraikan dalam bahasa Inggeris di [security.md](https://github.com/leifiyoo/Barre/blob/main/docs/security.md). Kod sumbernya terbuka, jadi sesiapa sahaja boleh menyemaknya.
