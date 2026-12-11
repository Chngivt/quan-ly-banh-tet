# Quản Lý Bán Hàng - Tiệm Bánh Tét (Rust + GitHub Pages)

Phần mềm quản lý bán hàng (POS) viết bằng **100% Rust** biên dịch sang **WebAssembly (WASM)** bằng framework `Yew` + `Trunk`, chạy trực tiếp trên **GitHub Pages** (`https://<ten-tai-khoan>.github.io/<ten-repo>/`).

## Tính năng chính
- **Bán Hàng (POS)**: Tìm kiếm theo tên/loại bánh, thêm vào giỏ hàng, chỉnh số lượng, giảm giá, ghi chú giao hàng, xuất hóa đơn và in (`In Hóa Đơn`).
- **Sản Phẩm & Kho**: Thêm, sửa, xóa sản phẩm bánh tét, cảnh báo tự động các món sắp hết hàng (`<= 5`).
- **Đơn Hàng**: Tra cứu mã đơn (`BT-0001`), xác nhận thu tiền cho đơn đặt trước, hủy đơn (tự động hoàn lại tồn kho), xem/in lại hóa đơn.
- **Báo Cáo & Sao Lưu**: Thống kê doanh thu, top bánh tét bán chạy, xuất/nhập file sao lưu `.json` để chuyển dữ liệu giữa các máy.

## Cách đưa lên GitHub và chạy bằng tên miền GitHub Pages
1. Tạo 1 repository mới trên GitHub (ví dụ: `quan-ly-banh-tet`).
2. Đẩy toàn bộ mã nguồn trong thư mục này lên nhánh `main` (hoặc `master`) của repository đó.
3. Trên GitHub, vào **Settings** -> **Pages**.
4. Tại mục **Build and deployment** -> **Source**, chọn **GitHub Actions**.
5. Vào tab **Actions** để xem workflow `Deploy Bánh Tét POS to GitHub Pages` chạy xong (mất khoảng 1-2 phút).
6. Truy cập đúng đường dẫn GitHub Pages của bạn (ví dụ `https://<ten-tai-khoan>.github.io/quan-ly-banh-tet/`), ai nhập đúng tên miền này đều mở và sử dụng được ngay.

> Lưu ý: Nếu bạn muốn giữ link mặc định `https://<ten-tai-khoan>.github.io/` (không có phần `/<ten-repo>`), hãy đặt tên repository đúng bằng `<ten-tai-khoan>.github.io`.

## Chạy kiểm thử / phát triển ở máy cá nhân
```bash
# Chạy unit test logic nghiệp vụ
cargo test

# Cài target WebAssembly và Trunk (nếu chưa có)
rustup target add wasm32-unknown-unknown
cargo install trunk

# Chạy bản dev trên máy
trunk serve --open
```
