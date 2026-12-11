// Dán toàn bộ đoạn code này vào Google Apps Script (Tiện ích mở rộng -> Apps Script)
// Sau đó bấm Triển khai (Deploy) -> Tùy chọn triển khai mới -> Ứng dụng web (Web app)
// Quyền truy cập: "Bất kỳ ai" (Anyone) -> Sao chép URL Web App (/exec) dán vào mục Cài đặt của phần mềm.

function appendOrderPayload(raw) {
  var sheet = SpreadsheetApp.getActiveSpreadsheet().getActiveSheet();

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

  var data = JSON.parse(raw || "{}");
  if (!data || (!data.code && !data.customer_name && !data.items_text)) {
    return;
  }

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

function doPost(e) {
  try {
    var raw = "{}";
    if (e && e.postData && e.postData.contents) {
      raw = e.postData.contents;
    } else if (e && e.parameter && e.parameter.payload) {
      raw = e.parameter.payload;
    }
    appendOrderPayload(raw);
    return ContentService
      .createTextOutput(JSON.stringify({ ok: true }))
      .setMimeType(ContentService.MimeType.JSON);
  } catch (err) {
    return ContentService
      .createTextOutput(JSON.stringify({ ok: false, error: String(err) }))
      .setMimeType(ContentService.MimeType.JSON);
  }
}

function doGet(e) {
  try {
    if (e && e.parameter && e.parameter.payload) {
      appendOrderPayload(e.parameter.payload);
      return ContentService
        .createTextOutput(JSON.stringify({ ok: true }))
        .setMimeType(ContentService.MimeType.JSON);
    }
    return ContentService
      .createTextOutput(JSON.stringify({ ok: true, message: "Web App đang hoạt động" }))
      .setMimeType(ContentService.MimeType.JSON);
  } catch (err) {
    return ContentService
      .createTextOutput(JSON.stringify({ ok: false, error: String(err) }))
      .setMimeType(ContentService.MimeType.JSON);
  }
}
