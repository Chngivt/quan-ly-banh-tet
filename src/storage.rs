use gloo_storage::{LocalStorage, Storage};
use wasm_bindgen::JsCast;
use web_sys::{Blob, BlobPropertyBag, HtmlAnchorElement, Url};

use crate::models::AppData;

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

fn trigger_file_download(filename: &str, content: &str, mime_type: &str) -> Result<(), String> {
    let window = web_sys::window().ok_or("Không truy cập được cửa sổ trình duyệt.")?;
    let document = window.document().ok_or("Không truy cập được DOM.")?;

    let array = js_sys::Array::new();
    array.push(&wasm_bindgen::JsValue::from_str(content));

    let bag = BlobPropertyBag::new();
    bag.set_type(mime_type);

    let blob = Blob::new_with_str_sequence_and_options(&array, &bag)
        .map_err(|_| "Không tạo được file tải xuống.")?;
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

pub fn trigger_json_download(filename: &str, content: &str) -> Result<(), String> {
    trigger_file_download(filename, content, "application/json;charset=utf-8")
}

pub fn trigger_excel_download(filename: &str, content: &str) -> Result<(), String> {
    trigger_file_download(filename, content, "application/vnd.ms-excel;charset=utf-8")
}

pub fn print_page() {
    if let Some(window) = web_sys::window() {
        let _ = window.print();
    }
}

/// Ngày hôm nay dạng "Thứ Bảy, 26/12/2026" cho phần đầu trang.
pub fn pretty_today_str() -> String {
    let now = js_sys::Date::new_0();
    let weekday = match now.get_day() {
        0 => "Chủ Nhật",
        1 => "Thứ Hai",
        2 => "Thứ Ba",
        3 => "Thứ Tư",
        4 => "Thứ Năm",
        5 => "Thứ Sáu",
        _ => "Thứ Bảy",
    };
    format!(
        "{weekday}, {:02}/{:02}/{:04}",
        now.get_date(),
        now.get_month() + 1,
        now.get_full_year()
    )
}

/// Hẹn giờ chạy một lần (dùng để tự ẩn thông báo). Trả về id để hủy.
pub fn set_timeout(ms: i32, f: impl FnOnce() + 'static) -> Option<i32> {
    let window = web_sys::window()?;
    let cb = wasm_bindgen::closure::Closure::once_into_js(f);
    window
        .set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), ms)
        .ok()
}

pub fn clear_timeout(id: i32) {
    if let Some(window) = web_sys::window() {
        window.clear_timeout_with_handle(id);
    }
}

/// Cuộn mượt tới một phần tử theo id (ví dụ giỏ hàng trên điện thoại).
pub fn scroll_to_id(id: &str) {
    if let Some(el) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id(id))
    {
        el.scroll_into_view();
    }
}
