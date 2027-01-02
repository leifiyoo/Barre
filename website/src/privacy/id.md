# Privasi

Barre adalah aplikasi email yang berjalan di komputer Anda. Barre tidak punya akun pengguna, email Anda tidak pernah lewat server kami, dan kami tidak menerima apa pun dari aplikasi ini kecuali Anda menyetujui statistik anonim. Halaman ini menjelaskan secara rinci apa yang dilakukan aplikasi dan situs web ini dengan data, siapa lagi yang terlibat, dan apa yang bisa Anda putuskan sendiri.

Terakhir diubah pada 1 Januari 2027.

## Email Anda

Barre terhubung langsung ke server penyedia email Anda. Barre menerima email melalui IMAP dan mengirimnya melalui SMTP. Koneksi ini selalu terenkripsi, dan Barre menolak server tanpa enkripsi. Tidak ada email yang pernah melewati server kami.

Barre menyimpan salinan di komputer Anda agar Anda bisa membaca dan mencari dengan cepat. Secara default, yang disimpan adalah email dari satu tahun terakhir. Anda bisa mengubah jangka waktu ini untuk setiap akun. Basis data dan lampiran terenkripsi. Siapa pun yang bisa memakai komputer Anda saat Anda sedang masuk juga bisa membuka Barre, kecuali Anda mengaktifkan kunci aplikasi dengan frasa sandi.

Penyedia Anda juga menyimpan email Anda. Untuk itu berlaku kebijakan privasi mereka sendiri. Apa yang Anda lakukan di Barre, misalnya mengarsipkan, menghapus, atau menandai sudah dibaca, juga terjadi di penyedia Anda.

## Lampiran, pencetakan, dan file yang disimpan

Barre menampilkan sendiri gambar, PDF, dan file teks, dalam proses terpisah tanpa akses jaringan. Jika Anda membuka lampiran di program lain, Barre menaruh salinan yang tidak terenkripsi di foldernya sendiri. Barre menghapus salinan ini saat dikunci, ditutup, atau dimulai ulang. File yang Anda simpan sendiri atau cetak sebagai PDF tidak terenkripsi dan tetap ada sampai Anda menghapusnya.

## Kata sandi dan proses masuk

Kata sandi berada di basis data terenkripsi di komputer Anda. Kuncinya berada di penyimpanan kata sandi sistem Anda: Manajer Kredensial di Windows, Rantai Kunci di macOS, dan GNOME Keyring atau KWallet di Linux. Barre hanya memberikan kata sandi kepada server email akun yang bersangkutan.

Jika Anda masuk dengan Google atau Microsoft, prosesnya berlangsung di browser Anda, di halaman mereka. Barre tidak pernah melihat kata sandi tersebut. Barre menerima apa yang disebut token dan hanya memakainya untuk membaca, mengirim, dan mengatur email Anda. Token jangka panjang berada di basis data terenkripsi. Jika Anda menghapus akun dari Barre, Barre menghapus token dan memberi tahu Google bahwa token itu tidak berlaku lagi. Dengan begitu, Barre di komputer Anda yang lain juga dikeluarkan dari akun. Microsoft tidak menyediakan cara untuk ini. Anda bisa menghapus Barre di pengaturan akun Microsoft Anda.

