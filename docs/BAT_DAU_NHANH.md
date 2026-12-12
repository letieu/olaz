# Bắt đầu nhanh (Dành cho người dùng phổ thông)

Chào mừng bạn đến với **ctdozlite** (`v0.1.7`) — ứng dụng nhắn tin Zalo trên máy tính được thiết kế gọn nhẹ tối đa, không cần gõ dòng lệnh hay am hiểu kỹ thuật vẫn cài đặt và sử dụng hằng ngày dễ dàng.

> **Lưu ý minh bạch:** `ctdozlite` là dự án mã nguồn mở miễn phí, phát triển độc lập bởi cộng đồng để chạy nhẹ trên Windows, macOS và Linux; **không thuộc VNG Corporation hay Zalo**.

---

## 1. ctdozlite có gì khác so với Zalo PC thông thường?

- **Siêu nhẹ (~97 MB RAM):** Tiết kiệm hơn **94% bộ nhớ** so với bản Zalo PC chạy nền trình duyệt (~1.900 MB), mở lên gần như tức thì (`< 0,15 giây`), phù hợp cả máy văn phòng cấu hình thấp hoặc laptop hay mở nhiều tab.
- **Giữ nguyên tin nhắn trên máy bạn:** Lịch sử trò chuyện và tệp đã tải nằm ngay trên ổ cứng máy tính, tách biệt từng tài khoản.
- **Dùng nhiều tài khoản cùng lúc:** Chuyển đổi nhanh giữa tài khoản cá nhân và công việc ngay trong một cửa sổ mà không bị trộn lẫn tin nhắn.

---

## 2. Bước 1 — Tải về và mở ứng dụng

