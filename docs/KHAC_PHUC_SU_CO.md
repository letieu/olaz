# Xử lý sự cố thường gặp

Bảng tra cứu các mã lỗi trả về từ máy chủ Zalo và các vấn đề môi trường khi biên dịch hoặc vận hành `ctdozlite`.

---

## 1. Mã lỗi giao thức Zalo

| Mã lỗi | Thông điệp từ server | Nguyên nhân | Cách xử lý trong ứng dụng |
|---|---|---|---|
| `18012` | `Invalid status` | Đã quét mã QR trên điện thoại nhưng chưa bấm xác nhận đăng nhập. | Tiếp tục long-polling chờ người dùng xác nhận trên điện thoại. |
| `18060` | `Invalid encryption protocol` | Payload gửi lên chưa được mã hóa qua `ParamCipher v2`. | Bọc tham số qua module `src/param_cipher.rs`. |
| `18022` | `Invalid Signature` | Sai chữ ký `signkey` do thừa hoặc thiếu tham số trong chuỗi băm MD5. | Chỉ đưa các tham số chính vào hàm tạo `signkey`. |
| `600` / `-102` | `zpw_sek` thiếu hoặc hết hạn | Cookie `zpw_sek` không được đính kèm cho domain đích hoặc phiên đã hết hạn trên server. | Tự động gắn `zpw_sek` cho toàn bộ các domain `*.zaloapp.com` / `*.chat.zalo.me`; nếu hết hạn thì xóa `session.json` và tạo mã QR mới. |
| `114` | `Tham số không hợp lệ` | Sai kiểu dữ liệu của các trường JSON lồng nhau (ví dụ `threadIdLocalMsgId`). | Chuẩn hóa định dạng chuỗi JSON trước khi mã hóa `params`. |
| `429` | `Too Many Requests` | Gọi API tải danh bạ (`getfriends`) quá dày. | Chỉ gọi `getfriends` khi khởi tạo hoặc khi người dùng bấm làm mới; vòng lặp định kỳ chỉ gọi `get_last_msgs`. |

---

## 2. Lỗi biên dịch và hiển thị

### 2.1. Lỗi CMake khi biên dịch `audiopus_sys` / `opus-sys`
- **Triệu chứng:** CMake 4.0+ báo lỗi `Compatibility with CMake < 3.5 has been removed`.
- **Cách khắc phục:** Đặt biến môi trường `CMAKE_POLICY_VERSION_MINIMUM=3.5` trước khi chạy `cargo build`, hoặc cài sẵn `opus` và `pkg-config` qua trình quản lý gói hệ thống (`brew install opus pkg-config` trên macOS, `libopus-dev` trên Ubuntu/Debian).

### 2.2. Lỗi hiển thị tiếng Việt trong GUI
- **Nguyên nhân:** Font mặc định của `egui` không chứa đầy đủ bảng mã Unicode tiếng Việt.
- **Cách khắc phục:** Hàm `setup_custom_fonts` trong `src/gui/theme.rs` tự động tìm và nạp các font hệ thống hỗ trợ tiếng Việt (`Segoe UI`, `Arial`, `Tahoma`, `NotoSans`, `DejaVuSans`, `Ubuntu`). Nếu chạy trên bản Linux tối giản chưa có font, hãy cài gói `fonts-noto-core` hoặc `fonts-dejavu-core`.

### 2.3. Không giải mã được hình ảnh cuộc gọi video
- **Nguyên nhân:** Tính năng gọi video H.264 sử dụng `ffmpeg` để thu hình từ thiết bị camera và giải mã luồng video nhận về.
- **Cách khắc phục:** Kiểm tra `ffmpeg -version` trong terminal và đảm bảo `ffmpeg` đã nằm trong `PATH` của hệ thống.

---

## 3. Sự cố phiên đăng nhập

### 3.1. "Phiên đăng nhập trong session.json đã hết hạn" dù vừa đăng nhập

**Đã khắc phục từ `v0.1.4+`** ([`#21`](https://github.com/ctdoteam1110/ctdozlite/issues/21)) và **gia cố thêm ở `v0.1.7`**:

- Các lỗi mạng tạm thời (mất Wi-Fi, DNS chập chờn, HTTP 404/500 ở một host ứng viên) không còn tự ý xoá `session.json`, đồng thời `--logout` giữ nguyên cơ sở dữ liệu lịch sử cục bộ `accounts/<uin>_history.db`.
- Từ `v0.1.7`, `session.json` được mã hoá cục bộ qua `session_vault` (Windows DPAPI theo user; macOS/Linux theo khóa AEAD gắn máy/người dùng). Nếu bạn chép `session.json` từ máy khác hoặc user OS khác sang, ứng dụng sẽ không giải mã được khóa phiên cũ và yêu cầu quét QR đăng nhập lại.
- Nếu cần kiểm tra lỗi mạng thực tế, chạy `ctdozlite --gui --dev` để xem log trong Dev Inspector.

### 3.2. TUI trống hoặc lỗi `HTTP 404 Not Found` trên `.zaloapp.com`

**Đã khắc phục từ `v0.1.4+`** ([`#22`](https://github.com/ctdoteam1110/ctdozlite/issues/22), [`#27`](https://github.com/ctdoteam1110/ctdozlite/issues/27)) nhờ danh sách host chuẩn hoá và tự động failover trong `src/endpoints.rs`.

Nếu bạn gặp lỗi do tệp `session.json` quá cũ từ các bản `v0.1.2` trở về trước (hiện từ `v0.1.7` `session.json` cũng đã được mã hoá qua `session_vault`), hãy đăng nhập lại bằng `ctdozlite --logout` rồi quét QR mới để tạo lại bản đồ domain chuẩn `.chat.zalo.me` sạch sẽ.

### 3.3. Dùng nhiều tài khoản trên cùng một máy

Từ `v0.1.6`–`v0.1.7`, bạn có thể thêm và chuyển đổi nhiều tài khoản ngay trong **cùng một cửa sổ GUI** (bộ chọn tài khoản ở thanh bên): mỗi tài khoản được cô lập bằng `accounts/<uin>_history.db` (SQLite v8 khóa `owner_uin` trong `storage_meta`), `accounts/<uin>_threads.json` (summary-only) và `AppSettings` riêng.

Nếu muốn mở **hai cửa sổ chạy song song** hai tài khoản cùng lúc (vì cơ chế `Single-Instance` khóa theo thư mục dữ liệu), hãy dùng `--profile <TÊN>` hoặc `--data-dir <ĐƯỜNG_DẪN>`:

```bash
ctdozlite --profile work --gui
# hoặc chỉ định thư mục riêng:
ctdozlite --data-dir ~/zalo-work --gui
```

Không chạy từ thư mục không có quyền ghi (ví dụ `C:\Program Files`) — ứng dụng sẽ kích hoạt thư mục dự phòng hoặc báo lỗi ghi phiên.

### 3.4. Đóng app xong mở lại phải quét QR

Kiểm tra bốn điểm:

1. Thư mục dữ liệu (xem bằng `ctdozlite --print-data-dir`) có quyền ghi hay không.
2. Có đang chạy kèm `--profile` hoặc `--data-dir` khác so với lần đăng nhập trước không.
3. Có chép `session.json` từ máy khác / tài khoản OS khác sang không (`session_vault` từ `v0.1.7` không cho phép phát lại phiên chép từ máy khác).
4. Trên điện thoại Zalo (*Cài đặt → Tài khoản và bảo mật → Lịch sử đăng nhập*), phiên máy tính trước đó còn hiệu lực hay đã bị đăng xuất thủ công.