Untuk data dari API Google, Barre mematuhi [Google API Services User Data Policy](https://developers.google.com/terms/api-services-user-data-policy), termasuk ketentuan penggunaan terbatas (“Limited Use”).

## Menemukan server

Barre mengenal server banyak penyedia. Jika tidak mengenal domain alamat Anda, Barre bertanya ke domain itu dan ke daftar publik Mozilla di autoconfig.thunderbird.net. Keduanya mengetahui domain tersebut dan alamat IP Anda, tetapi tidak mengetahui alamat email maupun kata sandi Anda.

## Gambar dalam email

Saat Anda membuka email, tidak ada yang dimuat dari internet. Banyak email berisi gambar yang berada di server pengirim. Jika gambar itu dimuat, pengirim mengetahui alamat IP Anda dan bahwa Anda telah membuka emailnya. Pada buletin, pengirim juga mengetahui seberapa besar jendela Anda dan seberapa tajam layar Anda. Karena itu, Barre bertanya dulu. Anda bisa mengizinkan gambar untuk pengirim tertentu atau selalu. Saat memuatnya, Barre tidak mengirim cookie dan tidak mengungkapkan dari halaman mana Anda datang.

Tautan hanya terbuka di browser saat Anda mengeklik. Sebelumnya, Barre membuang parameter pelacakan yang sudah dikenal. Berhenti berlangganan buletin juga hanya terjadi saat Anda mengeklik. Pengirim kemudian mengetahui bahwa Anda berhenti berlangganan.

## Logo perusahaan

Barre hanya menampilkan logo untuk pengirim yang sudah diperiksa oleh penyedia Anda. Banyak logo sudah disertakan dalam Barre, dan untuk itu tidak ada pihak yang ditanya. Logo lainnya diambil Barre dari situs web perusahaan itu sendiri, sekitar sebulan sekali. Secara default, ini hanya mencakup perusahaan terkenal dan pengirim yang Anda percaya. Situs web itu melihat alamat IP Anda dan bahwa sebuah aplikasi email sedang bertanya. Situs itu tidak mengetahui email apa yang Anda miliki, dan juga tidak mengetahui alamat Anda.

Jika Anda memilih logo untuk semua perusahaan, Barre langsung bertanya ke hingga 200 perusahaan yang emailnya Anda miliki. Di “Privasi”, Anda juga bisa mematikan logo sepenuhnya.

## AI

AI mati sampai kamu sendiri menghubungkan sebuah layanan. Setelah itu pun Barre hanya mengirim sesuatu saat kamu mengeklik, atau untuk ringkasan yang kamu nyalakan sendiri:

- Saat meringkas, teks email, subjeknya, dan nama pengirim dikirim ke layanan. Pertanyaan tentang email itu mengirim hal yang sama sekali lagi, bersama pertanyaan Anda dan jawaban-jawaban sebelumnya.
- Saat menulis dengan AI, permintaan Anda, teks Anda, dan email yang Anda balas dikirim ke layanan.
- Ringkasan di daftar mati sampai kamu menyalakannya. Lalu Barre mengirim sendiri email baru yang belum dibaca di kotak masuk ke layanan dan tanpa buletin: teks, subjek, dan nama pengirim. Kamu yang memilih berapa sehari, atau tanpa batas. Jika kamu memilih “Semua”, Barre mengirim setiap email di kotak masuk, juga yang sudah dibaca, yang lama, dan buletin. Jika kamu menyalakan ringkasan untuk email yang dibuka, setiap email yang kamu buka akan dikirim.

Data dikirim langsung dari komputer Anda ke layanan yang Anda pilih: Anthropic, OpenAI, OpenRouter, atau Google. Yang berlaku adalah kebijakan privasi layanan itu dan pengaturan akun Anda di sana. Barre meminta OpenAI untuk tidak menyimpan jawabannya. Barre meminta OpenRouter untuk hanya memakai perusahaan yang tidak mengumpulkan apa yang mereka terima. Dengan Ollama, semuanya tetap di komputer Anda.

Untuk langganan Claude, Barre menjalankan Claude Code yang terpasang di komputer Anda. Claude Code hanya menerima teks dari Barre dan tidak boleh memakai alat apa pun. Dengan sendirinya, Claude Code memberi tahu Anthropic beberapa hal tentang komputer Anda, misalnya versi sistem dan nama folder tempatnya berjalan.

Kunci dan data masuk berada di basis data terenkripsi. Saat Anda memutuskan sambungan, Barre menghapusnya dan memberi tahu ChatGPT bahwa sesi masuk itu tidak berlaku lagi. ChatGPT mengenali Barre di komputer ini melalui nomor acak. Nomor itu tetap ada sampai Anda mengatur ulang Barre.

## Pembaruan

Barre mencari versi baru saat dimulai, saat Anda menutup atau membuka kembali jendelanya, saat ditutup, dan setiap empat jam. Untuk itu, Barre bertanya ke GitHub atau ke server pembaruan versi Anda. Di Windows, tugas yang dibuat oleh penginstal juga bisa melakukannya saat Barre ditutup. Anda bisa menghapus centangnya di penginstal. Server melihat alamat IP Anda dan bahwa Barre sedang bertanya. Barre tidak mengirim nomor versi, pengenal diri Anda, atau apa pun tentang email Anda.

## Statistik anonim

Beberapa versi Barre bertanya sekali apakah Anda mau ikut dihitung. Tidak ada yang dikirim tanpa persetujuan Anda, dan Anda bisa mematikannya di Privasi. Setelah itu Barre mengirim paling banyak sekali sehari versinya, sistem Anda, bahasanya, dan apakah ini laporan pertama Anda, pertama minggu ini, atau pertama bulan ini. Tidak ada pengenal, alamat, atau apa pun tentang email Anda yang dikirim.

Laporan masuk ke penghitung kecil kami di Cloudflare di AS. Cloudflare melihat alamat IP Anda dan menentukan negara darinya. Penghitung hanya menyimpan jumlah, bukan alamat maupun laporannya. [Kebijakan privasi Cloudflare](https://www.cloudflare.com/privacypolicy/).

## Notifikasi dan pemeriksaan ejaan

Notifikasi menampilkan pengirim, subjek, dan awal email. Sistem Anda bisa menampilkannya di layar kunci. Di pengaturan notifikasi, Anda bisa membatasi atau mematikannya. Barre menarik kembali notifikasi saat dikunci atau ditutup.

Ejaan diperiksa di komputer Anda: oleh Windows, oleh macOS, atau oleh Barre sendiri di Linux. Kata yang Anda tambahkan masuk ke kamus sistem Anda, atau ke file milik Barre di Linux. Keduanya tidak terenkripsi.

## Log dan kerusakan aplikasi

Barre menulis log di komputer Anda. Log itu tidak berisi isi email, alamat, maupun kata sandi. Barre tidak mengirim laporan kerusakan.

## Situs web ini

Situs web ini tidak memasang cookie, tidak menghitung pengunjung, dan tidak memuat apa pun dari perusahaan lain. Font dan gambar disediakan oleh situs ini sendiri. Di halaman depan, sebuah skrip kecil membaca bahasa perangkat Anda dan membuka halaman yang sesuai. Skrip itu tidak menyimpan dan tidak mengirim apa pun.

Situs web ini berada di GitHub Pages, layanan dari GitHub, Inc. di Amerika Serikat. GitHub mencatat alamat IP pengunjung dan menyimpannya demi alasan keamanan. Unduhan juga berasal dari GitHub. Kami tidak bisa melihat alamat IP ini. Informasi lebih lanjut ada di [pernyataan privasi GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).

Jika Anda menulis kepada kami di GitHub, misalnya di sebuah issue, tulisan itu bersifat publik. Mohon jangan memublikasikan kata sandi atau email pribadi di sana.

## Menghapus data Anda

Jika Anda menghapus akun dari Barre, email dan data masuknya hilang dari komputer ini. Jika Anda mengatur ulang Barre, basis data, semua file, kunci, dan token akan dihapus. Dalam kedua kasus, email Anda tetap ada di penyedia. Saat mencopot pemasangan di Windows, Anda akan ditanya apakah email juga harus dihapus.

Kami tidak memiliki data tentang Anda dari aplikasi ini. Karena itu, tidak ada yang bisa kami serahkan, perbaiki, atau hapus untuk Anda. Untuk data yang dimiliki penyedia email Anda, GitHub, atau layanan AI, silakan hubungi mereka.

## Tanggung jawab

Barre adalah perangkat lunak gratis dan sumber terbuka. Anda menerimanya sebagaimana adanya, tanpa jaminan apa pun, baik tersurat maupun tersirat. Tidak ada yang menjanjikan bahwa Barre bebas dari kesalahan, aman, selalu berfungsi, atau cocok untuk tujuan tertentu. Tidak ada lembaga independen yang telah memeriksa keamanannya. Tidak ada hak untuk menuntut dukungan, perbaikan kesalahan, pembaruan, atau keberlanjutan Barre maupun situs web ini.

Anda menggunakan Barre dan situs web ini sepenuhnya atas risiko sendiri. Anda sendirilah yang bertanggung jawab atas cadangan email Anda, atas keamanan komputer dan kata sandi Anda, dan untuk memeriksa apakah email penting benar-benar terkirim atau diterima. Jangan hanya mengandalkan Barre jika suatu kesalahan bisa menimbulkan kerugian.

Sejauh diizinkan hukum, segala tanggung jawab pengelola dan semua orang yang ikut mengerjakan Barre dikecualikan, apa pun dasar hukumnya. Ini berlaku khususnya untuk:

- email yang hilang, rusak, terlambat, salah kirim, atau tidak terkirim, serta data yang hilang,
- tenggat yang terlewat, kehilangan keuntungan, terhentinya pekerjaan, dan kerugian tidak langsung lainnya,
- serangan, perangkat lunak berbahaya, email palsu, dan akses oleh orang lain,
- jawaban AI yang salah atau tidak lengkap, serta kesalahan dalam panduan, terjemahan, dan konten lainnya,
- gangguan, perubahan, biaya, dan aturan dari penyedia email, GitHub, layanan AI, dan pihak lain,
- situs web pihak lain yang ditautkan atau dihubungi oleh Barre atau situs web ini.

Yang tetap berlaku hanyalah tanggung jawab yang menurut hukum tidak dapat dikecualikan, misalnya dalam hal kesengajaan, kelalaian berat, atau kerugian terhadap nyawa, tubuh, atau kesehatan. Jika salah satu bagian dari ketentuan ini tidak sah, bagian lainnya tetap berlaku. Ketentuan lengkapnya ada dalam lisensi [MIT](https://github.com/leifiyoo/Barre/blob/main/LICENSE-MIT) dan [Apache-2.0](https://github.com/leifiyoo/Barre/blob/main/LICENSE-APACHE).

## Kontak

Pengelola situs web ini bisa dihubungi melalui email, tetapi hanya untuk hal penting: privasi, masalah hukum, dan masalah keamanan. Permintaan tentang privasi akan dijawab. Semua pesan lain tidak akan dijawab. Tidak ada dukungan melalui email, tidak ada bantuan untuk menyiapkan atau memakai Barre, dan tidak ada jawaban untuk iklan, penawaran, atau usulan.

Jika Anda menulis, pengelola menerima alamat dan pesan Anda. Apple meneruskan dan menyimpannya, karena alamat kontak itu berada di iCloud. Data itu hanya dipakai untuk menangani keperluan Anda. Alamat kontak ada di bagian paling akhir halaman ini.

## Perubahan dan detail teknis

Jika Barre berubah, halaman ini juga berubah. Semua versi sebelumnya tersedia untuk umum di [GitHub](https://github.com/leifiyoo/Barre/commits/main/docs/privacy.md). Setiap koneksi yang dibuat Barre dan cara melindunginya tercantum dalam bahasa Inggris di [security.md](https://github.com/leifiyoo/Barre/blob/main/docs/security.md). Kode sumbernya terbuka, sehingga siapa pun bisa memeriksanya.
