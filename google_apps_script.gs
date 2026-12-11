// Dán toàn bộ đoạn code này vào Google Apps Script (Tiện ích mở rộng -> Apps Script)
// Sau đó bấm Triển khai (Deploy) -> Tùy chọn triển khai mới -> Ứng dụng web (Web app)
// Quyền truy cập: "Bất kỳ ai" (Anyone) -> Sao chép URL Web App dán vào mục Cài đặt của phần mềm.

function doPost(e) {
  try {
    var sheet = SpreadsheetApp.getActiveSpreadsheet().getActiveSheet();

    // Tự động tạo dòng tiêu đề nếu sheet còn trống
    if (sheet.getLastRow() === 0) {
      sheet.appendRow([
        "Mã đơn",
        "Ngày lên đơn",
        "Ngày trả đơn",
        "Giờ trả đơn",
        "Thời gian tạo",
        "Tên khách hàng",
        "Số điện thoại",
        "Danh sách món đặt",
        "Giảm giá (VNĐ)",
        "Tổng tiền (VNĐ)",
        "Trạng thái",
        "Ghi chú",
        "Cửa hàng"
      ]);
      sheet.getRange(1, 1, 1, 13).setFontWeight("bold");
    }

    var raw = e && e.postData && e.postData.contents ? e.postData.contents : "{}";
    var data = JSON.parse(raw);

    if (data.type === "ping") {
      sheet.appendRow([
        "TEST-KET-NOI",
        data.order_date || "",
        "",
        "",
        data.created_at || "",
        "Kiểm tra kết nối",
        "",
        "Kết nối Google Sheet thành công!",
        0,
        0,
        "OK",
        "",
        data.shop_name || ""
      ]);
    } else {
      sheet.appendRow([
        data.code || "",
        data.order_date || "",
        data.delivery_date || "",
        data.delivery_time || "",
        data.created_at || "",
        data.customer_name || "",
        data.customer_phone || "",
        data.items_text || "",
        data.discount || 0,
        data.total || 0,
        data.status || "",
        data.note || "",
        data.shop_name || ""
      ]);
    }

    return ContentService
      .createTextOutput(JSON.stringify({ ok: true }))
      .setMimeType(ContentService.MimeType.JSON);
  } catch (err) {
    return ContentService
      .createTextOutput(JSON.stringify({ ok: false, error: String(err) }))
      .setMimeType(ContentService.MimeType.JSON);
  }
}
