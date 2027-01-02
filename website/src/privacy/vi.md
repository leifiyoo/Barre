# Quyền riêng tư

Barre là ứng dụng email chạy trên máy tính của bạn. Ứng dụng không có tài khoản người dùng, thư của bạn không bao giờ đi qua máy chủ của chúng tôi và chúng tôi không nhận được gì từ ứng dụng trừ khi bạn đồng ý gửi số liệu ẩn danh. Trang này mô tả chi tiết ứng dụng và trang web này làm gì với dữ liệu, còn ai khác tham gia và bạn có thể tự quyết định những gì.

Thay đổi lần cuối ngày 1 tháng 1 năm 2027.

## Thư của bạn

Barre kết nối trực tiếp với máy chủ của nhà cung cấp email của bạn. Ứng dụng nhận thư qua IMAP và gửi thư qua SMTP. Các kết nối này luôn được mã hóa, và Barre từ chối những máy chủ không có mã hóa. Không có thư nào đi qua máy chủ của chúng tôi.

Barre lưu một bản sao trên máy tính của bạn để bạn có thể đọc và tìm kiếm nhanh. Mặc định là thư của một năm gần nhất. Bạn có thể thay đổi khoảng thời gian này cho từng tài khoản. Cơ sở dữ liệu và các tệp đính kèm được mã hóa. Người nào dùng được máy tính khi bạn đang đăng nhập cũng có thể mở Barre, trừ khi bạn bật khóa ứng dụng bằng cụm mật khẩu.

Nhà cung cấp của bạn cũng lưu thư của bạn. Việc đó tuân theo chính sách quyền riêng tư của chính họ. Những gì bạn làm trong Barre, chẳng hạn như lưu trữ, xóa hoặc đánh dấu là đã đọc, cũng diễn ra ở phía nhà cung cấp.

## Tệp đính kèm, in và tệp đã lưu

Barre tự hiển thị hình ảnh, PDF và tệp văn bản trong một tiến trình riêng không có quyền truy cập mạng. Nếu bạn mở tệp đính kèm bằng chương trình khác, Barre sẽ đặt một bản sao không mã hóa trong thư mục riêng của mình. Barre xóa bản sao này khi bị khóa, khi thoát hoặc khi khởi động lại. Những tệp bạn tự lưu hoặc in thành PDF không được mã hóa và vẫn còn đó cho đến khi bạn xóa.

## Mật khẩu và đăng nhập

Mật khẩu nằm trong cơ sở dữ liệu được mã hóa trên máy tính của bạn. Khóa của cơ sở dữ liệu nằm trong kho mật khẩu của hệ thống: Trình quản lý Thông tin xác thực trên Windows, Chuỗi khóa trên macOS, và GNOME Keyring hoặc KWallet trên Linux. Barre chỉ đưa mật khẩu cho các máy chủ email của chính tài khoản đó.

Nếu bạn đăng nhập bằng Google hoặc Microsoft, việc đó diễn ra trong trình duyệt của bạn, trên trang của họ. Barre không bao giờ thấy mật khẩu này. Ứng dụng nhận được các mã gọi là token và chỉ dùng chúng để đọc, gửi và sắp xếp thư của bạn. Token dài hạn nằm trong cơ sở dữ liệu được mã hóa. Nếu bạn gỡ tài khoản, Barre sẽ xóa các token và báo cho Google rằng chúng không còn hiệu lực. Khi đó Barre cũng bị đăng xuất trên các máy tính khác của bạn. Microsoft không có cách nào để làm việc này. Bạn có thể gỡ Barre trong phần cài đặt của tài khoản Microsoft.