Bạn tải bộ cài tại **[Trang tải về ctdozlite](https://ctdoteam1110.github.io/ctdozlite/#download)** hoặc trang **[GitHub Releases mới nhất](https://github.com/ctdoteam1110/ctdozlite/releases/latest)**:

### Windows (Windows 10 / 11)
- **Muốn cài vào máy như app bình thường:** Tải file `ctdozlite-<phiên-bản>-setup-windows-x86_64.exe`, nhấn đúp chuột để cài và mở từ màn hình Desktop / Start Menu.
- **Muốn tải về bấm chạy ngay không cần cài:** Tải file `ctdozlite-<phiên-bản>-portable-windows-x86_64.exe`, bỏ vào một thư mục riêng rồi nhấn đúp để mở.
- **Nếu Windows hiện bảng xanh *"Windows protected your PC"*:** Vì đây là phần mềm cộng đồng miễn phí chưa mua chữ ký số thương mại, bạn bấm dòng chữ nhỏ **More info** (Thông tin thêm) → rồi bấm **Run anyway** (Vẫn chạy).

### macOS (MacBook chip Apple Silicon M1–M4 hoặc Intel)
1. Tải đúng file `.dmg`:
   - Máy dùng **chip M1 / M2 / M3 / M4**: chọn bản `macos-arm64.dmg`.
   - Máy **Mac Intel đời cũ**: chọn bản `macos-x86_64.dmg` (hoặc dùng bản `macos.dmg` Universal cho cả hai).
2. Mở file `.dmg`, kéo biểu tượng **ctdozlite** vào thư mục **Applications**.
3. Lần đầu mở nếu macOS hỏi xác nhận app tải từ Internet, hãy **bấm chuột phải (hoặc giữ Control + click)** vào icon `ctdozlite` trong *Applications* → chọn **Open** → bấm **Open** một lần nữa là xong (những lần sau mở bình thường).

### Linux (Ubuntu, Debian, Fedora…)
- Cách nhanh nhất không cần cài: tải file `.AppImage`, nhấn chuột phải → **Properties** → bật **Allow executing file as program**, rồi nhấn đúp để mở.
- Xem thêm các gói `.deb`, `.rpm`, `.tar.gz` trong [Hướng dẫn cài đặt chi tiết](CAI_DAT.md).

---

## 3. Bước 2 — Đăng nhập bằng mã QR

1. Mở ứng dụng **ctdozlite** — màn hình chính sẽ hiện **mã QR đăng nhập** (giống hệt lúc mở Zalo Web).
2. Mở **Zalo trên điện thoại** → bấm biểu tượng **Quét mã QR** ở góc trên bên phải → đưa camera vào màn hình máy tính → bấm **Đăng nhập**.
3. **Nếu để lâu quên quét (quá 3 phút):** Mã QR sẽ **tự động làm mờ** để tránh bạn quét nhầm mã đã hết hạn. Chỉ cần bấm nút **Tạo / Làm mới mã QR** để lấy mã mới.
4. Các lần mở ứng dụng tiếp theo, máy tự nhớ phiên đăng nhập sẵn có, không cần quét lại mã QR nữa.

---

## 4. Bước 3 — Lấy lại tin nhắn cũ từ điện thoại

Khi mới đăng nhập lần đầu, để kéo lịch sử tin nhắn cũ từ điện thoại sang máy tính:

1. Mở **Cài đặt** (biểu tượng bánh răng ⚙️ ở cột bên trái) → chọn mục **Đồng bộ tin nhắn**.
2. Bấm **Bắt đầu đồng bộ**, sau đó xác nhận thông báo hiện lên trên điện thoại Zalo của bạn.
3. Nếu bạn đang dùng Zalo PC chính thức trên máy và đã sao lưu sẵn tệp `.zl.zip`, có thể bấm **Nhập bản sao lưu Zalo Desktop** (xem thêm [hướng dẫn nhập bản sao lưu](HUONG_DAN_SAO_LUU_ZALO.md)).

---

## 5. Những thao tác tiện lợi dùng hằng ngày

| Việc muốn làm | Cách thao tác nhanh |
|---|---|
| **Gửi ảnh chụp màn hình** | Chụp ảnh màn hình rồi nhấn **`Ctrl + V`** (Windows/Linux) hoặc **`Cmd + V`** (macOS) trực tiếp vào ô chat — hoặc kéo thả ảnh/tệp thẳng vào cửa sổ. |
| **Thả tim / Trả lời nhanh** | Rê chuột qua bong bóng tin nhắn để bấm **`❤️`**, **Trả lời**, **Chuyển tiếp** — hoặc nhấn **chuột phải** để hiện đủ menu (sao chép, ghim, thu hồi, xoá phía tôi). |
| **Tìm bạn bè / tin nhắn cũ** | Gõ vào ô tìm kiếm phía trên danh sách chat — hỗ trợ **gõ không dấu** (ví dụ gõ `tuan anh` vẫn ra `Tuấn Anh`). |
| **Xem tài liệu ngay trong app** | Bấm trực tiếp vào tệp **PDF, Word, Excel, PowerPoint, ảnh, tệp nén** để xem trước luôn mà không cần mở phần mềm ngoài. |
| **Lưu tệp về máy** | Bấm nút tải trên tệp/ảnh — tệp được lưu vào đúng thư mục tải bạn đã chọn trong Cài đặt. |
| **Phân loại Ưu tiên / Khác & Tắt thông báo** | Dùng các tab **Tất cả / Ưu tiên / Khác**; bấm chuột phải vào hội thoại để **Ghim** hoặc **Tắt thông báo** (trạng thái tắt thông báo tự đồng bộ hai chiều với Zalo PC). |
| **Hẹn giờ gửi tin nhắn** | Bấm biểu tượng **đồng hồ `🕒`** ngay cạnh ô nhập tin nhắn để đặt giờ gửi tự động hoặc nhắc hẹn. |

---

## 6. Dùng nhiều tài khoản & Bảo vệ riêng tư

- **Thêm / Chuyển nhiều tài khoản:** Ở thanh bên trái có nút quản lý tài khoản giúp bạn đăng nhập thêm số Zalo thứ hai và chuyển qua lại nhanh chóng. Dữ liệu và tin nhắn của từng tài khoản được tách biệt riêng, **không bị lẫn vào nhau**.
- **Khóa màn hình bằng mã PIN 4 số:** Bật trong **Cài đặt → Quyền riêng tư**. Khi đứng dậy rời bàn làm việc, nhấn **`Ctrl + L`** (hoặc bấm biểu tượng ổ khóa trên thanh tiêu đề) để khóa app ngay lập tức — nội dung thông báo tin nhắn mới cũng được ẩn đi khi đang khóa.
- **Thu gọn xuống khay hệ thống (System Tray):** Khi bấm nút đóng `X`, bạn có thể bật chế độ cho app chạy ngầm ở góc taskbar (Windows / Linux) để vẫn nhận thông báo tin nhắn mới bình thường.
- **An toàn tài khoản:** Tuyệt đối **không gửi thư mục dữ liệu hay tệp `session.json`** cho người lạ. Từ `v0.1.7`, phiên đăng nhập đã được mã hóa riêng theo máy tính của bạn; nếu nghi ngờ lộ phiên, mở ngay Zalo trên điện thoại (*Cài đặt → Tài khoản và bảo mật → Lịch sử đăng nhập*) để đăng xuất từ xa.

---

## 7. Cập nhật phiên bản mới

- Mặc định **ctdozlite** tự động kiểm tra khi có bản ổn định mới và hiện thông báo **Có bản cập nhật mới** để bạn bấm **Cập nhật ngay** chỉ với 1 click.
- Trong **Cài đặt → Thông tin**, mục nhận bản thử nghiệm (**Beta**) mặc định nên để **tắt** nếu bạn ưu tiên sự ổn định hằng ngày.

---

## 8. Hỏi đáp nhanh

- **Dùng ctdozlite có làm mất tin nhắn trên điện thoại không?**
  Không. Tin nhắn trên điện thoại vẫn giữ nguyên như khi bạn dùng Zalo Web hoặc Zalo PC.
- **Những gì hiện chưa hỗ trợ?**
  Hiện chưa ghi âm gửi **tin nhắn thoại** trực tiếp và chưa hỗ trợ sửa tin nhắn đã gửi. Để gọi video có hình ảnh cần máy có sẵn `ffmpeg` (chi tiết trạng thái từng tính năng xem tại [Tính năng & giới hạn](TINH_NANG.md)).
- **Gặp lỗi hoặc không đăng nhập được thì xem ở đâu?**
  Xem nhanh [Xử lý sự cố thường gặp](KHAC_PHUC_SU_CO.md), [Danh sách lỗi đã biết](DA_BIET.md), hoặc gửi báo lỗi tại [GitHub Issues](https://github.com/ctdoteam1110/ctdozlite/issues) *(nhớ xóa/che thông tin cá nhân khi chụp ảnh màn hình)*.
