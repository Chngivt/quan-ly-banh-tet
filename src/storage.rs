use gloo_storage::{LocalStorage, Storage};
use serde::Serialize;
use wasm_bindgen::JsCast;
use web_sys::{Blob, BlobPropertyBag, HtmlAnchorElement, RequestInit, RequestMode, Url};

use crate::models::{AppData, Order};

const STORAGE_KEY: &str = "banh_tet_pos_v1";

pub fn load_data() -> AppData {
    LocalStorage::get::<AppData>(STORAGE_KEY).unwrap_or_else(|_| {
        let seeded = AppData::default_seeded();
        save_data(&seeded);
        seeded
    })
}

pub fn save_data(data: &AppData) {
    let _ = LocalStorage::set(STORAGE_KEY, data);
}

pub fn current_timestamp_str() -> String {
    let now = js_sys::Date::new_0();
    let year = now.get_full_year();
    let month = now.get_month() + 1;
    let day = now.get_date();
    let hour = now.get_hours();
    let min = now.get_minutes();
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{min:02}")
}

pub fn today_date_str() -> String {
    let now = js_sys::Date::new_0();
    let year = now.get_full_year();
    let month = now.get_month() + 1;
    let day = now.get_date();
    format!("{year:04}-{month:02}-{day:02}")
}

#[derive(Serialize)]
struct GoogleSheetPayload<'a> {
    #[serde(rename = "type")]
    kind: &'a str,
    code: &'a str,
    order_date: &'a str,
    delivery_date: &'a str,
    delivery_time: &'a str,
    created_at: &'a str,
    customer_name: &'a str,
    customer_phone: &'a str,
    items_text: String,
    discount: u64,
    total: u64,
    status: &'a str,
    note: &'a str,
    shop_name: &'a str,
}

fn validate_apps_script_url(webhook_url: &str) -> Result<String, String> {
    let url = webhook_url.trim();
    if url.is_empty() {
        return Err("Chưa nhập đường dẫn Google Apps Script Web App URL.".to_string());
    }
    if url.contains("docs.google.com/spreadsheets") {
        return Err("Bạn đang dán nhầm link file Google Sheet! Hãy vào Tiện ích mở rộng -> Apps Script -> Triển khai Ứng dụng web và dán link kết thúc bằng /exec.".to_string());
    }
    if url.ends_with("/dev") {
        return Err("Bạn đang dán link /dev (chỉ dùng thử). Hãy bấm Triển khai -> Ứng dụng web và copy link kết thúc bằng /exec.".to_string());
    }
    if !url.starts_with("https://script.google.com/macros/") {
        return Err("Link Web App phải bắt đầu bằng https://script.google.com/macros/... và kết thúc bằng /exec.".to_string());
    }
    Ok(url.to_string())
}

fn post_json_no_cors(webhook_url: &str, json_body: &str) -> Result<(), String> {
    let url = validate_apps_script_url(webhook_url)?;
    let window = web_sys::window().ok_or("Không truy cập được cửa sổ trình duyệt.")?;

    // Pure simple POST request (no custom Headers object) so browser sends text/plain body cleanly across no-cors.
    let opts = RequestInit::new();
    opts.set_method("POST");
    opts.set_mode(RequestMode::NoCors);
    opts.set_body(&wasm_bindgen::JsValue::from_str(json_body));

    let _promise = window.fetch_with_str_and_init(&url, &opts);
    Ok(())
}

pub fn push_order_to_google_sheet(
    webhook_url: &str,
    order: &Order,
    shop_name: &str,
) -> Result<(), String> {
    let items_text = order
        .items
        .iter()
        .map(|i| format!("{} (x{})", i.name, i.quantity))
        .collect::<Vec<_>>()
        .join(", ");

    let payload = GoogleSheetPayload {
        kind: "order",
        code: &order.code,
        order_date: &order.order_date,
        delivery_date: &order.delivery_date,
        delivery_time: &order.delivery_time,
        created_at: &order.created_at,
        customer_name: &order.customer_name,
        customer_phone: &order.customer_phone,
        items_text,
        discount: order.discount,
        total: order.total,
        status: order.status.label(),
        note: &order.note,
        shop_name,
    };

    let body = serde_json::to_string(&payload)
        .map_err(|_| "Không thể tạo dữ liệu JSON gửi sang Google Sheet.".to_string())?;
    post_json_no_cors(webhook_url, &body)
}

pub fn ping_google_sheet(webhook_url: &str, shop_name: &str) -> Result<(), String> {
    let payload = GoogleSheetPayload {
        kind: "ping",
        code: "TEST-KET-NOI",
        order_date: &today_date_str(),
        delivery_date: "",
        delivery_time: "",
        created_at: &current_timestamp_str(),
        customer_name: "Kiểm tra kết nối",
        customer_phone: "",
        items_text: "Kết nối Google Sheet thành công!".to_string(),
        discount: 0,
        total: 0,
        status: "OK",
        note: "",
        shop_name,
    };
    let body = serde_json::to_string(&payload)
        .map_err(|_| "Không thể tạo dữ liệu kiểm tra.".to_string())?;
    post_json_no_cors(webhook_url, &body)
}

pub fn trigger_json_download(filename: &str, content: &str) -> Result<(), String> {
    let window = web_sys::window().ok_or("Không truy cập được cửa sổ trình duyệt.")?;
    let document = window.document().ok_or("Không truy cập được DOM.")?;

    let array = js_sys::Array::new();
    array.push(&wasm_bindgen::JsValue::from_str(content));

    let bag = BlobPropertyBag::new();
    bag.set_type("application/json;charset=utf-8");

    let blob = Blob::new_with_str_sequence_and_options(&array, &bag)
        .map_err(|_| "Không tạo được file sao lưu.")?;
    let url = Url::create_object_url_with_blob(&blob)
        .map_err(|_| "Không tạo được đường dẫn tải xuống.")?;

    let element = document
        .create_element("a")
        .map_err(|_| "Không tạo được thẻ tải xuống.")?;
    let anchor: HtmlAnchorElement = element
        .dyn_into()
        .map_err(|_| "Không chuyển đổi được thẻ liên kết.")?;

    anchor.set_href(&url);
    anchor.set_download(filename);
    anchor.click();

    let _ = Url::revoke_object_url(&url);
    Ok(())
}

pub fn print_page() {
    if let Some(window) = web_sys::window() {
        let _ = window.print();
    }
}