Với dữ liệu từ các API của Google, Barre tuân thủ [Google API Services User Data Policy](https://developers.google.com/terms/api-services-user-data-policy), bao gồm các quy định về việc sử dụng có giới hạn (“Limited Use”).

## Tìm máy chủ

Barre biết máy chủ của nhiều nhà cung cấp. Nếu không biết tên miền trong địa chỉ của bạn, ứng dụng sẽ hỏi tên miền đó và danh sách công khai của Mozilla tại autoconfig.thunderbird.net. Cả hai đều biết tên miền và địa chỉ IP của bạn, nhưng không biết địa chỉ email và mật khẩu của bạn.

## Hình ảnh trong thư

Khi bạn mở thư, không có gì được tải từ internet. Nhiều thư chứa hình ảnh nằm trên máy chủ của người gửi. Nếu hình ảnh được tải, người gửi sẽ biết địa chỉ IP của bạn và biết bạn đã mở thư. Với bản tin, họ còn biết cửa sổ của bạn lớn bao nhiêu và màn hình của bạn sắc nét đến mức nào. Vì vậy Barre hỏi trước. Bạn có thể cho phép hình ảnh của từng người gửi hoặc luôn cho phép. Khi tải, Barre không gửi cookie và không tiết lộ bạn đến từ trang nào.

Liên kết chỉ mở trong trình duyệt khi bạn nhấp. Trước đó, Barre loại bỏ các tham số theo dõi đã biết. Việc hủy đăng ký bản tin cũng chỉ diễn ra khi bạn nhấp. Khi đó người gửi sẽ biết bạn đã hủy đăng ký.

## Logo của các công ty

Barre chỉ hiển thị logo của những người gửi đã được nhà cung cấp của bạn kiểm tra. Nhiều logo có sẵn trong Barre, và để hiển thị chúng, Barre không cần hỏi ai. Các logo khác được Barre lấy từ trang web của chính các công ty, khoảng mỗi tháng một lần. Mặc định, đó chỉ là các công ty nổi tiếng và những người gửi mà bạn tin cậy. Trang web đó thấy địa chỉ IP của bạn và thấy rằng một ứng dụng email đang hỏi. Trang web không biết bạn có những thư nào và cũng không biết địa chỉ của bạn.

Nếu bạn chọn logo cho mọi công ty, Barre sẽ hỏi ngay tối đa 200 công ty đã gửi thư cho bạn. Bạn cũng có thể tắt hẳn logo trong mục “Privacy”.

## AI

AI tắt cho đến khi bạn tự kết nối một dịch vụ. Sau đó, Barre cũng chỉ gửi đi khi bạn nhấp, hoặc cho các bản tóm tắt do chính bạn bật:

- Khi tóm tắt, nội dung thư, tiêu đề và tên người gửi được gửi đến dịch vụ. Nếu bạn đặt câu hỏi về thư đó, những thông tin này được gửi lại một lần nữa, cùng với câu hỏi của bạn và các câu trả lời trước đó.
- Khi viết bằng AI, yêu cầu của bạn, văn bản của bạn và thư mà bạn đang trả lời được gửi đến dịch vụ.
- Tóm tắt trong danh sách tắt cho đến khi bạn bật. Khi đó Barre tự gửi thư mới chưa đọc trong hộp thư đến cho dịch vụ và không gồm bản tin: nội dung, tiêu đề và tên người gửi. Bạn chọn bao nhiêu thư một ngày, hoặc không giới hạn. Nếu bạn chọn “Tất cả”, Barre gửi mọi thư trong hộp thư đến, kể cả thư đã đọc, thư cũ và bản tin. Nếu bạn bật tóm tắt cho thư đã mở, mỗi thư bạn mở đều được gửi.

Dữ liệu đi thẳng từ máy tính của bạn đến dịch vụ bạn đã chọn: Anthropic, OpenAI, OpenRouter hoặc Google. Chính sách quyền riêng tư của dịch vụ đó và phần cài đặt tài khoản của bạn ở đó được áp dụng. Barre yêu cầu OpenAI không lưu câu trả lời. Barre yêu cầu OpenRouter chỉ dùng những công ty không thu thập những gì họ nhận được. Với Ollama, mọi thứ ở lại trên máy tính của bạn.

Với gói đăng ký Claude, Barre khởi động Claude Code đã cài trên máy tính của bạn. Claude Code chỉ nhận văn bản từ Barre và không được dùng bất kỳ công cụ nào. Claude Code tự báo cho Anthropic một số thông tin về máy tính của bạn, chẳng hạn như phiên bản hệ thống và tên thư mục mà nó đang chạy.

Khóa và thông tin đăng nhập nằm trong cơ sở dữ liệu được mã hóa. Khi bạn ngắt kết nối, Barre sẽ xóa chúng và báo cho ChatGPT rằng lần đăng nhập đó không còn hiệu lực. ChatGPT nhận ra Barre trên máy tính này qua một số ngẫu nhiên. Số này được giữ lại cho đến khi bạn đặt lại Barre.

## Cập nhật

Barre tìm phiên bản mới khi khởi động, khi bạn đóng hoặc mở lại cửa sổ, khi thoát và cứ bốn giờ một lần. Để làm việc này, ứng dụng hỏi GitHub hoặc máy chủ cập nhật của phiên bản bạn dùng. Trên Windows, một tác vụ của trình cài đặt cũng có thể làm việc này trong khi Barre đang đóng. Bạn có thể bỏ dấu chọn mục này trong trình cài đặt. Máy chủ thấy địa chỉ IP của bạn và thấy rằng Barre đang hỏi. Barre không gửi số phiên bản, không gửi mã nhận dạng nào của bạn và không gửi gì về thư của bạn.

## Số liệu ẩn danh

Một số phiên bản Barre hỏi một lần xem bạn có muốn được đếm không. Không gì được gửi nếu bạn không đồng ý, và bạn có thể tắt trong mục Quyền riêng tư. Khi đó Barre gửi nhiều nhất mỗi ngày một lần phiên bản của nó, hệ thống của bạn, ngôn ngữ của nó và đây có phải báo cáo đầu tiên, đầu tiên trong tuần hay trong tháng không. Không gửi mã định danh, địa chỉ hay bất cứ gì về thư của bạn.

Báo cáo đến một bộ đếm nhỏ của chúng tôi tại Cloudflare ở Mỹ. Cloudflare thấy địa chỉ IP của bạn và suy ra quốc gia từ đó. Bộ đếm chỉ lưu tổng số, không lưu địa chỉ hay báo cáo. [Chính sách quyền riêng tư của Cloudflare](https://www.cloudflare.com/privacypolicy/).

## Thông báo và kiểm tra chính tả

Thông báo hiển thị người gửi, tiêu đề và phần đầu của thư. Hệ thống của bạn có thể hiển thị thông báo trên màn hình khóa. Bạn có thể hạn chế hoặc tắt việc này trong phần cài đặt thông báo. Barre thu hồi các thông báo khi bị khóa hoặc khi thoát.

Chính tả được kiểm tra trên máy tính của bạn: bởi Windows, bởi macOS, hoặc bởi chính Barre trên Linux. Từ bạn thêm vào sẽ được lưu trong từ điển của hệ thống, còn trên Linux thì trong một tệp của Barre. Cả hai đều không được mã hóa.

## Nhật ký và sự cố

Barre ghi nhật ký trên máy tính của bạn. Nhật ký không chứa nội dung thư, địa chỉ hay mật khẩu. Barre không gửi báo cáo sự cố.

## Trang web này

Trang web này không đặt cookie, không đếm người truy cập và không tải gì từ các công ty khác. Phông chữ và hình ảnh có sẵn trên chính trang web. Ở trang chủ, một đoạn mã nhỏ đọc ngôn ngữ của thiết bị và mở trang phù hợp. Đoạn mã này không lưu và không gửi gì cả.

Trang web nằm trên GitHub Pages, một dịch vụ của GitHub, Inc. tại Hoa Kỳ. GitHub ghi lại địa chỉ IP của người truy cập và lưu giữ vì lý do bảo mật. Các bản tải xuống cũng đến từ GitHub. Chúng tôi không nhìn thấy các địa chỉ IP này. Bạn có thể đọc thêm trong [tuyên bố về quyền riêng tư của GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).

Nếu bạn viết cho chúng tôi trên GitHub, chẳng hạn trong một issue, nội dung đó là công khai. Vui lòng không đăng mật khẩu hoặc thư riêng tư ở đó.

## Xóa dữ liệu của bạn

Nếu bạn gỡ một tài khoản trong Barre, thư và thông tin đăng nhập của tài khoản đó sẽ biến mất khỏi máy tính này. Nếu bạn đặt lại Barre, cơ sở dữ liệu, mọi tệp, khóa và token đều bị xóa. Trong cả hai trường hợp, thư của bạn vẫn còn ở nhà cung cấp. Khi gỡ cài đặt trên Windows, bạn sẽ được hỏi có muốn xóa cả thư hay không.

Chúng tôi không có dữ liệu nào về bạn từ ứng dụng. Vì vậy, không có gì để chúng tôi cung cấp, chỉnh sửa hoặc xóa cho bạn. Với dữ liệu mà nhà cung cấp email, GitHub hoặc một dịch vụ AI đang giữ, vui lòng liên hệ với họ.

## Trách nhiệm

Barre là phần mềm miễn phí, mã nguồn mở. Bạn nhận phần mềm đúng như hiện trạng, không kèm bất kỳ bảo hành nào, dù rõ ràng hay ngụ ý. Không ai hứa rằng phần mềm không có lỗi, an toàn, luôn hoạt động hoặc phù hợp với một mục đích cụ thể. Chưa có tổ chức độc lập nào kiểm tra tính bảo mật của phần mềm. Bạn không có quyền yêu cầu hỗ trợ, sửa lỗi, cập nhật hoặc yêu cầu Barre hay trang web này tiếp tục tồn tại.

Bạn sử dụng Barre và trang web này hoàn toàn tự chịu rủi ro. Chỉ mình bạn chịu trách nhiệm về việc sao lưu thư, về sự an toàn của máy tính và mật khẩu, và về việc kiểm tra xem một thư quan trọng có thực sự được gửi hoặc nhận hay không. Đừng chỉ dựa vào Barre nếu một lỗi có thể gây thiệt hại.

Trong phạm vi pháp luật cho phép, mọi trách nhiệm của người vận hành và của tất cả những người tham gia làm Barre đều được loại trừ, bất kể căn cứ pháp lý nào. Điều này đặc biệt áp dụng cho:

- thư bị mất, bị hỏng, bị chậm, gửi nhầm hoặc không được gửi, và dữ liệu bị mất,
- lỡ thời hạn, mất lợi nhuận, gián đoạn công việc và các thiệt hại gián tiếp khác,
- tấn công, phần mềm độc hại, thư giả mạo và việc truy cập của người khác,
- câu trả lời sai hoặc không đầy đủ của AI, và lỗi trong hướng dẫn, bản dịch và các nội dung khác,
- sự cố, thay đổi, chi phí và quy định của nhà cung cấp email, GitHub, dịch vụ AI và các bên khác,
- trang web của bên khác mà Barre hoặc trang web này dẫn liên kết hoặc kết nối tới.

Chỉ còn lại phần trách nhiệm mà pháp luật không cho phép loại trừ, ví dụ trong trường hợp cố ý, vô ý nghiêm trọng hoặc gây thiệt hại về tính mạng, thân thể hay sức khỏe. Nếu một phần của mục này không có hiệu lực, các phần khác vẫn được áp dụng. Các điều khoản đầy đủ nằm trong giấy phép [MIT](https://github.com/leifiyoo/Barre/blob/main/LICENSE-MIT) và [Apache-2.0](https://github.com/leifiyoo/Barre/blob/main/LICENSE-APACHE).

## Liên hệ

Bạn có thể liên hệ với người vận hành trang web này qua email, nhưng chỉ cho những việc quan trọng: quyền riêng tư, vấn đề pháp lý và vấn đề bảo mật. Các yêu cầu về quyền riêng tư sẽ được trả lời. Mọi tin nhắn khác sẽ không được trả lời. Không có hỗ trợ qua email, không có trợ giúp cài đặt hoặc sử dụng Barre, và không trả lời quảng cáo, chào hàng hay các mong muốn khác.

Khi bạn viết thư, người vận hành nhận được địa chỉ và tin nhắn của bạn. Apple chuyển và lưu những thông tin này, vì địa chỉ liên hệ thuộc iCloud. Chúng chỉ được dùng để xử lý việc của bạn. Địa chỉ liên hệ nằm ở cuối cùng của trang này.

## Thay đổi và chi tiết kỹ thuật

Khi Barre thay đổi, trang này cũng thay đổi. Mọi phiên bản trước đây đều được công khai trên [GitHub](https://github.com/leifiyoo/Barre/commits/main/docs/privacy.md). Mọi kết nối mà Barre thực hiện và cách bảo vệ chúng được liệt kê bằng tiếng Anh trong [security.md](https://github.com/leifiyoo/Barre/blob/main/docs/security.md). Mã nguồn được công khai, ai cũng có thể kiểm tra điều này.
