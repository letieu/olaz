window.CTD_GITHUB_ISSUES = {
  "fetchedAt": "2026-12-12T12:43:21Z",
  "repo": "ctdoteam1110/ctdozlite",
  "totalIssues": 143,
  "totalPrs": 131,
  "issues": [
    {
      "number": 281,
      "title": "fix(<scope>): <summary> lỗi đăng nhập",
      "state": "CLOSED",
      "author": {
        "login": "nthuc",
        "name": "nthuc"
      },
      "createdAt": "2026-12-11T09:06:53Z",
      "closedAt": "2026-12-12T11:54:42Z",
      "labels": [],
      "body": "### Summary\n\n⚠️ error sending request for url (https://wpa.zaloapp.com/api/login/reqqr?client_time=)\n\n### Reproduction\n\n1.\n2.\n3.\n\n\n### Area\n\nauth\n\n### Server error_code (if any)\n\n_No response_\n\n### Environment\n\n- OS / Version:\n- ctdozlite version:\n- Interface: GUI / TUI\n- Logs (redacted):\n\n\n### Secret check\n\n- [x] I confirm no session tokens, cookies, IMEI, phone numbers or raw captures are included."
    },
    {
      "number": 279,
      "title": "feat(chat): hỗ trợ thả & hiển thị reaction tùy chỉnh (emoji / chữ ngắn)",
      "state": "OPEN",
      "author": {
        "login": "twhunq",
        "name": "Trivela-Tuấn Hưng"
      },
      "createdAt": "2026-12-10T17:03:04Z",
      "closedAt": null,
      "labels": [],
      "body": ""
    },
    {
      "number": 278,
      "title": "học tập ý tưởng bên app zalo",
      "state": "CLOSED",
      "author": {
        "login": "uchihasuke755-arch",
        "name": "uchihasuke755-arch"
      },
      "createdAt": "2026-12-10T16:19:36Z",
      "closedAt": "2026-12-10T18:22:19Z",
      "labels": [],
      "body": "### Summary\n\nhttps://github.com/todo-laterx/zalux-r/issues\nidk, thay vì code tay ta có thể phát triển những ý tưởng mà app zalo bản rust này đang sài.\nTôi thấy có vài cái bản zalux nó y hệt ctdozlite ko biết là có thật ko.\n\n### Proposal\n\nnot \n\n### Evidence\n\n- Evidence / capture:\n- Observed error_code:\n\n\n### Context\n\n- ADR / RFC: None\n- Alternatives considered:\n"
    },
    {
      "number": 277,
      "title": "feat(<scope>):  In trực tiếp ảnh từ trong zlite",
      "state": "OPEN",
      "author": {
        "login": "amm119",
        "name": "Anbui"
      },
      "createdAt": "2026-12-10T02:28:58Z",
      "closedAt": null,
      "labels": [],
      "body": "### Summary\n\nMình cần in khá nhiều ảnh từ zalo, mỗi lần muốn in phải lưu về máy rồi mở = app preview rồi mới bắt đầu in được, mình muốn chuột phải vào tấm hình có thể in ngay từ zlite\n\n### Proposal\n\npop-up windown print chỉ cần những option cơ bản : \n- size giấy\n- orientation\n- option fit fullpage/fit in page\n\n\n"
    },
    {
      "number": 267,
      "title": "bug: Chọn thư mục tải về nhưng file được lưu ở nơi khác",
      "state": "CLOSED",
      "author": {
        "login": "Trinity030-dev",
        "name": "Trinity030-dev"
      },
      "createdAt": "2026-12-07T13:34:03Z",
      "closedAt": "2026-12-10T18:36:36Z",
      "labels": [
        "bug"
      ],
      "body": "Vị trí: [src/gui/worker.rs:6850–6852](https://github.com/ctdoteam1110/ctdozlite/blob/1f230a4a8cc454c233a2e4767a250d5f7f5a1778/src/gui/worker.rs#L6850-L6852); cài đặt vẫn lưu đường dẫn tại modals.rs:5275–5285 và lệnh tải truyền nó ở workspace.rs:7904–7907.\n\nTái hiện: chọn một thư mục tải file riêng trong Cài đặt; tải tài liệu trong chat. File được ghi vào storage_root/media/<uin>/files thay vì thư mục vừa chọn. Nút mở thư mục tải trong cài đặt vẫn mở đường dẫn đã chọn, khiến người dùng không thấy..."
    },
    {
      "number": 266,
      "title": "[Feature Request] Cho phép đặt tên gợi nhớ (Nickname / Alias) cho người dùng khác",
      "state": "CLOSED",
      "author": {
        "login": "hbtungg",
        "name": "sat thu da tinh"
      },
      "createdAt": "2026-12-07T07:00:46Z",
      "closedAt": "2026-12-07T16:08:23Z",
      "labels": [],
      "body": "### Summary\n\n**Mô tả tính năng (Feature Description)**\nĐề xuất bổ sung tính năng cho phép người dùng tự đặt **Tên gợi nhớ (Nickname / Alias)** cho bạn bè hoặc khách hàng trên `ctdozlite` (chỉ hiển thị phía người đặt).\n\n**Vấn đề / Nhu cầu thực tế (Problem / Use Case)**\nKhi làm việc với khách hàng hoặc đối tác trên Zalo, người dùng thường có thói quen đổi tên gợi nhớ theo cấu trúc `Tên + Số điện thoại` hoặc `Tên + Công ty/Dự án` để dễ phân biệt và tra cứu nhanh. Ngoài ra, nhiều người dùng đặt tên ..."
    },
    {
      "number": 265,
      "title": "[Feature Request] Hỗ trợ tính năng Ghim tin nhắn (Pinned Messages) trong cuộc trò chuyện",
      "state": "CLOSED",
      "author": {
        "login": "hbtungg",
        "name": "sat thu da tinh"
      },
      "createdAt": "2026-12-07T06:58:16Z",
      "closedAt": "2026-12-07T16:08:27Z",
      "labels": [],
      "body": "### Summary\n\n**Mô tả tính năng (Feature Description)**\nĐề xuất bổ sung tính năng **Ghim tin nhắn (Pinned Messages)** cho cả đoạn chat cá nhân (1-1) và nhóm chat trên `ctdozlite`.\n\n**Vấn đề / Nhu cầu thực tế (Problem / Use Case)**\nTrong các cuộc hội thoại công việc hoặc nhóm đông người, những tin nhắn quan trọng (thông báo, link tài liệu, lịch họp, thông tin tài khoản...) rất dễ bị trôi mất khi có nhiều tin nhắn mới. Việc phải cuộn lên tìm lại hoặc dùng thanh tìm kiếm gây mất thời gian.\n\n### Prop..."
    },
    {
      "number": 263,
      "title": "bug: đã đọc hết tin nhắn nhưng thông báo vẫn báo trên window 11",
      "state": "CLOSED",
      "author": {
        "login": "Trinity030-dev",
        "name": "Trinity030-dev"
      },
      "createdAt": "2026-12-06T13:58:01Z",
      "closedAt": "2026-12-12T09:46:11Z",
      "labels": [
        "bug"
      ],
      "body": ""
    },
    {
      "number": 261,
      "title": "[Bug] UI remains in Vietnamese when switching language to English (v0.1.5)",
      "state": "OPEN",
      "author": {
        "login": "Lexus101987",
        "name": "Lexus101987"
      },
      "createdAt": "2026-12-05T13:40:20Z",
      "closedAt": null,
      "labels": [],
      "body": "### Describe the bug\nWhen switching the language to **English** in Settings, the UI stays in Vietnamese even after restarting the app.\n\n### Steps to reproduce\n1. Open `ctdozlite` (`v0.1.5`).\n2. Go to **Settings** (Cài đặt) and select **English**.\n3. Fully exit the app (including from the system tray) and reopen it.\n\n### Expected behavior\nThe interface labels and menus should update to English.\n\n### Actual behavior\nThe language setting saves as English, but the GUI remains completely in Vietnames..."
    },
    {
      "number": 251,
      "title": "Native ZaloData import reports 0 messages on Windows v0.1.5",
      "state": "OPEN",
      "author": {
        "login": "xuan2261",
        "name": "Bui Thanh Xuan"
      },
      "createdAt": "2026-12-02T14:35:36Z",
      "closedAt": null,
      "labels": [],
      "body": "## Môi trường và vấn đề\n\n- Windows; CTDOZLite v0.1.5.\n- Nguồn: bản sao dữ liệu ZaloData native từ Zalo PC đã gỡ cài đặt.\n- Cấu trúc Database/_production/{account}/Core/Message, Index.db và Local Storage được bảo tồn.\n- Không có bản xuất .zdb hoặc .zl.zip được tìm thấy trong các thư mục đã kiểm tra.\n\n## Tái hiện\n\n1. Mở Cài đặt > Nhập lịch sử tin nhắn.\n2. Chọn thư mục ZaloData native.\n3. Kết quả ở bản gốc: 0 tin nhắn được nhập. Thử trên một mẫu 5 database cũng không phục hồi được tin nhắn.\n\n## Bằn..."
    },
    {
      "number": 250,
      "title": "bug:",
      "state": "CLOSED",
      "author": {
        "login": "nguyennvu2006",
        "name": "nguyennvu2006"
      },
      "createdAt": "2026-12-02T10:16:38Z",
      "closedAt": "2026-12-12T10:03:17Z",
      "labels": [
        "bug"
      ],
      "body": "> **Trước khi mở issue:** Vui lòng kiểm tra bảng **[Tính năng & giới hạn (`docs/TINH_NANG.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/TINH_NANG.md)** và **[Lỗi đã biết (`docs/DA_BIET.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/DA_BIET.md)** để xem vấn đề đã được ghi nhận chưa.\n\n## Môi trường\n- **Hệ điều hành:** (ví dụ: Windows 11 25H2\n- **Phiên bản `ctdozlite`:0.1.5\n- **Chế độ chạy:** em bật lên bình thường , cài bằng file ctdozlite-0.1.5-setup-windows-x86_6..."
    },
    {
      "number": 246,
      "title": "bug: Xem trước file Office giải nén zip không giới hạn, file zip bomb làm app tràn RAM",
      "state": "CLOSED",
      "author": {
        "login": "Trinity030-dev",
        "name": "Trinity030-dev"
      },
      "createdAt": "2026-12-01T11:52:01Z",
      "closedAt": "2026-12-03T13:37:34Z",
      "labels": [
        "bug"
      ],
      "body": "Môi trường\nPhiên bản ctdozlite: 0.1.5 (mã nguồn tag v0.1.5)\nHệ điều hành: Mọi nền tảng\nChế độ chạy: GUI (nút \"Xem trước\" trên bubble file đính kèm)\nMô tả\nread_zip_entry trong doc_preview.rs giải nén toàn bộ một entry trong file zip vào String bằng read_to_string, không dùng .take() và không kiểm tra file.size(). Hàm này được extract_docx, extract_xlsx_raw_xml và extract_pptx dùng. Giới hạn 10 MiB MAX_PREVIEW_BYTES trong download_preview_bytes chỉ áp dụng cho dữ liệu nén tải về, còn MAX_PREVIEW_C..."
    },
    {
      "number": 245,
      "title": "bug: dùng nhiều ram bất thường khi mở app",
      "state": "CLOSED",
      "author": {
        "login": "Trinity030-dev",
        "name": "Trinity030-dev"
      },
      "createdAt": "2026-12-01T04:51:34Z",
      "closedAt": "2026-12-07T17:52:48Z",
      "labels": [
        "bug"
      ],
      "body": "<img width=\"2354\" height=\"487\" alt=\"image\" src=\"https://github.com/user-attachments/assets/7d88f7dd-70f1-49bf-a766-96f1e6598685\" />\n\nwin 11 26h2\n"
    },
    {
      "number": 244,
      "title": "feat(<scope>): <summary> Plugin Support",
      "state": "OPEN",
      "author": {
        "login": "projecthorizon993",
        "name": "projecthorizon993"
      },
      "createdAt": "2026-12-01T02:59:08Z",
      "closedAt": null,
      "labels": [],
      "body": "### Summary\n\nZalo Client missing lot of feature from mobile also some are needed like save recalled message or UI enhancement\n\n### Proposal\n\ntạo 1 Module plugin loader cho phép access vào những module UI và các Module logic cho gửi tin nhắn và  cơ sở dữ liệu \n\n### Evidence\n\n- Evidence / capture:\n- Observed error_code:\n\n\n### Context\n\n- ADR / RFC: None\n- Alternatives considered:\n"
    },
    {
      "number": 236,
      "title": "fix(net): đồng bộ từ điện thoại không về dữ liệu khi máy không có Zalo PC (thiếu zproto WASM)",
      "state": "CLOSED",
      "author": {
        "login": "teexiii",
        "name": "teexiii"
      },
      "createdAt": "2026-11-30T07:52:08Z",
      "closedAt": "2026-12-12T10:03:13Z",
      "labels": [],
      "body": "## Summary\nBấm **Bắt đầu đồng bộ** ở mục *Đồng bộ tin nhắn từ điện thoại* thì không có dữ liệu nào từ điện thoại về app. Theo log, Sync V2 không mở được phiên vì máy không có Zalo PC, nên không có file `libzproto_wasm_bg.*.wasm`. App chuyển sang V1 `pull_mobile_msg` (cmd 12000). Lệnh này trả `error_code=0` nhưng không có tin nào về.\n\n**Kỳ vọng:** đồng bộ được tin nhắn. Nếu chưa làm được thì app phải báo rõ trên giao diện là thiếu Zalo PC/WASM và hướng dẫn cách xử lý, không để người dùng tưởng là..."
    },
    {
      "number": 235,
      "title": "bug: Ứng dụng có thể báo xóa tài khoản thành công mặc dù dữ liệu chưa được xóa",
      "state": "CLOSED",
      "author": {
        "login": "Trinity030-dev",
        "name": "Trinity030-dev"
      },
      "createdAt": "2026-11-29T13:37:04Z",
      "closedAt": "2026-12-01T17:07:59Z",
      "labels": [
        "bug"
      ],
      "body": "Mô tả vấn đề\n\nHàm delete_saved_account() hiện bỏ qua kết quả trả về của các thao tác remove_file() và remove_dir_all().\n\nDo đó, ngay cả khi không thể xóa session, database hoặc thư mục dữ liệu, hàm vẫn trả về Ok(()).\n\nGiao diện có thể thông báo đã xóa tài khoản thành công mặc dù một phần dữ liệu vẫn còn trên thiết bị.\n\nVị trí mã nguồn\n\nsrc/account_manager.rs:587–599\n\nsrc/gui/modals.rs:8829–8834\n\nĐề xuất khắc phục\n\nXử lý lỗi khi xóa từng file.\n\nChỉ thông báo thành công khi dữ liệu cần xóa đã được..."
    },
    {
      "number": 234,
      "title": "bug: Tin nhắn hẹn giờ có thể bị kẹt ở trạng thái sending sau khi ứng dụng bị crash",
      "state": "CLOSED",
      "author": {
        "login": "Trinity030-dev",
        "name": "Trinity030-dev"
      },
      "createdAt": "2026-11-29T13:33:01Z",
      "closedAt": "2026-12-03T12:55:28Z",
      "labels": [
        "bug"
      ],
      "body": "Mô tả vấn đề\n\nHàm claim_due_scheduled_messages() chuyển trạng thái tin nhắn từ pending sang sending trước khi thực hiện gửi qua Zalo API.\n\nNếu ứng dụng bị crash hoặc bị đóng đột ngột trong quá trình gửi, tin nhắn có thể bị lưu ở trạng thái sending.\n\nSau khi khởi động lại, scheduler chỉ truy vấn các tin nhắn có trạng thái pending, dẫn đến tin nhắn bị bỏ qua trong những lần xử lý tiếp theo.\n\nVị trí mã nguồn\n\nsrc/scheduler.rs:426–475\n\nsrc/gui/worker.rs:1224–1302\n\nĐề xuất khắc phục\n\nBổ sung cơ chế k..."
    },
    {
      "number": 233,
      "title": "bug: Nguy cơ mất dữ liệu khi thay đổi thư mục lưu trữ",
      "state": "CLOSED",
      "author": {
        "login": "Trinity030-dev",
        "name": "Trinity030-dev"
      },
      "createdAt": "2026-11-29T13:32:03Z",
      "closedAt": "2026-12-03T12:55:25Z",
      "labels": [
        "bug"
      ],
      "body": "Mô tả vấn đề\n\nTrong hàm relocate_storage_root(), kết quả của copy_dir_recursive() bị bỏ qua trước khi gọi remove_dir_all() để xóa thư mục nguồn.\n\nNgoài ra, hàm copy_dir_recursive() cũng bỏ qua lỗi trả về từ std::fs::copy().\n\nĐiều này có thể khiến dữ liệu gốc bị xóa ngay cả khi quá trình sao chép sang thư mục mới chưa hoàn tất hoặc thất bại.\n\nVị trí mã nguồn\n- src/storage_manager.rs:161–178\n- src/storage_manager.rs:181–194\nẢnh hưởng\n\nCó nguy cơ mất ảnh, video, file đính kèm và dữ liệu media cục b..."
    },
    {
      "number": 232,
      "title": "Bắt buộc xác minh SHA-256 đối với bản cập nhật",
      "state": "CLOSED",
      "author": {
        "login": "Trinity030-dev",
        "name": "Trinity030-dev"
      },
      "createdAt": "2026-11-29T13:28:18Z",
      "closedAt": "2026-11-30T18:47:27Z",
      "labels": [
        "bug"
      ],
      "body": "Mô tả vấn đề\n\nCơ chế cập nhật hiện tại có hỗ trợ xác minh SHA-256, tuy nhiên việc kiểm tra checksum vẫn mang tính tùy chọn.\n\nTrong trường hợp không có checksum, gói cập nhật vẫn có thể vượt qua quá trình kiểm tra dựa trên tên file, kích thước và magic bytes.\n\nNhững phương pháp kiểm tra này chưa đủ để xác minh tính toàn vẹn và tính xác thực của bản cập nhật.\n\nVị trí mã nguồn\n\nsrc/updater.rs:74–109\n\nsrc/updater.rs:186–193\n\nĐề xuất cải thiện\n\nBắt buộc xác minh SHA-256 trước khi cài đặt bản cập nhật..."
    },
    {
      "number": 231,
      "title": "REST/MCP API có thể sử dụng database của tài khoản cũ sau khi chuyển tài khoản",
      "state": "CLOSED",
      "author": {
        "login": "Trinity030-dev",
        "name": "Trinity030-dev"
      },
      "createdAt": "2026-11-29T13:27:25Z",
      "closedAt": "2026-12-01T17:07:55Z",
      "labels": [
        "bug"
      ],
      "body": "Mô tả vấn đề\n\nKhi REST/MCP HTTP API được khởi động, đường dẫn database được xác định dựa trên tài khoản đang hoạt động tại thời điểm đó.\n\nTuy nhiên, khi người dùng chuyển sang tài khoản khác, session và database context của GUI được cập nhật, trong khi HTTP API dường như vẫn giữ đường dẫn database ban đầu.\n\nĐiều này có thể dẫn đến sự không đồng nhất giữa session và database, tiềm ẩn nguy cơ truy cập nhầm dữ liệu hội thoại giữa các tài khoản.\n\nVị trí mã nguồn\n\nsrc/gui/worker.rs:1206–1222\n\nsrc/gui..."
    },
    {
      "number": 230,
      "title": "Race condition khi tải đồng thời nhiều file có cùng tê",
      "state": "CLOSED",
      "author": {
        "login": "Trinity030-dev",
        "name": "Trinity030-dev"
      },
      "createdAt": "2026-11-29T13:26:47Z",
      "closedAt": "2026-12-01T17:07:50Z",
      "labels": [
        "bug"
      ],
      "body": "Mô tả vấn đề\n\nTrong hàm write_unique_file(), ứng dụng kiểm tra sự tồn tại của file bằng exists() trước khi thực hiện ghi dữ liệu.\n\nTuy nhiên, hai thao tác kiểm tra và ghi file không được thực hiện một cách nguyên tử, có thể dẫn đến race condition dạng TOCTOU.\n\nKhi nhiều tác vụ tải file có cùng tên chạy đồng thời, chúng có thể lựa chọn cùng một đường dẫn, khiến dữ liệu bị ghi đè ngoài ý muốn.\n\nVị trí mã nguồn\n\nsrc/gui/worker.rs:5759–5787\n\nCách tái hiện đề xuất\n\nTìm hai file đính kèm khác nhau như..."
    },
    {
      "number": 229,
      "title": "Tối ưu mức sử dụng RAM khi tải file đính kèm",
      "state": "CLOSED",
      "author": {
        "login": "Trinity030-dev",
        "name": "Trinity030-dev"
      },
      "createdAt": "2026-11-29T13:26:06Z",
      "closedAt": "2026-12-03T13:58:17Z",
      "labels": [
        "bug"
      ],
      "body": "Mô tả vấn đề\n\nHiện tại, ctdozlite đọc toàn bộ nội dung file đính kèm vào RAM trước khi ghi xuống ổ đĩa thông qua resp.bytes().await.\n\nNgoài ra, giới hạn dung lượng 10 MB của chức năng xem trước tài liệu có thể chỉ được kiểm tra sau khi toàn bộ dữ liệu đã được tải vào RAM nếu máy chủ không cung cấp Content-Length.\n\nĐiều này có thể khiến ứng dụng tiêu tốn nhiều RAM, giảm độ phản hồi hoặc bị crash khi xử lý file có dung lượng lớn.\n\nVị trí mã nguồn\n\nsrc/gui/worker.rs:5727–5754\n\nsrc/gui/worker.rs:588..."
    },
    {
      "number": 226,
      "title": "fix(ui): chặn mở nhiều cửa sổ GUI trên Windows",
      "state": "CLOSED",
      "author": {
        "login": "DPhngNam",
        "name": "Đoàn Phương Nam"
      },
      "createdAt": "2026-11-28T19:09:48Z",
      "closedAt": "2026-11-29T14:06:13Z",
      "labels": [],
      "body": "## Summary\n\nTrên Windows, mở ctdozlite lần thứ hai (double-click exe lần nữa) sẽ tạo thêm một tiến trình GUI thứ hai dùng chung thư mục dữ liệu, thay vì đưa cửa sổ đang chạy lên trước. Hai tiến trình cùng ghi vào cùng `messages.db` (SQLite) và `session.json`, nên có nguy cơ hỏng dữ liệu hoặc lệch trạng thái đồng bộ.\n\nMong muốn: giống Linux/macOS (PR #182), lần mở thứ hai chỉ hiện lại cửa sổ đang chạy rồi thoát.\n\nLý do tôi nghĩ đây là lỗi chứ không chỉ là \"thiếu tính năng\": tài liệu `docs/TINH_NA..."
    },
    {
      "number": 224,
      "title": "GUI history import cannot read Zalo PC `*_zmessage.zdb` exports; can import another account's data and produces mojibake",
      "state": "CLOSED",
      "author": {
        "login": "Subgeneric",
        "name": "Subgeneric"
      },
      "createdAt": "2026-11-28T09:07:32Z",
      "closedAt": "2026-12-02T14:26:18Z",
      "labels": [],
      "body": "### Summary\n\nSettings → Đồng bộ tin nhắn → Chọn file hoặc thư mục để nhập does not work with Zalo PC's newer JSON-lines export format, and has no guard against importing another account's export into the currently active account.\n\n### Reproduction\n\n\n1. Export messages from Zalo PC into a folder containing:\n   - `<uin>_zmessage.zdb`\n   - `<uin>_zconversation.zdb`\n2. In ctdozlite, open Settings → Đồng bộ tin nhắn → Chọn file hoặc thư mục để nhập.\n3. Select that folder, or select an encrypted `back..."
    },
    {
      "number": 223,
      "title": "Đề xuất đổi tên dự án thành Ralo",
      "state": "OPEN",
      "author": {
        "login": "zenfas",
        "name": "zenfas"
      },
      "createdAt": "2026-11-28T07:17:54Z",
      "closedAt": null,
      "labels": [],
      "body": "### Summary\n\n1) Cái tên hiện tại khó đọc khó nhớ với nhiều người \n2) Rust +  Zalo => Ralo\n\n### Proposal\n\nTên ngắn gọn dễ nhớ như Zalo\n\n### Evidence\n\n_No response_\n\n### Context\n\nĐổi tên"
    },
    {
      "number": 222,
      "title": "sync v2 (iPhone): chỉ lấy hội thoại đã có trên máy, thiếu tin cũ, người gửi có thể sai",
      "state": "CLOSED",
      "author": {
        "login": "nguyenphivn",
        "name": "nguyenphivn"
      },
      "createdAt": "2026-11-28T06:52:28Z",
      "closedAt": "2026-12-12T10:03:30Z",
      "labels": [],
      "body": "Mình đang làm phần Sync v2 cho một client Zalo khác và đã chạy thử với iPhone thật. Đọc `src/history_sync.rs` và `src/chat.rs` ở `1a9215a`, mình thấy vài chỗ có thể là nguyên nhân của #221 (\"sync vẫn không đầy đủ mấy chat cũ\"). Mình ghi lại những gì đo được để các bạn tham khảo.\n\n**1. Chỉ hỏi những hội thoại đã có trên máy**\n\n`resolve_thread_partitions` lấy partition từ danh sách thread trên máy, rồi gửi tất cả trong một lệnh 590. Hội thoại nào máy chưa có thì không bao giờ được hỏi tới. Zalo PC..."
    },
    {
      "number": 221,
      "title": "bug: sync chat",
      "state": "CLOSED",
      "author": {
        "login": "trashcan9292",
        "name": "sickerduck"
      },
      "createdAt": "2026-11-28T05:53:12Z",
      "closedAt": "2026-12-12T10:03:27Z",
      "labels": [
        "bug"
      ],
      "body": "## Môi trường\n- **Hệ điều hành:** Win10 22h2 build 19045.\n- **Phiên bản `ctdozlite`:** 0.1.4\n- **Chế độ chạy:** GUI\n\nhầu như đã có thể main dùng app này nhưng mà sync vẫn k đầy đủ mấy chat cũ,..\n\n## Log\n** i dont know **"
    },
    {
      "number": 220,
      "title": "bug: screenshot/picture send through clipboard (wintoes,",
      "state": "CLOSED",
      "author": {
        "login": "trashcan9292",
        "name": "sickerduck"
      },
      "createdAt": "2026-11-28T05:50:15Z",
      "closedAt": "2026-12-03T13:58:19Z",
      "labels": [
        "bug"
      ],
      "body": "[clean.log](https://github.com/user-attachments/files/35540280/clean.log)\n\n## Môi trường\n- **Hệ điều hành:** Win10 22h2 build 19045.\n- **Phiên bản `ctdozlite`:** 0.1.4\n- **Chế độ chạy:** GUI\n\npaste ảnh từ clipboard và bị dupe tận gửi 2 lần (nếu bằng bàn phím, còn paste thủ công thì k bị, win+v lên menu r click paste lên thì 1 ảnh bth)\n\nđể ý: nếu ctrl+v và nó tự paste thì k có bị gì hết, nhưng mà click một cái vô textbox để chat r paste thì bị^^"
    },
    {
      "number": 219,
      "title": "bug: khi minimize lại xuất hiện thanh đen ngang trên màn",
      "state": "CLOSED",
      "author": {
        "login": "Trinity030-dev",
        "name": "Trinity030-dev"
      },
      "createdAt": "2026-11-28T03:19:04Z",
      "closedAt": "2026-11-30T18:22:10Z",
      "labels": [
        "bug"
      ],
      "body": "<img width=\"523\" height=\"264\" alt=\"image\" src=\"https://github.com/user-attachments/assets/3efb37fb-1acc-4287-bc2d-310d40f9a050\" />"
    },
    {
      "number": 218,
      "title": "bug: hit box ko xác với thực tế",
      "state": "CLOSED",
      "author": {
        "login": "Trinity030-dev",
        "name": "Trinity030-dev"
      },
      "createdAt": "2026-11-28T01:22:41Z",
      "closedAt": "2026-12-07T17:52:45Z",
      "labels": [
        "bug"
      ],
      "body": "win 11 26h2\nhitbox ko xác với thực tế phải click đúng chỗ thì mới được\n[\n\n<img width=\"2560\" height=\"1920\" alt=\"23b1e2c7784af814a15b\" src=\"https://github.com/user-attachments/assets/18a5280f-f0f2-4cf9-9112-dac0f893528b\" />\n\n"
    },
    {
      "number": 217,
      "title": "bug: ảnh không load được trên bản mới",
      "state": "CLOSED",
      "author": {
        "login": "Trinity030-dev",
        "name": "Trinity030-dev"
      },
      "createdAt": "2026-11-28T01:21:21Z",
      "closedAt": "2026-12-07T17:52:42Z",
      "labels": [
        "bug"
      ],
      "body": "win 11 26h2\nbản mới ảnh trong group ko hiện chỉ hiện đang tải ảnh \nmạng lan rất mạnh không phải lí do mạng yếu\n\n<img width=\"894\" height=\"596\" alt=\"image\" src=\"https://github.com/user-attachments/assets/8bb79973-54fd-47fe-adab-5b566d1eb574\" />"
    },
    {
      "number": 216,
      "title": "bug: lỗi icon cửa sổ",
      "state": "CLOSED",
      "author": {
        "login": "Trinity030-dev",
        "name": "Trinity030-dev"
      },
      "createdAt": "2026-11-28T01:15:23Z",
      "closedAt": "2026-12-07T17:52:38Z",
      "labels": [
        "bug"
      ],
      "body": "win 26h2 \n\n<img width=\"654\" height=\"96\" alt=\"image\" src=\"https://github.com/user-attachments/assets/50817e30-2402-4416-933c-dd5b7566ad7c\" />"
    },
    {
      "number": 215,
      "title": "bug: thanh tiến trình cập nhật",
      "state": "CLOSED",
      "author": {
        "login": "Trinity030-dev",
        "name": "Trinity030-dev"
      },
      "createdAt": "2026-11-28T01:12:34Z",
      "closedAt": "2026-12-07T17:52:35Z",
      "labels": [
        "bug"
      ],
      "body": "win 11 26h2 \nbug lỗi icon tiến trình tải cập nhật\n\n<img width=\"934\" height=\"61\" alt=\"image\" src=\"https://github.com/user-attachments/assets/dbf2c2f3-8f1a-48d0-92ef-7897962b9756\" />"
    },
    {
      "number": 214,
      "title": "bug: Không thấy có tính năng local pass",
      "state": "CLOSED",
      "author": {
        "login": "lazyboyvn",
        "name": "lazyboy"
      },
      "createdAt": "2026-11-27T16:54:32Z",
      "closedAt": "2026-11-30T18:22:14Z",
      "labels": [
        "bug"
      ],
      "body": "Mong bạn phát triển tính năng local pass giống telegram để tự động khoá zalo bằng pass work local"
    },
    {
      "number": 211,
      "title": "bug:",
      "state": "CLOSED",
      "author": {
        "login": "NeilllDev",
        "name": "Neil Coder"
      },
      "createdAt": "2026-11-25T06:49:25Z",
      "closedAt": "2026-11-27T14:24:38Z",
      "labels": [
        "bug"
      ],
      "body": "# [Bug] Crash khi nhấn đúp vào tin nhắn để chọn; ảnh load bị giật và màn hình nhấp nháy\n## Môi trường\n- **Hệ điều hành:** Windows 10 22H2\n- **Phiên bản `ctdozlite`:** 0.1.3\n- **Chế độ chạy:** GUI (`--gui`)\n\n## Các bước tái hiện\n\n### Lỗi 1: Crash khi nhấn đúp vào tin nhắn\n1. Mở ứng dụng ở chế độ GUI và vào một cuộc trò chuyện bất kỳ.\n2. Nhấn đúp (double-click) vào một tin nhắn để chọn nó.\n3. Ứng dụng bị crash (tự thoát / đứng hình / văng ra).\n\n### Lỗi 2: Ảnh load giật và màn hình nhấp nháy\n1. Mở ..."
    },
    {
      "number": 206,
      "title": "bug: giao diện bị giật và ai đó nhắc lại hình ảnh, dễ bị crash",
      "state": "CLOSED",
      "author": {
        "login": "uchihasuke755-arch",
        "name": "uchihasuke755-arch"
      },
      "createdAt": "2026-11-24T14:10:22Z",
      "closedAt": "2026-12-03T12:55:31Z",
      "labels": [
        "bug"
      ],
      "body": "\n\n## Môi trường\n- **Hệ điều hành:** (ví dụ: Windows 11 24H2 \n- **Phiên bản `ctdozlite`:** v.0.1.3\n\n## Các bước tái hiện\nphần giao diện bị giật:\n\nhttps://github.com/user-attachments/assets/d0eb0f69-e15b-45c3-a9ff-a545adf68ece\n\nphần hình ảnh: \n<img width=\"1125\" height=\"467\" alt=\"image\" src=\"https://github.com/user-attachments/assets/6b00dfb2-4be3-4bb1-b4a3-919027b6fbfd\" />\n\nphần crash: rất dễ bị crash khi vừa gọi và sài ứng dụng hoặc đôi khi bị cash mà ko hiểu\nhttps://drive.google.com/file/d/1XTIN..."
    },
    {
      "number": 205,
      "title": "bug: thông báo. phần ẩn/ hiện icon vàng, tính năng bật thông báo",
      "state": "CLOSED",
      "author": {
        "login": "uchihasuke755-arch",
        "name": "uchihasuke755-arch"
      },
      "createdAt": "2026-11-24T13:48:33Z",
      "closedAt": "2026-11-24T17:12:40Z",
      "labels": [
        "bug"
      ],
      "body": "\n## Môi trường\n- **Hệ điều hành:**  Windows 11 24H2 \n- **Phiên bản `ctdozlite`:** v.0.1.3\n\nvideo lỗi: https://drive.google.com/drive/folders/1v4BvmITxTE01m0eEI9iIWUPKkEM7oXa5?usp=sharing\n\n## báo cáo và mô tả lỗi\n\nPhần nào đã fix được tắt, mở thông báo so với bản 0.1.2\n     Nhưng lỗi xuất hiện khi tắt/ mở thông báo một nhóm. Tất cả các nhóm đều mất  icon tắt thông báo (màu vàng). Trong video \n            -> Để hiện icon tắt thông báo (màu vàng) lại phải đăng xuất, tắt ứng dụng rồi mở lại đợi 5s m..."
    },
    {
      "number": 204,
      "title": "bug: Lỗi UI",
      "state": "CLOSED",
      "author": {
        "login": "kaiserdevondo",
        "name": "Đỗ Quân"
      },
      "createdAt": "2026-11-24T09:26:48Z",
      "closedAt": "2026-11-27T14:24:44Z",
      "labels": [
        "bug"
      ],
      "body": "> **Trước khi mở issue:** Vui lòng kiểm tra bảng **[Tính năng & giới hạn (`docs/TINH_NANG.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/TINH_NANG.md)** và **[Lỗi đã biết (`docs/DA_BIET.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/DA_BIET.md)** để xem vấn đề đã được ghi nhận chưa.\n\n## Môi trường\n- **Hệ điều hành:** Windows 11 Pro for Workstations 26H2 build 26300.10075\n- **Phiên bản `ctdozlite`:** v0.1.3\n- **Chế độ chạy:** GUI (`--gui`)\n\n## Lỗi\n**I. App update t..."
    },
    {
      "number": 203,
      "title": "bug: Tắt thông báo nhóm chat (wintoes 10 22h2 build 19045, ctdozlite ver 0.1.3)",
      "state": "CLOSED",
      "author": {
        "login": "trashcan9292",
        "name": "sickerduck"
      },
      "createdAt": "2026-11-24T09:19:13Z",
      "closedAt": "2026-11-24T17:12:37Z",
      "labels": [
        "bug"
      ],
      "body": "group chat:\n<img width=\"514\" height=\"1282\" alt=\"image\" src=\"https://github.com/user-attachments/assets/679aa27e-c8b6-4f95-aa91-13d336f5ffff\" />\nuser bình thường: \n<img width=\"507\" height=\"233\" alt=\"image\" src=\"https://github.com/user-attachments/assets/43043068-815d-4873-98ad-c95f5cc23c6f\" />\n\nplot twist mà dev k muốn biết: tắt thông báo group trên app này xong qua app bên kia thì nhận là tắt thông báo rồi, và bên app này không nhận và thông báo ầm ầm, xong rồi tự nhiên đơ 1 hồi tắt mở lại thì a..."
    },
    {
      "number": 202,
      "title": "bug: Vẫn lỗi đồng bộ ở bản mới.",
      "state": "CLOSED",
      "author": {
        "login": "kaiserdevondo",
        "name": "Đỗ Quân"
      },
      "createdAt": "2026-11-24T05:27:19Z",
      "closedAt": "2026-12-03T12:55:35Z",
      "labels": [
        "bug"
      ],
      "body": "> **Trước khi mở issue:** Vui lòng kiểm tra bảng **[Tính năng & giới hạn (`docs/TINH_NANG.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/TINH_NANG.md)** và **[Lỗi đã biết (`docs/DA_BIET.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/DA_BIET.md)** để xem vấn đề đã được ghi nhận chưa.\n\n## Môi trường\n- **Hệ điều hành:** Windows 11 Pro for Workstations 26H2 build 26300.10075\n- **Phiên bản `ctdozlite`:** v0.1.3\n- **Chế độ chạy:** GUI (`--gui`)\n\n## Các bước tái hiện\n1. ..."
    },
    {
      "number": 201,
      "title": "bug: bản mới 0.1.3 vẫn bị lỗi đồng bộ tin nhắn ở lỗi -1 và chỉ chạy đến 70%",
      "state": "CLOSED",
      "author": {
        "login": "jaypham123",
        "name": "jaypham123"
      },
      "createdAt": "2026-11-23T15:00:20Z",
      "closedAt": "2026-11-30T18:23:44Z",
      "labels": [
        "bug"
      ],
      "body": "> **Trước khi mở issue:** Vui lòng kiểm tra bảng **[Tính năng & giới hạn (`docs/TINH_NANG.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/TINH_NANG.md)** và **[Lỗi đã biết (`docs/DA_BIET.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/DA_BIET.md)** để xem vấn đề đã được ghi nhận chưa.\n\n## Môi trường\n- **Hệ điều hành:** (ví dụ: Windows 11 26H2 / macOS 15.2 Apple Silicon / Ubuntu 24.04)\n- **Phiên bản `ctdozlite`:** (xem góc trên bên trái cửa sổ ứng dụng hoặc chạy `ctd..."
    },
    {
      "number": 200,
      "title": "bug: không đồng bộ được tin nhắn chỉ đừng ở 10%",
      "state": "CLOSED",
      "author": {
        "login": "jaypham123",
        "name": "jaypham123"
      },
      "createdAt": "2026-11-23T12:45:07Z",
      "closedAt": "2026-11-23T14:48:19Z",
      "labels": [
        "bug"
      ],
      "body": "> **Trước khi mở issue:** Vui lòng kiểm tra bảng **[Tính năng & giới hạn (`docs/TINH_NANG.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/TINH_NANG.md)** và **[Lỗi đã biết (`docs/DA_BIET.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/DA_BIET.md)** để xem vấn đề đã được ghi nhận chưa.\n\n## Môi trường\n- **Hệ điều hành:** (ví dụ: Windows 11 23H2 / macOS 15.2 Apple Silicon / Ubuntu 24.04)\n- **Phiên bản `ctdozlite`:** (xem góc trên bên trái cửa sổ ứng dụng hoặc chạy `ctd..."
    },
    {
      "number": 199,
      "title": "bug: tắt thông báo bị lỗi ,",
      "state": "CLOSED",
      "author": {
        "login": "doulinggo2-lgtm",
        "name": "doulinggo2-lgtm"
      },
      "createdAt": "2026-11-23T06:12:49Z",
      "closedAt": "2026-11-23T12:03:45Z",
      "labels": [
        "bug"
      ],
      "body": "khi tắt thông báo nhóm thì ko tắt được ,đồng bộ tin nhắn cũng v"
    },
    {
      "number": 198,
      "title": "bug: App tải xong tắt đi nhưng không mở lại được",
      "state": "CLOSED",
      "author": {
        "login": "AndrewMANBYTE",
        "name": "AndrewMANBYTE"
      },
      "createdAt": "2026-11-22T15:09:24Z",
      "closedAt": "2026-12-03T12:55:39Z",
      "labels": [
        "bug"
      ],
      "body": "Ctdozlite vừa cài xong, lúc cài xong mở lên bình thường nhưng lúc thoát ra mở lại ko lên. Vào TaskMGR thấy ctdozlite lên xong lại tắt. Vào file root của ctdozlite, xoá session mới mở được. Hệ Điều Hành: Windows 11 Pro (Canary Build). Ctdozlite VER: v0.1.2"
    },
    {
      "number": 197,
      "title": "feature request: video",
      "state": "CLOSED",
      "author": {
        "login": "trashcan9292",
        "name": "sickerduck"
      },
      "createdAt": "2026-11-22T13:58:29Z",
      "closedAt": "2026-11-22T19:41:03Z",
      "labels": [
        "bug"
      ],
      "body": "tạ ơn nếu có ai đó làm tính năng kéo file video thì gửi dạng video chứ k phải dạng file"
    },
    {
      "number": 196,
      "title": "bug: Các Mini App gửi ảnh bị lỗi",
      "state": "CLOSED",
      "author": {
        "login": "KgamingVN1135",
        "name": "Kiett Vuu"
      },
      "createdAt": "2026-11-22T02:23:12Z",
      "closedAt": "2026-11-23T12:04:01Z",
      "labels": [
        "bug"
      ],
      "body": "<img width=\"376\" height=\"106\" alt=\"Screenshot 2026-11-22 091813\" src=\"https://github.com/user-attachments/assets/7ca32a64-1721-43ea-a975-70271a2620cc\" />\n\n## Môi trường\n- **Hệ điều hành:** Windows 10 Pro 22h2\n- **Phiên bản `ctdozlite`:** Native v0.1.2\n- **Chế độ chạy:** \n\n## Các bước tái hiện\n1. Chọn vào các tin nhắn của Mini App (vd:Wintel, VIB,...)\n\n"
    },
    {
      "number": 195,
      "title": "bug: giao diện",
      "state": "CLOSED",
      "author": {
        "login": "Trinity030-dev",
        "name": "Trinity030-dev"
      },
      "createdAt": "2026-11-21T04:48:35Z",
      "closedAt": "2026-11-22T19:22:57Z",
      "labels": [
        "bug"
      ],
      "body": "win 11 26h2 bug giao diện \n\n<img width=\"682\" height=\"92\" alt=\"image\" src=\"https://github.com/user-attachments/assets/9137408f-0b06-4973-be6f-855c6dadf6b0\" />"
    },
    {
      "number": 183,
      "title": "bug: lượng RAM sử dụng vẫn khá cao so với bản Zalo Desktop chính thức, ứng dụng tự động bị tắt (chưa rõ nguyên nhân). Kèm một số trải nghiệm UX",
      "state": "CLOSED",
      "author": {
        "login": "BuiTrungKien333",
        "name": "Bùi Trung Kiên"
      },
      "createdAt": "2026-11-18T07:34:37Z",
      "closedAt": "2026-11-23T12:49:13Z",
      "labels": [
        "bug"
      ],
      "body": "<img width=\"1099\" height=\"196\" alt=\"image\" src=\"https://github.com/user-attachments/assets/e69c2fdd-5f67-4104-8f8b-54545448f84e\" />\n\n<img width=\"987\" height=\"139\" alt=\"image\" src=\"https://github.com/user-attachments/assets/e15f2bc1-6a5c-4483-a262-a91f2039fc41\" />\n\n<img width=\"365\" height=\"80\" alt=\"image\" src=\"https://github.com/user-attachments/assets/8cad3577-246e-4cad-b80b-e0bae2bbc20c\" />\n\nUX: bộ gõ phím tiếng việt trên bản windown còn khá chậm và đơ nhẹ, nên bỏ phần bôi đen khi gõ tiếng việt..."
    },
    {
      "number": 164,
      "title": "bug: tat thong bao ca nhan, nhom",
      "state": "CLOSED",
      "author": {
        "login": "uchihasuke755-arch",
        "name": "uchihasuke755-arch"
      },
      "createdAt": "2026-11-17T03:24:32Z",
      "closedAt": "2026-11-22T19:13:26Z",
      "labels": [
        "bug"
      ],
      "body": "> **Trước khi mở issue:** Vui lòng kiểm tra bảng **[Tính năng & giới hạn (`docs/TINH_NANG.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/TINH_NANG.md)** và **[Lỗi đã biết (`docs/DA_BIET.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/DA_BIET.md)** để xem vấn đề đã được ghi nhận chưa.\n\n## Môi trường\n- **Hệ điều hành: Windows 11 23H2)\n- **Phiên bản `ctdozlite`:** native v0.1.2\n- **Chế độ chạy:** em cài bản: 'ctdozlite-0.1.2-setup-windows-x86_64'\n\n## Các bước tái hiện..."
    },
    {
      "number": 160,
      "title": "bug: âm thanh chất lượng thấp hơn zalo bản thường",
      "state": "OPEN",
      "author": {
        "login": "hmk-25",
        "name": "hmk-25"
      },
      "createdAt": "2026-11-16T13:24:03Z",
      "closedAt": null,
      "labels": [
        "bug"
      ],
      "body": ""
    },
    {
      "number": 158,
      "title": "Fix lại giao diện",
      "state": "CLOSED",
      "author": {
        "login": "kaiserdevondo",
        "name": "Đỗ Quân"
      },
      "createdAt": "2026-11-16T08:04:34Z",
      "closedAt": "2026-11-22T19:11:36Z",
      "labels": [],
      "body": "### Summary\n\nGiao diện nhiều chỗ chưa tối ưu, gây khó đọc,...\n\n<img width=\"1919\" height=\"1001\" alt=\"image\" src=\"https://github.com/user-attachments/assets/809ca771-2c61-4474-b981-4615cb7de511\" />\n\n<img width=\"335\" height=\"787\" alt=\"image\" src=\"https://github.com/user-attachments/assets/7a0e371c-3c3c-4564-a69b-2950e0c4b4a0\" />\n\n### Proposal\n\nChỉnh lại giao diện 1 chút cho phù hợp.Nhất là menu biểu tượng cảm xúc. Với danh sách thành viên, dev nên cho nút scale danh sách ra để xem dễ hơn.\n"
    },
    {
      "number": 157,
      "title": "Thêm mã khoá bảo mật để có thể khoá Zalo tránh đọc lén. ( Mong dev đọc kĩ đừng vội cho đề xuất trùng lặp )",
      "state": "CLOSED",
      "author": {
        "login": "kaiserdevondo",
        "name": "Đỗ Quân"
      },
      "createdAt": "2026-11-16T07:46:33Z",
      "closedAt": "2026-11-27T14:24:34Z",
      "labels": [],
      "body": "### Summary\n\nThêm mã khoá bảo mật để có thể khoá Zalo tránh đọc lén.\n\n### Proposal\n\nĐã có 1 người dùng đề xuất tính năng này #110 ,mong dev sẽ thực hiện theo bạn ấy .Nhưng tôi muốn tính năng này thuận tiện hơn Zalo, đó là đóng cửa sổ app là nó tự khoá luôn thay vì phải thêm 1 thao tác như Zalo gốc.\n\n### Evidence\n\n- Evidence / capture:\n- Observed error_code:\n\n\n### Context\n\n- ADR / RFC: None\n- Alternatives considered:\n"
    },
    {
      "number": 156,
      "title": "bug: Tường nhà/Nhật kí bạn bè",
      "state": "CLOSED",
      "author": {
        "login": "kaiserdevondo",
        "name": "Đỗ Quân"
      },
      "createdAt": "2026-11-16T07:38:10Z",
      "closedAt": "2026-11-27T14:24:48Z",
      "labels": [
        "bug"
      ],
      "body": "> **Trước khi mở issue:** Vui lòng kiểm tra bảng **[Tính năng & giới hạn (`docs/TINH_NANG.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/TINH_NANG.md)** và **[Lỗi đã biết (`docs/DA_BIET.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/DA_BIET.md)** để xem vấn đề đã được ghi nhận chưa.\n\n## Môi trường\n- **Hệ điều hành:** Windows 11 Pro for Workstations 26H2 build 26300.9974\n- **Phiên bản `ctdozlite`:** v0.1.2\n- **Chế độ chạy:** GUI (`--gui`)\n\n## Các bước tái hiện\n1. V..."
    },
    {
      "number": 155,
      "title": "bug: Không đồng bộ được tin nhắn.",
      "state": "CLOSED",
      "author": {
        "login": "kaiserdevondo",
        "name": "Đỗ Quân"
      },
      "createdAt": "2026-11-16T07:31:26Z",
      "closedAt": "2026-11-23T14:48:15Z",
      "labels": [
        "bug"
      ],
      "body": "> **Trước khi mở issue:** Vui lòng kiểm tra bảng **[Tính năng & giới hạn (`docs/TINH_NANG.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/TINH_NANG.md)** và **[Lỗi đã biết (`docs/DA_BIET.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/DA_BIET.md)** để xem vấn đề đã được ghi nhận chưa.\n\n## Môi trường\n- **Hệ điều hành:** Windows 11 Pro for Workstations 26H2 build 26300.9974\n- **Phiên bản `ctdozlite`:** v0.1.2\n- **Chế độ chạy:** GUI (`--gui`)\n\n## Các bước tái hiện\n1. V..."
    },
    {
      "number": 151,
      "title": "fix(net): Sửa lỗi gửi yêu cầu đồng bộ Sync V2 về điện thoại và đường dẫn log trên Windows",
      "state": "CLOSED",
      "author": {
        "login": "nguyenhoclaptrinh",
        "name": "Nguyen Truong"
      },
      "createdAt": "2026-11-15T05:54:07Z",
      "closedAt": "2026-11-15T09:22:10Z",
      "labels": [],
      "body": "Yêu cầu đồng bộ tin nhắn Sync V2 không hiển thị thông báo trên điện thoại\n\n## Tái hiện\n1. Vào Cài đặt, chọn tab Đồng bộ tin nhắn.\n2. Bấm 'Bắt đầu đồng bộ'.\n3. Zalo trên điện thoại không hiện popup xác nhận đồng bộ; giao diện dừng ở 10% và báo hết thời gian chờ sau 90 giây.\n\n## Nguyên nhân\n- `request_phone_sync_v2_http` tại `src/chat.rs:8867` gửi danh sách phân vùng lớn qua query string của HTTP GET, vượt giới hạn độ dài URL (lỗi HTTP 414).\n- `src/logger.rs:154` ghi log đồng bộ vào `/tmp/sync_deb..."
    },
    {
      "number": 150,
      "title": "fix(ui): Triệt tiêu hiện tượng nháy cửa sổ console khi tải thumbnail media trên Windows",
      "state": "CLOSED",
      "author": {
        "login": "nguyenhoclaptrinh",
        "name": "Nguyen Truong"
      },
      "createdAt": "2026-11-15T05:53:53Z",
      "closedAt": "2026-11-15T09:24:24Z",
      "labels": [],
      "body": "Hiện tượng nháy cửa sổ console khi duyệt tin nhắn nhóm trên Windows\n\n## Tái hiện\n1. Mở 'Cloud của tôi' hoặc bất kỳ cuộc trò chuyện nào.\n2. Bấm vào một nhóm có tin nhắn video hoặc sticker động.\n3. Xuất hiện cửa sổ conhost.exe / cmd.exe màu đen nháy lên trong khoảng 100ms rồi biến mất khi trích xuất thumbnail.\n\n## Nguyên nhân\nHàm `extract_first_video_frame` tại `src/gui/worker.rs:4938` gọi `ffmpeg` thiếu cờ `CREATE_NO_WINDOW` (`0x0800_0000`).\n\n## Tiêu chí nghiệm thu\n- Không còn nháy cửa sổ cmd khi..."
    },
    {
      "number": 147,
      "title": "bug: Tính năng đồng bộ tin nhắn từ điện thoại bị lỗi không hoạt động",
      "state": "CLOSED",
      "author": {
        "login": "nguyenhoclaptrinh",
        "name": "Nguyen Truong"
      },
      "createdAt": "2026-11-13T13:34:04Z",
      "closedAt": "2026-11-15T02:33:54Z",
      "labels": [
        "bug"
      ],
      "body": "> **Trước khi mở issue:** Vui lòng kiểm tra bảng **[Tính năng & giới hạn (`docs/TINH_NANG.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/TINH_NANG.md)** và **[Lỗi đã biết (`docs/DA_BIET.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/DA_BIET.md)** để xem vấn đề đã được ghi nhận chưa.\n\n## Môi trường\n- **Hệ điều hành:** Windows 11 26H2 \n- **Phiên bản `ctdozlite`:** v0.1.1\n- **Chế độ chạy:** GUI\n\n## Các bước tái hiện\n1. Mở Zalo và đăng nhập mới\n2. Mở cài đặt\n3. Nhấn n..."
    },
    {
      "number": 146,
      "title": "bug: Fix tình trạng thông báo đã đọc hiện đi hiện lại",
      "state": "CLOSED",
      "author": {
        "login": "vudubai-2026",
        "name": "Tom"
      },
      "createdAt": "2026-11-13T10:11:32Z",
      "closedAt": "2026-11-15T02:34:18Z",
      "labels": [
        "bug"
      ],
      "body": "> **Trước khi mở issue:** Vui lòng kiểm tra bảng **[Tính năng & giới hạn (`docs/TINH_NANG.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/TINH_NANG.md)** và **[Lỗi đã biết (`docs/DA_BIET.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/DA_BIET.md)** để xem vấn đề đã được ghi nhận chưa.\n\n## Môi trường\n- **Hệ điều hành:** Arch Linux\n- **Phiên bản `ctdozlite`:** v0.1.1\n- **Chế độ chạy:** GUI\n\n## Các bước tái hiện\n1. Mở app\n2. Thông báo đọc r hiện lại\n\n## Kết quả thực tế..."
    },
    {
      "number": 141,
      "title": "regression: Mất tính năng chống thu hồi tin nhắn (Anti-Recall) ở bản cập nhật mới",
      "state": "CLOSED",
      "author": {
        "login": "Lean-Duong",
        "name": "Duong"
      },
      "createdAt": "2026-11-13T06:27:58Z",
      "closedAt": "2026-11-15T02:34:21Z",
      "labels": [],
      "body": "> **Trước khi mở issue:** Vui lòng kiểm tra bảng **[Tính năng & giới hạn (`docs/TINH_NANG.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/TINH_NANG.md)** và **[Lỗi đã biết (`docs/DA_BIET.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/DA_BIET.md)** để xem vấn đề đã được ghi nhận chưa.\n\n## Môi trường\n- **Hệ điều hành:** Windows 10 (bản 64-bit)\n- **Phiên bản `ctdozlite`:** bản cập nhật mới nhất (sau khi PR #78 được merge ngày 06/11/2026) — người dùng sẽ bổ sung số phi..."
    },
    {
      "number": 139,
      "title": "feat(install): Hỗ trợ AUR và FlatHub",
      "state": "CLOSED",
      "author": {
        "login": "Shigure-Ruiseki",
        "name": "Ruiseki"
      },
      "createdAt": "2026-11-13T03:31:31Z",
      "closedAt": "2026-12-01T03:05:20Z",
      "labels": [],
      "body": "### Summary\n\nCó thể tải và cập nhật ở Arch đơn giản và nhanh hơn.\n\n### Proposal\n\nNhư title.\n\n### Evidence\n\n- Evidence / capture:\n- Observed error_code:\n\n\n### Context\n\n- ADR / RFC: None\n- Alternatives considered:\n"
    },
    {
      "number": 138,
      "title": "bug: Chat chưa tag tên được, chưa ghim tin nhắn lên được, không xoá nhóm được, không thu hồi tin nhắn được, file chia sẻ đi người được chia sẻ sẽ không đọc được file",
      "state": "CLOSED",
      "author": {
        "login": "dinhhanh37k14-code",
        "name": "dinhhanh37k14-code"
      },
      "createdAt": "2026-11-13T03:21:46Z",
      "closedAt": "2026-12-03T12:55:42Z",
      "labels": [
        "bug"
      ],
      "body": "> **Trước khi mở issue:** Vui lòng kiểm tra bảng **[Tính năng & giới hạn (`docs/TINH_NANG.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/TINH_NANG.md)** và **[Lỗi đã biết (`docs/DA_BIET.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/DA_BIET.md)** để xem vấn đề đã được ghi nhận chưa.\n\n## Môi trường\n- **Hệ điều hành:** (ví dụ: Windows 11 23H2 / macOS 15.2 Apple Silicon / Ubuntu 24.04)\n- **Phiên bản `ctdozlite`:** (xem góc trên bên trái cửa sổ ứng dụng hoặc chạy `ctd..."
    },
    {
      "number": 135,
      "title": "bug: CPU 100%",
      "state": "CLOSED",
      "author": {
        "login": "waynenguyen2212",
        "name": "waynenguyen2212"
      },
      "createdAt": "2026-11-12T04:27:55Z",
      "closedAt": "2026-11-13T02:04:04Z",
      "labels": [
        "bug"
      ],
      "body": "<img width=\"670\" height=\"319\" alt=\"1K770360V_448BDM\" src=\"https://github.com/user-attachments/assets/01713b20-0f63-4167-8371-f4d9ddc02e20\" />\nBản 0.1.1 ăn CPU quá nhiều"
    },
    {
      "number": 133,
      "title": "feat(<scope>): <summary> bị lỗi UI khi active search",
      "state": "CLOSED",
      "author": {
        "login": "tinzisreal",
        "name": "Nguyen Huu Tung"
      },
      "createdAt": "2026-11-11T12:29:44Z",
      "closedAt": "2026-11-11T18:29:38Z",
      "labels": [],
      "body": "### Summary\n\n<img width=\"511\" height=\"82\" alt=\"image\" src=\"https://github.com/user-attachments/assets/3fd1052b-1595-41bd-be94-10c3d3b23729\" />\n\n### Proposal\n\nbị lỗi UI khi active search\n\n<img width=\"511\" height=\"82\" alt=\"image\" src=\"https://github.com/user-attachments/assets/1bad0f32-cde4-4990-a55e-2716c6cdb3c9\" />\n\n### Evidence\n\n- Evidence / capture:\n- Observed error_code:\n\n\n### Context\n\n- ADR / RFC: None\n- Alternatives considered:\n"
    },
    {
      "number": 131,
      "title": "bug(gui): avatar liên hệ/nhóm bị phóng to và cắt xén nội dung (chủ yếu avatar mặc định của Zalo)",
      "state": "CLOSED",
      "author": {
        "login": "Lean-Duong",
        "name": "Duong"
      },
      "createdAt": "2026-11-10T14:57:46Z",
      "closedAt": "2026-11-11T18:29:41Z",
      "labels": [],
      "body": "### Summary\r\n\r\nAvatar của liên hệ/nhóm trong danh sách hội thoại (sidebar trái) hiển thị bị **phóng to quá mức và cắt xén nội dung**: chỉ thấy phần giữa ảnh, phần xung quanh (mặt, logo, chữ, hoạ tiết) bị cắt mất.\r\n\r\n- Không xảy ra với tất cả avatar. Chủ yếu là **avatar mặc định của Zalo gốc**; đôi khi ảnh do người dùng tự tải lên cũng bị.\r\n- Hậu quả: không nhìn/nhận diện nhanh được nhóm của mình, danh sách hội thoại dài càng khó phân biệt.\r\n\r\nKỳ vọng: avatar hiển thị đủ nội dung và đúng tỉ lệ nh..."
    },
    {
      "number": 130,
      "title": "feat(auth): xác nhận trước khi đăng xuất và đăng nhập nhanh bằng tài khoản đã lưu (kiểu Facebook)",
      "state": "CLOSED",
      "author": {
        "login": "Lean-Duong",
        "name": "Duong"
      },
      "createdAt": "2026-11-10T14:46:12Z",
      "closedAt": "2026-11-11T18:29:44Z",
      "labels": [],
      "body": "### Summary\n\nHai vấn đề nằm cùng luồng đăng xuất / đăng nhập, nên gộp chung một issue:\n\n1. **Đăng xuất không có bước xác nhận.** Trong Cài đặt và menu hồ sơ, nút \"Đăng xuất tài khoản\" thực hiện ngay khi bấm một lần — cả 3 điểm vào đều đặt `do_logout = true` rồi gửi `WorkerCmd::Logout` luôn. Với trackpad hoặc màn hình cảm ứng, một cú chạm nhầm là phiên bị xoá ngay và phải quét lại mã QR.\n2. **Chưa có danh sách tài khoản đã lưu + đăng nhập nhanh.** Multi-account đã có sẵn (`accounts/<uin>.json`, `..."
    },
    {
      "number": 128,
      "title": "bug: lỗi hiển thị và đồng bộ",
      "state": "CLOSED",
      "author": {
        "login": "Dragon-pixel-archive",
        "name": "Dragon-pixel-archive"
      },
      "createdAt": "2026-11-09T06:35:24Z",
      "closedAt": "2026-11-11T18:29:47Z",
      "labels": [
        "bug"
      ],
      "body": "\n## Môi trường\n- **Hệ điều hành:** Windows 10\n- **Phiên bản `ctdozlite`:** v0.1.0\n- **Chế độ chạy:** app\n\n## Các bước tái hiện\n1. đăng nhập tài khoản\n2. mở cloud cá nhân\n3. mở tường nhà và nhật kí bạn bè\n4. chọn đồng bộ tin nhắn\n5. gửi tin nhắn từ tài khoản khác và thu hồi\n\n## Kết quả thực tế vs. kỳ vọng\n- **Thực tế:** \n- could cá nhân ko hiện tin nhắn văn bản, chỉ hiện thời gian\n- tường nhà và nhật kí bạn bè không hiện ảnh, chỉ hiện các skeleton, nếu mở link ảnh bằng trình duyệt ngoài thì vẫn t..."
    },
    {
      "number": 126,
      "title": "Preserve placeholder-like contact aliases across offline restarts",
      "state": "CLOSED",
      "author": {
        "login": "app/coderabbitai",
        "name": "app/coderabbitai"
      },
      "createdAt": "2026-11-09T03:15:36Z",
      "closedAt": "2026-11-11T18:29:50Z",
      "labels": [],
      "body": "## Summary\n\nContact aliases that resemble generated placeholders, such as `123` or `Nhóm học`, may not replace an older thread name in SQLite. If the thread cache is unavailable during an offline restart, the older name can be displayed.\n\n## Required change\n\nUpdate the thread persistence path in `src/store.rs` and related contact-name handling in `src/chat.rs` so that persistence can distinguish contact aliases from generated placeholders. Preserve the safeguard that prevents generated placehold..."
    },
    {
      "number": 123,
      "title": "bug:",
      "state": "CLOSED",
      "author": {
        "login": "ngthzuan",
        "name": "ngthzuan"
      },
      "createdAt": "2026-11-08T10:23:35Z",
      "closedAt": "2026-11-08T17:12:20Z",
      "labels": [
        "bug"
      ],
      "body": "<img width=\"1069\" height=\"750\" alt=\"Image\" src=\"https://github.com/user-attachments/assets/0622076e-0989-472c-ae3e-36d4f6ff17d2\" />\nBị như hình-=))\n"
    },
    {
      "number": 122,
      "title": "gửi lại thông báo cũ khi mở app",
      "state": "CLOSED",
      "author": {
        "login": "Trinity030-dev",
        "name": "Trinity030-dev"
      },
      "createdAt": "2026-11-08T06:51:39Z",
      "closedAt": "2026-11-08T17:00:36Z",
      "labels": [
        "bug"
      ],
      "body": "win 11 26h2\nLỗi gửi lại thông báo cũ khi mở lại app trên win.\nthông báo của tin nhắn đã đọc và cuộc gọi cũ cũng bị gửi lại"
    },
    {
      "number": 120,
      "title": "bug:",
      "state": "CLOSED",
      "author": {
        "login": "bao2222-hub",
        "name": "bao2222-hub"
      },
      "createdAt": "2026-11-08T02:04:45Z",
      "closedAt": "2026-11-08T17:07:41Z",
      "labels": [
        "bug"
      ],
      "body": "## Môi trường\n- **Hệ điều hành: Windows 11 26H2 Insider Preview (26340.9843)\n- **Phiên bản `ctdozlite`:** v 0.0.9 Latest\n- **Chế độ chạy:** GUI (`--gui`) \n\n## Các bước tái hiện\n1. nhấn vào đồng bộ tin nhắn trên điện thoại trên ctdozlite\n2. điện thoại nhận được yêu cầu đồng bộ tin nhắn\n3. app Zalo trên điện thoại crash ngay khi nhấn \"đồng bộ ngay\"\n\n## Kết quả thực tế vs. kỳ vọng\n- **Thực tế:** Ctdozlite treo hoặc không đồng bộ được tin nhắn\n- **Kỳ vọng:** đồng bộ được tin nhắn\n\n## Log (`--dev`)\nt..."
    },
    {
      "number": 119,
      "title": "Lỗi đã đọc tin nhắn rồi nhưng vẫn còn báo chưa đọc",
      "state": "CLOSED",
      "author": {
        "login": "Trinity030-dev",
        "name": "Trinity030-dev"
      },
      "createdAt": "2026-11-08T00:08:19Z",
      "closedAt": "2026-11-08T12:41:39Z",
      "labels": [
        "bug"
      ],
      "body": "<img width=\"122\" height=\"789\" alt=\"Image\" src=\"https://github.com/user-attachments/assets/080cae27-8a60-48ac-9efe-445da72b3c58\" /> đã đọc tin nhưng khi mở app vô lại các dấu chọn báo tin nhắn không biến mất mà vẫn hiện như cũ\n"
    },
    {
      "number": 118,
      "title": "lỗi không hiển thị ảnh mà hiện link trong tin nhắn gửi",
      "state": "CLOSED",
      "author": {
        "login": "Trinity030-dev",
        "name": "Trinity030-dev"
      },
      "createdAt": "2026-11-08T00:06:46Z",
      "closedAt": "2026-11-08T13:04:56Z",
      "labels": [
        "bug"
      ],
      "body": "<img width=\"691\" height=\"367\" alt=\"Image\" src=\"https://github.com/user-attachments/assets/13be682e-d722-4d09-811c-1f02e487e69d\" />\nlỗi không hiển thị ảnh mà hiện link trong tin nhắn gửi"
    },
    {
      "number": 117,
      "title": "bug:",
      "state": "CLOSED",
      "author": {
        "login": "Trinity030-dev",
        "name": "Trinity030-dev"
      },
      "createdAt": "2026-11-08T00:04:30Z",
      "closedAt": "2026-11-08T00:07:25Z",
      "labels": [
        "bug"
      ],
      "body": "win 26h2 win 11\nbug tin nhắn đọc rồi nhưng khi vào lại vẫn hiện số đỏ bên phải hộp tin nhắn \nCác tin nhắn group đọc hết vẫn hiện số đỏ báo tin nhắn mới kế bên như cũ gây nhầm lẫn cho người sử dụng"
    },
    {
      "number": 116,
      "title": "bug: Đồng bộ tin nhắn điện thoại thất bại do đường dẫn WASM bị hardcode trong sync_v2_helper.js",
      "state": "CLOSED",
      "author": {
        "login": "nguyenvanhuy0612",
        "name": "Nguyen Van Huy"
      },
      "createdAt": "2026-11-07T08:14:13Z",
      "closedAt": "2026-11-08T13:05:00Z",
      "labels": [],
      "body": "## Môi trường\n- **Hệ điều hành:** Windows 11 (x86_64)\n- **Phiên bản `ctdozlite`:** v0.0.8 (bản portable phát hành sẵn)\n- **Chế độ chạy:** GUI (`--gui --dev`)\n- **Môi trường phụ trợ:** Node.js v26.13.0\n\n## Tóm tắt lỗi\nKhi thực hiện tính năng \"Đồng bộ tin nhắn từ điện thoại ngay\" (`WorkerCmd::SyncPhoneMessages`), điện thoại có nhận được thông báo và người dùng đã bấm xác nhận đồng bộ, tuy nhiên phía client PC không thể giải mã và không kéo được tin nhắn về `zalo_history.db`.\n\nKhi kiểm tra luồng xử..."
    },
    {
      "number": 115,
      "title": "bug: TUI trên ubuntu server 22.04.5 LTS không đồng bộ được danh sách tin nhắn",
      "state": "CLOSED",
      "author": {
        "login": "lttkiet",
        "name": "lk"
      },
      "createdAt": "2026-11-07T03:00:19Z",
      "closedAt": "2026-11-11T18:29:53Z",
      "labels": [
        "bug"
      ],
      "body": "## Môi trường\n- **Hệ điều hành:** Ubuntu server 24.04.5 LTS headless\n- **Phiên bản `ctdozlite`:** v0.0.8\n- **Chế độ chạy:** TUI\n\n## Các bước tái hiện\n1. Chạy ctdozlite TUI `ctdozlite --tui --qr`\n2. Đăng nhập qua qr, xác nhận đăng nhập\n\n## Kết quả thực tế vs. kỳ vọng\n- **Thực tế:** App báo đăng nhập thành công, giao diện chính hiện lên nhưng không có tin nhắn, không có danh sách tin nhắn.\n- **Kỳ vọng:** App tải được danh sách tin nhắn và nội dung tin nhắn\n\n## Log (`--dev`)\nChạy lại với `ctdozlite..."
    },
    {
      "number": 112,
      "title": "bug: Gõ tiếng việt trên debian 13 kde wayland",
      "state": "CLOSED",
      "author": {
        "login": "timaivn",
        "name": "TìmAI"
      },
      "createdAt": "2026-11-06T14:50:49Z",
      "closedAt": "2026-11-11T18:29:56Z",
      "labels": [
        "bug"
      ],
      "body": "> **Trước khi mở issue:** Vui lòng kiểm tra bảng **[Tính năng & giới hạn (`docs/TINH_NANG.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/TINH_NANG.md)** và **[Lỗi đã biết (`docs/DA_BIET.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/DA_BIET.md)** để xem vấn đề đã được ghi nhận chưa.\n\n## Môi trường\n- **Hệ điều hành:** : Debian 13 Trixie Wayland\n- **Phiên bản `ctdozlite`:** (xem góc trên bên trái cửa sổ ứng dụng hoặc chạy `ctdozlite --version`)\n- **Chế độ chạy:** GU..."
    },
    {
      "number": 111,
      "title": "bug: Link không xuất hiện trong tin nhắn",
      "state": "CLOSED",
      "author": {
        "login": "fouze555",
        "name": "fouze555"
      },
      "createdAt": "2026-11-06T06:35:04Z",
      "closedAt": "2026-11-08T13:04:53Z",
      "labels": [
        "bug"
      ],
      "body": "## Môi trường\n- **Hệ điều hành:** (ví dụ: Windows 11 24H2 LTSC\n- **Phiên bản `ctdozlite`:** v0.07\n- **Chế độ chạy:** GUI (`--gui`) \n\n## Các bước tái hiện\n1. Gửi đường link một trang web bất kỳ\n2. Zalo tự tạo thumbnail cho đường link\n3. Chỉ hiện lên và mở được thumbnail như ảnh chứ không thấy được đường link\n\n## Kết quả thực tế vs. kỳ vọng\n- **Thực tế:** Chỉ thấy được thumbnail và mở lên như ảnh\n- **Kỳ vọng:** Thấy được đường link và có thể click vào\n\n\n"
    },
    {
      "number": 110,
      "title": "feat(<scope>): <summary>Thêm mã khoá Zalo để mục đích riêng tư hơn (có thể 4 chữ số hoặc custom lên)",
      "state": "CLOSED",
      "author": {
        "login": "LKW1989-kw",
        "name": "Penguinitty"
      },
      "createdAt": "2026-11-06T03:51:30Z",
      "closedAt": "2026-11-27T14:24:31Z",
      "labels": [],
      "body": "### Summary\n\nTrong zalo PC có 1 chức năng về privacy khoá zalo bằng mặt mã 4 số và shortcut Ctrl + L để khoá nhanh zalo và nhập mk 4 số dc cài sẵn để truy cập vào zalo \n\n### Proposal\n\n.\n\n### Evidence\n\n- Evidence / capture:\n- Observed error_code:\n\n\n### Context\n\n- ADR / RFC: None\n- Alternatives considered:\n"
    },
    {
      "number": 109,
      "title": "bug: tin nhắn người khác gửi chữ bị giật",
      "state": "CLOSED",
      "author": {
        "login": "Trinity030-dev",
        "name": "Trinity030-dev"
      },
      "createdAt": "2026-11-06T00:24:26Z",
      "closedAt": "2026-11-15T18:11:06Z",
      "labels": [
        "bug"
      ],
      "body": "win 11 26h2 \nv0.0.8\nMở app lên thì một số chữ trong chat cá nhân bị giật khung hình nhòe chữ\n"
    },
    {
      "number": 108,
      "title": "bug: Không đồng bộ đc tin nhăn ở phiên bản mới nhất",
      "state": "CLOSED",
      "author": {
        "login": "clockertron",
        "name": "clockertron"
      },
      "createdAt": "2026-11-05T15:06:44Z",
      "closedAt": "2026-11-08T17:07:45Z",
      "labels": [
        "bug"
      ],
      "body": "## Môi trường\n-Hệ điều hành: Windows 10 IoT Enterprise LTSC 2021\n-Phiên bản `ctdozlite`: 0.0.8\n-Chế độ chạy GUI\n\n## Các bước tái hiện\n1. Bấm đồng bộ trong zlite\n2. Điện thoại báo về \n3. Bấm đồng bộ mà bên PC thì ko có đồng bộ dcd\n"
    },
    {
      "number": 107,
      "title": "bug: Không mở/xem được link trên Windows 10",
      "state": "CLOSED",
      "author": {
        "login": "SanRocKk2005",
        "name": "SRKK"
      },
      "createdAt": "2026-11-05T13:07:52Z",
      "closedAt": "2026-11-11T18:29:58Z",
      "labels": [
        "bug"
      ],
      "body": "> **Trước khi mở issue:** Tôi đã kiểm tra danh sách tính năng và lỗi đã biết.\n\n## Môi trường\n- **Hệ điều hành:** Windows 10\n- **Phiên bản `ctdozlite`:** 0.0.8\n- **Chế độ chạy:** GUI (`--gui`)\n\n## Các bước tái hiện\n1. Mở ứng dụng `ctdozlite` trên Windows 10.\n2. Gửi một đường dẫn (link) trong cửa sổ hội thoại.\n3. Nhấp vào đường dẫn đã gửi để mở hoặc xem.\n\n## Kết quả thực tế vs. kỳ vọng\n- **Thực tế:** Nhấp vào link không có phản hồi, link không thể xem/mở được trong trình duyệt.\n- **Kỳ vọng:** Khi ..."
    },
    {
      "number": 106,
      "title": "bug: Không đổi được thư mục lưu dữ liệu",
      "state": "CLOSED",
      "author": {
        "login": "LeCmnGend",
        "name": "LeCmnGend"
      },
      "createdAt": "2026-11-05T08:41:47Z",
      "closedAt": "2026-11-11T18:30:01Z",
      "labels": [
        "bug"
      ],
      "body": "> **Trước khi mở issue:** Vui lòng kiểm tra bảng **[Tính năng & giới hạn (`docs/TINH_NANG.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/TINH_NANG.md)** và **[Lỗi đã biết (`docs/DA_BIET.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/DA_BIET.md)** để xem vấn đề đã được ghi nhận chưa.\n\n## Môi trường\n- **Hệ điều hành:** (ví dụ: Windows 11 23H2 / macOS 15.2 Apple Silicon / Ubuntu 24.04)\n- **Phiên bản `ctdozlite`:** (xem góc trên bên trái cửa sổ ứng dụng hoặc chạy `ctd..."
    },
    {
      "number": 103,
      "title": "bug: Lỗi đa tài khoản",
      "state": "CLOSED",
      "author": {
        "login": "vietsonbui",
        "name": "Bùi Việt Sơn"
      },
      "createdAt": "2026-11-05T03:54:20Z",
      "closedAt": "2026-11-11T18:30:06Z",
      "labels": [
        "bug"
      ],
      "body": "> **Trước khi mở issue:** Vui lòng kiểm tra bảng **[Tính năng & giới hạn (`docs/TINH_NANG.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/TINH_NANG.md)** và **[Lỗi đã biết (`docs/DA_BIET.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/DA_BIET.md)** để xem vấn đề đã được ghi nhận chưa.\n\n## Môi trường\n- **Hệ điều hành:**Windows 11 26H2\n- **Phiên bản `ctdozlite`:** 0.0.8\n- **Chế độ chạy:** GUI\n\n## Các bước tái hiện\n1. Cài đặt\n2. Tài khoản\n3. Đa tài khoản\n4. Không thêm ..."
    },
    {
      "number": 102,
      "title": "bug: Không xem video được trực tiếp trong tin nhắn",
      "state": "CLOSED",
      "author": {
        "login": "UhhhhOkayyyy",
        "name": "UhhhhOkayyyy"
      },
      "createdAt": "2026-11-05T03:01:04Z",
      "closedAt": "2026-11-11T18:30:09Z",
      "labels": [
        "bug"
      ],
      "body": "\n## Môi trường\n- **Hệ điều hành:** Windows 10 \n- **Phiên bản `ctdozlite`:** ctdozlite-0.0.8-setup-windows-x86_64.exe\n\n\nHi ad, mình thấy người khác gởi video nhưng mình ko bấm xem được, bấm nó tải file về máy tính nhưng cũng ko mở thư mục chứa file nên mình mất công tìm kiếm nữa. Nhờ bạn fix với ạ. Cảm ơn bạn. \n<img width=\"634\" height=\"1025\" alt=\"Image\" src=\"https://github.com/user-attachments/assets/916fdb2f-49e9-4eb9-93f3-cea479d25735\" />\n\nKhi tải xong file bị mã hóa cũng ko mở được ạ\n\n<img wid..."
    },
    {
      "number": 101,
      "title": "Bug: Không gõ được tiếng Việt",
      "state": "CLOSED",
      "author": {
        "login": "baodinhgia2011github",
        "name": "baodinhgia2011github"
      },
      "createdAt": "2026-11-05T02:41:10Z",
      "closedAt": "2026-11-11T18:30:12Z",
      "labels": [],
      "body": "### Summary\n\nKhi sử dụng Zalo Rust GUI, không thể trò chuyện qua thanh chat hoặc tìm kiếm tên người dùng bằng tiếng Việt\n\n### Reproduction\n\n1. Mở ctdozlite\n2. Chạy Unikey bằng fcitx5\n3. Gõ trò chuyện vào thanh chat và tìm kiếm người dùng\n\n\n### Area\n\nauth\n\n### Server error_code (if any)\n\n_No response_\n\n### Environment\n\n- OS / Version: Arch Linux x86_64 6.18.55-1-lts\n- ctdozlite version: v0.0.8\n- Interface: GUI\n- Logs (redacted): None\n\n\n### Secret check\n\n- [x] I confirm no session tokens, cookies,..."
    },
    {
      "number": 100,
      "title": "bug: trên mac chip apple , lỗi không đồng bộ tin nhắn được",
      "state": "CLOSED",
      "author": {
        "login": "lebad280324",
        "name": "Lê Bá Dũng"
      },
      "createdAt": "2026-11-05T01:23:19Z",
      "closedAt": "2026-11-08T17:07:47Z",
      "labels": [
        "bug"
      ],
      "body": "> **Trước khi mở issue:** Vui lòng kiểm tra bảng **[Tính năng & giới hạn (`docs/TINH_NANG.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/TINH_NANG.md)** và **[Lỗi đã biết (`docs/DA_BIET.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/DA_BIET.md)** để xem vấn đề đã được ghi nhận chưa.\n\n## Môi trường\n- **Hệ điều hành:** (ví dụ: Windows 11 23H2 / macOS 15.2 Apple Silicon / Ubuntu 24.04)\n- **Phiên bản `ctdozlite`:** (xem góc trên bên trái cửa sổ ứng dụng hoặc chạy `ctd..."
    },
    {
      "number": 98,
      "title": "Lỗi hiện tại là không trả lời tin nhắn chỉ định , không thả hiệu ứng được cho tin nhắn , âm thanh thông báo của app vẫn chưa có và chưa thấy nổi thông báo mới khi người khác nhắn tin cần ưu tiên hoàn thiện các tính năng thông báo trước",
      "state": "CLOSED",
      "author": {
        "login": "phamducit2005-bot",
        "name": "phamducit2005-bot"
      },
      "createdAt": "2026-11-04T18:26:59Z",
      "closedAt": "2026-11-07T19:06:15Z",
      "labels": [
        "bug"
      ],
      "body": "> **Trước khi mở issue:** Vui lòng kiểm tra bảng **[Tính năng & giới hạn (`docs/TINH_NANG.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/TINH_NANG.md)** và **[Lỗi đã biết (`docs/DA_BIET.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/DA_BIET.md)** để xem vấn đề đã được ghi nhận chưa.\n\n## Môi trường\n- **Hệ điều hành:** (ví dụ: Windows 11 23H2 / macOS 15.2 Apple Silicon / Ubuntu 24.04)\n- **Phiên bản `ctdozlite`:** (xem góc trên bên trái cửa sổ ứng dụng hoặc chạy `ctd..."
    },
    {
      "number": 95,
      "title": "bug: Đồng bộ thành công nhưng không tải được nội dung tin nhắn (openSUSE)(GUI)",
      "state": "CLOSED",
      "author": {
        "login": "lttkiet",
        "name": "lk"
      },
      "createdAt": "2026-11-04T12:54:43Z",
      "closedAt": "2026-11-04T15:39:02Z",
      "labels": [
        "bug"
      ],
      "body": "## Môi trường\n- **Hệ điều hành:** openSUSE Tumbleweed 20261102\n- **Phiên bản `ctdozlite`:** 0.0.7\n- **Chế độ chạy:** GUI (`--gui`)\n\n## Các bước tái hiện\n1. Chạy ctdozlite\n2. Đăng nhập bằng mã QR\n3. Bấm đồng bộ tin nhắn tại màn hình chính hoặc qua tab đồng bộ trong menu cài đặt\n\n## Kết quả thực tế vs. kỳ vọng\n- **Thực tế:** App hiện thông báo đồng bộ thành công, lấy được danh sách nhóm và người đã có tin nhắn, nhưng không hiển thị nội dung tin nhắn. \n> [!NOTE]\n> App vẫn lấy được nội dung trong ph..."
    },
    {
      "number": 94,
      "title": "bug: Không tạo được reminder hẹn giờ, không có âm thanh tin nhắn mới, không thả icon được, không sync tin nhắn được",
      "state": "CLOSED",
      "author": {
        "login": "UhhhhOkayyyy",
        "name": "UhhhhOkayyyy"
      },
      "createdAt": "2026-11-04T09:40:43Z",
      "closedAt": "2026-11-07T19:06:17Z",
      "labels": [
        "bug"
      ],
      "body": "> **Trước khi mở issue:** Vui lòng kiểm tra bảng **[Tính năng & giới hạn (`docs/TINH_NANG.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/TINH_NANG.md)** và **[Lỗi đã biết (`docs/DA_BIET.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/DA_BIET.md)** để xem vấn đề đã được ghi nhận chưa.\n\n## Môi trường\n- **Hệ điều hành:**  macos 26.7 + Windows 10 \n- **Phiên bản `ctdozlite`:** ctdozlite-0.0.7 \n\nHi bạn, Cảm ơn bạn đã tạo app này, rất hữu ích cho mình cần đăng nhập zalo t..."
    },
    {
      "number": 91,
      "title": "bug: Changing the languages the saved download file address problem and the sync message future doesn't seems to work",
      "state": "CLOSED",
      "author": {
        "login": "Lexus101987",
        "name": "Lexus101987"
      },
      "createdAt": "2026-11-04T06:31:12Z",
      "closedAt": "2026-11-08T17:07:50Z",
      "labels": [
        "bug"
      ],
      "body": "change the languages the saved download address is try to choose a file instead of a folder and although I selected english it still in the vietnamese interface without any button to make the change however the setting still remain in english even after restart and well the message sync future doesn't work at all although some new message of today still recived but the old messages on my personal phone don't And beside that hope you also reduce the annoying amount of notifications that show up i..."
    },
    {
      "number": 89,
      "title": "bug: tag tên người sử dụng @ không hoạt động",
      "state": "CLOSED",
      "author": {
        "login": "cuongdm75",
        "name": "cuongdm75"
      },
      "createdAt": "2026-11-04T04:23:46Z",
      "closedAt": "2026-11-06T16:04:47Z",
      "labels": [
        "bug"
      ],
      "body": "## Môi trường\n- **Hệ điều hành:** Windows 11 23H2\n- **Phiên bản `ctdozlite`:** v0.0.7\n- **Chế độ chạy:** GUI\n\n## Các bước tái hiện\n1. mở app\n2. vào một group bất kỳ\n3. nhấn @ để kiểm tra, list tên người không hiện ra, cũng không có đề xuất người trong group\n\n## Kết quả thực tế vs. kỳ vọng\n- **Thực tế:** Không sử dụng được tag @name\n- **Kỳ vọng:** Sử dụng được\n\n## Log (`--dev`)\nChạy lại với `ctdozlite --gui --dev` và dán đoạn log liên quan tại đây (nhớ xoá thông tin nhạy cảm / cookie nếu có):\n```..."
    },
    {
      "number": 88,
      "title": "feat(<scope>): <summary>Cho phép đổi font chữ của giao diện",
      "state": "CLOSED",
      "author": {
        "login": "cuongdm75",
        "name": "cuongdm75"
      },
      "createdAt": "2026-11-04T04:21:04Z",
      "closedAt": "2026-11-11T18:30:15Z",
      "labels": [],
      "body": "### Summary\n\ngiao diện hiện tại không thể đổi được font chữ trên windows 64\n\n### Proposal\n\nĐiều chỉnh trong setting của app thay vì sửa đổi json\n\n### Evidence\n\n- Evidence / capture:\n- Observed error_code:\n\n\n### Context\n\n- ADR / RFC: None\n- Alternatives considered:\n"
    },
    {
      "number": 87,
      "title": "bug: Lỗi đồng bộ tin nhắn, đồng bộ trạng thái GHIM TIN NHẮN trên Zalo",
      "state": "CLOSED",
      "author": {
        "login": "ubuntu2310fake",
        "name": "Truong Thanh Hieu"
      },
      "createdAt": "2026-11-04T04:20:09Z",
      "closedAt": "2026-11-08T17:07:53Z",
      "labels": [
        "bug"
      ],
      "body": "> **Trước khi mở issue:** Vui lòng kiểm tra bảng **[Tính năng & giới hạn (`docs/TINH_NANG.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/TINH_NANG.md)** và **[Lỗi đã biết (`docs/DA_BIET.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/DA_BIET.md)** để xem vấn đề đã được ghi nhận chưa.\n\n## Môi trường\n- **Hệ điều hành:** Fedora Linux 44\n- **Phiên bản `ctdozlite`:** Native 0.0.7\n- **Chế độ chạy:** GUI\n\n## Các bước tái hiện\n1. Đăng nhập Zalo\n2. Chọn đồng bộ tin nhắn\n\n##..."
    },
    {
      "number": 86,
      "title": "bug: Lỗi ko có icon dưới thanh dock trong ubuntu 26.04, ko đồng bộ đc tin nhắn vs điện thoại. Ko tương thích với bộ gõ ngó sen (gõ bị mất chữ tiếng Việt",
      "state": "CLOSED",
      "author": {
        "login": "toilinh237",
        "name": "toilinh237"
      },
      "createdAt": "2026-11-04T03:18:28Z",
      "closedAt": "2026-11-08T17:07:56Z",
      "labels": [
        "bug"
      ],
      "body": "> **Trước khi mở issue:** Vui lòng kiểm tra bảng **[Tính năng & giới hạn (`docs/TINH_NANG.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/TINH_NANG.md)** và **[Lỗi đã biết (`docs/DA_BIET.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/DA_BIET.md)** để xem vấn đề đã được ghi nhận chưa.\n\n## Môi trường\n- **Hệ điều hành:** Ubuntu 26.04 Gnome 50\n- **Phiên bản `ctdozlite`: Native v0.0.7\n- **Chế độ chạy:** GUI \n"
    },
    {
      "number": 84,
      "title": "feat(<scope>): <summary> Nên thêm nút Auto-Scroll button để xuống tin nhắn mới nhất, và hay bị flick khi ấn vào cuộc hội thoại có tin nhắn mới",
      "state": "CLOSED",
      "author": {
        "login": "tinzisreal",
        "name": "Nguyen Huu Tung"
      },
      "createdAt": "2026-11-04T02:59:29Z",
      "closedAt": "2026-11-04T15:53:31Z",
      "labels": [],
      "body": "### Summary\n\n<img width=\"1497\" height=\"903\" alt=\"Image\" src=\"https://github.com/user-attachments/assets/63302807-377a-4058-b074-148e647579b6\" />\n\n### Proposal\n\nNên thêm nút Auto-Scroll button để xuống tin nhắn mới nhất, và hay bị flick khi ấn vào cuộc hội thoại có tin nhắn mới\n\n### Evidence\n\n- Evidence / capture:\n- Observed error_code:\n\n\n### Context\n\n- ADR / RFC: None\n- Alternatives considered:\n"
    },
    {
      "number": 83,
      "title": "[Feature Request] Support importing chat history from the official Zalo PC client",
      "state": "CLOSED",
      "author": {
        "login": "Subgeneric",
        "name": "Subgeneric"
      },
      "createdAt": "2026-11-03T22:56:10Z",
      "closedAt": "2026-11-15T18:11:08Z",
      "labels": [],
      "body": "### Summary\n\nI'm trying to switch from the official Zalo PC client to ctdozlite, but I don't want to lose my existing chat history. Although ctdozlite supports importing certain database and JSON formats, support for the official Zalo PC client's native data or backup format isn't clear such as zl.zip files.\n\n\n### Proposal\n\nPlease add support for importing chat history directly from the official Zalo PC client, including:\n\n- Detecting or selecting the official Zalo PC data folder.\n- Reading and ..."
    },
    {
      "number": 82,
      "title": "bug:",
      "state": "CLOSED",
      "author": {
        "login": "NahXD",
        "name": "NahXD"
      },
      "createdAt": "2026-11-03T14:04:52Z",
      "closedAt": "2026-11-03T14:09:34Z",
      "labels": [
        "bug"
      ],
      "body": "\n## Môi trường\n- **Hệ điều hành:** Windows 11 Pro 26H2\n- **Phiên bản `ctdozlite`:** 0.07\n- **Chế độ chạy:** GUI \n\n## Các bước tái hiện\n1. Chat bình thường trên điện thoại\n2. mở hộp thoại của người mình vưa nhắn\n\n## Kết quả thực tế vs. kỳ vọng\n- **Thực tế:** Bị lỗi phải tắt đi mở lại mới thấy tin mà tin nhắn bị lỗi ko đọc được\n- **Kỳ vọng:** tin nhắn sync tự điện thoại sang pc nhanh chóng, nhắn tiếng việt có dấu bình thường\n\n<img width=\"1039\" height=\"717\" alt=\"Image\" src=\"https://github.com/user-..."
    },
    {
      "number": 81,
      "title": "bug:",
      "state": "CLOSED",
      "author": {
        "login": "Saphira8585",
        "name": "Saphira8585"
      },
      "createdAt": "2026-11-03T12:11:58Z",
      "closedAt": "2026-11-11T18:30:18Z",
      "labels": [
        "bug"
      ],
      "body": "> **Trước khi mở issue:** Vui lòng kiểm tra bảng **[Tính năng & giới hạn (`docs/TINH_NANG.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/TINH_NANG.md)** và **[Lỗi đã biết (`docs/DA_BIET.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/DA_BIET.md)** để xem vấn đề đã được ghi nhận chưa.\n\n## Môi trường\n- **Hệ điều hành:** Arch Linux (ví dụ: Windows 11 23H2 / macOS 15.2 Apple Silicon / Ubuntu 24.04)\n- **Phiên bản `ctdozlite`:v0.0.7 Native ** (xem góc trên bên trái cửa s..."
    },
    {
      "number": 80,
      "title": "mình thấy nên thêm tính năng lưu acc chứ mỗi lần đăng nhập vào phải quét lại mã nó mất khá nhiều tin nhắn",
      "state": "CLOSED",
      "author": {
        "login": "phamducit2005-bot",
        "name": "phamducit2005-bot"
      },
      "createdAt": "2026-11-03T11:25:46Z",
      "closedAt": "2026-11-11T18:30:22Z",
      "labels": [],
      "body": "### Summary\n\ngóp ý\n\n### Proposal\n\nmình thấy nên thêm tính năng lưu acc chứ mỗi lần đăng nhập vào phải quét lại mã nó mất khá nhiều tin nhắn\n\n### Evidence\n\n- Evidence / capture:\n- Observed error_code:\n\n\n### Context\n\n- ADR / RFC: None\n- Alternatives considered:\n"
    },
    {
      "number": 79,
      "title": "feat: chống thu hồi tin nhắn, chuyển tiếp media, gửi ảnh gốc HD, chụp màn hình và hiển thị đang soạn thảo / đã xem",
      "state": "CLOSED",
      "author": {
        "login": "hoanglong149",
        "name": "Long Hoang"
      },
      "createdAt": "2026-11-03T10:32:29Z",
      "closedAt": "2026-11-06T16:03:05Z",
      "labels": [],
      "body": "### Summary\n\nNhằm nâng cao trải nghiệm nhắn tin hàng ngày trên `ctdozlite` tương đương hoặc vượt trội so với Zalo PC chính thức, nhóm tính năng tương tác hội thoại cốt lõi sau đã được bổ sung & hoàn thiện:\n\n1. **Chống xoá / xem lại tin nhắn đã bị thu hồi (Anti-Recall)**: Giữ lại toàn bộ văn bản và media/ảnh/sticker của tin nhắn thay vì xoá trắng thành `[Tin nhắn đã thu hồi]`.\n2. **Chuyển tiếp tin nhắn (Forward Message)**: Hỗ trợ chuyển tiếp mượt mà cả Text, Sticker và Hình ảnh (tự động nhận diện..."
    },
    {
      "number": 77,
      "title": "bug(gui): avatar nhóm bị sai tỷ lệ hình học (phình to lòi góc) và méo aspect ratio",
      "state": "CLOSED",
      "author": {
        "login": "hoanglong149",
        "name": "Long Hoang"
      },
      "createdAt": "2026-11-03T07:24:36Z",
      "closedAt": "2026-11-06T16:03:03Z",
      "labels": [],
      "body": "### Summary\n\nAvatar nhóm (cả avatar tổng hợp `zavatar-multi` và ảnh đại diện nhóm tùy chỉnh) hiện đang gặp các vấn đề nghiêm trọng về mặt hình học và tỷ lệ hiển thị (aspect ratio):\n\n1. **Avatar nhóm tổng hợp (`zavatar-multi` / `multi:`) bị phình to và lồi 4 góc ra ngoài**:\n   - Trong `src/gui/theme.rs`, toạ độ của các avatar con 4 góc được tính bằng `center ± (radius - sub_r)`.\n   - Khoảng cách từ tâm đến các góc là $d = \\sqrt{2} \\cdot (R - r)$.\n   - Với $r = 0.52 R$, điểm xa nhất của avatar con..."
    },
    {
      "number": 76,
      "title": "feat(group): hiển thị avatar người gửi, danh sách thành viên nhóm và highlight @mention",
      "state": "CLOSED",
      "author": {
        "login": "hoanglong149",
        "name": "Long Hoang"
      },
      "createdAt": "2026-11-03T07:11:36Z",
      "closedAt": "2026-11-06T16:03:02Z",
      "labels": [],
      "body": "### Summary\n\nTrải nghiệm trò chuyện nhóm (Group Chat) trong ctdozlite hiện còn thiếu một số thành phần quan trọng so with Zalo PC chuẩn:\n\n1. **Avatar người gửi trong nhóm chat**: Các tin nhắn đến từ thành viên nhóm hiện chỉ hiển thị chữ cái đầu trên nền màu (fallback), chưa hiển thị ảnh đại diện thật của từng người gửi (do `avatar_by_name` hiện tại chỉ lấy từ danh bạ chat 1-1 `threads.filter(|th| !th.is_group)`, chưa lấy từ danh sách thành viên của nhóm).\n2. **Không xem được danh sách thành viên..."
    },
    {
      "number": 75,
      "title": "bug(chat): gửi tập tin đính kèm (PDF, DOCX, ZIP...) thất bại với HTTP 405 do asyncfile/msg thiếu fileUrl từ WebSocket file_done",
      "state": "CLOSED",
      "author": {
        "login": "hoanglong149",
        "name": "Long Hoang"
      },
      "createdAt": "2026-11-03T06:25:33Z",
      "closedAt": "2026-11-04T15:31:40Z",
      "labels": [],
      "body": "## Môi trường\n\n• Phiên bản: `v0.0.6` & `v0.0.7`\n• Hệ điều hành: macOS / Linux / Windows\n• Tính năng: Gửi tập tin đính kèm (File / Document: `.pdf`, `.docx`, `.xlsx`, `.zip`, `.txt`...) & Video trong hội thoại cá nhân và nhóm.\n\n---\n\n## Mô tả lỗi & Các bước tái hiện\n\n1. Mở bất kỳ hội thoại nào (cá nhân, nhóm hoặc Cloud của tôi).\n2. Bấm vào biểu tượng kẹp ghim (Gửi File / Video) và chọn một tập tin tài liệu (ví dụ: `file_test.pdf` hoặc `.docx`).\n3. **Thực tế:** Ứng dụng báo lỗi đỏ:\n   `Lỗi gửi 'fil..."
    },
    {
      "number": 74,
      "title": "bug: Lưu file file bị đổi tên",
      "state": "CLOSED",
      "author": {
        "login": "amm119",
        "name": "Anbui"
      },
      "createdAt": "2026-11-03T03:47:23Z",
      "closedAt": "2026-11-03T05:45:23Z",
      "labels": [
        "bug"
      ],
      "body": "> **Trước khi mở issue:** Vui lòng kiểm tra bảng **[Tính năng & giới hạn (`docs/TINH_NANG.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/TINH_NANG.md)** và **[Lỗi đã biết (`docs/DA_BIET.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/DA_BIET.md)** để xem vấn đề đã được ghi nhận chưa.\n\n## Môi trường\n- **Hệ điều hành:** macOS 26.5.2 Apple Silicon\n- **Phiên bản `ctdozlite`:** 0.0.6\n- **Chế độ chạy:** GUI\n\n## Các bước tái hiện\nNhận file từ người dùng khác lưu về (tôi g..."
    },
    {
      "number": 73,
      "title": "bug: Lỗi đồng bộ tin nhắn",
      "state": "CLOSED",
      "author": {
        "login": "nguyenphuong10102003",
        "name": "nguyenphuong10102003"
      },
      "createdAt": "2026-11-03T03:34:58Z",
      "closedAt": "2026-11-03T05:45:21Z",
      "labels": [
        "bug"
      ],
      "body": "Tôi đăng nhập nhưng tin nhắn không có đồng bộ lên app và app ko gửi lệnh đồng bộ lên app zalo trên đt"
    },
    {
      "number": 72,
      "title": "feat(gui): cải thiện hiển thị ảnh trong chat (tăng kích thước, ẩn raw link, thêm trình xem ảnh in-app)",
      "state": "CLOSED",
      "author": {
        "login": "slothteabar",
        "name": "slothteabar"
      },
      "createdAt": "2026-11-03T03:25:34Z",
      "closedAt": "2026-11-03T05:45:19Z",
      "labels": [],
      "body": "### Summary\n\nTrên bản Windows 11 (Native v0.0.6), tin nhắn hình ảnh trong khung chat hiện tại đang hiển thị giống dạng thẻ link preview hơn là tin nhắn media chuẩn, gây bất tiện khi theo dõi:\n1. Kích thước ảnh thu nhỏ (thumbnail) quá bé.\n2. Hiển thị thừa phần text đường dẫn CDN (`photo-stal-...zdn.vn/...`) và tên miền ở ngay dưới bức ảnh, gây rối mắt.\n3. Khi click vào ảnh thì bị đẩy ra trình duyệt web bên ngoài thay vì xem trực tiếp được trong ứng dụng.\n\n<img width=\"294\" height=\"239\" alt=\"Image\"..."
    },
    {
      "number": 71,
      "title": "bug(gui): lỗi nuốt dấu cách / dính chữ khi gõ bộ gõ tiếng Việt Telex mặc định trên macOS",
      "state": "CLOSED",
      "author": {
        "login": "hoanglong149",
        "name": "Long Hoang"
      },
      "createdAt": "2026-11-03T02:49:51Z",
      "closedAt": "2026-11-03T05:45:16Z",
      "labels": [],
      "body": "## Môi trường\n- **Hệ điều hành:** macOS (Apple Silicon M-series & Intel, macOS 14 Sonoma / macOS 15 Sequoia)\n- **Bộ gõ:** Bộ gõ tiếng Việt mặc định của macOS (Vietnamese Simple Telex / Telex)\n- **Phiên bản `ctdozlite`:** v0.0.6\n- **Chế độ chạy:** GUI (`--gui`)\n\n## Mô tả lỗi & Các bước tái hiện\n1. Mở `ctdozlite` trên macOS và chọn bộ gõ tiếng Việt mặc định của hệ điều hành.\n2. Tại ô nhập tin nhắn (hoặc ô tìm kiếm), gõ một câu tiếng Việt bình thường (ví dụ: `xin chào các bạn`).\n3. **Thực tế:** Các..."
    },
    {
      "number": 68,
      "title": "feat: thêm tính năng đồng bộ tin nhắn từ điện thoại",
      "state": "CLOSED",
      "author": {
        "login": "Zqw1k",
        "name": "Zuqikee"
      },
      "createdAt": "2026-11-02T09:31:12Z",
      "closedAt": "2026-11-02T14:06:16Z",
      "labels": [],
      "body": "### Summary\n\nhiện tại project chỉ đồng bộ từ cloud, không có chức năng sync từ điện thoại như web/pc\n\n### Proposal\n\nthêm tính năng đồng bộ từ điện thoại\n\n### Evidence\n\n\n\n\n### Context\n\n- ADR / RFC: None\n- Alternatives considered:\n"
    },
    {
      "number": 67,
      "title": "fix(notifications): mute/unmute state does not sync with official Zalo PC",
      "state": "CLOSED",
      "author": {
        "login": "Harry-Huy",
        "name": "Harry-Huy"
      },
      "createdAt": "2026-11-02T06:48:59Z",
      "closedAt": "2026-11-02T14:06:13Z",
      "labels": [],
      "body": "### Summary\n\nActual: Notification mute/unmute state is not synchronized between ctdozlite and official Zalo PC.\n\nExpected: Both clients should reflect the same notification mute/unmute state for the same conversation.\n\nThe affected direction(s), timing, and behavior after restarting have not been confirmed.\n\n### Reproduction\n\n1. Sign in to the same Zalo account in ctdozlite and official Zalo PC.\n2. Change a conversation's notification setting (mute/unmute) in one client.\n3. Check the same conver..."
    },
    {
      "number": 66,
      "title": "bug:",
      "state": "CLOSED",
      "author": {
        "login": "dangvusns",
        "name": "dangvusns"
      },
      "createdAt": "2026-11-02T06:31:52Z",
      "closedAt": "2026-11-02T06:44:58Z",
      "labels": [
        "bug"
      ],
      "body": "> **Trước khi mở issue:** Vui lòng kiểm tra bảng **[Tính năng & giới hạn (`docs/TINH_NANG.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/TINH_NANG.md)** và **[Lỗi đã biết (`docs/DA_BIET.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/DA_BIET.md)** để xem vấn đề đã được ghi nhận chưa.\n\n## Môi trường\n- **Hệ điều hành:** Windows 11 23H2\n- **Phiên bản `ctdozlite`:** Native 0.0.5\n- **Chế độ chạy:** GUI trên Windows\n\nHiện tại mình không gõ tiếng Việt được, mình đang sử d..."
    },
    {
      "number": 64,
      "title": "feat(<scope>): <summary>Mong team thêm proxy vào để sử dụng được nhiều Zalo trên PC",
      "state": "CLOSED",
      "author": {
        "login": "lhbkhanh801-a11y",
        "name": "lhbkhanh801-a11y"
      },
      "createdAt": "2026-11-02T05:10:10Z",
      "closedAt": "2026-11-02T14:06:18Z",
      "labels": [],
      "body": "### Summary\n\nMong team thêm proxy vào để sử dụng được nhiều Zalo trên PC\n\n### Proposal\n\nMong team thêm proxy vào để sử dụng được nhiều Zalo trên PC\n\n### Evidence\n\n- Evidence / capture:\n- Observed error_code:\n\n\n### Context\n\n- ADR / RFC: None\n- Alternatives considered:\n"
    },
    {
      "number": 63,
      "title": "bug: lỗi khi tên zalo trùng nhau",
      "state": "CLOSED",
      "author": {
        "login": "buildertv",
        "name": "BuilderTV"
      },
      "createdAt": "2026-11-02T02:19:49Z",
      "closedAt": "2026-11-02T03:06:48Z",
      "labels": [
        "bug"
      ],
      "body": "> **Trước khi mở issue:** Vui lòng kiểm tra bảng **[Tính năng & giới hạn (`docs/TINH_NANG.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/TINH_NANG.md)** và **[Lỗi đã biết (`docs/DA_BIET.md`)](https://github.com/ctdoteam1110/ctdozlite/blob/main/docs/DA_BIET.md)** để xem vấn đề đã được ghi nhận chưa.\n\n## Môi trường\n- **Hệ điều hành:** Windows 11 25H2\n- **Phiên bản `ctdozlite`:** 0.0.4\n- **Chế độ chạy:** GUI\n\n## Các bước tái hiện\n1. ấn vào tên 1 người vừa nhận tin nhắn\n2. tự động nh..."
    },
    {
      "number": 58,
      "title": "bug(windows): Microsoft Defender flags ctdozlite-0.0.3-setup-windows-x86_64.exe as Trojan (Severe) and removes it",
      "state": "CLOSED",
      "author": {
        "login": "thedtvn",
        "name": "The DT"
      },
      "createdAt": "2026-11-01T17:57:59Z",
      "closedAt": "2026-11-01T19:07:22Z",
      "labels": [],
      "body": "### Summary\n\nRight after downloading the Windows setup installer from the official v0.0.3 GitHub release, Microsoft Defender (Windows Security) blocked and removed it as a **Severe Trojan**. The installer never ran.\n\n**Defender alert details**\n\n| Field | Value |\n|---|---|\n| Alert level | Severe |\n| Status | Removed |\n| Date | 02/11/2026 00:51 (UTC+7) |\n| Category | Trojan |\n| Details | \"This program is dangerous and executes commands from an attacker.\" |\n| Affected file | `C:\\Users\\<user>\\Downlo..."
    },
    {
      "number": 56,
      "title": "app chiếm quá nhiều ram trong windows server 2019",
      "state": "CLOSED",
      "author": {
        "login": "heroes1412",
        "name": "heroes1412"
      },
      "createdAt": "2026-11-01T15:42:01Z",
      "closedAt": "2026-11-01T15:46:32Z",
      "labels": [],
      "body": "### Summary\n\n<img width=\"633\" height=\"235\" alt=\"Image\" src=\"https://github.com/user-attachments/assets/4bff49cd-0448-41ea-ba76-7a9090e826e8\" />\nmình là ng dùng bình thường, k phải marketing hay gì mà nhiều group nhưng v0.0.2 thấy chiếm 400mb ram, 0.0.3 chiếm 2gb luôn\n\n### Reproduction\n\n1.\n2.\n3.\n\n\n### Area\n\nauth\n\n### Server error_code (if any)\n\n_No response_\n\n### Environment\n\n- OS / Version:\n- ctdozlite version:\n- Interface: GUI / TUI\n- Logs (redacted):\n\n\n### Secret check\n\n- [x] I confirm no sess..."
    },
    {
      "number": 38,
      "title": "feat(<scope>): <summary> Hẹn giờ gửi tin nhắn (Schedule message)",
      "state": "CLOSED",
      "author": {
        "login": "vuduc810",
        "name": "vuduc810"
      },
      "createdAt": "2026-11-01T11:16:06Z",
      "closedAt": "2026-11-01T19:07:24Z",
      "labels": [],
      "body": "### Summary\n\nỨng dụng hiện tại chưa hỗ trợ lập lịch gửi tin nhắn vào một thời điểm cụ thể trong tương lai. \n\nTính năng này giúp người dùng chủ động gửi tin nhắn công việc, đặt lịch nhắc nhở hoặc nhắn tin ngoài giờ làm việc mà không làm phiền người nhận ngay lập tức (tương tự như trải nghiệm hẹn giờ gửi trên app tin nhắn của Google trên Android).\n\n### Proposal\n\nThêm tính năng \"Hẹn giờ gửi tin nhắn\" (Schedule Send) tương tự app tin nhắn của Google trên Android:\n\n- Luồng thao tác: Nhấn giữ nút \"Gửi..."
    },
    {
      "number": 35,
      "title": "Bổ sung REST API, MCP",
      "state": "CLOSED",
      "author": {
        "login": "congnvp",
        "name": "congnvp"
      },
      "createdAt": "2026-11-01T10:48:21Z",
      "closedAt": "2026-11-01T19:07:26Z",
      "labels": [],
      "body": "Mình đang rất kỳ vọng dự án này có thể phát triển mở các tính năng tích hợp công cụ thứ ba vào để quản lý tin nhắn, trả lời tự động... Và có phương thức trả dữ liệu/đồng bộ dữ liệu cho công cụ thứ ba để dễ quản lý và lưu trữ. "
    },
    {
      "number": 34,
      "title": "Rủi ro pháp lý về thương hiệu & bản quyền từ VNG và đề xuất hướng khắc phục",
      "state": "CLOSED",
      "author": {
        "login": "OngAnBaNgan",
        "name": "Ông An Bà Ngân"
      },
      "createdAt": "2026-11-01T09:46:02Z",
      "closedAt": "2026-11-01T19:07:29Z",
      "labels": [],
      "body": "Chào tác giả và đội ngũ phát triển,\n\nTrước tiên, cảm ơn các bạn vì đã tạo ra một dự án mã nguồn mở rất thú vị và chất lượng bằng Rust. Tuy nhiên, với tư cách là một người quan tâm đến sự phát triển lâu dài của dự án, mình muốn đóng góp một vài ý kiến quan trọng liên quan đến **rủi ro pháp lý** từ phía VNG/Zalo. \n\nCác công ty công nghệ lớn như VNG thường có chính sách bảo vệ thương hiệu và Điều khoản sử dụng (ToS) rất khắt khe đối với các ứng dụng bên thứ ba (đặc biệt là hành vi reverse engineeri..."
    },
    {
      "number": 33,
      "title": "Lỗi phông chữ ở mục đăng nhập Zalo, không hiển thị trên tên/logo app ở chuyển tab",
      "state": "CLOSED",
      "author": {
        "login": "maiminhdung",
        "name": "maiminhdung"
      },
      "createdAt": "2026-11-01T09:32:42Z",
      "closedAt": "2026-11-01T10:47:00Z",
      "labels": [],
      "body": "Thông tin hệ điều hàng:\n+ OS: Nobara Linux 44 (Fedora 44)\n+ DE: GNOME 50.6\n+ WM: Mutter (Wayland)\n\nLỗi xảy ra ở phiên bản 0.0.2 của app.\n\n<img width=\"1016\" height=\"703\" alt=\"Image\" src=\"https://github.com/user-attachments/assets/98561c10-1a73-4453-bbb1-0a986c54223c\" />\n<img width=\"1016\" height=\"703\" alt=\"Image\" src=\"https://github.com/user-attachments/assets/191c7fc3-aefa-4708-8437-ea7db3f3455a\" />"
    },
    {
      "number": 32,
      "title": "fix(ui): trạng thái online đang đặt cứng — mọi hội thoại 1-1 đều hiện chấm xanh",
      "state": "CLOSED",
      "author": {
        "login": "ngxccc",
        "name": "Ngoc Tran"
      },
      "createdAt": "2026-11-01T09:24:29Z",
      "closedAt": "2026-11-01T10:46:58Z",
      "labels": [],
      "body": "## Context\n- Báo cáo gốc: #31 (mục 3, macOS, bản đầu): *\"Giao diện luôn hiển thị mặc định những người dùng là đang online dù không hề biết state online của người đó\"*.\n- Cùng triệu chứng xuất hiện trong ảnh của #8 (`Nhóm đang hoạt động`) và trong ảnh #31 (`Chưa kết bạn trên Zalo` vẫn có chấm xanh).\n\n## Current behaviour\nApp chưa từng gọi bất kỳ API/field presence nào — toàn bộ chỉ báo online là hằng số trong code giao diện:\n\n- `src/gui/workspace.rs:804` — mọi hội thoại không phải nhóm (`!t.is_gr..."
    },
    {
      "number": 31,
      "title": "Issue trên MacOS version đầu",
      "state": "CLOSED",
      "author": {
        "login": "trungnt1000vn",
        "name": "Trung Nguyễn "
      },
      "createdAt": "2026-11-01T09:05:23Z",
      "closedAt": "2026-11-01T10:47:14Z",
      "labels": [],
      "body": "<img width=\"1395\" height=\"760\" alt=\"Image\" src=\"https://github.com/user-attachments/assets/0ed69a73-0fd5-456c-a9e1-12ca7c5112c2\" />\n\n<img width=\"1397\" height=\"791\" alt=\"Image\" src=\"https://github.com/user-attachments/assets/0dbb06f0-3ff9-4e7c-9f35-9f28c91af493\" />\n\nList các vấn đề : \n- Danh sách chat đang bị sai, hiển thị sai cả về mặt thời gian, thứ tự \n- Chưa sync được lịch sử tin nhắn, hoàn toàn không có gì dù đã đồng ý chuyển tin nhắn sang.\n- Giao diện luôn hiển thị mặc định những người dùng..."
    },
    {
      "number": 27,
      "title": "task(net): try multiple host candidates per endpoint instead of one verified constant",
      "state": "CLOSED",
      "author": {
        "login": "ngxccc",
        "name": "Ngoc Tran"
      },
      "createdAt": "2026-11-01T07:44:25Z",
      "closedAt": "2026-11-01T19:07:31Z",
      "labels": [],
      "body": "## Context\n\n- Parent: #3 (item 2 — domain 404)\n- Follows: #22 (Fix A: hằng số đã verify thắng `zpw_service_map_v3`)\n- Blocked by: None\n- Nhãn đề xuất: `tech-debt` (repo chưa có nhãn này; account mở issue không có quyền `push` để tạo nhãn upstream)\n\n## Scope\n\nFix A khiến mỗi endpoint chỉ còn **một** host đã verify. Đúng cho lỗi 404 hiện tại, nhưng đổi lại: khi Zalo xoay host đã verify (`tt-chat3` → `tt-chat4`, `p5-msg-chat` → `p6-…`), client bám hằng số cũ và 404 cho tới khi có bản build mới. Đợt..."
    },
    {
      "number": 24,
      "title": "Lỗi (windows) và đề xuất tính năng",
      "state": "CLOSED",
      "author": {
        "login": "DEWE-ex",
        "name": "DEWE-ex"
      },
      "createdAt": "2026-11-01T07:15:42Z",
      "closedAt": "2026-11-01T19:07:34Z",
      "labels": [],
      "body": "Lỗi:\n\n<img width=\"1026\" height=\"66\" alt=\"Image\" src=\"https://github.com/user-attachments/assets/26c6025b-13da-44a9-b5e7-e488d7165acd\" />\n- Phần border khi thu nhỏ cửa sổ/upfile bị lỗi\n- Không có tin nhắn group\n- Files từ điện thoại lên pc bị chuyển thành link (từ laptop về điện thoại bình thường)\nĐề xuất tính năng (về cơ bản là mấy cái tính năng sẵn có của zalo thôi)\n- Xóa tin nhắn\n- Xóa cuộc trò truyện\n- Lưu file về máy\n- Ẩn tin nhắn =)))\n- Nhắc hẹn\nDaika cứ làm dần, cuối tuần sau em rảnh em te..."
    },
    {
      "number": 23,
      "title": "fix(ui): \"Đồng bộ tin nhắn\" only refreshes previews — rename, show real progress and errors",
      "state": "CLOSED",
      "author": {
        "login": "ngxccc",
        "name": "Ngoc Tran"
      },
      "createdAt": "2026-11-01T07:10:13Z",
      "closedAt": "2026-11-01T19:06:37Z",
      "labels": [],
      "body": "## Context\nParent: #3 (item 3 — \"Bấm nút đồng bộ chỉ có một toast notification hiện lên, không có pop-up tiến trình, và không có gì xảy ra\").\n\nTrùng: #10 (nội dung \"chưa thể đồng bộ toàn bộ tin nhắn\"), #8 (không đồng bộ được đoạn chat cũ).\n\n## Root cause\nNút gửi `WorkerCmd::RefreshThreads` (`src/gui/modals.rs:73`). Handler (`src/gui/worker.rs:609`) chỉ:\n- validate session + `sync_profile_me`\n- `get_friends`\n- `poll_new_messages` → ~50 tin gần nhất mỗi nhóm / Cloud\n\n**Không** tải lịch sử đầy đủ, ..."
    },
    {
      "number": 22,
      "title": "fix(net): zpw_service_map_v3 overrides verified domains — TUI friend list 404s on tt-friend-wpa.zaloapp.com",
      "state": "CLOSED",
      "author": {
        "login": "ngxccc",
        "name": "Ngoc Tran"
      },
      "createdAt": "2026-11-01T07:10:12Z",
      "closedAt": "2026-11-01T10:46:51Z",
      "labels": [],
      "body": "## Context\nParent: #3 (item 2 — `HTTP 404 Not Found from https://tt-friend-wpa.zaloapp.com/api/...`).\n\n## Root cause\nĐịa chỉ API đến từ 3 tầng, và thứ tự ưu tiên hiện tại là **sai**:\n\n| Tầng | Nguồn | Hiện tại |\n|---|---|---|\n| 1 | `endpoints::SERVICE_MAP_V3` — đã verify thật 2026-10-21 | bị ghi đè |\n| 2 | `zpw_service_map_v3` từ server lúc login | **thắng tuyệt đối** (`apply_server_info`, `src/session.rs:535`) |\n| 3 | `session.json` lưu lại | lưu vĩnh viễn cái sai |\n\n`load_from_file()` (`src/se..."
    },
    {
      "number": 21,
      "title": "fix(session): network/HTTP errors are treated as \"expired\" and delete session.json",
      "state": "CLOSED",
      "author": {
        "login": "ngxccc",
        "name": "Ngoc Tran"
      },
      "createdAt": "2026-11-01T07:10:10Z",
      "closedAt": "2026-11-01T10:45:59Z",
      "labels": [],
      "body": "## Context\nParent: #3 (item 1 — \"Phiên đăng nhập trong session.json đã hết hạn … tài khoản được log out ngay khi đóng app\").\n\n## Root cause\n`Session::validate_session()` (`src/session.rs:242`) trả `false` cho **mọi** `Err`, kể cả lỗi mạng, HTTP 404/500, sai domain:\n\n```rust\nmatch self.get(&url).await {\n    Ok(resp) => resp.error_code == 0,\n    Err(_) => false,          // network error, 404, parse error -> \"expired\"\n}\n```\n\nCaller rồi xoá thẳng credentials:\n\n| Caller | Hành vi khi `false` |\n|---|..."
    },
    {
      "number": 20,
      "title": "docs: generate user docs site from docs/*.md (mdBook) — deploy blocked on Hostinger access",
      "state": "CLOSED",
      "author": {
        "login": "ngxccc",
        "name": "Ngoc Tran"
      },
      "createdAt": "2026-11-01T07:10:08Z",
      "closedAt": "2026-11-01T19:07:38Z",
      "labels": [],
      "body": "## Context\nParent: #3 (item 4 — \"làm một trang docs về feature parity\").\n\nNgười dùng cuối không đọc GitHub. Docs chỉ nằm trong repo là sai chỗ. Nhưng hiện tại **không có đường ống deploy**:\n\n- `ctdozlite.ctdo.net` là HTML tĩnh, host **Hostinger (hPanel)**, sau Cloudflare.\n- Chỉ có `index.html`, `contributors.html`, `privacy.html`, `disclaimer.html`. Không có trang docs, không có `sitemap.xml`.\n- Repo chỉ có 1 workflow (`ci-release.yml`), không đụng tới website.\n- Người báo issue / contributor **..."
    },
    {
      "number": 19,
      "title": "feat(sync): full message history sync from Zalo cloud",
      "state": "CLOSED",
      "author": {
        "login": "ngxccc",
        "name": "Ngoc Tran"
      },
      "createdAt": "2026-11-01T06:57:36Z",
      "closedAt": "2026-11-01T19:07:41Z",
      "labels": [],
      "body": "## Context\n- Parent: #3 (item 3)\n- Duplicate report: #10 (\"chỉ mới đồng bộ tin nhắn của My document\")\n\n## Current behaviour\nThe \"Đồng bộ tin nhắn\" button sends `WorkerCmd::RefreshThreads`, which only:\n- validates the session and refreshes the profile,\n- calls `get_friends` to reload the thread list,\n- calls `poll_new_messages`, which merges ~50 recent messages per group / Cloud thread.\n\nIt does **not** download full history, emits **no progress events**, and swallows errors via `unwrap_or_defaul..."
    },
    {
      "number": 17,
      "title": "chore(repo): require pull requests on main (branch protection)",
      "state": "CLOSED",
      "author": {
        "login": "ngxccc",
        "name": "Ngoc Tran"
      },
      "createdAt": "2026-11-01T06:29:56Z",
      "closedAt": "2026-11-01T19:07:44Z",
      "labels": [],
      "body": "## Context\n- Parent: #2\n- Release notes now list **merged PRs only**. Direct commits to `main` appear only via the Full Changelog link, so they are invisible in the release description.\n\n## Problem\nNothing currently prevents direct pushes to `main`, and the repository history up to `v0.0.2` was pushed directly. As long as that is allowed, auto-generated release notes will silently miss changes.\n\nThe current maintainer account used for this work has **pull-only access**, so this cannot be enabled..."
    },
    {
      "number": 16,
      "title": "docs(release): decide whether to keep a cumulative CHANGELOG.md in the repository",
      "state": "CLOSED",
      "author": {
        "login": "ngxccc",
        "name": "Ngoc Tran"
      },
      "createdAt": "2026-11-01T06:26:06Z",
      "closedAt": "2026-11-01T19:07:47Z",
      "labels": [],
      "body": "## Context\n- Parent: #2\n- Release notes are now auto-generated by GitHub from merged PRs (`generate_release_notes`).\n- The hand-maintained changelog section in `README.md` was removed to avoid duplication; the README now points to GitHub Releases.\n\n## Problem\nThe repository has **no `CHANGELOG.md`**. Release history exists only on the Releases page, and it is:\n- generated **once** at release creation (it does not update later);\n- **per release**, not cumulative;\n- **PR-only** (direct commits app..."
    },
    {
      "number": 15,
      "title": "build(packaging): inject Cargo.toml version into local installer.iss / Info.plist builds",
      "state": "CLOSED",
      "author": {
        "login": "ngxccc",
        "name": "Ngoc Tran"
      },
      "createdAt": "2026-11-01T06:26:06Z",
      "closedAt": "2026-11-01T19:07:50Z",
      "labels": [],
      "body": "## Context\n- Parent: #2\n- `packaging/windows/installer.iss` and `packaging/macos/Info.plist` no longer contain a real version. They default to the sentinel `0.0.0`.\n- CI injects the real version from `Cargo.toml`:\n  - Windows: `iscc /DMyAppVersion=<version> packaging/windows/installer.iss`\n  - macOS: `plutil -replace CFBundleShortVersionString -string <version> .../Info.plist`\n\n## Problem\nA local packaging run without the CI flags produces installers labelled `0.0.0`. That is safe (it cannot be ..."
    },
    {
      "number": 14,
      "title": "task(release): categorize auto-generated release notes with .github/release.yml",
      "state": "CLOSED",
      "author": {
        "login": "ngxccc",
        "name": "Ngoc Tran"
      },
      "createdAt": "2026-11-01T06:21:09Z",
      "closedAt": "2026-11-01T19:07:52Z",
      "labels": [],
      "body": "## Context\n- Parent: #2\n- Related: release notes now rely on `generate_release_notes`, so merged PRs are listed automatically.\n\n## Problem\nGitHub reads `.github/release.yml` to group auto-generated release notes into categories. Categories are matched by **PR labels**, but the upstream repository currently has **no labels configured** (a label taxonomy exists only on the fork). Adding `release.yml` before labels exist would push every PR into a single catch-all category, which is no better than ..."
    },
    {
      "number": 13,
      "title": "task(ci): add dry-run packaging workflow_dispatch",
      "state": "CLOSED",
      "author": {
        "login": "ngxccc",
        "name": "Ngoc Tran"
      },
      "createdAt": "2026-11-01T06:05:41Z",
      "closedAt": "2026-11-01T19:07:55Z",
      "labels": [],
      "body": "## Context\n- Parent: #2\n- Blocked by: None\n\n## Scope\nAdd a `workflow_dispatch` entry point that builds and packages all platforms without creating a GitHub Release, so release plumbing can be validated without pushing a real `v*` tag.\n\n- Input `version` (optional, default from `Cargo.toml`).\n- Input `publish` (default `false`); the release job is skipped when false.\n- Reuse the single version-propagation mechanism introduced for #2; do not duplicate version logic.\n\n## Acceptance\n- [ ] Manual run..."
    },
    {
      "number": 12,
      "title": "task(release): resolve self-updater manifest and manual release assets",
      "state": "CLOSED",
      "author": {
        "login": "ngxccc",
        "name": "Ngoc Tran"
      },
      "createdAt": "2026-11-01T06:05:41Z",
      "closedAt": "2026-11-01T19:07:57Z",
      "labels": [],
      "body": "## Context\n- Parent: #2\n- Blocked by: None\n\n## Evidence\n- Release `v0.0.2` contains `latest.json` (`version: 0.0.2`, `sha256`, `repository`, `notes`) and `ctdozlite-0.0.2-portable-windows-x86_64.exe`.\n- Neither artifact exists in the tagged tree (`git grep latest.json v0.0.2` returns nothing) nor in any workflow.\n- `src/` contains no self-updater code, yet the `v0.0.2` release notes claim in-place auto-update.\n- `latest.json` has 7 downloads, so something may consume it.\n- The other 9 assets in ..."
    },
    {
      "number": 10,
      "title": "Đồng bộ tin nhắn",
      "state": "CLOSED",
      "author": {
        "login": "T1st-isme",
        "name": "Hà Trung Triển"
      },
      "createdAt": "2026-11-01T05:23:17Z",
      "closedAt": "2026-11-01T19:08:00Z",
      "labels": [],
      "body": "Chưa thể đồng bộ toàn bộ tin nhắn từ zalo, chỉ mới đồng bộ tin nhắn của \"My document\""
    },
    {
      "number": 9,
      "title": "Cập nhật thứ tự nhắn tin sai , không hiện nhóm , tin nhắn được ghim lên đầu nên thêm tự import tin nhắn từ folder có sẵn ( migrate )",
      "state": "CLOSED",
      "author": {
        "login": "Khoasoma",
        "name": "khoasoma"
      },
      "createdAt": "2026-11-01T03:39:56Z",
      "closedAt": "2026-11-01T19:08:02Z",
      "labels": [],
      "body": "<img width=\"1019\" height=\"473\" alt=\"Image\" src=\"https://github.com/user-attachments/assets/d8e4d51d-8a44-443a-a07a-da718456655a\" />\n\n\ngửi ảnh hiện url cdn ( nên sửa )\n<img width=\"373\" height=\"546\" alt=\"Image\" src=\"https://github.com/user-attachments/assets/fe2e9f8e-8891-4450-b478-399e7cea2872\" />\n\n\n\nDự án hiện tại đã khá hoàn chỉnh , phần cốt lõi như giao nhận tin nhắn đã hoàn thành , chỉ cần cải thiện về mặt giao diện là được"
    },
    {
      "number": 8,
      "title": "Không có tên nhóm, không đồng bộ được đoạn chat cũ + Lỗi UI cài đặt. Win11",
      "state": "CLOSED",
      "author": {
        "login": "slothteabar",
        "name": "slothteabar"
      },
      "createdAt": "2026-11-01T03:15:47Z",
      "closedAt": "2026-11-01T10:47:11Z",
      "labels": [],
      "body": "<img width=\"1220\" height=\"349\" alt=\"Image\" src=\"https://github.com/user-attachments/assets/a36e3289-2329-4852-85c7-ab30ce09fe33\" /> \n\n<img width=\"1224\" height=\"615\" alt=\"Image\" src=\"https://github.com/user-attachments/assets/e2af67ba-1e1b-4063-9ddd-ab1724c32f52\" />"
    },
    {
      "number": 7,
      "title": "[Feature Request] Thêm API hỗ trợ Dev Plugin và Theme",
      "state": "CLOSED",
      "author": {
        "login": "Shigure-Ruiseki",
        "name": "Ruiseki"
      },
      "createdAt": "2026-11-01T03:14:54Z",
      "closedAt": "2026-11-01T19:08:05Z",
      "labels": [],
      "body": "Mình muốn hỏi liệu dự án có dự định cung cấp API để cộng đồng có thể tự phát triển plugin hoặc theme trong tương lai không?\nMình nghĩ nếu có API chính thức thì sẽ rất hữu ích, vì mọi người có thể tự mở rộng tính năng hoặc tùy chỉnh giao diện theo nhu cầu mà không cần phải chỉnh sửa trực tiếp mã nguồn của dự án.\nVí dụ: Custom Sticker Pack sync bằng GD hoặc cloud nào đó, theme sync với gtk và qt"
    },
    {
      "number": 6,
      "title": "Không thể hiển thị được chữ",
      "state": "CLOSED",
      "author": {
        "login": "Nghia323223",
        "name": "Nghia323223"
      },
      "createdAt": "2026-11-01T02:21:03Z",
      "closedAt": "2026-11-01T10:47:03Z",
      "labels": [],
      "body": "Mình dùng nó không hiện được chữ việt, hay tàu, ảnh là link và bấm cũng không làm được hay xem được\nmình chạy trên Fedora 44.\n\n<img width=\"1023\" height=\"696\" alt=\"Image\" src=\"https://github.com/user-attachments/assets/f8b96f48-0504-4815-9dc8-22946c974be6\" />"
    },
    {
      "number": 5,
      "title": "k hiển thị dc chữ tàu, k hiển thị dc ảnh, group nhiều thành viên bị chớp chớp???",
      "state": "CLOSED",
      "author": {
        "login": "heroes1412",
        "name": "heroes1412"
      },
      "createdAt": "2026-11-01T02:18:23Z",
      "closedAt": "2026-11-01T19:08:07Z",
      "labels": [],
      "body": "chữ tàu thì hiện ô vuông, ảnh thì là 1 cái link, nhưng bấm vào link cũng k xem dc ảnh.\n group nhiều thành viên bị chớp chớp, kiểu bị refresh hay sao đó\nmình chạy trên windows"
    },
    {
      "number": 4,
      "title": "Hiện không đúng giờ",
      "state": "CLOSED",
      "author": {
        "login": "tinzisreal",
        "name": "Nguyen Huu Tung"
      },
      "createdAt": "2026-11-01T01:37:39Z",
      "closedAt": "2026-11-01T10:47:08Z",
      "labels": [],
      "body": "<img width=\"877\" height=\"716\" alt=\"Image\" src=\"https://github.com/user-attachments/assets/6f3f2921-d8ff-4e4a-b70d-d01a3126fb48\" />"
    },
    {
      "number": 3,
      "title": "`session.json`, TUI và đồng bộ tin nhắn",
      "state": "CLOSED",
      "author": {
        "login": "shinishiho",
        "name": "Đỗ Quang Minh"
      },
      "createdAt": "2026-10-31T23:34:40Z",
      "closedAt": "2026-11-01T10:47:05Z",
      "labels": [],
      "body": "1. `⚠️ Phiên đăng nhập trong session.json đã hết hạn. Đang chuyển sang đăng nhập mới…` (trên TUI). Tương tự trong GUI, tài khoản được log out ngay khi đóng app.\n2. TUI trống, không tải được danh sách chat: `Lỗi tải danh sách bạn bè: HTTP 404 Not Found from https://tt-friend-wpa.zaloapp.com/api/...`\n3. Đồng bộ tin nhắn trên GUI: Bấm nút đông bộ chỉ có một toast notification hiện lên, không có pop-up tiến trình, và không có gì xảy ra.\n\nBtw, mình biết phần mềm đang \"beta\", nên nếu được thì bạn hãy ..."
    },
    {
      "number": 2,
      "title": "CI release version",
      "state": "CLOSED",
      "author": {
        "login": "shinishiho",
        "name": "Đỗ Quang Minh"
      },
      "createdAt": "2026-10-31T23:24:27Z",
      "closedAt": "2026-11-01T10:46:00Z",
      "labels": [],
      "body": "CI release đang hardcode version là `0.0.1` thì phải, kết quả là release cho v0.0.2 mà filename vẫn ghi `0.0.1`.\nTrên góc trái GUI hoặc `zalo-rust --version` cũng đều hiện `v0.0.1`.\n\nEdit: có vẻ từ tag 0.0.1 -- 0.0.2 chỉ có commit về CI và docs."
    },
    {
      "number": 1,
      "title": "Bug UI",
      "state": "CLOSED",
      "author": {
        "login": "duyan0",
        "name": "Võ Duy Ân"
      },
      "createdAt": "2026-10-31T15:58:20Z",
      "closedAt": "2026-10-31T17:24:00Z",
      "labels": [],
      "body": "<img width=\"1026\" height=\"638\" alt=\"Image\" src=\"https://github.com/user-attachments/assets/f2c6946f-e15d-40ea-9f69-0f95763a351b\" />"
    }
  ],
  "prs": [
    {
      "number": 282,
      "title": "fix(ui): zoom the image viewer 25% per mouse-wheel notch",
      "state": "OPEN",
      "author": {
        "login": "teexiii",
        "name": "teexiii"
      },
      "createdAt": "2026-12-11T10:03:58Z",
      "closedAt": null,
      "labels": [],
      "body": "## Lỗi\nCuộn chuột một nấc trong trình xem ảnh làm ảnh phóng quá sâu.\n\n## Nguyên nhân\nSau frame có sự kiện wheel, `raw_scroll_delta` về 0 nên code chuyển sang đọc `smooth_scroll_delta`. egui rải chính nấc cuộn đó qua nhiều frame tiếp theo, và mỗi frame lại nhân zoom ×1.15, nên một nấc thành nhiều bước.\n\n## Sửa\n- Chỉ đọc `raw_scroll_delta`; mỗi nấc (`line_scroll_speed` điểm) đổi zoom ±25%, giống nút +/- trên toolbar, giới hạn 25%–800%.\n- Delta nhỏ của trackpad được cộng dồn tới đủ một nấc.\n- Zoom ..."
    },
    {
      "number": 280,
      "title": "feat(ui): photo album mosaic with save-all, fix viewer shaking",
      "state": "OPEN",
      "author": {
        "login": "teexiii",
        "name": "teexiii"
      },
      "createdAt": "2026-12-11T05:57:38Z",
      "closedAt": null,
      "labels": [],
      "body": "## What\r\n- Photo albums render as a mosaic: wider rows on top, square tiles below, one header with the photo count and a \"Tải tất cả\" button.\r\n- Albums of 10+ photos use the full bubble width in 4 columns and collapse to 4 rows; the last tile shows \"+N\" and expands the album. \"Thu gọn\" sits in the header and under the grid.\r\n- \"Tải tất cả\" saves every photo, original resolution when Zalo sent one, into a new folder `<download_dir>/<chat name> <YYYY-MM-DD HH-MM-SS>` (` (2)` when that name is take..."
    },
    {
      "number": 276,
      "title": "fix(ui): move sidebar search and history import off the UI thread",
      "state": "OPEN",
      "author": {
        "login": "ziq3",
        "name": "Nguyen Tuan Khoi"
      },
      "createdAt": "2026-12-08T12:25:02Z",
      "closedAt": null,
      "labels": [],
      "body": "## What\n- Move two SQLite paths that stalled the egui UI thread onto background threads (INV-3):\n  - sidebar search;\n  - history import (settings).\n- Commit SQLite-file imports every 500 rows instead of once per file.\n\n## Why\nMeasured on `main` (release build, 200k-message DB):\n\n| Path | Cost | Effect |\n| :--- | :--- | :--- |\n| Sidebar search, query of 2+ chars | 26–96 ms scan | Ran **every frame**: `thread_list_cache` only covers queries under 2 chars. Typing in search stuttered. |\n| History im..."
    },
    {
      "number": 275,
      "title": "fix(media): save user downloads to configured download_dir",
      "state": "MERGED",
      "author": {
        "login": "thanhtrieunguyen",
        "name": "Dylan"
      },
      "createdAt": "2026-12-08T08:48:19Z",
      "closedAt": "2026-12-10T18:36:35Z",
      "labels": [],
      "body": "## What\n- Save user-initiated attachment downloads, photo/video saves, backup media saves, and cached video saves to `settings.download_dir`.\n- Resolve and open the same directory from Settings (\"Mở thư mục\"), showing an error toast if the path points to a file or cannot be created.\n- Move cached video saving in `VideoPlayerModal` off the UI thread into the worker with filename sanitization and unique file naming.\n- Fix the toast \"Mở thư mục\" button on Windows so Explorer selects files whose pat..."
    },
    {
      "number": 274,
      "title": "feat(sync): pure-Rust Phone Sync V2 (crypto, state machine, protocol & V1 hardening)",
      "state": "MERGED",
      "author": {
        "login": "Keinamvy",
        "name": "Keinamvy"
      },
      "createdAt": "2026-12-08T03:11:22Z",
      "closedAt": "2026-12-12T04:30:21Z",
      "labels": [],
      "body": "## What\n- Implement pure-Rust **Phone Sync V2** end-to-end (X25519 + XEdDSA + PCG32/ChaCha20 AAD + HKDF-SHA256 + ChaCha20-Poly1305) with zero external `libzproto_wasm_bg` binary requirement (`wasmtime` moved behind opt-in `wasm-zproto` feature).\n- Add pure IO-free `Ho1Y` / `1y5R` Sync V2 protobuf decoder and normalizer (`src/sync_proto.rs`), typed session state machine with Idle/Active resume timers (`src/sync_state.rs`), WS `590/591/592` `reqId`-keyed ACK waiters (`src/socket.rs`), and complete..."
    },
    {
      "number": 273,
      "title": "fix(macos): support Cmd+V and NSImage pasteboard for clipboard image paste",
      "state": "MERGED",
      "author": {
        "login": "NguyenThoaizippro",
        "name": "Nguyen Ngoc Thoai"
      },
      "createdAt": "2026-12-08T03:00:51Z",
      "closedAt": "2026-12-12T04:25:29Z",
      "labels": [],
      "body": "## Summary\n- Fix macOS clipboard image paste shortcut detection in `egui_paste_event_triggered` (`src/gui/messages.rs`): check `modifiers.command || modifiers.ctrl || modifiers.mac_cmd` instead of only `modifiers.ctrl`, since macOS `Cmd+V` sets `command`/`mac_cmd` rather than `ctrl` when `egui-winit` falls through on non-text clipboard contents.\n- Improve macOS `read_clipboard_image_to_png` to use AppKit `NSImage.initWithPasteboard` → `NSBitmapImageRep` → PNG via JXA, supporting screenshots and ..."
    },
    {
      "number": 272,
      "title": "chore(release): prepare ctdozlite v0.1.6",
      "state": "MERGED",
      "author": {
        "login": "TIPC1110",
        "name": "ctdo"
      },
      "createdAt": "2026-12-07T18:19:48Z",
      "closedAt": "2026-12-07T18:19:52Z",
      "labels": [],
      "body": "## Release `ctdozlite v0.1.6`\n\nPrepares release metadata and changelog for **v0.1.6**:\n- Bump package version `0.1.5` -> `0.1.6` in `Cargo.toml` and `Cargo.lock`\n- Add `## [0.1.6] - 2026-12-08` section in `CHANGELOG.md` (with release highlights since `v0.1.5`, PR #271 bug fixes for #215–#218/#245, contributor credits, and explicit note that Zalo temporary CDN images older than 14 days expire with HTTP `404` unless cached locally, restored from Desktop backup, or fetched via zCloud)\n- Update `REA..."
    },
    {
      "number": 271,
      "title": "fix(ui,media,startup): resolve issues #215, #216, #217, #218, #245",
      "state": "MERGED",
      "author": {
        "login": "TIPC1110",
        "name": "ctdo"
      },
      "createdAt": "2026-12-07T17:52:10Z",
      "closedAt": "2026-12-07T18:17:06Z",
      "labels": [],
      "body": "## What\nFixes five reported Windows/GUI/media/startup bugs in one verified batch:\n- **#215** (`bug: thanh tiến trình cập nhật`): Remove animated spinner overlay colliding with percentage text on progress bars.\n- **#216** (`bug: lỗi icon cửa sổ`): Remove the protruding left accent bar in toast notifications and avoid duplicate green dot when toast text already begins with an icon.\n- **#217** (`bug: ảnh không load được trên bản mới`): Fix ffmpeg pipe deadlock and semaphore leaks, enforce safe URL ..."
    },
    {
      "number": 270,
      "title": "fix(gui): keep the chat view still when rows merge above it",
      "state": "OPEN",
      "author": {
        "login": "ziq3",
        "name": "Nguyen Tuan Khoi"
      },
      "createdAt": "2026-12-07T16:15:40Z",
      "closedAt": null,
      "labels": [],
      "body": "## Tóm tắt & Nguyên nhân gốc (Root Cause)\n\nTier 2 (bugfix). On start, the open chat jumps far up and then snaps back to the bottom, even with no new messages.\n\n- Cause: when a merge reaches the open chat, `chat_render_window` grows by every row the merge adds (`src/gui.rs`, `merge_thread_into` path), including rows older than anything drawn.\n- On start the WebSocket queue replay and the SQLite hydration add about 1550 rows to a busy group in about 25 batches. Each batch grows the content above t..."
    },
    {
      "number": 269,
      "title": "fix(mute): align mute snapshot and control sync with Zalo PC",
      "state": "MERGED",
      "author": {
        "login": "thanhtrieunguyen",
        "name": "Dylan"
      },
      "createdAt": "2026-12-07T15:33:09Z",
      "closedAt": "2026-12-10T18:36:28Z",
      "labels": [],
      "body": "## Summary\n\nConversations muted in Official Zalo PC were showing as unmuted in ctdozlite because mute snapshot and control parsing diverged from Official Zalo PC (`Zalo-26.11.20`):\n\n- `parse_mute_entry` in `src/unread.rs` dropped any `/api/social/profile/getmute` entry whose `muteMode` was not `0` or `1`, and treated `muteMode == 0` as unmuted. Official Zalo PC (`Yf.setMutedConversations`) treats every entry in `chatEntries` and `groupChatEntries` as muted regardless of `muteMode`.\n- Timed mute ..."
    },
    {
      "number": 268,
      "title": "fix(ui): close account races and chat interaction regressions",
      "state": "OPEN",
      "author": {
        "login": "Trinity030-dev",
        "name": "Trinity030-dev"
      },
      "createdAt": "2026-12-07T15:17:19Z",
      "closedAt": null,
      "labels": [],
      "body": "## What\n\nNgăn chat, forward, sticker, voice, attachment và lịch gửi dùng sai tài khoản khi session thay đổi. Giữ nháp và phần attachment chưa gửi qua A → B → A; giữ nội dung sửa lịch riêng. Sửa gửi trùng khi lưu chỉnh sửa, chuyển tiếp vị trí, zoom bản đồ và thư mục tải về.\n\nNhánh dựa trên `main@97f6707`; giữ nguyên các commit và bản sửa đã xác minh trước đó.\n\n## Why\n\n- Công việc async có thể chờ mutex/metadata/upload rồi dùng session mới hoặc trả kết quả vào GUI tài khoản khác. Nội dung forward ..."
    },
    {
      "number": 264,
      "title": "fix(chat): show stored group history hidden after a restart",
      "state": "OPEN",
      "author": {
        "login": "ziq3",
        "name": "Nguyen Tuan Khoi"
      },
      "createdAt": "2026-12-06T14:04:51Z",
      "closedAt": null,
      "labels": [],
      "body": "## Tóm tắt & Nguyên nhân gốc (Root Cause)\n\nTier 2 (bugfix). **Redesigned on 2026-12-12.** The earlier version filtered `get-last-msgs` rows at poll time. It is replaced by a simpler rule on the display side: an open thread holds one unbroken run of the newest stored history.\n\n**Symptom:** after a restart, a real group jumped from tonight's messages straight to messages 5 days old. The 1428 messages in between were in SQLite but never shown.\n\n**Cause:**\n- `poll_new_messages` sends `get-last-msgs`..."
    },
    {
      "number": 262,
      "title": "Feature/mcp server",
      "state": "OPEN",
      "author": {
        "login": "cuongdm75",
        "name": "cuongdm75"
      },
      "createdAt": "2026-12-05T13:53:25Z",
      "closedAt": null,
      "labels": [],
      "body": "$ python3 scripts/check_invariants.py\n[PASS] R1 Panic-free GUI (.unwrap/.expect)\n[PASS] R2 Safe dynamic .clamp(min, max)\n[PASS] R3 Layer boundaries (non-GUI -> GUI)\n[PASS] R4 No UI sleep & no HACK/WORKAROUND comments\n[PASS] R5 Session/data & git tracking hygiene\n[PASS] R6 Regular comment ratchet (<= 1430)\n[PASS] R7 Manual GUI timer ratchet (<= 31)\n[PASS] R8 Custom popup on Windows (no PowerShell notify)\n\nAll repository invariants satisfied (0 violations).\n\n$ CMAKE_POLICY_VERSION_MINIMUM=3.5 carg..."
    },
    {
      "number": 260,
      "title": "feat(ui): implement 2-way synced priority and other inbox",
      "state": "MERGED",
      "author": {
        "login": "thanhtrieunguyen",
        "name": "Dylan"
      },
      "createdAt": "2026-12-05T03:29:28Z",
      "closedAt": "2026-12-07T13:32:19Z",
      "labels": [],
      "body": "## What\n- Implement 2-way synced **Priority / Other** (\"Ưu tiên / Khác\") inbox splitting (`split_priority_inbox`) matching official Zalo PC/Mobile behavior:\n  - Sync `archived_chat_status` via `GET {wpa_chat}/api/setting/me` (`cmd 12113`) and `GET {wpa_chat}/api/setting/update` (`cmd 12033`, `archivedChatStatus: 0|1`).\n  - Sync archived conversation membership via `GET {label}/api/archivedchat/list` (`cmd 12076`) and `POST {label}/api/archivedchat/update` (`cmd 12077`, `actionType`: `0` = move t..."
    },
    {
      "number": 259,
      "title": "fix(chat,gui): strip file-size suffix before resolving attachment extensions and preview",
      "state": "MERGED",
      "author": {
        "login": "TIPC1110",
        "name": "ctdo"
      },
      "createdAt": "2026-12-04T18:52:18Z",
      "closedAt": "2026-12-06T17:57:18Z",
      "labels": [],
      "body": "## Nguyên nhân\n- Khi gửi tập tin (`send_attachment_in_layout`), `link_title` bị ghép thêm dung lượng (vd `4B-Trees2.ppt (1.4 MB)`, `Flight Booking CTA Preference Test Report.pdf (183.1 KB)`).\n- `resolve_attachment_file_name` không tách hậu tố ` (<size>)` và các hàm tách đuôi file (`classify_attachment`, `previewable_ext`, `render_doc_card`, `WorkerCmd::FetchDocPreview`, `render_doc_viewer_modal`) đều cắt theo dấu `.` cuối cùng, khiến đuôi bị parse nhầm thành `4 mb)` / `1 kb)` → mất nút **Xem trư..."
    },
    {
      "number": 258,
      "title": "fix(ui): insert IME commits that come without a preedit on Linux",
      "state": "MERGED",
      "author": {
        "login": "nguyenphivn",
        "name": "nguyenphivn"
      },
      "createdAt": "2026-12-04T11:53:36Z",
      "closedAt": "2026-12-04T18:20:34Z",
      "labels": [],
      "body": "## Tóm tắt & Nguyên nhân gốc (Root Cause)\n\nTrên Linux, gõ tiếng Việt bằng Ngó Sen (chế độ mặc định) thì mất hết chữ có dấu, chỉ còn chữ không dấu (ngosen/ngosen#1154). Ngó Sen cho chữ đi thẳng vào app như phím thường, rồi gửi Backspace và commit chữ có dấu (`thw` → `ư`), không có preedit.\n\n`TextEdit` của egui 0.29 chỉ chèn commit nếu con trỏ còn ở chỗ nó ghi lại khi composition bắt đầu, tức lúc nhận `Enabled` hoặc `Preedit` (`text_edit/builder.rs`). Bản vá egui-winit trên Linux bỏ qua `Enabled`,..."
    },
    {
      "number": 257,
      "title": "fix(ui): resolve five GUI UX bugs reported on Windows",
      "state": "OPEN",
      "author": {
        "login": "teexiii",
        "name": "teexiii"
      },
      "createdAt": "2026-12-04T07:19:19Z",
      "closedAt": null,
      "labels": [],
      "body": "## What\nFixes five GUI bugs reported on Windows (one commit each):\n- Vietnamese accents (é, ặ…) drawn detached or missing\n- Chat header keeps \"Đã gửi lời mời / Chờ đồng ý\" after the friend request was accepted\n- File cards: no download progress, no \"open folder\", every click saves a `name (1).ext` duplicate\n- App does not start with Windows; reopening the app only raises the first account window when two accounts run\n- `@mention` suggestions in groups can only be picked with the mouse (Tab/arrow..."
    },
    {
      "number": 256,
      "title": "Fix startup after an administrator install on Windows",
      "state": "MERGED",
      "author": {
        "login": "Leoaxo098",
        "name": "Leo"
      },
      "createdAt": "2026-12-04T06:56:31Z",
      "closedAt": "2026-12-06T17:57:43Z",
      "labels": [],
      "body": "## What\nWindows now falls back to %LOCALAPPDATA%\\Programs\\ctdozlite when its default data folder is unwritable. It saves that location for later launches. If existing app data is present, a dialog shows both paths and offers **Copy data**, **Start fresh**, and **Do not ask again**.\n\n## Why\nThe administrator installer starts the app in C:\\Program Files\\ctdozlite. When a standard user opens the shortcut, the startup write check can fail before the GUI appears. Previously, affected users had to man..."
    },
    {
      "number": 255,
      "title": "feat(chat): import Zalo Desktop backups",
      "state": "MERGED",
      "author": {
        "login": "Leoaxo098",
        "name": "Leo"
      },
      "createdAt": "2026-12-04T06:12:54Z",
      "closedAt": "2026-12-07T14:41:15Z",
      "labels": [],
      "body": "## What\n- Rebase #96 onto current `main` and restore import for Zalo Desktop V2 `.zl.zip` exports, including matching media.\n\n## Why\n- Let users restore exported conversations and attachments into their existing account history.\n- Related to #251, which tracks recovery from native ZaloData directories.\n\n## How\n- Use the signed-in account’s existing database path and preserve the upstream Sync V2 repair.\n- Verify the encrypted archive before merging records and media in a single SQLite transactio..."
    },
    {
      "number": 254,
      "title": "fix(media,gui): stream attachment I/O, bound sync decompression, and deduplicate clipboard paste (#229, #220)",
      "state": "MERGED",
      "author": {
        "login": "TIPC1110",
        "name": "ctdo"
      },
      "createdAt": "2026-12-03T13:52:41Z",
      "closedAt": "2026-12-03T13:58:15Z",
      "labels": [],
      "body": "## Summary\nAddresses two Wave 1 stability & memory issues on `main` (post-`#249`):\n\n- **Fixes #229 — Bounded streaming I/O & sync decompression:**\n  - `src/storage_manager.rs`: extract `create_unique_file_atomic()` (shared by `write_unique_file_atomic()`).\n  - `src/gui/worker.rs`: replace `resp.bytes().await` in `download_attachment_with_original_name` and `save_media_to_downloads` with `stream_response_to_unique_file()` (bounded 4-chunk channel -> `BufWriter`, O(1) RAM, automatic cleanup of par..."
    },
    {
      "number": 253,
      "title": "feat(chat): hiển thị bản đồ trong tin nhắn gửi vị trí.",
      "state": "MERGED",
      "author": {
        "login": "cuongdm75",
        "name": "cuongdm75"
      },
      "createdAt": "2026-12-03T06:42:28Z",
      "closedAt": "2026-12-07T12:42:16Z",
      "labels": [],
      "body": "- Add src/location.rs with WGS-84 validation, O(n) wire/text location parsing (NFC/NFD Vietnamese coordinates, geo: URI, Google Maps/OSM links), Web Mercator tile projection, centered RGBA stitching, and cookieless OSM tile client with bounded reads and atomic disk cache\n- Centralize OSM and Google Maps base URLs in src/endpoints.rs\n- Persist and hydrate structured and legacy text location messages via SQLite raw_json without schema changes\n- Fetch and stitch map tiles off the UI thread via Work..."
    },
    {
      "number": 249,
      "title": "fix(media): bound Office preview ZIP decompression",
      "state": "MERGED",
      "author": {
        "login": "Leoaxo098",
        "name": "Leo"
      },
      "createdAt": "2026-12-01T13:55:15Z",
      "closedAt": "2026-12-03T13:37:31Z",
      "labels": [],
      "body": "## What\n\n- Giới hạn bản xem trước Office ở 16 MiB mỗi mục ZIP và 32 MiB tổng. Khi vượt ngưỡng, GUI hiển thị `File quá lớn để xem trước`.\n\n## Why\n\n- Giới hạn tải xuống áp dụng cho tệp nén. Bản xem trước cần giới hạn riêng cho dữ liệu đã giải nén.\n\n## How\n\n- Kiểm tra kích thước khai báo và giới hạn số byte đọc từ luồng ZIP. Kiểm tra bảng tính trước Calamine, kể cả ZIP mang đuôi `.xls`.\n- Thêm kiểm thử biên, mục ZIP hỏng, bảng tính hợp lệ và luồng hiển thị lỗi trên GUI.\n\n## Verification\n\n- [x] `car..."
    },
    {
      "number": 248,
      "title": "Fix/load older messages history",
      "state": "MERGED",
      "author": {
        "login": "cuongdm75",
        "name": "cuongdm75"
      },
      "createdAt": "2026-12-01T13:22:10Z",
      "closedAt": "2026-12-04T17:47:18Z",
      "labels": [],
      "body": "## Tóm tắt & Nguyên nhân gốc (Root Cause)\n<!-- Mô tả ngắn gọn lỗi/tính năng và nguyên nhân gốc. KHÔNG dùng comment HACK/WORKAROUND để biện minh trong code. -->\n\n## Kiểm tra bằng mã đã thêm (Code-Enforced Invariant)\n- [x] Đã thêm/cập nhật rule trong `scripts/check_invariants.py`, type/clippy lint, hoặc unit/property test để agent/dev không lặp lại lỗi này\n- [x] Thông báo lỗi khi vi phạm chỉ rõ cách sửa nguyên nhân gốc\n\n## Bằng chứng kiểm chứng (Evidence)\n<!-- Bắt buộc đính kèm output test/lint th..."
    },
    {
      "number": 247,
      "title": "Feature/minimize to tray",
      "state": "MERGED",
      "author": {
        "login": "cuongdm75",
        "name": "cuongdm75"
      },
      "createdAt": "2026-12-01T12:54:59Z",
      "closedAt": "2026-12-04T17:47:58Z",
      "labels": [],
      "body": "## Tóm tắt & Nguyên nhân gốc (Root Cause)\n<!-- Mô tả ngắn gọn lỗi/tính năng và nguyên nhân gốc. KHÔNG dùng comment HACK/WORKAROUND để biện minh trong code. -->\n\n## Kiểm tra bằng mã đã thêm (Code-Enforced Invariant)\n- [x] Đã thêm/cập nhật rule trong `scripts/check_invariants.py`, type/clippy lint, hoặc unit/property test để agent/dev không lặp lại lỗi này\n- [x] Thông báo lỗi khi vi phạm chỉ rõ cách sửa nguyên nhân gốc\n\n## Bằng chứng kiểm chứng (Evidence)\n<!-- Bắt buộc đính kèm output test/lint th..."
    },
    {
      "number": 243,
      "title": "fix(update): replace the AppImage file, not its FUSE mount",
      "state": "MERGED",
      "author": {
        "login": "ziq3",
        "name": "Nguyen Tuan Khoi"
      },
      "createdAt": "2026-11-30T23:35:00Z",
      "closedAt": "2026-12-04T18:07:14Z",
      "labels": [],
      "body": "## Tóm tắt & Nguyên nhân gốc (Root Cause)\n\nOn Linux, in-app update from an AppImage install fails. KDE shows *\"For security reasons, launching executables is not allowed in this context.\"*\n\nRoot cause: inside an AppImage, `std::env::current_exe()` resolves to the read-only FUSE mount (`/tmp/.mount_*/usr/bin/ctdozlite`). `install_release(.., Portable(exe_path), ..)` cannot create its staging file there. `apply_github_release_update` then falls back to saving the AppImage to `~/Downloads` and runn..."
    },
    {
      "number": 242,
      "title": "chore(release): prepare ctdozlite v0.1.5",
      "state": "MERGED",
      "author": {
        "login": "TIPC1110",
        "name": "ctdo"
      },
      "createdAt": "2026-11-30T18:40:47Z",
      "closedAt": "2026-11-30T18:44:27Z",
      "labels": [],
      "body": "## What\n- Tái cấu trúc GUI, TUI, đồng bộ, tài khoản, lưu trữ và cập nhật.\n- Chuẩn bị version 0.1.5, README, Changelog và ghi chú phát hành lấy từ Changelog.\n\n## Why\n- Gom thay đổi đã rà vào một bản phát hành và giữ ghi chú đúng phiên bản.\n\n## How\n- Bắt buộc SHA-256 cho updater và token cho REST/MCP HTTP.\n- Giữ quy trình đóng gói Windows, Linux và macOS cùng `SHA256SUMS.txt` và `latest.json`.\n- [ADR ghi chú phát hành](docs/adr/0003-changelog-policy.md) và [ADR đồng bộ](docs/adr/0001-history-sync...."
    },
    {
      "number": 241,
      "title": "feat(call): integrate native video capture and playback",
      "state": "OPEN",
      "author": {
        "login": "Leoaxo098",
        "name": "Leo"
      },
      "createdAt": "2026-11-30T17:55:38Z",
      "closedAt": null,
      "labels": [],
      "body": "## What\n- Integrate native camera capture, encoding, and incoming video playback for calls.\n- Replace FFmpeg-based webcam capture and remove placeholder H.264 frames.\n\n## Why\n- Enable native video calling without an FFmpeg webcam dependency.\n\n## How\n- Connect native capture and codec components to the call worker and bounded GUI frame mailbox.\n- Handle camera failures and session changes without blocking the UI.\n- Includes earlier changes from #225, #237, #238, #239, and #240. Review in that ord..."
    },
    {
      "number": 240,
      "title": "feat(media): decode incoming call video natively",
      "state": "OPEN",
      "author": {
        "login": "Leoaxo098",
        "name": "Leo"
      },
      "createdAt": "2026-11-30T14:47:24Z",
      "closedAt": null,
      "labels": [],
      "body": "## Summary\nfeat(media): decode incoming call video natively as a reviewable layer from #184.\n\n## Dependencies\nMerge after #239. This PR includes the earlier stack commits until its dependencies merge. Review the isolated layer in https://github.com/Leoaxo098/ctdozlite/pull/5.\n\n## Validation\nWindows: 22 ingress crate tests and all eight invariants passed. Outgoing camera capture and local preview still use FFmpeg. Live direct, relay and group calls remain unverified. Linux and macOS verification ..."
    },
    {
      "number": 239,
      "title": "feat(media): extract bounded video fanout",
      "state": "OPEN",
      "author": {
        "login": "Leoaxo098",
        "name": "Leo"
      },
      "createdAt": "2026-11-30T14:47:22Z",
      "closedAt": null,
      "labels": [],
      "body": "## Summary\nfeat(media): extract bounded video fanout as a reviewable layer from #184.\n\n## Dependencies\nMerge after #238. This PR includes the earlier stack commits until its dependencies merge. Review the isolated layer in https://github.com/Leoaxo098/ctdozlite/pull/4.\n\n## Validation\nWindows: 15 ingress crate tests and all eight invariants passed. Linux and macOS verification of this exact head remains pending.\n- Current revision checks: [Native video CI](https://github.com/ctdoteam1110/ctdozlit..."
    },
    {
      "number": 238,
      "title": "feat(media): extract native camera capture",
      "state": "OPEN",
      "author": {
        "login": "Leoaxo098",
        "name": "Leo"
      },
      "createdAt": "2026-11-30T14:47:19Z",
      "closedAt": null,
      "labels": [],
      "body": "## Summary\nfeat(media): extract native camera capture as a reviewable layer from #184.\n\n## Dependencies\nMerge after #237. This PR includes the earlier stack commits until its dependencies merge. Review the isolated layer in https://github.com/Leoaxo098/ctdozlite/pull/3.\n\n## Validation\nWindows: 14 capture tests and all eight invariants passed. Physical camera testing remains outstanding. Linux and macOS verification of this exact head remains pending.\n- Current revision checks: [Native video CI](..."
    },
    {
      "number": 237,
      "title": "feat(media): extract bounded video ingress",
      "state": "MERGED",
      "author": {
        "login": "Leoaxo098",
        "name": "Leo"
      },
      "createdAt": "2026-11-30T14:47:17Z",
      "closedAt": "2026-12-07T12:42:24Z",
      "labels": [],
      "body": "## Summary\nfeat(media): extract bounded video ingress as a reviewable layer from #184.\n\n## Dependencies\nMerge after #225. This PR includes the earlier stack commits until its dependencies merge. Review the isolated layer in https://github.com/Leoaxo098/ctdozlite/pull/1.\n\n## Validation\nWindows: 12 ingress tests and all eight invariants passed. Linux and macOS verification of this exact head remains pending.\n- Current revision checks: [Native video CI](https://github.com/ctdoteam1110/ctdozlite/act..."
    },
    {
      "number": 228,
      "title": "fix(ui): hide Windows tray window strip",
      "state": "MERGED",
      "author": {
        "login": "Leoaxo098",
        "name": "Leo"
      },
      "createdAt": "2026-11-29T07:01:41Z",
      "closedAt": "2026-11-29T08:58:33Z",
      "labels": [],
      "body": "## What\n- Hide the classic minimized window strip when ctdozlite closes to the Windows tray.\n\n## Why\nWindows draws a small title bar on the desktop for the minimized tool window. Tray mode should leave only the notification-area icon.\n\n## How\nSet an empty Win32 window region before parking, then clear it before restoring the original placement. The parked window stays eligible for repaint events.\n\n## Verification\n- [x] Repository invariants and Git diff checks.\n- [x] Windows x64 v0.1.4 release b..."
    },
    {
      "number": 227,
      "title": "fix(ui): allow one GUI instance per data folder on Windows",
      "state": "CLOSED",
      "author": {
        "login": "DPhngNam",
        "name": "Đoàn Phương Nam"
      },
      "createdAt": "2026-11-28T19:10:50Z",
      "closedAt": "2026-11-29T14:06:09Z",
      "labels": [],
      "body": "Fixes #226\n\n## Tóm tắt & Nguyên nhân gốc (Root Cause)\n\nTrên Windows, `src/single_instance.rs` là no-op ngoài Unix, nên mỗi lần mở exe tạo thêm một tiến trình GUI dùng chung thư mục dữ liệu. PR này thêm cơ chế chặn mở trùng trên Windows, theo cùng ý tưởng với #182 (Linux/macOS):\n\n- Khóa `ctdozlite.lock` bằng `share_mode(0)`. Lần mở thứ hai nhận `ERROR_SHARING_VIOLATION` khi tiến trình đầu đang giữ file.\n- Tiến trình đầu tạo một named auto-reset event `Local\\ctdozlite-show-<hash>`, với hash FNV-1a..."
    },
    {
      "number": 225,
      "title": "feat(video): add native H.264 codec",
      "state": "MERGED",
      "author": {
        "login": "Leoaxo098",
        "name": "Leo"
      },
      "createdAt": "2026-11-28T16:05:29Z",
      "closedAt": "2026-12-04T17:46:49Z",
      "labels": [],
      "body": "## Summary\n- Add a source-linked OpenH264 codec crate as the first reviewable native video layer.\n- Keep codec regression tests in the crate's `tests/` directory and include license notices.\n- Add Linux, Windows, and macOS codec CI.\n\n## Validation\n- Codec CI passed on Linux, Windows, and macOS 15.\n- The upstream Linux application test suite passed on the previous revision.\n- Current revision checks: [Native video CI](https://github.com/ctdoteam1110/ctdozlite/actions/runs/46610232577) and [Applic..."
    },
    {
      "number": 213,
      "title": "feat(ui): add Windows close-to-tray mode",
      "state": "CLOSED",
      "author": {
        "login": "Leoaxo098",
        "name": "Leo"
      },
      "createdAt": "2026-11-27T13:21:24Z",
      "closedAt": "2026-11-27T16:58:00Z",
      "labels": [],
      "body": "## What\n- Add a default-off Windows setting to close the window to the notification area.\n- Keep message delivery running and show native alerts using the existing mute and sound preferences.\n- Restore the same window from the tray or an incoming call and retain an explicit full-quit action.\n\n## Why\nWindows users can receive messages without keeping the chat workspace on screen.\n\n## How\nThe Windows window minimizes as a tool window so it can still process events outside the taskbar. While parked..."
    },
    {
      "number": 212,
      "title": "fix(ui): prevent chat scroll jumps when photos load",
      "state": "CLOSED",
      "author": {
        "login": "Leoaxo098",
        "name": "Leo"
      },
      "createdAt": "2026-11-26T11:10:25Z",
      "closedAt": "2026-11-27T16:58:10Z",
      "labels": [],
      "body": "## Tóm tắt & Nguyên nhân gốc (Root Cause)\n\nKhi ảnh tải xong hoặc bị loại khỏi cache, kích thước bubble thay đổi. egui tính lại vị trí cuộn, khiến tin nhắn nhảy lên xuống.\n\nPR giữ khung ảnh cố định tối đa 280 × 150 pt trong các trạng thái đang tải, đã tải và hết hạn. Ảnh được căn giữa và giữ nguyên tỉ lệ.\n\nLiên quan [#206](https://github.com/ctdoteam1110/ctdozlite/issues/206), xử lý phần giao diện bị giật khi tải ảnh.\n\n## Kiểm tra bằng mã đã thêm (Code-Enforced Invariant)\n\n- [x] Thêm unit test eg..."
    },
    {
      "number": 210,
      "title": "Feature/custom macos - Sửa lại giao diện trên macos, theo style macos. Fix lỗi khi double click vào tin nhắn để reply bị lỗi not responding",
      "state": "CLOSED",
      "author": {
        "login": "duchai196",
        "name": "Hai Duc Nguyen"
      },
      "createdAt": "2026-11-25T05:52:33Z",
      "closedAt": "2026-12-07T14:27:12Z",
      "labels": [],
      "body": "## Tóm tắt & Nguyên nhân gốc (Root Cause)\n<!-- Mô tả ngắn gọn lỗi/tính năng và nguyên nhân gốc. KHÔNG dùng comment HACK/WORKAROUND để biện minh trong code. -->\n\n## Kiểm tra bằng mã đã thêm (Code-Enforced Invariant)\n- [ ] Đã thêm/cập nhật rule trong `scripts/check_invariants.py`, type/clippy lint, hoặc unit/property test để agent/dev không lặp lại lỗi này\n- [ ] Thông báo lỗi khi vi phạm chỉ rõ cách sửa nguyên nhân gốc\n\n## Bằng chứng kiểm chứng (Evidence)\n<!-- Bắt buộc đính kèm output test/lint th..."
    },
    {
      "number": 209,
      "title": "fix(ui): stop double-click-to-reply from deadlocking the GUI",
      "state": "CLOSED",
      "author": {
        "login": "ziq3",
        "name": "Nguyen Tuan Khoi"
      },
      "createdAt": "2026-11-24T16:16:21Z",
      "closedAt": "2026-11-27T13:23:59Z",
      "labels": [],
      "body": "## Tóm tắt & Nguyên nhân gốc (Root Cause)\n\nDouble-clicking a message bubble freezes the app for good: the window keeps its last frame, ignores input, and KDE shows \"not responding\". Reproduced on v0.1.3, Linux (KDE Plasma, Wayland).\n\nCause: the double-click-to-reply check in `render_chat_bubble` (`src/gui/messages.rs`, two copies) calls `ui.ctx().layer_id_at(p)` **inside** a `ui.input(|i| ...)` closure. `Context::input` holds the context's `RwLock` (write) for the whole closure, and `layer_id_at..."
    },
    {
      "number": 208,
      "title": "fix(ui): show the corner popup only on Windows",
      "state": "MERGED",
      "author": {
        "login": "ziq3",
        "name": "Nguyen Tuan Khoi"
      },
      "createdAt": "2026-11-24T14:25:36Z",
      "closedAt": "2026-11-27T13:23:08Z",
      "labels": [],
      "body": "## Tóm tắt & Nguyên nhân gốc (Root Cause)\n\nOn Linux Wayland (seen on KDE Plasma), the app lags badly after launch while incoming messages arrive. Turning off `enable_notifications` removes the lag.\n\nCause: for each new incoming message, the GUI does two things on Linux and macOS:\n1. Posts an OS banner through `os_notify::notify_chat_batch` (`src/gui.rs`, gated `not(windows)` by R8).\n2. Opens the corner popup (`show_viewport_immediate` in `src/gui/modals.rs`). It requests a repaint every 40 ms fo..."
    },
    {
      "number": 207,
      "title": "fix(ui): quit on close under Wayland instead of hiding to tray",
      "state": "MERGED",
      "author": {
        "login": "ziq3",
        "name": "Nguyen Tuan Khoi"
      },
      "createdAt": "2026-11-24T14:25:33Z",
      "closedAt": "2026-11-27T13:23:21Z",
      "labels": [],
      "body": "## Tóm tắt & Nguyên nhân gốc (Root Cause)\n\nOn Linux Wayland (seen on KDE Plasma), the close button does nothing since the tray icon landed (#166). The window stays open, and the only ways to quit are Ctrl+Q or \"Thoát\" in the tray menu.\n\nCause: with a tray host online, closing sends `CancelClose` and then `Visible(false)`. winit cannot hide a window on Wayland, so `set_visible` is a no-op there (winit 0.30.13, `platform_impl/linux/wayland/window/mod.rs`: \"Not possible on Wayland\"). The close is c..."
    },
    {
      "number": 194,
      "title": "fix(chat): show poll votes as notices, not \"[Hình ảnh]\"",
      "state": "CLOSED",
      "author": {
        "login": "minhngoc2512",
        "name": "minhngoc2512"
      },
      "createdAt": "2026-11-20T09:45:47Z",
      "closedAt": "2026-11-22T15:49:54Z",
      "labels": [],
      "body": "## What\n- Group poll events (`msgType: \"group.poll\"`, votes and creation) show as centred one-line notices, e.g. \"Lan tham gia cuộc bình chọn: …\", instead of empty \"[Hình ảnh]\" bubbles.\n- Rows saved by older builds are repaired when the thread cache loads, and when the server sends the message again.\n\n## Why\n- A vote carries no text and an empty `href`/`thumb`, so the parser's last fallback labelled it \"[Hình ảnh]\". In a group with an active poll, every vote showed up as a fake photo.\n\n## How\n- ..."
    },
    {
      "number": 193,
      "title": "feat(gui): show group polls as cards and vote from the app",
      "state": "MERGED",
      "author": {
        "login": "minhngoc2512",
        "name": "minhngoc2512"
      },
      "createdAt": "2026-11-20T09:30:49Z",
      "closedAt": "2026-11-22T15:49:48Z",
      "labels": [],
      "body": "## What\n- A group poll now shows as a card under the poll's newest message: question, options, vote counts, and voter names (hidden for anonymous polls).\n- You can vote or change your vote from the card. Closed, expired and \"hide results until voted\" polls follow the same rules as Zalo Web.\n- Poll vote/create events show as one-line notices instead of \"[Hình ảnh]\". These are the first two commits (`6ce705d`, `dd79d2b`, from `fix/poll-vote-notice`, reviewed separately in #194; merge that first). ..."
    },
    {
      "number": 192,
      "title": "fix(gui): hold media's final size while thumbnails load",
      "state": "CLOSED",
      "author": {
        "login": "minhngoc2512",
        "name": "minhngoc2512"
      },
      "createdAt": "2026-11-20T08:08:35Z",
      "closedAt": "2026-11-27T16:58:03Z",
      "labels": [],
      "body": "## Problem\n\nOpening a chat with many photos or videos made the message list jump. Rows waiting for a thumbnail drew a small placeholder and grew when it loaded, pushing every row below. A temporary per-row height log on a real account counted 83 rows changing height while loading: videos (99 → 264 px), image-file previews (144 → 406), link preview thumbnails (~155 → ~347), stickers (38 → 136), plus single photos (fixed 280×150 placeholder → up to 360×340).\n\n## Change\n\n- `ChatMessage::media_size`..."
    },
    {
      "number": 191,
      "title": "fix(chat): classify audio attachments by extension",
      "state": "MERGED",
      "author": {
        "login": "NamGTitm",
        "name": "NamGTitm"
      },
      "createdAt": "2026-11-19T13:22:45Z",
      "closedAt": "2026-11-22T15:48:36Z",
      "labels": [],
      "body": "## What\n- Preserve the attachment extension so audio files with opaque URLs reach the existing audio card.\n\n## Why\n- `fileExt` was lost when the message had no title and its URL had no extension. Duration then led to video classification, or otherwise left the audio card without an extension to classify.\n\n## How\n- Reuse the existing filename resolver to build a filename from the opaque URL and append `fileExt`.\n- Treat duration as a video hint only when no file extension exists.\n- Share the exis..."
    },
    {
      "number": 190,
      "title": "fix(chat): send the quoted message's real owner and ids in replies",
      "state": "MERGED",
      "author": {
        "login": "minhngoc2512",
        "name": "minhngoc2512"
      },
      "createdAt": "2026-11-19T09:04:45Z",
      "closedAt": "2026-11-22T15:48:29Z",
      "labels": [],
      "body": "## Problem\n\nA reply sent from the desktop client shows on the phone as a plain message, with no link to the message it replies to. Seen in groups when replying to another member.\n\n## Cause\n\n`send_quote_message_with_client_id` filled the quote fields from the wrong data:\n\n- `qmsgOwner` came from `ChatMessage::sender`. For group rows from live pushes, that field is the display name, so groups always sent `\"0\"`.\n- `qmsgId` came from `ChatMessage::id`, which can hold the `cliMsgId` (`re-notes/35_exa..."
    },
    {
      "number": 189,
      "title": "feat(gui): draw emoji in colour with Twemoji",
      "state": "MERGED",
      "author": {
        "login": "minhngoc2512",
        "name": "minhngoc2512"
      },
      "createdAt": "2026-11-19T08:56:39Z",
      "closedAt": "2026-11-22T15:49:37Z",
      "labels": [],
      "body": "Stacked on #188 (bundled Noto Emoji); this PR includes that commit. Merge #188 first, or review only the last commit.\n\n## Problem\n\negui only draws single-colour font glyphs, so emoji in messages showed in the text colour, unlike Zalo on the phone.\n\n## Change\n\n`src/gui/color_emoji.rs`: after each frame's UI, `ColorEmoji::paint`:\n\n1. Scans the text shapes in every layer for emoji sequences.\n2. Collapses those glyph quads in a copy of the galley.\n3. Paints the matching Twemoji image on top.\n\nThe te..."
    },
    {
      "number": 188,
      "title": "fix(gui): bundle Noto Emoji so newer emoji stop drawing as boxes",
      "state": "CLOSED",
      "author": {
        "login": "minhngoc2512",
        "name": "minhngoc2512"
      },
      "createdAt": "2026-11-19T08:21:46Z",
      "closedAt": "2026-11-22T15:49:42Z",
      "labels": [],
      "body": "## Problem\n\nSome emoji in messages draw as `◻`:\n\n- egui 0.29 ships a Noto Emoji subset that stops around Unicode 8, so 🤣 (Unicode 9), 🫠 and about a thousand others have no glyph.\n- egui has no glyph for the U+FE0F variation selector, so \"❤️\" sent from a phone ends in a `◻`.\n\n## Change\n\n- Bundle `src/assets/fonts/NotoEmoji-Regular.ttf` (848 KB), with its OFL licence.\n  - Source: google/fonts `ofl/notoemoji/NotoEmoji[wght].ttf`, v3.002.\n  - Reduced to a single Regular (400) weight; layout tables d..."
    },
    {
      "number": 187,
      "title": "fix(chat): send seen receipts whenever a thread is read",
      "state": "CLOSED",
      "author": {
        "login": "minhngoc2512",
        "name": "minhngoc2512"
      },
      "createdAt": "2026-11-19T02:54:48Z",
      "closedAt": "2026-12-03T12:55:07Z",
      "labels": [],
      "body": "## Summary\n\nAfter a conversation was read in the desktop client, the phone kept showing it as unread.\n\nTwo client-side causes:\n\n1. **Receipts were sent from only one place.** A seen receipt (`seenv2`) was sent only when the thread was clicked in the sidebar.\n   - A new message arriving in the open, focused thread moved only the local read point. It did that only when `collect_fresh_incoming_unread` accepted the message, which it often does not.\n   - Refocusing the window on the open thread also ..."
    },
    {
      "number": 184,
      "title": "Native call video without FFmpeg on v0.1.3",
      "state": "CLOSED",
      "author": {
        "login": "Leoaxo098",
        "name": "Leo"
      },
      "createdAt": "2026-11-18T10:05:30Z",
      "closedAt": "2026-11-29T07:15:26Z",
      "labels": [],
      "body": "## What\n\nReplace FFmpeg in the call-video path with native camera capture and bundled OpenH264. Rebase the work from #129 onto upstream main at `cde5c7c` and resolve the review findings against the newer account, history, and call implementations.\n\n## Why\n\nCalls should capture, encode, and display video without requiring an FFmpeg executable or a runtime codec download. The rebased code must also keep account switches, delayed calls, and history deletion safe.\n\n## How\n\n- Preserve upstream Sync v..."
    },
    {
      "number": 182,
      "title": "fix(gui): allow one GUI instance per data folder",
      "state": "MERGED",
      "author": {
        "login": "minhngoc2512",
        "name": "minhngoc2512"
      },
      "createdAt": "2026-11-18T07:32:00Z",
      "closedAt": "2026-11-27T13:23:32Z",
      "labels": [],
      "body": "## What\n- A second `--gui` launch for the same data folder now brings the running window to the front and exits 0, instead of starting another process.\n\n## Why\n- Opening the app while a copy was already running started a second process: two windows (or two tray icons), two WebSocket logins on one account, and sync confusion. Seen on Linux after reinstalling the `.deb`, when the old process kept running from the deleted binary.\n\n## How\n- New `src/single_instance.rs`: a non-blocking `flock(LOCK_EX..."
    },
    {
      "number": 181,
      "title": "perf(gui): lay out only chat rows near the viewport",
      "state": "CLOSED",
      "author": {
        "login": "minhngoc2512",
        "name": "minhngoc2512"
      },
      "createdAt": "2026-11-18T03:23:30Z",
      "closedAt": "2026-12-03T12:55:02Z",
      "labels": [],
      "body": "## What\nThe chat view lays out only the message rows near the visible area. Rows farther away are replaced by spacers of their measured height, so scrolling and loading older history stay smooth in large conversations.\n\n## Why\nEvery frame re-laid out every loaded bubble (markdown, link and photo cards), even far off-screen; \"Tải thêm tin nhắn cũ\" keeps growing that set. Measured with a release build on a ~600-message conversation (\"Cloud của tôi\") after loading older history: ~11.7 ms per frame ..."
    },
    {
      "number": 180,
      "title": "feat(gui): add bundled Open Sans as a font choice",
      "state": "MERGED",
      "author": {
        "login": "minhngoc2512",
        "name": "minhngoc2512"
      },
      "createdAt": "2026-11-18T03:23:27Z",
      "closedAt": "2026-11-22T15:48:57Z",
      "labels": [],
      "body": "## What\nAdds \"Open Sans\" to Cài đặt → Giao diện → font. Open Sans (the face Telegram Desktop uses) is bundled, Regular + SemiBold, so it looks the same on every machine. The default stays Be Vietnam Pro.\n\n## Why\nUsers asked for a lighter, wider reading font like Telegram's; the existing alternatives (Segoe UI, Arial, Tahoma) are read from the system and missing on most Linux installs.\n\n## How\n- `src/assets/fonts/OpenSans-Regular.ttf`, `OpenSans-SemiBold.ttf` and `OpenSans-OFL.txt`, taken unmodif..."
    },
    {
      "number": 179,
      "title": "feat(gui): show attachments as uploading bubbles right after sending",
      "state": "CLOSED",
      "author": {
        "login": "minhngoc2512",
        "name": "minhngoc2512"
      },
      "createdAt": "2026-11-18T02:53:39Z",
      "closedAt": "2026-12-03T12:54:59Z",
      "labels": [],
      "body": "## What\nQueued files and photos appear in the conversation as soon as Enter is pressed, as outgoing placeholder bubbles (thumbnail or file icon, name, image size) marked \"Đang chờ gửi…\" then \"Đang tải lên…\" with a spinner. Each placeholder is replaced by the real message when its upload finishes; a failed upload keeps its bubble with the error and a \"Bỏ qua\" button.\n\n## Why\nAfter Enter the composer cleared but the chat showed nothing until every upload finished, so it looked as if nothing was be..."
    },
    {
      "number": 178,
      "title": "fix(gui): make \"Khởi động Zalo khi mở máy\" register the app on Linux",
      "state": "CLOSED",
      "author": {
        "login": "minhngoc2512",
        "name": "minhngoc2512"
      },
      "createdAt": "2026-11-18T02:32:23Z",
      "closedAt": "2026-12-03T12:54:56Z",
      "labels": [],
      "body": "## What\n\"Khởi động Zalo khi mở máy\" now registers ctdozlite as a login item on Linux, and removes it when switched off.\n\n## Why\nThe toggle only stored `autostart_on_boot` in `app_settings.json`; nothing created a login item, so the app never started with the OS even though the setting defaults to on.\n\n## How\n- New `src/autostart.rs`: on Linux writes or removes `$XDG_CONFIG_HOME/autostart/ctdozlite.desktop` (default `~/.config/autostart`, empty/relative override ignored) with `Exec=\"<current exe>..."
    },
    {
      "number": 177,
      "title": "feat(gui): browse a conversation's photos in the image viewer",
      "state": "MERGED",
      "author": {
        "login": "minhngoc2512",
        "name": "minhngoc2512"
      },
      "createdAt": "2026-11-18T02:18:28Z",
      "closedAt": "2026-11-22T15:51:18Z",
      "labels": [],
      "body": "## What\nThe image viewer can browse every photo of the open conversation instead of only the one that was clicked:\n- prev/next arrow buttons on the stage and Left/Right keys;\n- a \"3 / 12\" counter and a thumbnail strip (up to 11 photos around the current one, square-cropped, click to jump);\n- a floating close button on the stage (the toolbar close button and Esc still work).\n\n## Why\nWith several photos in a chat the user had to close the viewer and click each photo again.\n\n## How\n- `ImageViewerMo..."
    },
    {
      "number": 176,
      "title": "fix(notify): keep the new-message popup content inside the window",
      "state": "MERGED",
      "author": {
        "login": "minhngoc2512",
        "name": "minhngoc2512"
      },
      "createdAt": "2026-11-18T02:18:25Z",
      "closedAt": "2026-11-22T15:48:50Z",
      "labels": [],
      "body": "## What\nThe new-message corner popup keeps all its content inside the window: the preview is capped at two lines (ending in \"…\"), the sender/group name stays on one line, and the window is sized for that content.\n\n## Why\nThe popup is a fixed-size native window (148 px). A preview that wrapped to three lines pushed the quick-reply input and \"Gửi\" button past the bottom edge, so they were cut off (seen on Linux with long group names and messages).\n\n## How\n- `gui/modals.rs`: sender name rendered wi..."
    },
    {
      "number": 175,
      "title": "fix(notify): do not re-announce reactions that happened before startup",
      "state": "CLOSED",
      "author": {
        "login": "minhngoc2512",
        "name": "minhngoc2512"
      },
      "createdAt": "2026-11-17T15:51:33Z",
      "closedAt": "2026-11-22T15:50:08Z",
      "labels": [],
      "body": "## What\nReactions that happened before the app started no longer raise an OS banner or a reaction unread count when the app is reopened.\n\n## Why\nAfter a restart the server replays recent `chat.reaction` frames. `ReactionInbox` deduplicates only in memory, so every replayed reaction on one of my messages was treated as new and announced again (e.g. \"X đã thả 👍 vào tin nhắn của bạn: …\" on every launch). The existing `ReactionEvent::historical` gate in the banner and unread loops was never set for ..."
    },
    {
      "number": 174,
      "title": "feat(gui): quick heart reaction button and exact @mention highlight",
      "state": "CLOSED",
      "author": {
        "login": "minhngoc2512",
        "name": "minhngoc2512"
      },
      "createdAt": "2026-11-17T15:33:07Z",
      "closedAt": "2026-11-27T16:58:06Z",
      "labels": [],
      "body": "## What\n- **Quick heart:** hovering a message shows a small round ❤️ button on the bubble's bottom-right corner, as in the official client; one click reacts with a heart.\n- **@mention highlight:** only the tagged name is underlined, not the words after it.\n\n## Why\n- Reacting needed a right-click and a second click.\n- The mention parser guessed the name as up to five words after `@`, so `@Minh Ngọc a xem cuối tuần…` underlined most of the sentence.\n\n## How\n- `quick_react_button` in `gui/messages...."
    },
    {
      "number": 173,
      "title": "fix(gui): settings popup spacing, borderless message menu, thread list overlap",
      "state": "MERGED",
      "author": {
        "login": "minhngoc2512",
        "name": "minhngoc2512"
      },
      "createdAt": "2026-11-17T15:33:03Z",
      "closedAt": "2026-11-22T15:51:11Z",
      "labels": [],
      "body": "## What\nLayout fixes in three places:\n- **Settings popup:** controls no longer touch or overlap; thinner input borders; visible slider rail.\n- **Message right-click menu:** borderless rows with a hover fill; the translate source list becomes a flyout beside the menu.\n- **Thread list:** long conversation names no longer run under the time.\n\n## Why\n- The Settings sidebar row set `item_spacing.x = 0`, which leaked into every tab: buttons touched, labels overlapped inputs (\"Tên hồ sơ\", proxy field),..."
    },
    {
      "number": 172,
      "title": "fix(gui): keep downloaded videos where sandboxed players can read them",
      "state": "CLOSED",
      "author": {
        "login": "minhngoc2512",
        "name": "minhngoc2512"
      },
      "createdAt": "2026-11-17T15:33:01Z",
      "closedAt": "2026-12-03T12:54:52Z",
      "labels": [],
      "body": "## What\nVideos opened in the system player are now saved to `<XDG videos dir>/ctdozlite` (usually `~/Videos/ctdozlite`) on Linux instead of `/tmp`. The leftover \"Windows Media Player\" wording in the video player toasts/tooltip is replaced with neutral text.\n\n## Why\nOn Ubuntu the default VLC is often the snap package. Snap (and flatpak) players have a private `/tmp` and cannot read hidden home folders such as `~/.cache`, so opening a video failed with `cannot open file /tmp/zlite_video_<hash>.mp4..."
    },
    {
      "number": 171,
      "title": "fix(chat): send reactions with the message's server and client ids",
      "state": "MERGED",
      "author": {
        "login": "minhngoc2512",
        "name": "minhngoc2512"
      },
      "createdAt": "2026-11-17T15:32:57Z",
      "closedAt": "2026-11-22T15:48:21Z",
      "labels": [],
      "body": "## What\nReactions sent from ctdozlite now reach other devices: `send_reaction` puts the message's server id in `rMsg.gMsgID` and its `cliMsgId` in `rMsg.cMsgID`.\n\n## Why\nBefore this change a reaction was accepted by the server (`error_code` 0) and shown locally, but never appeared on the phone or for the other participant. `gMsgID` was filled with `ChatMessage::id`, which prefers `cliMsgId` (see `re-notes/35_exact_message_identity.md`), and `cMsgID` with the message timestamp, so other clients c..."
    },
    {
      "number": 169,
      "title": "fix(ui): anti-alias circular avatars and render /-code emoticons",
      "state": "MERGED",
      "author": {
        "login": "minhngoc2512",
        "name": "minhngoc2512"
      },
      "createdAt": "2026-11-17T10:36:04Z",
      "closedAt": "2026-11-22T15:50:59Z",
      "labels": [],
      "body": "## What\n- Circular avatars (chat list, bubbles, group composites, profile, saved accounts) now have smooth edges instead of a jagged polygon rim.\n- Avatar and thumbnail textures use mipmaps, so large images drawn at ~32 px are no longer grainy.\n- Zalo `/-code` emoticons sent as text (e.g. the quick-like `/-strong`) render as emoji (👍) instead of the raw code.\n\n## Why\n- `paint_circular_image` drew a textured 48-segment mesh. egui anti-aliases its own shapes but not textured meshes, so every avata..."
    },
    {
      "number": 168,
      "title": "fix(storage): use XDG data dir on Linux and migrate legacy data",
      "state": "MERGED",
      "author": {
        "login": "minhngoc2512",
        "name": "minhngoc2512"
      },
      "createdAt": "2026-11-17T10:27:19Z",
      "closedAt": "2026-11-22T15:48:15Z",
      "labels": [],
      "body": "## What\n- Linux now stores session, history, caches and settings in `$XDG_DATA_HOME/ctdozlite` (default `~/.local/share/ctdozlite`, mode `0700`) instead of the process working directory.\n- First run copies legacy data from the most recently used old folder (working directory or `~`) into the new one; the original is left untouched.\n- macOS is unchanged; Windows keeps the working directory. `--data-dir` and `--profile` behave as before.\n\n## Why\n- On Linux the data folder was the working directory..."
    },
    {
      "number": 167,
      "title": "feat(ui): save photos and videos to the OS Downloads folder",
      "state": "MERGED",
      "author": {
        "login": "minhngoc2512",
        "name": "minhngoc2512"
      },
      "createdAt": "2026-11-17T10:06:44Z",
      "closedAt": "2026-11-22T15:50:53Z",
      "labels": [],
      "body": "## What\n- Download button for photos and videos in chat:\n  - round download button on hover over single photos, album tiles and video thumbnails;\n  - \"Tải ảnh về máy\" in the photo context menu; images/videos sent as files get \"Tải về máy\";\n  - \"Tải về\" button in the image viewer toolbar; the video player's \"Lưu về máy\" uses the same folder.\n- Photos and videos are saved straight into the **OS user's Downloads folder**. Other attachments keep the configurable per-account folder (`download_dir/<UI..."
    },
    {
      "number": 166,
      "title": "feat(ui): add Linux tray icon with unread dot",
      "state": "MERGED",
      "author": {
        "login": "minhngoc2512",
        "name": "minhngoc2512"
      },
      "createdAt": "2026-11-17T09:41:43Z",
      "closedAt": "2026-11-22T15:50:46Z",
      "labels": [],
      "body": "## What\n- Linux-only system-tray icon (StatusNotifierItem) that shows a small red dot while there are unread messages.\n- Tooltip and the first menu row show the unread count; clicking the icon raises the window; menu has \"Mở ctdozlite\" and \"Thoát\".\n- New module `src/gui/tray.rs`, wired into `ZaloGuiApp` behind `#[cfg(target_os = \"linux\")]`; new Linux-only dependency `ksni = \"0.3\"`.\n\n## Why\n- On Ubuntu the Dock takes the icon from the `.desktop` file, so the badged window icon (`load_app_icon_wit..."
    },
    {
      "number": 165,
      "title": "fix(ui): keep Ctrl+V key event when clipboard holds only an image",
      "state": "MERGED",
      "author": {
        "login": "minhngoc2512",
        "name": "minhngoc2512"
      },
      "createdAt": "2026-11-17T09:32:48Z",
      "closedAt": "2026-11-22T15:47:25Z",
      "labels": [],
      "body": "## What\n- Ctrl+V / Shift+Insert now pastes an image from the clipboard on Linux when the clipboard holds only an image (e.g. Ubuntu screenshots, `image/png` only).\n- One-line patch to the vendored `egui-winit` plus a note in `vendor/egui-winit/PATCHES.md`.\n\n## Why\n- Upstream `egui-winit` turns the paste shortcut into `Event::Paste(text)` and returns early, dropping the key event even when the clipboard has no text.\n- With an image-only clipboard the app therefore saw nothing: `is_clipboard_paste..."
    },
    {
      "number": 162,
      "title": "fix(chat): report incomplete history sync",
      "state": "MERGED",
      "author": {
        "login": "NamGTitm",
        "name": "NamGTitm"
      },
      "createdAt": "2026-11-16T14:52:04Z",
      "closedAt": "2026-11-22T15:50:39Z",
      "labels": [],
      "body": "## What\n- Surface non-fatal polling, preview, and Cloud/group fetch failures in phone sync results.\n- Report stalled history pagination as incomplete instead of silently treating it as complete.\n\n## Why\n- Issue #155 reports history sync that can be incomplete or return no messages.\n- Several phone-sync fetch errors were discarded, and group/Cloud history could stop when the server reported more pages without an advancing cursor.\n- The issue has no `--dev` logs, so the account-specific server-sid..."
    },
    {
      "number": 161,
      "title": "fix(ui): stop mention styling at message text",
      "state": "MERGED",
      "author": {
        "login": "NamGTitm",
        "name": "NamGTitm"
      },
      "createdAt": "2026-11-16T14:10:07Z",
      "closedAt": "2026-11-22T15:48:43Z",
      "labels": [],
      "body": "## What\n- Stop inline mention styling when lowercase message text follows a capitalized display-name word.\n\n## Why\n- The renderer currently absorbs words such as `dạ anh` into a multi-word `@Hoang Nam` mention, styling ordinary message text as a blue mention.\n\n## How\n- End the mention candidate when a lowercase word follows whitespace, while retaining multi-word names whose parts start with uppercase letters.\n\n## Verification\n- [x] `git diff --check` — passed.\n- [x] `cargo fmt --all -- --check` ..."
    },
    {
      "number": 159,
      "title": "fix(api): implement authentication and CORS for local REST API",
      "state": "CLOSED",
      "author": {
        "login": "NamGTitm",
        "name": "NamGTitm"
      },
      "createdAt": "2026-11-16T12:16:38Z",
      "closedAt": "2026-12-03T12:54:48Z",
      "labels": [],
      "body": "## What\n\n- Require a valid Bearer token for REST and MCP HTTP requests.\n- Restrict CORS to explicitly configured trusted origins and validate loopback Host values.\n\n## Why\n\n- The API previously allowed unauthenticated requests when CTDOZLITE_API_TOKEN was missing and used wildcard CORS.\n\n## How\n\n- Fail closed when the token is missing or invalid; compare tokens in constant time.\n- Allow preflight only for trusted origins; require authentication on the actual request.\n- Add TCP regression tests a..."
    },
    {
      "number": 154,
      "title": "fix(chat): stop re-showing reaction banners on every launch",
      "state": "MERGED",
      "author": {
        "login": "ziq3",
        "name": "Nguyen Tuan Khoi"
      },
      "createdAt": "2026-11-15T16:03:53Z",
      "closedAt": "2026-11-22T15:50:02Z",
      "labels": [],
      "body": "## What\r\n- Stop showing OS banners again, on every launch, for reactions that were already shown in an earlier run.\r\n- Persist, per account, how far reaction banners have been handled (`accounts/<uin>/reaction_banner_mark`): a mark (highest server id handled) plus pending ids whose target message was not loaded yet. Show a banner, and count the reaction as unread, only for reactions that are not done yet.\r\n\r\n## Why\r\n- Each connect pulls `610_1`/`611_1` with `lastId: 1`, so the server replays eve..."
    },
    {
      "number": 153,
      "title": "fix(net): resolve sync v2 mobile handshake failure and windows sync logger path",
      "state": "CLOSED",
      "author": {
        "login": "nguyenhoclaptrinh",
        "name": "Nguyen Truong"
      },
      "createdAt": "2026-11-15T06:06:52Z",
      "closedAt": "2026-11-15T09:00:01Z",
      "labels": [],
      "body": "## What\n- Align Sync V2 handshake payload with upstream Zalo PC two-phase flow to trigger mobile confirmation prompt.\n- Replace HTTP GET query string with POST form submission on command 12888 to avoid URI line length limits.\n- Resolve Windows sync diagnostic log path under AppData.\n\n## Why\n- Initiating Sync V2 with massive message partition query lists causes HTTP 414 URI Too Long on upstream reverse proxies and causes mobile clients to reject the unconfirmed session.\n- Logging to Unix `/tmp` o..."
    },
    {
      "number": 152,
      "title": "fix(ui): suppress console window flicker on windows media thumbnails",
      "state": "CLOSED",
      "author": {
        "login": "nguyenhoclaptrinh",
        "name": "Nguyen Truong"
      },
      "createdAt": "2026-11-15T05:59:46Z",
      "closedAt": "2026-11-15T08:59:57Z",
      "labels": [],
      "body": "## What\n- Suppress console window flicker when loading video thumbnails and native dialogs on Windows.\n\n## Why\n- Subprocesses executed via `std::process::Command::new` without `CREATE_NO_WINDOW` allocate a console host window on Windows, causing visual flicker during chat browsing.\n\n## How\n- Attached `CREATE_NO_WINDOW` (`0x0800_0000`) flag to ffmpeg and powershell subprocess calls on Windows via `std::os::windows::process::CommandExt`.\n- Documented upstream findings in `re-notes/38_sync_v2_hands..."
    },
    {
      "number": 148,
      "title": "feat(ui,media,sync): redesign file cards, fix video playback, polish …",
      "state": "MERGED",
      "author": {
        "login": "Fin12n",
        "name": "Trần Đức Thịnh"
      },
      "createdAt": "2026-11-14T04:54:31Z",
      "closedAt": "2026-11-15T02:33:53Z",
      "labels": [],
      "body": "feat(ui,media,sync): redesign file cards, fix video playback, polish composer & sync v2 protobuf\n\n<!--\nTier guide (see docs/standards/git-flow-and-pr-matrix.md):\n- Tier 1 (docs/typo/deps): keep What + Why, delete the rest.\n- Tier 2 (feature/bugfix/refactor): fill every section, tick the checks you ran.\n- Tier 3 (protocol/schema/crypto/breaking): add ADR link, evidence and rollback detail.\nUse concise bullets, not paragraphs. Never paste session.json, cookies, zpw_sek/zpw_enk, IMEI or raw capture..."
    },
    {
      "number": 145,
      "title": "fix(sync): load Sync V2 WASM from Zalo PC app.asar",
      "state": "MERGED",
      "author": {
        "login": "gr219",
        "name": "Tuyến Trần"
      },
      "createdAt": "2026-11-13T08:37:15Z",
      "closedAt": "2026-11-15T02:33:53Z",
      "labels": [],
      "body": "## What\n- \"Đồng bộ tin nhắn từ điện thoại\" now finds the Sync V2 WASM (`libzproto_wasm_bg.*.wasm`) inside an installed Zalo PC's `resources/app.asar`, not only in plain folders.\n- When the phone (V2) step cannot open a session, the sync no longer idles in the 90 s \"waiting for confirmation\" loop; it moves straight on to the pinned / queue / Cloud / group phases.\n- The final summary keeps the reason the phone step failed (\"Không đồng bộ được từ điện thoại: …\") instead of overwriting it.\n- Clearer..."
    },
    {
      "number": 144,
      "title": "feat(tui): console workspace + LLM providers + agent loop + MCP thread lock + privacy gate",
      "state": "MERGED",
      "author": {
        "login": "hoanglong149",
        "name": "Long Hoang"
      },
      "createdAt": "2026-11-13T08:28:56Z",
      "closedAt": "2026-11-15T08:59:21Z",
      "labels": [],
      "body": "## What\nTUI thành mini-workspace per-thread (không đụng bridge):\n- Console `/`: note/watch/stats/script/sum/help/find/privacy/model/provider + popup gợi ý (↑↓/Tab/Enter/Esc), Ctrl+F tìm trong chat (n/N, highlight vàng), sort recency + ghim theo GUI, footer 1 dòng + model indicator, splash boot animation, focus ring + sidebar Ctrl+B, linkify + OSC8 + attachment lines.\n- LLM đa provider (OpenAI-compatible): resolve env → opencode.json → ollama local; registry 20+ hãng (deepseek/minimax/openai/anth..."
    },
    {
      "number": 143,
      "title": "feat(bridge): Telegram ↔ Zalo text relay + quota LRU + echo-guard",
      "state": "MERGED",
      "author": {
        "login": "hoanglong149",
        "name": "Long Hoang"
      },
      "createdAt": "2026-11-13T07:45:06Z",
      "closedAt": "2026-11-15T08:59:21Z",
      "labels": [],
      "body": "## What\nBridge 2 chiều text-only Zalo ⇄ Telegram qua topic map (auto-provision forum topic):\n- `src/tg_bridge.rs` mới: poll Zalo → queue gửi Telegram (`TgJob` + retry backoff);\n  long-poll Telegram → gửi Zalo. Batch flush 1 lần/poll giữ thứ tự.\n- Quota LRU 10GB (`--bridge-quota-gb`), từ chối file đơn quá quota, bảng `bridge_files` + `bridge_sent` (echo-guard riêng, `zalo_privacy` tool).\n- CLI: `--tg-bridge --tg-map --tg-owner [--dry-run] [--media]`. Mặc định text-only; media PR sau.\n- Skip `get_..."
    },
    {
      "number": 142,
      "title": "Feature/multi account switcher",
      "state": "MERGED",
      "author": {
        "login": "ducseul",
        "name": "ducseul"
      },
      "createdAt": "2026-11-13T06:41:42Z",
      "closedAt": "2026-11-15T02:33:53Z",
      "labels": [],
      "body": "## What\r\n- Avatar menu lists the signed-in accounts (unread badge per inactive account, check mark on the current one), switches on click, and has a \"Thêm tài khoản\" entry.\r\n- \"Thêm tài khoản\" opens the existing login screen (QR or phone) with a \"Thoát thêm tài khoản\" button that returns to the previous account and cancels any pending QR/password login.\r\n- Inactive accounts keep a passive `zpw_ws` socket: their messages are stored in their own history database and raise OS banners labelled `send..."
    },
    {
      "number": 140,
      "title": "feat(bridge): Telegram ↔ Zalo text relay + quota LRU + echo-guard (PR1)",
      "state": "CLOSED",
      "author": {
        "login": "hoanglong149",
        "name": "Long Hoang"
      },
      "createdAt": "2026-11-13T04:12:35Z",
      "closedAt": "2026-11-15T09:00:19Z",
      "labels": [],
      "body": "# feat(bridge): Telegram ↔ Zalo text relay + quota LRU + echo-guard (PR1)\n\n## What\nCầu chat 2 chiều text giữa Zalo thread và Telegram topic:\n- `src/tg_bridge.rs` mới: poll Zalo (tái dùng `poll_new_messages`) → forward sang\n  Telegram (`sendMessage` + `reply_parameters`), Telegram long-poll → gửi về\n  Zalo (`send_message`/`send_group_message`).\n- Topic map `--tg-map \"<tg_chat>[/topic]:<zalo_tid>[,...]\"`, owner gate\n  `--tg-owner`, quota `--bridge-quota-gb` (mặc định 10), `--dry-run`.\n- SQLite: bả..."
    },
    {
      "number": 137,
      "title": "feat(tui): console workspace + LLM providers + MCP thread lock + privacy gate",
      "state": "MERGED",
      "author": {
        "login": "hoanglong149",
        "name": "Long Hoang"
      },
      "createdAt": "2026-11-12T10:36:00Z",
      "closedAt": "2026-11-15T08:59:21Z",
      "labels": [],
      "body": "## What\nTUI thành mini-workspace per-thread: console lệnh `/` (note/watch/stats/script/sum/help/find/privacy/model/provider) với popup gợi ý, Ctrl+F tìm trong chat (n/N, highlight), sort recency + ghim theo GUI, footer hiện model đang dùng, splash boot animation.\n\nLLM đa provider (OpenAI-compatible): resolve env → opencode.json → ollama local; registry hãng (deepseek/minimax/openai/anthropic/google/qwen/moonshot/zhipu/groq/together/xAI/Mistral/Nga+TQ...); `fetch_models` live từ server; key qua K..."
    },
    {
      "number": 136,
      "title": "fix(gui): gate poll-driven relayout + cache sidebar filter/sort",
      "state": "MERGED",
      "author": {
        "login": "hoanglong149",
        "name": "Long Hoang"
      },
      "createdAt": "2026-11-12T10:25:50Z",
      "closedAt": "2026-11-15T02:33:53Z",
      "labels": [],
      "body": "## What\n- Worker poll 1.2s gửi `ThreadsUpdated` vô điều kiện → relayout toàn bộ message list mỗi tick kể cả khi không có tin mới.\n- Sidebar filter+sort ~1300 threads chạy lại mỗi frame repaint.\n- Thêm fingerprint gate (id/preview/len/last-msg/unread) và sidebar cache 500ms.\n\n## Why\nFixes #135 — bản 0.1.1 ăn 100% CPU trên máy yếu (Air 2020 i3). Đo trên Mac: idle 43% → 20%, RAM 864MB → 421MB.\n\n## How\n- `src/gui/worker.rs`: fingerprint trước khi send, bỏ tick không đổi.\n- `src/gui/workspace.rs` + `..."
    },
    {
      "number": 134,
      "title": "fix(chat): preserve url in rich link forward text fallback",
      "state": "MERGED",
      "author": {
        "login": "cuongdm75",
        "name": "cuongdm75"
      },
      "createdAt": "2026-11-12T01:38:10Z",
      "closedAt": "2026-11-15T02:33:53Z",
      "labels": [],
      "body": "- In send_link_message_with_client_id: when sendlink fails, text fallback retains URL even if caption omitted it\n- In forward_message_with_client_id: add rich-link card forwarding flow and robust text fallback\n- In parse_chat_message: prioritize link cards over photo CDN thumbnails and correctly classify MessageKind::Link\n- Add comprehensive regression tests in tests/test_message_forward.rs\n\n<!--\nTier guide (see docs/standards/git-flow-and-pr-matrix.md):\n- Tier 1 (docs/typo/deps): keep What + Wh..."
    },
    {
      "number": 132,
      "title": "Fix UI ux",
      "state": "CLOSED",
      "author": {
        "login": "Fin12n",
        "name": "Trần Đức Thịnh"
      },
      "createdAt": "2026-11-11T07:40:28Z",
      "closedAt": "2026-11-11T18:29:18Z",
      "labels": [],
      "body": "<!--\nTier guide (see docs/standards/git-flow-and-pr-matrix.md):\n- Tier 1 (docs/typo/deps): keep What + Why, delete the rest.\n- Tier 2 (feature/bugfix/refactor): fill every section, tick the checks you ran.\n- Tier 3 (protocol/schema/crypto/breaking): add ADR link, evidence and rollback detail.\nUse concise bullets, not paragraphs. Never paste session.json, cookies, zpw_sek/zpw_enk, IMEI or raw captures.\n-->\n\n## What\n-\n\n## Why\n-\n\n## How\n-\n\n## Verification\n- [x] `cargo test --locked`\n- [x] `cargo cl..."
    },
    {
      "number": 129,
      "title": "feat(media): replace FFmpeg call video with native capture and bundled H.264",
      "state": "CLOSED",
      "author": {
        "login": "Leoaxo098",
        "name": "Leo"
      },
      "createdAt": "2026-11-10T07:22:49Z",
      "closedAt": "2026-11-15T09:01:04Z",
      "labels": [],
      "body": "## What\n\n- Replace FFmpeg call-video discovery, capture, preview and decoding with native camera APIs and bundled source-built OpenH264.\n- Rebase onto current upstream v0.1.0, preserving native Wasmtime Sync v2, persisted read points and upstream UI behavior.\n- Retain the reviewed account/history isolation, camera-off, reaction replay and read-receipt fixes.\n\n## Why\n\n- Call video should work without an FFmpeg executable/library or runtime codec download.\n- Integrate the feature without reverting..."
    },
    {
      "number": 127,
      "title": "feat(ui): attach many files and send photos as one album",
      "state": "MERGED",
      "author": {
        "login": "gr219",
        "name": "Tuyến Trần"
      },
      "createdAt": "2026-11-09T03:35:53Z",
      "closedAt": "2026-11-15T08:59:21Z",
      "labels": [],
      "body": "## What\n- Composer attachment queue (up to 50 files, same limit as Zalo PC): paste, drag-and-drop, screenshots and pickers now **append** instead of replacing the previous file.\n- `Ctrl+V` pastes every copied file — Explorer `CF_HDROP` (all entries, any type), Finder (NSURL via JXA), Linux `text/uri-list` — not only the first image.\n- Attach button opens **Chọn File / Chọn Thư mục**; file and image dialogs are multi-select; folder pick queues the visible top-level files (skips hidden, empty, sub..."
    },
    {
      "number": 125,
      "title": "fix(chat): show contact aliases in the friend list",
      "state": "CLOSED",
      "author": {
        "login": "gr219",
        "name": "Tuyến Trần"
      },
      "createdAt": "2026-11-09T02:21:25Z",
      "closedAt": "2026-11-11T18:29:11Z",
      "labels": [],
      "body": "## What\n- The friend list (\"Danh sách bạn bè\") and the sidebar now show the alias (tên gợi nhớ) the user set for a contact on the phone or official Zalo app, the same name \"Nhật Ký\" already shows.\n- `SidebarPresentation::contact_name` marks names from the friend list (`getfriends` `displayName`). These names win in `merge_thread_into` and are no longer overridden by `hydrate_threads`.\n- `upsert_thread` now stores the latest real name. Placeholders (`''`, `Người dùng …`, `Nhóm …`, all-digit IDs) ..."
    },
    {
      "number": 124,
      "title": "fix(unread): persist thread read-point to prevent recount on app reopen (#119)",
      "state": "MERGED",
      "author": {
        "login": "TIPC1110",
        "name": "ctdo"
      },
      "createdAt": "2026-11-08T12:41:34Z",
      "closedAt": "2026-11-08T12:46:41Z",
      "labels": [],
      "body": "Fixes #119.\n\n- Add last_read_msg_id column to threads table with migration and ON CONFLICT preservation\n- Persist read-point to active account SQLite on thread selection\n- Restore last_seen_id during thread hydration\n- Don't clear unread counts on session refresh under the same account\n- Only count incoming messages newer than last_seen_id for newly loaded threads\n- Add unit test verifying read-point roundtrip and re-upsert preservation\n\n<!-- This is an auto-generated comment: release notes by c..."
    },
    {
      "number": 121,
      "title": "feat: OS banner, reaction unread, preview file, vanish, voice, UI Zalo + fix 13 issues",
      "state": "MERGED",
      "author": {
        "login": "hoanglong149",
        "name": "Long Hoang"
      },
      "createdAt": "2026-11-08T04:42:48Z",
      "closedAt": "2026-11-11T18:28:24Z",
      "labels": [],
      "body": "# PR body — feat/reaction-noti-preview → ctdoteam1110:main\n\n## feat: OS banner, reaction unread, preview file, vanish, voice, UI Zalo + fix 13 issues (trên v0.0.9)\n\n15 commit, đối chiếu hành vi Zalo PC chính thức 26.11.10. Giữ nguyên incoming_popup + chime + reaction_inbox của upstream.\n\n### Đợt 1 — notification & preview\n1. **Preview file đa dạng** (`c11b030`): video thumbnail inline (CDN/ffmpeg); voice bubble ▶ + duration, mở player ngoài; doc-card phân loại PDF/Word/Excel/PPT + Mở/Lưu. Không ..."
    },
    {
      "number": 113,
      "title": "Codex/macos arm64 public release",
      "state": "CLOSED",
      "author": {
        "login": "lebad280324",
        "name": "Lê Bá Dũng"
      },
      "createdAt": "2026-11-06T17:40:40Z",
      "closedAt": "2026-11-15T09:01:00Z",
      "labels": [],
      "body": "<!--\nTier guide (see docs/standards/git-flow-and-pr-matrix.md):\n- Tier 1 (docs/typo/deps): keep What + Why, delete the rest.\n- Tier 2 (feature/bugfix/refactor): fill every section, tick the checks you ran.\n- Tier 3 (protocol/schema/crypto/breaking): add ADR link, evidence and rollback detail.\nUse concise bullets, not paragraphs. Never paste session.json, cookies, zpw_sek/zpw_enk, IMEI or raw captures.\n-->\n\n## What\n-\n\n## Why\n-\n\n## How\n-\n\n## Verification\n- [ ] `cargo test --locked`\n- [ ] `cargo cl..."
    },
    {
      "number": 105,
      "title": "feat(ui): add native download folder picker, direct UI customizer, message quote-reply, and forward dialog",
      "state": "CLOSED",
      "author": {
        "login": "cuongdm75",
        "name": "cuongdm75"
      },
      "createdAt": "2026-11-05T08:18:55Z",
      "closedAt": "2026-11-11T18:29:15Z",
      "labels": [],
      "body": "## What\n- **R1 (Download Directory)**: Replaces file picker with native Windows COM folder dialog (`IFileOpenDialog` with `FOS_PICKFOLDERS`, `SHBrowseForFolderW` / PowerShell fallbacks). Auto-creates missing target directories and displays full directory tooltips.\n- **R2 (UI Customization)**: Adds direct visual theme customizer in Appearance settings:\n  - Font family selector (`Be Vietnam Pro`, `Segoe UI`, `Arial`, `Tahoma`) with full Vietnamese glyph fallbacks.\n  - UI scaling slider (80%..=140%..."
    },
    {
      "number": 104,
      "title": "Feat/liquid glass",
      "state": "CLOSED",
      "author": {
        "login": "lebad280324",
        "name": "Lê Bá Dũng"
      },
      "createdAt": "2026-11-05T06:29:01Z",
      "closedAt": "2026-11-15T09:00:57Z",
      "labels": [],
      "body": "<!--\nTier guide (see docs/standards/git-flow-and-pr-matrix.md):\n- Tier 1 (docs/typo/deps): keep What + Why, delete the rest.\n- Tier 2 (feature/bugfix/refactor): fill every section, tick the checks you ran.\n- Tier 3 (protocol/schema/crypto/breaking): add ADR link, evidence and rollback detail.\nUse concise bullets, not paragraphs. Never paste session.json, cookies, zpw_sek/zpw_enk, IMEI or raw captures.\n-->\n\n## What\n-\n\n## Why\n-\n\n## How\n-\n\n## Verification\n- [ ] `cargo test --locked`\n- [ ] `cargo cl..."
    },
    {
      "number": 99,
      "title": "fix(harness): retry notification helper spawn on ETXTBSY",
      "state": "MERGED",
      "author": {
        "login": "gr219",
        "name": "Tuyến Trần"
      },
      "createdAt": "2026-11-05T00:39:34Z",
      "closedAt": "2026-11-06T16:19:09Z",
      "labels": [],
      "body": "## What\n- `native_notifications::invoke` now spawns the helper through a new `spawn_helper`. It retries up to 5 times (10, 20, … 50 ms backoff) when spawning fails with `ErrorKind::ExecutableFileBusy` (`ETXTBSY`).\n- Every other spawn error still maps to `HelperUnavailable`.\n\n## Why\n- The `Cargo Test Suite (Linux x86_64)` job failed on `main` at `477d6de` (a README-only commit) in [run 41862925699](https://github.com/ctdoteam1110/ctdozlite/actions/runs/41862925699):\n  - `mock_executable_timeout_a..."
    },
    {
      "number": 97,
      "title": "feat(chat): lock composer for restricted group members",
      "state": "MERGED",
      "author": {
        "login": "Leoaxo098",
        "name": "Leo"
      },
      "createdAt": "2026-11-04T14:27:49Z",
      "closedAt": "2026-11-06T16:48:50Z",
      "labels": [],
      "body": "## What\n- Respect group posting restrictions and administrator roles.\n- Show a localized notice when members cannot send messages.\n\n## Why\n- Match Zalo’s group chat behavior when only the owner and deputies can post.\n\n## How\n- Read `lockSendMsg` and group administrator metadata during group refresh.\n- Hide the composer for restricted members; show a Vietnamese or English notice based on the selected language.\n\n## Verification\n- [x] Library tests: 190 passed, 1 ignored.\n- [ ] `cargo test --locked..."
    },
    {
      "number": 96,
      "title": "feat(chat): import Zalo Desktop backups",
      "state": "CLOSED",
      "author": {
        "login": "Leoaxo098",
        "name": "Leo"
      },
      "createdAt": "2026-11-04T13:29:01Z",
      "closedAt": "2026-11-15T09:00:55Z",
      "labels": [],
      "body": "## What\n\n- Add local Zalo Desktop V2 backup import: decrypt and validate archives, merge messages, and restore matched media in conversations.\n- Recover account keys locally; preserve existing history and make repeat imports safe.\n\n## Why\n\n- Let users recover backed-up Zalo history and attachments in ctdozlite without exposing account keys or private backup data.\n\n## How\n\n- Stream and validate encrypted archives before a transactional SQLite merge.\n- Match conversations and messages by identity ..."
    },
    {
      "number": 93,
      "title": "fix(gui): restore Linux IME composition events",
      "state": "MERGED",
      "author": {
        "login": "TraiNguyenVan",
        "name": "Nguyễn Văn Trãi"
      },
      "createdAt": "2026-11-04T08:19:47Z",
      "closedAt": "2026-11-11T18:28:24Z",
      "labels": [],
      "body": "## Nội dung\n- Chuyển tiếp sự kiện preedit và commit của bộ gõ tiếng Việt trên Linux qua bản vá tích hợp `egui-winit`.\n- Xem sự kiện IME `Enabled` là thông báo tiêu điểm nhập liệu, không phải trạng thái đang ghép chữ.\n\n## Lý do\n- Trước đây, nội dung từ bộ gõ Linux không được chuyển đúng vào các ô nhập liệu; thao tác Enter cũng có thể bị chặn khi IME chỉ vừa được bật.\n\n## Cách thực hiện\n- Đưa `egui-winit 0.29.1` vào repository và chỉnh sửa để chuyển tiếp các sự kiện ghép chữ trên Linux.\n- Cập nhật..."
    },
    {
      "number": 92,
      "title": "fix/upstream-clipboard-dibfix(ui): validate Windows clipboard DIB layouts",
      "state": "CLOSED",
      "author": {
        "login": "bqqhuy",
        "name": "henryb"
      },
      "createdAt": "2026-11-04T06:36:40Z",
      "closedAt": "2026-11-06T17:02:51Z",
      "labels": [],
      "body": "## What\nHarden the Windows `CF_DIB` / `CF_DIBV5` clipboard fallback with a small pure-Rust decoder and eight synthetic regression tests.\n\n## Why\nThe current reader advertises DIBV5 support but only probes/requests format 8 (`CF_DIB`), so a clipboard exposing only format 17 is missed. It also treats bitfield pixels as fixed BGRA, which swaps colors for alternative masks and mishandles 10-bit channels/alpha. Dimensions, planes and compression are not fully validated before allocating the destinati..."
    },
    {
      "number": 90,
      "title": "fix(ui): paste clipboard images into composer on macOS",
      "state": "CLOSED",
      "author": {
        "login": "zt-hky",
        "name": "Kyle Nguyễn"
      },
      "createdAt": "2026-11-04T05:02:38Z",
      "closedAt": "2026-11-15T09:00:23Z",
      "labels": [],
      "body": "## What\n- `Cmd+V` dán ảnh từ Clipboard vào khung chat trên macOS (ảnh chụp màn hình, \"Copy Image\" từ trình duyệt/Preview, file ảnh copy trong Finder) → hiện thanh xem trước có sẵn, nhập chú thích, `Enter` để gửi.\n- Menu chuột phải khung chat hiển thị `Cmd+V` trên macOS.\n\n## Why\n- `egui-winit` 0.29.1 (`on_keyboard_input`) chỉ phát `Event::Paste` khi Clipboard có **text**, rồi `return` — sự kiện nhấn `V` bị nuốt, chỉ còn sự kiện nhả. Với Clipboard chỉ chứa ảnh, `is_clipboard_paste_triggered` không..."
    },
    {
      "number": 85,
      "title": "fix(chat): wait for file_done before sending async file attachments",
      "state": "MERGED",
      "author": {
        "login": "gr219",
        "name": "Tuyến Trần"
      },
      "createdAt": "2026-11-04T03:14:32Z",
      "closedAt": "2026-11-04T15:31:38Z",
      "labels": [],
      "body": "## What\r\n- `send_attachment` now waits for the `act_type: \"file_done\"` control event to get the `fileUrl` before calling `asyncfile/msg` (file, document and video sends).\r\n- New `fileId`-keyed waiter registry in `src/chat.rs`. It is fed by the GUI WebSocket loop (`src/gui/worker.rs`) and the `lp_control` poller (`src/call.rs`). An event that arrives before its waiter registers is kept for 120s.\r\n- Chunk upload failures and non-zero `error_code` from `asyncfile/upload` are now returned as errors...."
    },
    {
      "number": 78,
      "title": "feat(chat): nhóm chat, chống thu hồi, forward media, gửi ảnh gốc HD, chụp màn hình & typing/seen",
      "state": "MERGED",
      "author": {
        "login": "hoanglong149",
        "name": "Long Hoang"
      },
      "createdAt": "2026-11-03T07:24:58Z",
      "closedAt": "2026-11-06T16:03:00Z",
      "labels": [],
      "body": "## Mô tả các tính năng & sửa lỗi (Resolves #76, Resolves #77, Resolves #79)\n\nPR này bao gồm toàn bộ các tính năng hoàn thiện trải nghiệm trò chuyện, quản lý nhóm và các tương tác cốt lõi trên `ctdozlite`:\n\n### 1. Hiển thị Avatar thật & Tên người gửi trong nhóm chat (Closes #76)\n• Bổ sung `WorkerCmd::FetchGroupMembers`: gọi `fetch_group_profiles` (`getmg-v2`) và `get_mini_profiles` (`/api/social/group/members`) để lấy thông tin thành viên (`displayName`, `avatar` URL, vai trò `creator`/`admin`).\n..."
    },
    {
      "number": 70,
      "title": "Claude/v0.1.2",
      "state": "CLOSED",
      "author": {
        "login": "quangthoai1985",
        "name": "Dương Quang Thoại"
      },
      "createdAt": "2026-11-02T13:30:57Z",
      "closedAt": "2026-11-15T09:00:52Z",
      "labels": [],
      "body": "<!--\nTier guide (see docs/standards/git-flow-and-pr-matrix.md):\n- Tier 1 (docs/typo/deps): keep What + Why, delete the rest.\n- Tier 2 (feature/bugfix/refactor): fill every section, tick the checks you ran.\n- Tier 3 (protocol/schema/crypto/breaking): add ADR link, evidence and rollback detail.\nUse concise bullets, not paragraphs. Never paste session.json, cookies, zpw_sek/zpw_enk, IMEI or raw captures.\n-->\n\n## What\n-\n\n## Why\n-\n\n## How\n-\n\n## Verification\n- [ ] `cargo test --locked`\n- [ ] `cargo cl..."
    },
    {
      "number": 69,
      "title": "Claude/a8 media",
      "state": "CLOSED",
      "author": {
        "login": "quangthoai1985",
        "name": "Dương Quang Thoại"
      },
      "createdAt": "2026-11-02T13:30:43Z",
      "closedAt": "2026-11-15T09:00:27Z",
      "labels": [],
      "body": "<!--\nTier guide (see docs/standards/git-flow-and-pr-matrix.md):\n- Tier 1 (docs/typo/deps): keep What + Why, delete the rest.\n- Tier 2 (feature/bugfix/refactor): fill every section, tick the checks you ran.\n- Tier 3 (protocol/schema/crypto/breaking): add ADR link, evidence and rollback detail.\nUse concise bullets, not paragraphs. Never paste session.json, cookies, zpw_sek/zpw_enk, IMEI or raw captures.\n-->\n\n## What\n-\n\n## Why\n-\n\n## How\n-\n\n## Verification\n- [ ] `cargo test --locked`\n- [ ] `cargo cl..."
    },
    {
      "number": 65,
      "title": "feat(ui): add Linux close-to-tray setting",
      "state": "CLOSED",
      "author": {
        "login": "esvm4",
        "name": "Thanh Ngoc"
      },
      "createdAt": "2026-11-02T05:52:00Z",
      "closedAt": "2026-11-15T09:00:49Z",
      "labels": [],
      "body": "- Add a persisted Linux-only close-to-tray preference.\\n- Add a StatusNotifier tray item for restore and quit actions.\\n- Preserve Ctrl+Q as an explicit application exit.\n\nCo-Authored-By: Claude Opus 5 <noreply@anthropic.com>\n"
    },
    {
      "number": 62,
      "title": "feat(chat): khôi phục bộ tính năng chat trên upstream v0.0.4",
      "state": "CLOSED",
      "author": {
        "login": "thuongtin",
        "name": "Ethan"
      },
      "createdAt": "2026-11-02T00:38:31Z",
      "closedAt": "2026-11-15T09:00:45Z",
      "labels": [],
      "body": "## Nội dung và mục tiêu\n\nPR này khôi phục các phần tính năng còn lại từ nhánh phát triển cũ lên upstream v0.0.4, lấy `20e742c` làm nền. Mục tiêu là giữ lại tính năng đã xây dựng nhưng nối chúng vào kiến trúc worker, mô hình tin nhắn và vòng đời hiện tại của upstream, thay vì chép đè nguyên GUI archive.\n\nThay đổi có cả phần người dùng nhìn thấy như **emoji, reaction, mention, ảnh và điều hướng lịch sử**, lẫn nền tảng cần thiết để các phần đó giữ đúng dữ liệu khi tải lại, đổi tài khoản, gửi lỗi ho..."
    },
    {
      "number": 61,
      "title": "fix(chat): hợp nhất tin nhắn theo định danh chính xác",
      "state": "MERGED",
      "author": {
        "login": "thuongtin",
        "name": "Ethan"
      },
      "createdAt": "2026-11-01T22:29:16Z",
      "closedAt": "2026-11-02T04:32:29Z",
      "labels": [],
      "body": "## Thay đổi\n- Hợp nhất tin nhắn bằng định danh chính xác trong thread, preview và lịch sử nhóm; giữ các tin khác nhau dù trùng nội dung và thời gian.\n- Giữ client ID xuyên suốt thao tác gửi và phản hồi worker, tránh nhân đôi khi server push đến trước acknowledgement.\n- Giữ thời gian server khi acknowledgement cục bộ đến muộn, không đảo thứ tự cuộc trò chuyện.\n\n## Lý do\n- So khớp theo nội dung hoặc thời gian có thể làm mất tin hợp lệ; chỉ thêm tin cục bộ sau phản hồi cũng có thể tạo bản sao.\n- Đâ..."
    },
    {
      "number": 60,
      "title": "feat(ui): điều hướng tới tin nhắn trích dẫn đã nạp",
      "state": "MERGED",
      "author": {
        "login": "thuongtin",
        "name": "Ethan"
      },
      "createdAt": "2026-11-01T22:28:26Z",
      "closedAt": "2026-11-02T04:32:36Z",
      "labels": [],
      "body": "## Thay đổi\n- Nhấn phần trích dẫn để cuộn tới và làm nổi bật tin nhắn gốc đã nạp trong cuộc trò chuyện.\n- Định vị theo định danh chính xác, không đoán theo nội dung hay thời gian. Báo rõ khi chưa nạp hoặc định danh không duy nhất.\n\n## Lý do\n- Upstream đã hiển thị trích dẫn nhưng chưa có thao tác quay về tin gốc. Đây là phần được tách từ nhánh tính năng đã xây, không gửi lại nền dữ liệu đã được nhận.\n\n## Cách thực hiện\n- Phân giải tham chiếu server/client theo namespace và từ chối kết quả mơ hồ.\n..."
    },
    {
      "number": 59,
      "title": "feat(ui): hiển thị trạng thái quyền thông báo macOS",
      "state": "MERGED",
      "author": {
        "login": "thuongtin",
        "name": "Ethan"
      },
      "createdAt": "2026-11-01T22:16:31Z",
      "closedAt": "2026-11-02T04:32:41Z",
      "labels": [],
      "body": "## Thay đổi\n- Thêm phần hiển thị trạng thái quyền thông báo macOS và nút yêu cầu quyền riêng trong Cài đặt.\n- Chỉ bổ sung phần quản lý quyền của cầu nối thông báo native đã có trong bản tùy biến. Chưa gửi thông báo native, để không bỏ qua kiểm tra tài khoản, tắt tiếng và trạng thái cửa sổ.\n\n## Lý do\n- Helper `DailyNotifier.app` đã được đóng gói, nhưng công tắc thông báo của ứng dụng chưa thể hiện quyền do hệ điều hành cấp.\n- Không tự xin quyền khi khởi động hoặc đăng nhập; bật công tắc thông báo..."
    },
    {
      "number": 55,
      "title": "feat(chat): bảo toàn định danh và trạng thái tin nhắn",
      "state": "MERGED",
      "author": {
        "login": "thuongtin",
        "name": "Ethan"
      },
      "createdAt": "2026-11-01T14:14:31Z",
      "closedAt": "2026-11-01T15:18:16Z",
      "labels": [],
      "body": "## Nội dung\n- Tách model tin nhắn và trạng thái thành PR độc lập: loại tin, wire identity, delivery state, unread policy, reaction summary/replay ledger và sidebar presentation.\n- Bổ sung các pure helper `message_model`, `reactions`, `unread`, export cho library/binary và giá trị mặc định tại các constructor hiện có.\n\n## Lý do\n- Giữ định danh và metadata gốc qua các lần merge; tránh đánh đồng unread với kích thước history batch hoặc xóa reaction khi nhận snapshot cũ.\n- Cung cấp nền nhỏ nhất cho ..."
    },
    {
      "number": 54,
      "title": "feat(core): tải cập nhật có giới hạn và hoàn tác",
      "state": "MERGED",
      "author": {
        "login": "thuongtin",
        "name": "Ethan"
      },
      "createdAt": "2026-11-01T14:05:14Z",
      "closedAt": "2026-11-01T15:27:08Z",
      "labels": [],
      "body": "## Nội dung\n- Thêm module độc lập để tải release có giới hạn dung lượng/deadline, kiểm tên asset, size, SHA-256 tùy chọn và chữ ký định dạng executable.\n- Cài đặt giao dịch qua sibling staging/backup, launcher callback và hoàn tác nếu launch thất bại; hỗ trợ portable deferred stage/abort/drop.\n\n## Lý do\n- Ngăn ghi gói chưa xác thực lên bản đang chạy và giữ được bản cũ khi thay thế hoặc khởi chạy thất bại.\n\n## Cách thực hiện\n- Nền độc lập mới nhất: upstream `main` tại `1345f5d0cfd24fdb7d54e5caf3a..."
    },
    {
      "number": 53,
      "title": "feat(media): giới hạn tài nguyên và cô lập cache",
      "state": "MERGED",
      "author": {
        "login": "thuongtin",
        "name": "Ethan"
      },
      "createdAt": "2026-11-01T14:05:09Z",
      "closedAt": "2026-11-01T15:23:04Z",
      "labels": [],
      "body": "## Nội dung\n- Thêm module độc lập cho tải media có giới hạn, định danh cache theo tài khoản/thread/message/chất lượng và lỗi có kiểu.\n- Có cancellation ticket, ghi original qua file tạm riêng, cache account-isolated, prune cache, LRU texture và admission giới hạn trước khi spawn.\n\n## Lý do\n- Cung cấp lớp tài nguyên dùng lại để hạn chế bộ nhớ, dung lượng đĩa và số job đồng thời; không trộn adapter GUI vào PR nền tảng.\n\n## Cách thực hiện\n- Nền độc lập mới nhất: upstream `main` tại `1345f5d0cfd24fd..."
    },
    {
      "number": 52,
      "title": "fix(session): ghi phiên bằng thay thế nguyên tử",
      "state": "MERGED",
      "author": {
        "login": "thuongtin",
        "name": "Ethan"
      },
      "createdAt": "2026-11-01T14:05:04Z",
      "closedAt": "2026-11-01T15:18:19Z",
      "labels": [],
      "body": "## Nội dung\n- Ghi `session.json` qua file tạm riêng có quyền `0600` trên Unix, flush hoàn chỉnh rồi rename thay thế.\n- Bổ sung kiểm thử ghi lần hai, lỗi thay thế không phá đích, dọn file tạm và roundtrip định dạng phiên.\n\n## Lý do\n- Tránh cắt cụt file phiên khi ghi thất bại; giữ định dạng `SavedSession` và luồng đăng nhập hiện có.\n\n## Cách thực hiện\n- Nền độc lập mới nhất: upstream `main` tại `1345f5d0cfd24fdb7d54e5caf3a88e3e3b2acd4a`, đã bao gồm các PR upstream #40 và #41. Giữ nguyên thay đổi b..."
    },
    {
      "number": 51,
      "title": "feat(ci): đóng gói và kiểm tra helper macOS độc lập",
      "state": "MERGED",
      "author": {
        "login": "thuongtin",
        "name": "Ethan"
      },
      "createdAt": "2026-11-01T13:09:23Z",
      "closedAt": "2026-11-01T15:18:05Z",
      "labels": [],
      "body": "## Nội dung\n- Đóng gói độc lập 5 helper macOS theo đúng arm64, x86_64 hoặc universal của app.\n- Rebase nguyên patch lên upstream `1345f5d`; 23 file, +1349/-0, không sửa Rust hoặc giao thức.\n\n## Lý do\n- Gói macOS cần đầy đủ helper với kiến trúc đồng nhất và contract headless có thể tái lập.\n\n## Cách thực hiện\n- Compile từng Swift slice, liên kết tĩnh zstd 1.5.7 đã kiểm SHA256 và đưa BSD license vào bundle.\n- Public build không tải/đóng gói codec JS/WASM bên ngoài; missing-assets trả lỗi có hướng ..."
    },
    {
      "number": 50,
      "title": "chore(ci): strip symbols from release binaries",
      "state": "MERGED",
      "author": {
        "login": "GrootTheDeveloper",
        "name": "Dang Phuc An Khang"
      },
      "createdAt": "2026-11-01T13:04:31Z",
      "closedAt": "2026-11-01T13:29:43Z",
      "labels": [],
      "body": "## What\n- `[profile.release] strip = true`: Windows release exe 33.4 MB → 24.9 MB\n\n## Why\n- The release exe carried its symbol table\n\n## How\n- strip only; codegen unchanged. Thin LTO + `codegen-units = 1` reached 15.3 MB but used more CPU during the first seconds after start in my measurements, so it is left out\n\n## Verification\n- [x] `cargo test --locked` (107 passed)\n- [ ] `cargo clippy --all-targets -- -D warnings`: `main` already fails it (56 lib warnings); this branch adds none (per-lint co..."
    },
    {
      "number": 49,
      "title": "fix(ci): link the Windows icon on the GNU toolchain",
      "state": "MERGED",
      "author": {
        "login": "GrootTheDeveloper",
        "name": "Dang Phuc An Khang"
      },
      "createdAt": "2026-11-01T13:04:28Z",
      "closedAt": "2026-11-01T13:29:47Z",
      "labels": [],
      "body": "## What\n- `cargo build` works on `x86_64-pc-windows-gnu` (MSYS2 / MinGW) again\n\n## Why\n- `build.rs` passes the raw `app_icon.res` to the linker; GNU ld cannot read `.res`, so the GNU build fails at link time\n\n## How\n- On `target_env = \"gnu\"`, `windres` (MinGW binutils) converts the `.res` to a COFF object which is linked instead; MSVC path unchanged\n\n## Verification\n- [x] `cargo test --locked` (107 passed)\n- [ ] `cargo clippy --all-targets -- -D warnings`: `main` already fails it (56 lib warning..."
    },
    {
      "number": 48,
      "title": "perf(ui): load the CJK fallback font only when CJK text appears",
      "state": "MERGED",
      "author": {
        "login": "GrootTheDeveloper",
        "name": "Dang Phuc An Khang"
      },
      "createdAt": "2026-11-01T13:04:25Z",
      "closedAt": "2026-11-01T13:29:55Z",
      "labels": [],
      "body": "## What\n- Startup RAM 253 MB → 196 MB when no Han / Kana / Hangul text is present (offline fixture: fake session, 303 threads, 200 messages per 1-1 thread, 62k rows in `zalo_history.db`, network blocked); unchanged once CJK text shows up\n\n## Why\n- `setup_custom_fonts` read `msyh.ttc` (~20 MB) or another CJK font at every start and egui kept it for the whole run\n\n## How\n- Fonts are built without it; `ensure_cjk_font` rebuilds them with the same CJK fallback the first time such text appears in the..."
    },
    {
      "number": 47,
      "title": "perf(ui): render only what is on screen",
      "state": "MERGED",
      "author": {
        "login": "GrootTheDeveloper",
        "name": "Dang Phuc An Khang"
      },
      "createdAt": "2026-11-01T13:04:21Z",
      "closedAt": "2026-11-01T13:30:00Z",
      "labels": [],
      "body": "## What\n- Idle RAM 208 MB → 162–166 MB, idle CPU 3.0–3.4 % → 0.6–1.2 % (offline fixture: fake session, 303 threads, 200 messages per 1-1 thread, 62k rows in `zalo_history.db`, network blocked, a 2 000-message group open)\n\n## Why\n- egui laid out every bubble of the open chat each frame (2 000 galleys per repaint in a large group) and painted every thread row, downloading every avatar\n- Each group bubble scanned all threads to find the sender avatar\n- Images were decoded twice (validate, then use)..."
    },
    {
      "number": 46,
      "title": "perf(ui): move the message poll timer into the worker",
      "state": "MERGED",
      "author": {
        "login": "GrootTheDeveloper",
        "name": "Dang Phuc An Khang"
      },
      "createdAt": "2026-11-01T13:04:19Z",
      "closedAt": "2026-11-01T19:06:35Z",
      "labels": [],
      "body": "## What\n- The GUI no longer repaints every 1.2 s while idle; idle CPU 3.0–3.4 % → 2.3–2.7 % of one core (offline fixture: fake session, 303 threads, 200 messages per 1-1 thread, 62k rows in `zalo_history.db`, network blocked; the fixture itself triggers a reconnect event every ~2.4 s, so a real idle session saves more)\n\n## Why\n- The `PollMessages` trigger lived in `update()`, so `request_repaint_after(1200 ms)` re-laid out the whole UI forever just to fire a timer\n\n## How\n- A tokio interval in t..."
    },
    {
      "number": 45,
      "title": "feat(chat): resumable history sync for groups and Cloud",
      "state": "MERGED",
      "author": {
        "login": "GrootTheDeveloper",
        "name": "Dang Phuc An Khang"
      },
      "createdAt": "2026-11-01T13:04:15Z",
      "closedAt": "2026-11-01T19:06:35Z",
      "labels": [],
      "body": "> Draft. Stacked on #43 (first commit). Not yet exercised against a live account (my phone camera cannot scan the login QR right now); it reuses the same `getoldv2` call and digit-only cursor rule as the existing `LoadGroupHistory` backfill. Overlaps in purpose with the history parts of #42; happy to close if that lands first.\n\n## What\n- Settings → \"Đồng bộ ngay\" pages old history for every group and \"Cloud của tôi\" into `zalo_history.db`, with progress in the status line and a \"Dừng\" button\n- E..."
    },
    {
      "number": 44,
      "title": "perf(store): open the window faster with a large history",
      "state": "MERGED",
      "author": {
        "login": "GrootTheDeveloper",
        "name": "Dang Phuc An Khang"
      },
      "createdAt": "2026-11-01T13:04:13Z",
      "closedAt": "2026-11-01T13:29:51Z",
      "labels": [],
      "body": "> Stacked on #43 (first commit). Please review the last 3 commits; I will rebase once #43 lands.\n\n## What\n- Window shows in 0.61–0.70 s instead of 1.04–1.12 s with a large history (Windows 11, release build, offline fixture: fake session, 303 threads, 200 messages per 1-1 thread, 62k rows in `zalo_history.db`, network blocked)\n\n## Why\n- Every hydrate ran `DELETE FROM messages WHERE text = 'sendBubbleMessage'` (full table scan) and loaded every `(msg_id, thread_id)` row in the database into a Has..."
    },
    {
      "number": 43,
      "title": "fix(store): return the newest rows from messages_for",
      "state": "MERGED",
      "author": {
        "login": "GrootTheDeveloper",
        "name": "Dang Phuc An Khang"
      },
      "createdAt": "2026-11-01T13:04:04Z",
      "closedAt": "2026-11-01T13:29:53Z",
      "labels": [],
      "body": "## What\n- `messages_for(thread, n)` returns the newest `n` messages (still oldest-first) instead of the oldest `n`\n- `persist_threads` runs in one transaction\n\n## Why\n- `ORDER BY ts ASC LIMIT n` handed back the *oldest* rows, so any thread with more stored history than the hydrate limit (200 at startup, 500 when opened) reopened on stale messages and the newest ones were missing\n- In autocommit every inserted row was its own fsync\n\n## How\n- `SELECT ... FROM (SELECT ... ORDER BY ts DESC LIMIT ?2)..."
    },
    {
      "number": 42,
      "title": "docs(chat): mục lục các PR nhỏ thay thế bản tổng",
      "state": "CLOSED",
      "author": {
        "login": "thuongtin",
        "name": "Ethan"
      },
      "createdAt": "2026-11-01T12:30:11Z",
      "closedAt": "2026-11-01T13:37:47Z",
      "labels": [],
      "body": "# PR #42: chuỗi đóng góp đã rebase và chia theo dependency\n\nKhông yêu cầu review/merge monolith này. Giữ nguyên source cũ để tham chiếu; mỗi PR bên dưới có delta riêng.\n\n## Nền và trạng thái hiện tại\n\n- Upstream `main`: `1345f5d0cfd24fdb7d54e5caf3a88e3e3b2acd4a`; đã có #40/#41 và các thay đổi history/render/CJK, GNU/MSVC icon, release strip, đổi binary thành `ctdozlite`, avatar nhóm và group-call/audio mới.\n- Integration tip: `20a7412a5a78c722a709f12252ce5fe30f6a3db7`. Đã giải quyết conflict bằn..."
    },
    {
      "number": 41,
      "title": "fix(store): chọn thư mục dữ liệu ghi được trước khi khởi động",
      "state": "MERGED",
      "author": {
        "login": "thuongtin",
        "name": "Ethan"
      },
      "createdAt": "2026-11-01T12:06:21Z",
      "closedAt": "2026-11-01T13:15:57Z",
      "labels": [],
      "body": "## Thay đổi (What)\n\nBổ sung cơ chế chọn và kiểm tra thư mục dữ liệu **trước khi mở phiên đăng nhập, cache, log hoặc cơ sở dữ liệu**:\n\n- `--data-dir <PATH>` và `--data-dir=PATH` để chọn rõ thư mục dữ liệu.\n- `--print-data-dir` để chuẩn bị, in thư mục được chọn rồi thoát trước các thao tác khác.\n- `--version`/`-V` thoát trước khi chuẩn bị nơi lưu dữ liệu, không tạo Application Support chỉ để xem phiên bản.\n\n**Phạm vi PR: fix độc lập về khởi động/lưu trữ. UI tổng thể chưa được tối ưu/hoàn thiện, kh..."
    },
    {
      "number": 40,
      "title": "fix(chat): hiển thị giờ tin nhắn theo múi giờ hệ điều hành",
      "state": "MERGED",
      "author": {
        "login": "thuongtin",
        "name": "Ethan"
      },
      "createdAt": "2026-11-01T12:06:16Z",
      "closedAt": "2026-11-01T12:56:10Z",
      "labels": [],
      "body": "## Thay đổi (What)\n\nSửa cách hiển thị thời gian tin nhắn và hội thoại để dùng **múi giờ của hệ điều hành**, thay vì mặc định hiển thị UTC từ phép chia epoch.\n\n**Phạm vi PR: fix độc lập về tính đúng đắn của thời gian. UI tổng thể chưa được tối ưu/hoàn thiện, không phải lý do loại các tính năng có UI khỏi đóng góp. Chỉ mới kiểm thử trên Mac (macOS 27.0.1, Apple Silicon arm64); Windows và Linux chưa được kiểm thử.**\n\n## Lý do (Why)\n\nCách tính giờ cũ lấy epoch, chia giây rồi modulo 24. Kết quả là gi..."
    },
    {
      "number": 39,
      "title": "ci(pr): thêm bot kiểm tra PR tự động miễn phí 100%",
      "state": "CLOSED",
      "author": {
        "login": "cypherdo37",
        "name": "Đỗ Thành Công"
      },
      "createdAt": "2026-11-01T11:19:38Z",
      "closedAt": "2026-11-01T11:21:05Z",
      "labels": [],
      "body": "## What\n- Thêm job `pr-guard` vào workflow CI.\n- Tự động quét và chặn commit nhầm `session.json`, database `*.db`, file log hoặc credentials.\n- Kiểm tra chuẩn tiêu đề Conventional Commits.\n- Kiểm tra độ dài mô tả PR.\n- Xuất bảng Checklist đánh giá tự động trực tiếp trên tab Summary của PR.\n\n## Why\n- Miễn phí 100%, bảo vệ repo an toàn mà không cần thêm API key nào.\n\n## Verification\n- Chạy thử nghiệm trên chính PR này."
    },
    {
      "number": 37,
      "title": "ci(pr): thêm bot kiểm tra PR tự động miễn phí 100%",
      "state": "CLOSED",
      "author": {
        "login": "cypherdo37",
        "name": "Đỗ Thành Công"
      },
      "createdAt": "2026-11-01T11:08:00Z",
      "closedAt": "2026-11-01T11:16:37Z",
      "labels": [],
      "body": "## What\n- Thêm workflow `.github/workflows/pr-check.yml` kiểm tra tự động cho mọi Pull Request.\n- Kiểm tra bảo mật: chặn commit nhầm `session.json`, `*.db`, file log hoặc credentials.\n- Kiểm tra chuẩn tiêu đề Conventional Commits và mô tả PR.\n- Kiểm tra format mã nguồn Rust (`cargo fmt`).\n- Tự động comment bảng checklist đánh giá lên PR bằng `github-actions[bot]` mà không cần bất kỳ API key nào.\n\n## Why\n- Team nhỏ, cần tự động hóa việc review cơ bản và chặn rò rỉ dữ liệu nhạy cảm mà hoàn toàn mi..."
    },
    {
      "number": 36,
      "title": "docs: test gemini code assist bot",
      "state": "CLOSED",
      "author": {
        "login": "TIPC1110",
        "name": "ctdo"
      },
      "createdAt": "2026-11-01T11:02:25Z",
      "closedAt": "2026-11-01T11:04:21Z",
      "labels": [],
      "body": "Test PR to verify @gemini-code-assist bot review"
    },
    {
      "number": 30,
      "title": "fix(session): keep session.json on network errors, prompt only on a real expiry",
      "state": "MERGED",
      "author": {
        "login": "ngxccc",
        "name": "Ngoc Tran"
      },
      "createdAt": "2026-11-01T09:53:59Z",
      "closedAt": "2026-11-01T10:45:58Z",
      "labels": [],
      "body": "> Independent of #29, but both touch `session.rs`: #29 rewrites the domain heal path, this one the session status path. Merging #29 first keeps the conflict trivial.\n\n## What\n\n- `SessionStatus { Valid, Expired, Unreachable }` replaces `validate_session() -> bool`. Only `error_code` `600` / `-102` mean the credentials are gone; transport, HTTP, parse and unrelated codes are `Unreachable`.\n- `SessionError` carries the numeric code, so `send()` and the seven `chat.rs` call sites no longer bury it i..."
    },
    {
      "number": 29,
      "title": "fix(net): let verified endpoints win over zpw_service_map_v3",
      "state": "MERGED",
      "author": {
        "login": "ngxccc",
        "name": "Ngoc Tran"
      },
      "createdAt": "2026-11-01T07:51:20Z",
      "closedAt": "2026-11-01T10:45:09Z",
      "labels": [],
      "body": "## What\n\n- `Domains::heal_from_verified()` restores every endpoint listed in `endpoints::SERVICE_MAP_V3` whenever a session is loaded, so a verified constant always wins over what `session.json` kept.\n- `Domains::apply_service_map()`: `zpw_service_map_v3` now only fills keys that have no verified entry (`group_cloud_message`), or slots that are still empty.\n- `Domains::default()` heals itself, so a fresh QR login no longer starts on the `p*-msg-chat.zaloapp.com` / `p*-ctl-chat.zaloapp.com` long-..."
    },
    {
      "number": 28,
      "title": "Add macOS x86_64 build to CI workflow",
      "state": "MERGED",
      "author": {
        "login": "vuhuymicrosoft-bot",
        "name": "jesse"
      },
      "createdAt": "2026-11-01T07:47:58Z",
      "closedAt": "2026-11-01T10:45:58Z",
      "labels": [],
      "body": ""
    },
    {
      "number": 26,
      "title": "ci(macos): build native Intel (x86_64) .dmg alongside Apple Silicon",
      "state": "MERGED",
      "author": {
        "login": "quangnguyenn98",
        "name": "quangnguyenn98"
      },
      "createdAt": "2026-11-01T07:43:51Z",
      "closedAt": "2026-11-01T10:45:58Z",
      "labels": [],
      "body": "Turn the macos-dmg job into an arm64/x86_64 matrix (macos-14 and macos-15-intel), suffix the .dmg and artifact names with the arch, and update the release notes and README accordingly."
    },
    {
      "number": 25,
      "title": "docs: user-facing feature matrix + mdBook docs site (build only, deploy pending)",
      "state": "MERGED",
      "author": {
        "login": "ngxccc",
        "name": "Ngoc Tran"
      },
      "createdAt": "2026-11-01T07:23:30Z",
      "closedAt": "2026-11-01T10:45:58Z",
      "labels": [],
      "body": "## What\n- Add `docs/TINH_NANG.md`: a 38-row feature matrix over login, messaging, history, friends, calls and platform.\n- Add `docs/DA_BIET.md`: a page generated from the live GitHub issue list, never hand-edited.\n- Extend `docs/KHAC_PHUC_SU_CO.md` with session expiry, friend-list 404, multi-account working directories and re-scan QR cases.\n- Add `book.toml`, `scripts/gen-known-issues.sh`, `scripts/build-docs.sh` and `.github/workflows/docs.yml` to render `docs/*.md` as a static site.\n- Link the..."
    },
    {
      "number": 18,
      "title": "fix(release): derive version from Cargo.toml and generate release notes",
      "state": "MERGED",
      "author": {
        "login": "ngxccc",
        "name": "Ngoc Tran"
      },
      "createdAt": "2026-11-01T06:30:43Z",
      "closedAt": "2026-11-01T10:45:58Z",
      "labels": [],
      "body": "## What\n- Make `Cargo.toml` the single source of truth for the release version.\n- Derive every artifact name, package metadata and installer version from it in CI.\n- Replace the hand-written release body with GitHub's generated notes (merged PRs).\n\n## Why\n- Issue #2: `v0.0.2` shipped 9 assets still named `0.0.1` because the version was hardcoded in 6 places.\n- Release descriptions were maintained by hand and duplicated the README install section.\n- A tag could be pushed with a version that did n..."
    },
    {
      "number": 11,
      "title": "docs(harness): add engineering standards and issue workflow",
      "state": "MERGED",
      "author": {
        "login": "ngxccc",
        "name": "Ngoc Tran"
      },
      "createdAt": "2026-11-01T05:43:08Z",
      "closedAt": "2026-11-01T10:45:05Z",
      "labels": [],
      "body": "## What\r\n- Add `AGENTS.md` with build/test commands, architecture map and non-negotiables.\r\n- Add `GLOSSARY.md` with session/protocol/chat/runtime vocabulary and `INV-1..4`.\r\n- Add nine standards under `docs/standards/`: comments, API/errors, SQLite, concurrency, testing, security, git flow, issue tracking, domain docs.\r\n- Add `docs/adr/README.md` template + index; link the standards from `docs/README.md`.\r\n- Add GitHub issue forms (bug, feature, task, sub-issue) and ignore local agent tooling a..."
    }
  ]
};
