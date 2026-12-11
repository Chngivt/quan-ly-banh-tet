mod models;
#[cfg(target_arch = "wasm32")]
mod storage;

use models::{format_vnd, AppData, CartItem, Order, OrderStatus, Product, ShopSettings};
use wasm_bindgen::JsCast;
use web_sys::{Event, FileReader, HtmlInputElement, HtmlSelectElement, HtmlTextAreaElement, ProgressEvent};
use yew::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Home,
    Menu,
    EditMenu,
    Reports,
    Settings,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum HomeOrderView {
    Create,
    List,
}

#[derive(Clone, PartialEq)]
struct BannerMessage {
    is_error: bool,
    text: String,
}

#[cfg(target_arch = "wasm32")]
fn load_initial_data() -> AppData {
    storage::load_data()
}
#[cfg(not(target_arch = "wasm32"))]
fn load_initial_data() -> AppData {
    AppData::default_seeded()
}

#[cfg(target_arch = "wasm32")]
fn persist_data(data: &AppData) {
    storage::save_data(data);
}
#[cfg(not(target_arch = "wasm32"))]
fn persist_data(_data: &AppData) {}

#[cfg(target_arch = "wasm32")]
fn now_str() -> String {
    storage::current_timestamp_str()
}
#[cfg(not(target_arch = "wasm32"))]
fn now_str() -> String {
    "2026-12-11 00:00".to_string()
}

#[cfg(target_arch = "wasm32")]
fn today_str() -> String {
    storage::today_date_str()
}
#[cfg(not(target_arch = "wasm32"))]
fn today_str() -> String {
    "2026-12-11".to_string()
}

#[cfg(target_arch = "wasm32")]
fn sync_order_to_sheet(url: &str, order: &Order, shop_name: &str) -> Result<(), String> {
    storage::push_order_to_google_sheet(url, order, shop_name)
}
#[cfg(not(target_arch = "wasm32"))]
fn sync_order_to_sheet(_url: &str, _order: &Order, _shop_name: &str) -> Result<(), String> {
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn test_sheet_ping(url: &str, shop_name: &str) -> Result<(), String> {
    storage::ping_google_sheet(url, shop_name)
}
#[cfg(not(target_arch = "wasm32"))]
fn test_sheet_ping(_url: &str, _shop_name: &str) -> Result<(), String> {
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn download_json(filename: &str, content: &str) -> Result<(), String> {
    storage::trigger_json_download(filename, content)
}
#[cfg(not(target_arch = "wasm32"))]
fn download_json(_filename: &str, _content: &str) -> Result<(), String> {
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn trigger_print() {
    storage::print_page();
}
#[cfg(not(target_arch = "wasm32"))]
fn trigger_print() {}

fn input_value(e: &InputEvent) -> String {
    e.target()
        .and_then(|t| t.dyn_into::<HtmlInputElement>().ok())
        .map(|i| i.value())
        .unwrap_or_default()
}

fn change_input_value(e: &Event) -> String {
    e.target()
        .and_then(|t| t.dyn_into::<HtmlInputElement>().ok())
        .map(|i| i.value())
        .unwrap_or_default()
}

fn select_value(e: &Event) -> String {
    e.target()
        .and_then(|t| t.dyn_into::<HtmlSelectElement>().ok())
        .map(|s| s.value())
        .unwrap_or_default()
}

fn textarea_value(e: &InputEvent) -> String {
    e.target()
        .and_then(|t| t.dyn_into::<HtmlTextAreaElement>().ok())
        .map(|t| t.value())
        .unwrap_or_default()
}

fn icon_home() -> Html {
    html! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path d="M3 9.5 12 3l9 6.5V20a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1V9.5Z" />
        </svg>
    }
}

fn icon_food() -> Html {
    html! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path d="M4 3v7a3 3 0 0 0 6 0V3M7 3v18M16 3c0 5 3 6 3 10v8M16 3v18" />
        </svg>
    }
}

fn icon_edit_menu() -> Html {
    html! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path d="M12 20h9" />
            <path d="M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4Z" />
        </svg>
    }
}

fn icon_chart() -> Html {
    html! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path d="M3 20h18M7 16v-5M12 16V7M17 16v-8" />
        </svg>
    }
}

fn icon_settings() -> Html {
    html! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <circle cx="12" cy="12" r="3" />
            <path d="M19.4 15a1.7 1.7 0 0 0 .3 1.9l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.9-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1-1.5 1.7 1.7 0 0 0-1.9.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.9 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1 1.7 1.7 0 0 0-.3-1.9l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.9.3h.1a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.9-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.9v.1a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1Z" />
        </svg>
    }
}

fn icon_trash() -> Html {
    html! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path d="M3 6h18M8 6V4h8v2M19 6l-1 14H6L5 6" />
        </svg>
    }
}

fn icon_print() -> Html {
    html! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path d="M6 9V3h12v6M6 18H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2" />
            <rect x="6" y="14" width="12" height="7" />
        </svg>
    }
}

fn icon_check() -> Html {
    html! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2">
            <path d="m5 13 4 4L19 7" />
        </svg>
    }
}

fn icon_cloud() -> Html {
    html! {
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path d="M17.5 19H9a5 5 0 0 1-.8-9.9A6 6 0 0 1 19.5 11a4 4 0 0 1-2 8Z" />
            <path d="M12 12v6m0-6-2.5 2.5M12 12l2.5 2.5" />
        </svg>
    }
}

const APPS_SCRIPT_SNIPPET: &str = r#"function doPost(e) {
  var sheet = SpreadsheetApp.getActiveSpreadsheet().getActiveSheet();
  if (sheet.getLastRow() === 0) {
    sheet.appendRow(["Mã đơn","Ngày lên đơn","Ngày trả đơn","Giờ trả đơn","Thời gian tạo","Tên khách hàng","SĐT","Danh sách món","Giảm giá","Tổng tiền","Trạng thái","Ghi chú","Cửa hàng"]);
    sheet.getRange(1,1,1,13).setFontWeight("bold");
  }
  var data = JSON.parse((e && e.postData && e.postData.contents) || "{}");
  sheet.appendRow([
    data.code || "", data.order_date || "", data.delivery_date || "", data.delivery_time || "",
    data.created_at || "", data.customer_name || "", data.customer_phone || "",
    data.items_text || "", data.discount || 0, data.total || 0,
    data.status || "", data.note || "", data.shop_name || ""
  ]);
  return ContentService.createTextOutput(JSON.stringify({ok: true})).setMimeType(ContentService.MimeType.JSON);
}"#;

#[function_component(App)]
fn app() -> Html {
    let data = use_state(load_initial_data);
    let active_tab = use_state(|| Tab::Home);
    let home_view = use_state(|| HomeOrderView::Create);
    let banner = use_state(|| Option::<BannerMessage>::None);

    // Menu (Món ăn) & Chỉnh sửa món ăn state
    let menu_search = use_state(String::new);
    let menu_cat_filter = use_state(|| "Tất cả".to_string());
    let show_product_modal = use_state(|| false);
    let editing_product_id = use_state(|| Option::<u64>::None);
    let prod_name = use_state(String::new);
    let prod_category = use_state(|| "Bánh Tét Mặn".to_string());
    let prod_price = use_state(|| "120000".to_string());
    let prod_stock = use_state(|| "20".to_string());
    let prod_unit = use_state(|| "đòn".to_string());

    // POS (Trang chủ -> Tạo đơn khách) state
    let pos_search = use_state(String::new);
    let pos_cat_filter = use_state(|| "Tất cả".to_string());
    let cart = use_state(Vec::<CartItem>::new);
    let customer_name = use_state(String::new);
    let customer_phone = use_state(String::new);
    let order_date_input = use_state(today_str);
    let delivery_date_input = use_state(today_str);
    let delivery_time_input = use_state(|| "17:00".to_string());
    let discount_input = use_state(|| "0".to_string());
    let order_note = use_state(String::new);
    let order_status_select = use_state(|| OrderStatus::Paid);
    let receipt_order = use_state(|| Option::<Order>::None);

    // Orders list filter
    let order_search = use_state(String::new);
    let order_status_filter = use_state(|| "Tất cả".to_string());

    // Settings form state
    let set_shop_name = use_state(|| data.settings.shop_name.clone());
    let set_owner_name = use_state(|| data.settings.owner_name.clone());
    let set_phone = use_state(|| data.settings.phone.clone());
    let set_address = use_state(|| data.settings.address.clone());
    let set_footer = use_state(|| data.settings.footer_note.clone());
    let set_sheet_url = use_state(|| data.settings.google_sheet_webhook_url.clone());

    let set_msg = {
        let banner = banner.clone();
        move |is_error: bool, text: String| {
            banner.set(Some(BannerMessage { is_error, text }));
        }
    };

    let update_and_save = {
        let data = data.clone();
        move |new_data: AppData| {
            persist_data(&new_data);
            data.set(new_data);
        }
    };

    let mut categories: Vec<String> = vec!["Tất cả".to_string()];
    for p in &data.products {
        if !categories.contains(&p.category) {
            categories.push(p.category.clone());
        }
    }

    let on_add_to_cart = {
        let cart = cart.clone();
        let set_msg = set_msg.clone();
        Callback::from(move |product: Product| {
            if product.stock == 0 {
                set_msg(true, format!("'{}' đã hết hàng.", product.name));
                return;
            }
            let mut next = (*cart).clone();
            if let Some(existing) = next.iter_mut().find(|i| i.product_id == product.id) {
                if existing.quantity >= product.stock {
                    set_msg(
                        true,
                        format!("'{}' chỉ còn {} {} trong kho.", product.name, product.stock, product.unit),
                    );
                    return;
                }
                existing.quantity += 1;
            } else {
                next.push(CartItem {
                    product_id: product.id,
                    name: product.name.clone(),
                    price: product.price,
                    quantity: 1,
                });
            }
            cart.set(next);
        })
    };

    let on_change_qty = {
        let cart = cart.clone();
        let data = data.clone();
        let set_msg = set_msg.clone();
        Callback::from(move |(product_id, delta): (u64, i32)| {
            let max_stock = data
                .products
                .iter()
                .find(|p| p.id == product_id)
                .map(|p| p.stock)
                .unwrap_or(0);
            let mut next = (*cart).clone();
            if let Some(idx) = next.iter().position(|i| i.product_id == product_id) {
                let updated = next[idx].quantity as i32 + delta;
                if updated <= 0 {
                    next.remove(idx);
                } else if (updated as u32) > max_stock {
                    set_msg(true, format!("Trong kho chỉ còn tối đa {max_stock}."));
                    return;
                } else {
                    next[idx].quantity = updated as u32;
                }
            }
            cart.set(next);
        })
    };

    let subtotal: u64 = cart.iter().map(|i| i.price.saturating_mul(u64::from(i.quantity))).sum();
    let discount_val: u64 = discount_input.trim().parse::<u64>().unwrap_or(0);
    let final_total = subtotal.saturating_sub(discount_val);

    let on_checkout = {
        let data = data.clone();
        let cart = cart.clone();
        let customer_name = customer_name.clone();
        let customer_phone = customer_phone.clone();
        let order_date_input = order_date_input.clone();
        let delivery_date_input = delivery_date_input.clone();
        let delivery_time_input = delivery_time_input.clone();
        let discount_input = discount_input.clone();
        let order_note = order_note.clone();
        let order_status_select = order_status_select.clone();
        let receipt_order = receipt_order.clone();
        let update_and_save = update_and_save.clone();
        let set_msg = set_msg.clone();

        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let mut next_data = (*data).clone();
            let discount = discount_input.trim().parse::<u64>().unwrap_or(0);
            match next_data.create_order(
                (*cart).clone(),
                (*customer_name).clone(),
                (*customer_phone).clone(),
                (*order_note).clone(),
                discount,
                *order_status_select,
                now_str(),
                (*order_date_input).clone(),
                (*delivery_date_input).clone(),
                (*delivery_time_input).clone(),
            ) {
                Ok(order) => {
                    let sheet_url = next_data.settings.google_sheet_webhook_url.clone();
                    let shop_name = next_data.settings.shop_name.clone();
                    update_and_save(next_data);
                    cart.set(vec![]);
                    customer_name.set(String::new());
                    customer_phone.set(String::new());
                    discount_input.set("0".to_string());
                    order_note.set(String::new());
                    receipt_order.set(Some(order.clone()));

                    if !sheet_url.trim().is_empty() {
                        match sync_order_to_sheet(&sheet_url, &order, &shop_name) {
                            Ok(()) => set_msg(false, format!("Đã tạo đơn {} và tự động đẩy về Google Sheet!", order.code)),
                            Err(err) => set_msg(true, format!("Đã tạo đơn {}, nhưng gửi Sheet lỗi: {}", order.code, err)),
                        }
                    } else {
                        set_msg(false, format!("Đã tạo đơn {} thành công! (Chưa gắn link Google Sheet ở mục Cài đặt)", order.code));
                    }
                }
                Err(err) => set_msg(true, err),
            }
        })
    };

    let on_save_product = {
        let data = data.clone();
        let show_product_modal = show_product_modal.clone();
        let editing_product_id = editing_product_id.clone();
        let prod_name = prod_name.clone();
        let prod_category = prod_category.clone();
        let prod_price = prod_price.clone();
        let prod_stock = prod_stock.clone();
        let prod_unit = prod_unit.clone();
        let update_and_save = update_and_save.clone();
        let set_msg = set_msg.clone();

        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let Ok(price) = prod_price.trim().parse::<u64>() else {
                set_msg(true, "Giá bán phải là số nguyên dương.".to_string());
                return;
            };
            let Ok(stock) = prod_stock.trim().parse::<u32>() else {
                set_msg(true, "Tồn kho phải là số nguyên không âm.".to_string());
                return;
            };

            let mut next_data = (*data).clone();
            let res = if let Some(id) = *editing_product_id {
                next_data.update_product(
                    id,
                    (*prod_name).clone(),
                    (*prod_category).clone(),
                    price,
                    stock,
                    (*prod_unit).clone(),
                )
            } else {
                next_data
                    .add_product(
                        (*prod_name).clone(),
                        (*prod_category).clone(),
                        price,
                        stock,
                        (*prod_unit).clone(),
                    )
                    .map(|_| ())
            };

            match res {
                Ok(()) => {
                    let was_edit = editing_product_id.is_some();
                    update_and_save(next_data);
                    editing_product_id.set(None);
                    show_product_modal.set(false);
                    set_msg(
                        false,
                        if was_edit { "Đã cập nhật món ăn!" } else { "Đã thêm món ăn mới!" }.to_string(),
                    );
                }
                Err(err) => set_msg(true, err),
            }
        })
    };

    let on_save_settings = {
        let data = data.clone();
        let set_shop_name = set_shop_name.clone();
        let set_owner_name = set_owner_name.clone();
        let set_phone = set_phone.clone();
        let set_address = set_address.clone();
        let set_footer = set_footer.clone();
        let set_sheet_url = set_sheet_url.clone();
        let update_and_save = update_and_save.clone();
        let set_msg = set_msg.clone();

        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let mut next_data = (*data).clone();
            next_data.settings = ShopSettings {
                shop_name: if set_shop_name.trim().is_empty() {
                    "Tiệm Bánh Tét Truyền Thống".to_string()
                } else {
                    set_shop_name.trim().to_string()
                },
                owner_name: if set_owner_name.trim().is_empty() {
                    "Chủ Tiệm".to_string()
                } else {
                    set_owner_name.trim().to_string()
                },
                phone: set_phone.trim().to_string(),
                address: set_address.trim().to_string(),
                footer_note: set_footer.trim().to_string(),
                google_sheet_webhook_url: set_sheet_url.trim().to_string(),
            };
            update_and_save(next_data);
            set_msg(false, "Đã lưu cài đặt cửa hàng & kết nối Google Sheet!".to_string());
        })
    };

    let on_test_sheet = {
        let data = data.clone();
        let set_sheet_url = set_sheet_url.clone();
        let update_and_save = update_and_save.clone();
        let set_msg = set_msg.clone();
        Callback::from(move |_| {
            let url = set_sheet_url.trim().to_string();
            if url.is_empty() {
                set_msg(true, "Hãy dán Google Apps Script Web App URL vào ô trước khi kiểm tra.".to_string());
                return;
            }
            let mut next_data = (*data).clone();
            next_data.settings.google_sheet_webhook_url = url.clone();
            let shop_name = next_data.settings.shop_name.clone();
            update_and_save(next_data);
            match test_sheet_ping(&url, &shop_name) {
                Ok(()) => set_msg(false, "Đã lưu link và gửi dòng kiểm tra TEST-KET-NOI sang Google Sheet!".to_string()),
                Err(err) => set_msg(true, err),
            }
        })
    };

    let on_export_json = {
        let data = data.clone();
        let set_msg = set_msg.clone();
        Callback::from(move |_| match serde_json::to_string_pretty(&*data) {
            Ok(json) => {
                if let Err(err) = download_json("banh-tet-pos-backup.json", &json) {
                    set_msg(true, err);
                } else {
                    set_msg(false, "Đã tải xuống file sao lưu JSON.".to_string());
                }
            }
            Err(_) => set_msg(true, "Không thể xuất JSON.".to_string()),
        })
    };

    let on_import_json = {
        let update_and_save = update_and_save.clone();
        let set_shop_name = set_shop_name.clone();
        let set_owner_name = set_owner_name.clone();
        let set_phone = set_phone.clone();
        let set_address = set_address.clone();
        let set_footer = set_footer.clone();
        let set_sheet_url = set_sheet_url.clone();
        let set_msg = set_msg.clone();

        Callback::from(move |e: Event| {
            let input: Option<HtmlInputElement> = e.target().and_then(|t| t.dyn_into::<HtmlInputElement>().ok());
            let Some(input) = input else { return };
            let Some(files) = input.files() else { return };
            let Some(file) = files.get(0) else { return };
            let Ok(reader) = FileReader::new() else {
                set_msg(true, "Trình duyệt không hỗ trợ đọc file.".to_string());
                return;
            };
            let reader_clone = reader.clone();
            let update_and_save = update_and_save.clone();
            let set_shop_name = set_shop_name.clone();
            let set_owner_name = set_owner_name.clone();
            let set_phone = set_phone.clone();
            let set_address = set_address.clone();
            let set_footer = set_footer.clone();
            let set_sheet_url = set_sheet_url.clone();
            let set_msg = set_msg.clone();

            let onload = wasm_bindgen::closure::Closure::wrap(Box::new(move |_: ProgressEvent| {
                if let Ok(result) = reader_clone.result() {
                    if let Some(text) = result.as_string() {
                        match serde_json::from_str::<AppData>(&text) {
                            Ok(parsed) => {
                                set_shop_name.set(parsed.settings.shop_name.clone());
                                set_owner_name.set(parsed.settings.owner_name.clone());
                                set_phone.set(parsed.settings.phone.clone());
                                set_address.set(parsed.settings.address.clone());
                                set_footer.set(parsed.settings.footer_note.clone());
                                set_sheet_url.set(parsed.settings.google_sheet_webhook_url.clone());
                                update_and_save(parsed);
                                set_msg(false, "Đã khôi phục dữ liệu từ file JSON!".to_string());
                            }
                            Err(_) => set_msg(true, "File JSON không đúng định dạng.".to_string()),
                        }
                    }
                }
            }) as Box<dyn FnMut(ProgressEvent)>);

            reader.set_onload(Some(onload.as_ref().unchecked_ref()));
            let _ = reader.read_as_text(&file);
            onload.forget();
            input.set_value("");
        })
    };

    let on_reset_sample = {
        let update_and_save = update_and_save.clone();
        let cart = cart.clone();
        let set_shop_name = set_shop_name.clone();
        let set_owner_name = set_owner_name.clone();
        let set_phone = set_phone.clone();
        let set_address = set_address.clone();
        let set_footer = set_footer.clone();
        let set_sheet_url = set_sheet_url.clone();
        let set_msg = set_msg.clone();
        Callback::from(move |_| {
            let seeded = AppData::default_seeded();
            set_shop_name.set(seeded.settings.shop_name.clone());
            set_owner_name.set(seeded.settings.owner_name.clone());
            set_phone.set(seeded.settings.phone.clone());
            set_address.set(seeded.settings.address.clone());
            set_footer.set(seeded.settings.footer_note.clone());
            set_sheet_url.set(seeded.settings.google_sheet_webhook_url.clone());
            update_and_save(seeded);
            cart.set(vec![]);
            set_msg(false, "Đã khôi phục dữ liệu mẫu ban đầu.".to_string());
        })
    };
    let open_add_product_modal = {
        let show_product_modal = show_product_modal.clone();
        let editing_product_id = editing_product_id.clone();
        let prod_name = prod_name.clone();
        let prod_category = prod_category.clone();
        let prod_price = prod_price.clone();
        let prod_stock = prod_stock.clone();
        let prod_unit = prod_unit.clone();
        Callback::from(move |_| {
            editing_product_id.set(None);
            prod_name.set(String::new());
            prod_category.set("Bánh Tét Mặn".to_string());
            prod_price.set("120000".to_string());
            prod_stock.set("20".to_string());
            prod_unit.set("đòn".to_string());
            show_product_modal.set(true);
        })
    };

    let low_stock = data.low_stock_products(5);
    let top_products = data.top_selling_products();
    let header_subtitle = match *active_tab {
        Tab::Home => "Đơn khách: Lên đơn nhanh, hẹn ngày giờ trả đơn & tự động lưu Google Sheet",
        Tab::Menu => "Thực đơn bánh tét hiện có tại cửa hàng",
        Tab::EditMenu => "Thêm món ăn mới, bỏ món hoặc chỉnh sửa giá bán và tồn kho",
        Tab::Reports => "Thống kê doanh thu và mặt hàng bán chạy nhất",
        Tab::Settings => "Thiết lập cửa hàng, kết nối Google Sheet và sao lưu dữ liệu",
    };

    let sheet_connected = !data.settings.google_sheet_webhook_url.trim().is_empty();

    html! {
        <div class="admin-layout">
            <aside class="sidebar no-print">
                <div>
                    <div class="sidebar-brand">
                        <div class="brand-icon">{"BT"}</div>
                        <div class="brand-text">
                            <h1>{"Bánh Tét POS"}</h1>
                            <span>{"Quản lý bán hàng"}</span>
                        </div>
                    </div>

                    <nav class="sidebar-nav">
                        <button
                            class={classes!("nav-item", (*active_tab == Tab::Home).then_some("active"))}
                            onclick={let active_tab = active_tab.clone(); move |_| active_tab.set(Tab::Home)}
                        >
                            {icon_home()}
                            <span>{"Trang chủ"}</span>
                        </button>
                        <button
                            class={classes!("nav-item", (*active_tab == Tab::Menu).then_some("active"))}
                            onclick={let active_tab = active_tab.clone(); move |_| active_tab.set(Tab::Menu)}
                        >
                            {icon_food()}
                            <span>{"Món ăn"}</span>
                        </button>
                        <button
                            class={classes!("nav-item", (*active_tab == Tab::EditMenu).then_some("active"))}
                            onclick={let active_tab = active_tab.clone(); move |_| active_tab.set(Tab::EditMenu)}
                        >
                            {icon_edit_menu()}
                            <span>{"Chỉnh sửa món ăn"}</span>
                        </button>
                        <button
                            class={classes!("nav-item", (*active_tab == Tab::Reports).then_some("active"))}
                            onclick={let active_tab = active_tab.clone(); move |_| active_tab.set(Tab::Reports)}
                        >
                            {icon_chart()}
                            <span>{"Báo cáo"}</span>
                        </button>
                        <button
                            class={classes!("nav-item", (*active_tab == Tab::Settings).then_some("active"))}
                            onclick={let active_tab = active_tab.clone(); move |_| active_tab.set(Tab::Settings)}
                        >
                            {icon_settings()}
                            <span>{"Cài đặt"}</span>
                        </button>
                    </nav>
                </div>

                <div class="sidebar-footer">
                    <div class="user-avatar">{"QT"}</div>
                    <div class="user-meta">
                        <strong>{&data.settings.owner_name}</strong>
                        <span>{if sheet_connected { "Đã nối Google Sheet" } else { "Chưa nối Sheet" }}</span>
                    </div>
                </div>
            </aside>

            <div class="workspace">
                <header class="top-header no-print">
                    <div class="header-title">
                        <h2>{&data.settings.shop_name}</h2>
                        <p>{header_subtitle}</p>
                    </div>
                    <div class="time-pill">
                        <span>{now_str()}</span>
                    </div>
                </header>

                <main class="page-body">
                    {
                        if let Some(msg) = &*banner {
                            html! {
                                <div class={classes!("banner", if msg.is_error { "error" } else { "success" }, "no-print")}>
                                    <span>{&msg.text}</span>
                                    <button class="banner-close" onclick={let banner = banner.clone(); move |_| banner.set(None)}>{"×"}</button>
                                </div>
                            }
                        } else {
                            html! {}
                        }
                    }

                    {
                        match *active_tab {
                            // TRANG CHỦ = PHẦN ĐƠN KHÁCH (Tạo đơn mới + Danh sách đơn)
                            Tab::Home => html! {
                                <section class="panel-card">
                                    <div class="panel-header">
                                        <div class="panel-title-wrap">
                                            <div class="panel-icon">{icon_home()}</div>
                                            <div>
                                                <h3>
                                                    {if *home_view == HomeOrderView::Create { "Đơn Khách · Tạo Đơn Mới" } else { "Đơn Khách · Danh Sách Đơn" }}
                                                </h3>
                                                <p>
                                                    {if sheet_connected { "Đã kết nối Google Sheet · Đơn mới sẽ tự động lưu về Sheet" } else { "Vào Cài đặt để gắn link Google Sheet tự động lưu đơn" }}
                                                </p>
                                            </div>
                                        </div>
                                        <div class="panel-actions">
                                            <button
                                                class={classes!("btn", if *home_view == HomeOrderView::List { "btn-green" } else { "btn-outline" })}
                                                onclick={let home_view = home_view.clone(); move |_| home_view.set(HomeOrderView::List)}
                                            >
                                                {format!("Danh Sách Đơn ({})", data.orders.len())}
                                            </button>
                                            <button
                                                class="btn btn-gold"
                                                onclick={let home_view = home_view.clone(); move |_| home_view.set(HomeOrderView::Create)}
                                            >
                                                {"+ Tạo Đơn Mới"}
                                            </button>
                                        </div>
                                    </div>

                                    {
                                        if *home_view == HomeOrderView::Create {
                                            let pq = pos_search.trim().to_lowercase();
                                            let pos_items: Vec<Product> = data
                                                .products
                                                .iter()
                                                .filter(|p| {
                                                    let match_cat = *pos_cat_filter == "Tất cả" || p.category == *pos_cat_filter;
                                                    let match_q = pq.is_empty() || p.name.to_lowercase().contains(&pq);
                                                    match_cat && match_q
                                                })
                                                .cloned()
                                                .collect();

                                            html! {
                                                <div class="pos-layout">
                                                    <div>
                                                        <div class="toolbar">
                                                            <input
                                                                class="input"
                                                                type="text"
                                                                placeholder="Tìm bánh tét để thêm vào đơn..."
                                                                value={(*pos_search).clone()}
                                                                oninput={let pos_search = pos_search.clone(); move |e: InputEvent| pos_search.set(input_value(&e))}
                                                            />
                                                            <select
                                                                class="select"
                                                                onchange={let pos_cat_filter = pos_cat_filter.clone(); move |e: Event| pos_cat_filter.set(select_value(&e))}
                                                            >
                                                                {
                                                                    for categories.iter().map(|c| html! {
                                                                        <option value={c.clone()} selected={*pos_cat_filter == *c}>{c}</option>
                                                                    })
                                                                }
                                                            </select>
                                                        </div>

                                                        <div class="product-grid">
                                                            {
                                                                for pos_items.iter().map(|product| {
                                                                    let p_clone = product.clone();
                                                                    let on_add = on_add_to_cart.clone();
                                                                    let out = product.stock == 0;
                                                                    html! {
                                                                        <div class={classes!("product-card", out.then_some("out-of-stock"))}>
                                                                            <div>
                                                                                <span class="pill pill-green">{&product.category}</span>
                                                                                <div class="product-name">{&product.name}</div>
                                                                            </div>
                                                                            <div>
                                                                                <div class="product-meta">
                                                                                    <span class="product-price">{format_vnd(product.price)}</span>
                                                                                    <span>{format!("Còn: {} {}", product.stock, product.unit)}</span>
                                                                                </div>
                                                                                <button
                                                                                    class="btn btn-green btn-sm"
                                                                                    style="width: 100%; margin-top: 10px;"
                                                                                    disabled={out}
                                                                                    onclick={move |_| on_add.emit(p_clone.clone())}
                                                                                >
                                                                                    {if out { "Hết hàng" } else { "+ Chọn món" }}
                                                                                </button>
                                                                            </div>
                                                                        </div>
                                                                    }
                                                                })
                                                            }
                                                        </div>
                                                    </div>

                                                    <aside class="cart-box">
                                                        <div style="display:flex; justify-content:space-between; align-items:center; margin-bottom:12px;">
                                                            <strong>{"Giỏ Hàng Khách"}</strong>
                                                            {
                                                                if !cart.is_empty() {
                                                                    html! {
                                                                        <button type="button" class="btn btn-outline btn-sm" onclick={let cart = cart.clone(); move |_| cart.set(vec![])}>
                                                                            {"Xóa giỏ"}
                                                                        </button>
                                                                    }
                                                                } else {
                                                                    html! {}
                                                                }
                                                            }
                                                        </div>

                                                        {
                                                            if cart.is_empty() {
                                                                html! { <div class="empty-state" style="padding: 18px 8px;">{"Chọn món bên trái để thêm vào đơn."}</div> }
                                                            } else {
                                                                html! {
                                                                    <div class="cart-list">
                                                                        {
                                                                            for cart.iter().map(|item| {
                                                                                let pid = item.product_id;
                                                                                let on_qty = on_change_qty.clone();
                                                                                let line = item.price.saturating_mul(u64::from(item.quantity));
                                                                                html! {
                                                                                    <div class="cart-item">
                                                                                        <div style="flex:1;">
                                                                                            <div style="font-weight:700; font-size:0.88rem;">{&item.name}</div>
                                                                                            <div class="item-sub">{format!("{} × {} = {}", format_vnd(item.price), item.quantity, format_vnd(line))}</div>
                                                                                        </div>
                                                                                        <div class="qty-controls">
                                                                                            <button type="button" class="qty-btn" onclick={let on_qty = on_qty.clone(); move |_| on_qty.emit((pid, -1))}>{"-"}</button>
                                                                                            <span style="min-width:18px; text-align:center; font-weight:700;">{item.quantity}</span>
                                                                                            <button type="button" class="qty-btn" onclick={move |_| on_qty.emit((pid, 1))}>{"+"}</button>
                                                                                        </div>
                                                                                    </div>
                                                                                }
                                                                            })
                                                                        }
                                                                    </div>
                                                                }
                                                            }
                                                        }

                                                        <form onsubmit={on_checkout}>
                                                            <div class="form-grid">
                                                                <div class="field">
                                                                    <label>{"Tên khách hàng"}</label>
                                                                    <input class="input" type="text" placeholder="Khách lẻ" value={(*customer_name).clone()} oninput={let customer_name = customer_name.clone(); move |e: InputEvent| customer_name.set(input_value(&e))} />
                                                                </div>
                                                                <div class="field">
                                                                    <label>{"Số điện thoại"}</label>
                                                                    <input class="input" type="text" placeholder="09xx..." value={(*customer_phone).clone()} oninput={let customer_phone = customer_phone.clone(); move |e: InputEvent| customer_phone.set(input_value(&e))} />
                                                                </div>
                                                            </div>

                                                            <div class="form-grid">
                                                                <div class="field">
                                                                    <label>{"Ngày khách lên đơn"}</label>
                                                                    <input class="input" type="date" value={(*order_date_input).clone()} onchange={let order_date_input = order_date_input.clone(); move |e: Event| order_date_input.set(change_input_value(&e))} />
                                                                </div>
                                                                <div class="field">
                                                                    <label>{"Ngày trả đơn"}</label>
                                                                    <input class="input" type="date" value={(*delivery_date_input).clone()} onchange={let delivery_date_input = delivery_date_input.clone(); move |e: Event| delivery_date_input.set(change_input_value(&e))} />
                                                                </div>
                                                                <div class="field">
                                                                    <label>{"Giờ trả đơn"}</label>
                                                                    <input class="input" type="time" value={(*delivery_time_input).clone()} onchange={let delivery_time_input = delivery_time_input.clone(); move |e: Event| delivery_time_input.set(change_input_value(&e))} />
                                                                </div>
                                                            </div>

                                                            <div class="form-grid">
                                                                <div class="field">
                                                                    <label>{"Giảm giá (VNĐ)"}</label>
                                                                    <input class="input" type="number" min="0" step="1000" value={(*discount_input).clone()} oninput={let discount_input = discount_input.clone(); move |e: InputEvent| discount_input.set(input_value(&e))} />
                                                                </div>
                                                                <div class="field">
                                                                    <label>{"Trạng thái"}</label>
                                                                    <select class="select" onchange={let order_status_select = order_status_select.clone(); move |e: Event| {
                                                                        if select_value(&e) == "Pending" { order_status_select.set(OrderStatus::Pending); } else { order_status_select.set(OrderStatus::Paid); }
                                                                    }}>
                                                                        <option value="Paid" selected={*order_status_select == OrderStatus::Paid}>{"Đã thanh toán"}</option>
                                                                        <option value="Pending" selected={*order_status_select == OrderStatus::Pending}>{"Đặt trước / Chờ thu"}</option>
                                                                    </select>
                                                                </div>
                                                            </div>
                                                            <div class="field" style="margin-bottom:10px;">
                                                                <label>{"Ghi chú giao / nhận"}</label>
                                                                <textarea class="textarea" rows="2" placeholder="Ví dụ: Cắt sẵn, giao tận nơi..." value={(*order_note).clone()} oninput={let order_note = order_note.clone(); move |e: InputEvent| order_note.set(textarea_value(&e))} />
                                                            </div>
                                                            <div class="summary-box">
                                                                <div class="summary-row"><span>{"Tạm tính"}</span><span>{format_vnd(subtotal)}</span></div>
                                                                <div class="summary-row"><span>{"Giảm giá"}</span><span>{format_vnd(discount_val)}</span></div>
                                                                <div class="summary-row total"><span>{"Thành tiền"}</span><span>{format_vnd(final_total)}</span></div>
                                                            </div>
                                                            <button type="submit" class="btn btn-gold" style="width:100%; margin-top:12px;" disabled={cart.is_empty()}>
                                                                {"Hoàn Tất & Lưu Đơn"}
                                                            </button>
                                                        </form>
                                                    </aside>
                                                </div>
                                            }
                                        } else {
                                            let oq = order_search.trim().to_lowercase();
                                            let filtered_orders: Vec<Order> = data
                                                .orders
                                                .iter()
                                                .filter(|o| {
                                                    let match_q = oq.is_empty()
                                                        || o.code.to_lowercase().contains(&oq)
                                                        || o.customer_name.to_lowercase().contains(&oq)
                                                        || o.customer_phone.to_lowercase().contains(&oq);
                                                    let match_status = match order_status_filter.as_str() {
                                                        "Paid" => o.status == OrderStatus::Paid,
                                                        "Pending" => o.status == OrderStatus::Pending,
                                                        "Cancelled" => o.status == OrderStatus::Cancelled,
                                                        _ => true,
                                                    };
                                                    match_q && match_status
                                                })
                                                .cloned()
                                                .collect();

                                            html! {
                                                <div>
                                                    <div class="toolbar">
                                                        <input
                                                            class="input"
                                                            type="text"
                                                            placeholder="Tìm mã đơn (BT-0001), tên khách, SĐT..."
                                                            value={(*order_search).clone()}
                                                            oninput={let order_search = order_search.clone(); move |e: InputEvent| order_search.set(input_value(&e))}
                                                        />
                                                        <select
                                                            class="select"
                                                            onchange={let order_status_filter = order_status_filter.clone(); move |e: Event| order_status_filter.set(select_value(&e))}
                                                        >
                                                            <option value="Tất cả" selected={*order_status_filter == "Tất cả"}>{"Tất cả trạng thái"}</option>
                                                            <option value="Paid" selected={*order_status_filter == "Paid"}>{"Đã thanh toán"}</option>
                                                            <option value="Pending" selected={*order_status_filter == "Pending"}>{"Chờ thanh toán"}</option>
                                                            <option value="Cancelled" selected={*order_status_filter == "Cancelled"}>{"Đã hủy"}</option>
                                                        </select>
                                                    </div>

                                                    {
                                                        if filtered_orders.is_empty() {
                                                            html! { <div class="empty-state">{"Chưa có đơn hàng nào khớp tìm kiếm."}</div> }
                                                        } else {
                                                            html! {
                                                                <div class="table-wrap">
                                                                    <table>
                                                                        <thead>
                                                                            <tr>
                                                                                <th>{"Khách hàng"}</th>
                                                                                <th>{"Món đã đặt"}</th>
                                                                                <th>{"Ngày lên / Trả đơn"}</th>
                                                                                <th>{"Tổng tiền"}</th>
                                                                                <th>{"Trạng thái"}</th>
                                                                                <th>{"Thao tác"}</th>
                                                                            </tr>
                                                                        </thead>
                                                                        <tbody>
                                                                            {
                                                                                for filtered_orders.iter().map(|ord| {
                                                                                    let oid = ord.id;
                                                                                    let ord_print = ord.clone();
                                                                                    let ord_sync = ord.clone();
                                                                                    let receipt_order = receipt_order.clone();
                                                                                    let data_paid = data.clone();
                                                                                    let update_paid = update_and_save.clone();
                                                                                    let msg_paid = set_msg.clone();
                                                                                    let data_cancel = data.clone();
                                                                                    let update_cancel = update_and_save.clone();
                                                                                    let msg_cancel = set_msg.clone();
                                                                                    let msg_sync = set_msg.clone();
                                                                                    let sheet_url = data.settings.google_sheet_webhook_url.clone();
                                                                                    let shop_name = data.settings.shop_name.clone();

                                                                                    let pill = match ord.status {
                                                                                        OrderStatus::Paid => "pill pill-green",
                                                                                        OrderStatus::Pending => "pill pill-gold",
                                                                                        OrderStatus::Cancelled => "pill pill-red",
                                                                                    };
                                                                                    let items_summary = ord
                                                                                        .items
                                                                                        .iter()
                                                                                        .map(|i| format!("{} (×{})", i.name, i.quantity))
                                                                                        .collect::<Vec<_>>()
                                                                                        .join(", ");
                                                                                    let initials: String = ord.customer_name.chars().take(2).collect();

                                                                                    let order_day = if ord.order_date.is_empty() { &ord.created_at } else { &ord.order_date };
                                                                                    let return_info = match (ord.delivery_date.is_empty(), ord.delivery_time.is_empty()) {
                                                                                        (false, false) => format!("Trả: {} lúc {}", ord.delivery_date, ord.delivery_time),
                                                                                        (false, true) => format!("Trả: {}", ord.delivery_date),
                                                                                        (true, false) => format!("Trả lúc {}", ord.delivery_time),
                                                                                        (true, true) => "Giao ngay".to_string(),
                                                                                    };

                                                                                    html! {
                                                                                        <tr>
                                                                                            <td>
                                                                                                <div class="item-cell">
                                                                                                    <div class="item-thumb">{initials}</div>
                                                                                                    <div>
                                                                                                        <strong>{&ord.customer_name}</strong>
                                                                                                        <div class="item-sub">
                                                                                                            {if ord.customer_phone.is_empty() { ord.code.clone() } else { format!("{} · {}", ord.code, ord.customer_phone) }}
                                                                                                        </div>
                                                                                                    </div>
                                                                                                </div>
                                                                                            </td>
                                                                                            <td style="max-width: 240px;">{items_summary}</td>
                                                                                            <td>
                                                                                                <div><strong>{format!("Lên: {}", order_day)}</strong></div>
                                                                                                <div class="item-sub">{return_info}</div>
                                                                                            </td>
                                                                                            <td><strong>{format_vnd(ord.total)}</strong></td>
                                                                                            <td><span class={pill}>{ord.status.label()}</span></td>
                                                                                            <td>
                                                                                                <div class="icon-actions">
                                                                                                    <button class="circle-btn gold" title="Xem / In hóa đơn" onclick={move |_| receipt_order.set(Some(ord_print.clone()))}>
                                                                                                        {icon_print()}
                                                                                                    </button>
                                                                                                    {
                                                                                                        if !sheet_url.trim().is_empty() {
                                                                                                            html! {
                                                                                                                <button class="circle-btn edit" title="Đẩy đơn lên Google Sheet" onclick={move |_| {
                                                                                                                    match sync_order_to_sheet(&sheet_url, &ord_sync, &shop_name) {
                                                                                                                        Ok(()) => msg_sync(false, format!("Đã đẩy đơn {} lên Google Sheet!", ord_sync.code)),
                                                                                                                        Err(e) => msg_sync(true, e),
                                                                                                                    }
                                                                                                                }}>
                                                                                                                    {icon_cloud()}
                                                                                                                </button>
                                                                                                            }
                                                                                                        } else {
                                                                                                            html! {}
                                                                                                        }
                                                                                                    }
                                                                                                    {
                                                                                                        if ord.status == OrderStatus::Pending {
                                                                                                            html! {
                                                                                                                <button class="circle-btn edit" title="Xác nhận thu tiền" onclick={move |_| {
                                                                                                                    let mut next = (*data_paid).clone();
                                                                                                                    match next.mark_order_paid(oid) {
                                                                                                                        Ok(()) => {
                                                                                                                            update_paid(next);
                                                                                                                            msg_paid(false, "Đã xác nhận thanh toán!".to_string());
                                                                                                                        }
                                                                                                                        Err(e) => msg_paid(true, e),
                                                                                                                    }
                                                                                                                }}>
                                                                                                                    {icon_check()}
                                                                                                                </button>
                                                                                                            }
                                                                                                        } else {
                                                                                                            html! {}
                                                                                                        }
                                                                                                    }
                                                                                                    {
                                                                                                        if ord.status != OrderStatus::Cancelled {
                                                                                                            html! {
                                                                                                                <button class="circle-btn delete" title="Hủy đơn & hoàn kho" onclick={move |_| {
                                                                                                                    let mut next = (*data_cancel).clone();
                                                                                                                    match next.cancel_order(oid) {
                                                                                                                        Ok(()) => {
                                                                                                                            update_cancel(next);
                                                                                                                            msg_cancel(false, "Đã hủy đơn và hoàn tồn kho.".to_string());
                                                                                                                        }
                                                                                                                        Err(e) => msg_cancel(true, e),
                                                                                                                    }
                                                                                                                }}>
                                                                                                                    {icon_trash()}
                                                                                                                </button>
                                                                                                            }
                                                                                                        } else {
                                                                                                            html! {}
                                                                                                        }
                                                                                                    }
                                                                                                </div>
                                                                                            </td>
                                                                                        </tr>
                                                                                    }
                                                                                })
                                                                            }
                                                                        </tbody>
                                                                    </table>
                                                                </div>
                                                            }
                                                        }
                                                    }
                                                </div>
                                            }
                                        }
                                    }
                                </section>
                            },

                            // MÓN ĂN: Xem thực đơn & giá bán nhanh
                            Tab::Menu => html! {
                                <section class="panel-card">
                                    <div class="panel-header">
                                        <div class="panel-title-wrap">
                                            <div class="panel-icon">{icon_food()}</div>
                                            <div>
                                                <h3>{"Thực Đơn Món Ăn Hiện Có"}</h3>
                                                <p>{"Xem nhanh các loại bánh tét đang mở bán tại tiệm"}</p>
                                            </div>
                                        </div>
                                        <div class="panel-actions">
                                            <button
                                                class="btn btn-gold"
                                                onclick={let active_tab = active_tab.clone(); move |_| active_tab.set(Tab::EditMenu)}
                                            >
                                                {"Chỉnh Sửa Món Ăn"}
                                            </button>
                                            <button
                                                class="btn btn-green"
                                                onclick={
                                                    let active_tab = active_tab.clone();
                                                    let home_view = home_view.clone();
                                                    move |_| {
                                                        home_view.set(HomeOrderView::Create);
                                                        active_tab.set(Tab::Home);
                                                    }
                                                }
                                            >
                                                {"+ Lên Đơn Ngay"}
                                            </button>
                                        </div>
                                    </div>

                                    <div class="product-grid">
                                        {
                                            for data.products.iter().map(|p| {
                                                let out = p.stock == 0;
                                                html! {
                                                    <div class={classes!("product-card", out.then_some("out-of-stock"))}>
                                                        <div>
                                                            <span class="pill pill-green">{&p.category}</span>
                                                            <div class="product-name">{&p.name}</div>
                                                        </div>
                                                        <div class="product-meta">
                                                            <span class="product-price">{format_vnd(p.price)}</span>
                                                            <span>{format!("Còn: {} {}", p.stock, p.unit)}</span>
                                                        </div>
                                                    </div>
                                                }
                                            })
                                        }
                                    </div>
                                </section>
                            },

                            // CHỈNH SỬA MÓN ĂN (thay cho vị trí Đơn khách cũ): Thêm, bỏ món, chỉnh giá
                            Tab::EditMenu => {
                                let mq = menu_search.trim().to_lowercase();
                                let filtered: Vec<Product> = data
                                    .products
                                    .iter()
                                    .filter(|p| {
                                        let match_cat = *menu_cat_filter == "Tất cả" || p.category == *menu_cat_filter;
                                        let match_q = mq.is_empty()
                                            || p.name.to_lowercase().contains(&mq)
                                            || p.category.to_lowercase().contains(&mq);
                                        match_cat && match_q
                                    })
                                    .cloned()
                                    .collect();

                                html! {
                                    <section class="panel-card">
                                        <div class="panel-header">
                                            <div class="panel-title-wrap">
                                                <div class="panel-icon">{icon_edit_menu()}</div>
                                                <div>
                                                    <h3>{"Chỉnh Sửa Món Ăn"}</h3>
                                                    <p>{"Tự thêm món ăn mới, bỏ món hoặc chỉnh sửa giá bán & tồn kho"}</p>
                                                </div>
                                            </div>
                                            <div class="panel-actions">
                                                <button class="btn btn-gold" onclick={open_add_product_modal}>
                                                    {"+ Thêm Món Mới"}
                                                </button>
                                            </div>
                                        </div>

                                        <div class="toolbar">
                                            <input
                                                class="input"
                                                type="text"
                                                placeholder="Tìm tên món ăn để chỉnh giá hoặc xóa..."
                                                value={(*menu_search).clone()}
                                                oninput={let menu_search = menu_search.clone(); move |e: InputEvent| menu_search.set(input_value(&e))}
                                            />
                                            <select
                                                class="select"
                                                onchange={let menu_cat_filter = menu_cat_filter.clone(); move |e: Event| menu_cat_filter.set(select_value(&e))}
                                            >
                                                {
                                                    for categories.iter().map(|c| html! {
                                                        <option value={c.clone()} selected={*menu_cat_filter == *c}>{c}</option>
                                                    })
                                                }
                                            </select>
                                        </div>

                                        <div class="table-wrap">
                                            <table>
                                                <thead>
                                                    <tr>
                                                        <th>{"Món ăn"}</th>
                                                        <th>{"Phân loại"}</th>
                                                        <th>{"Giá bán"}</th>
                                                        <th>{"Tồn kho"}</th>
                                                        <th>{"Thao tác"}</th>
                                                    </tr>
                                                </thead>
                                                <tbody>
                                                    {
                                                        for filtered.iter().map(|p| {
                                                            let p_edit = p.clone();
                                                            let pid = p.id;
                                                            let show_product_modal = show_product_modal.clone();
                                                            let editing_product_id = editing_product_id.clone();
                                                            let prod_name = prod_name.clone();
                                                            let prod_category = prod_category.clone();
                                                            let prod_price = prod_price.clone();
                                                            let prod_stock = prod_stock.clone();
                                                            let prod_unit = prod_unit.clone();
                                                            let data_del = data.clone();
                                                            let update_del = update_and_save.clone();
                                                            let msg_del = set_msg.clone();

                                                            let initials: String = p.name.chars().take(2).collect();
                                                            let stock_pill = if p.stock == 0 {
                                                                "pill pill-red"
                                                            } else if p.stock <= 5 {
                                                                "pill pill-gold"
                                                            } else {
                                                                "pill pill-green"
                                                            };

                                                            html! {
                                                                <tr>
                                                                    <td>
                                                                        <div class="item-cell">
                                                                            <div class="item-thumb">{initials}</div>
                                                                            <div>
                                                                                <strong>{&p.name}</strong>
                                                                                <div class="item-sub">{format!("Mã: BT-{:03}", p.id)}</div>
                                                                            </div>
                                                                        </div>
                                                                    </td>
                                                                    <td><span class="pill pill-green">{&p.category}</span></td>
                                                                    <td><strong>{format_vnd(p.price)}</strong></td>
                                                                    <td><span class={stock_pill}>{format!("{} {}", p.stock, p.unit)}</span></td>
                                                                    <td>
                                                                        <div class="icon-actions">
                                                                            <button
                                                                                class="circle-btn edit"
                                                                                title="Sửa món & giá"
                                                                                onclick={move |_| {
                                                                                    editing_product_id.set(Some(p_edit.id));
                                                                                    prod_name.set(p_edit.name.clone());
                                                                                    prod_category.set(p_edit.category.clone());
                                                                                    prod_price.set(p_edit.price.to_string());
                                                                                    prod_stock.set(p_edit.stock.to_string());
                                                                                    prod_unit.set(p_edit.unit.clone());
                                                                                    show_product_modal.set(true);
                                                                                }}
                                                                            >
                                                                                {icon_edit_menu()}
                                                                            </button>
                                                                            <button
                                                                                class="circle-btn delete"
                                                                                title="Bỏ món"
                                                                                onclick={move |_| {
                                                                                    let mut next = (*data_del).clone();
                                                                                    next.delete_product(pid);
                                                                                    update_del(next);
                                                                                    msg_del(false, "Đã bỏ món ăn khỏi thực đơn.".to_string());
                                                                                }}
                                                                            >
                                                                                {icon_trash()}
                                                                            </button>
                                                                        </div>
                                                                    </td>
                                                                </tr>
                                                            }
                                                        })
                                                    }
                                                </tbody>
                                            </table>
                                        </div>
                                    </section>
                                }
                            }

                            Tab::Reports => html! {
                                <div class="stack">
                                    <div class="kpi-grid">
                                        <div class="kpi-card">
                                            <div class="kpi-label">{"Tổng Doanh Thu (Đã Thu)"}</div>
                                            <div class="kpi-value">{format_vnd(data.total_revenue())}</div>
                                        </div>
                                        <div class="kpi-card gold-accent">
                                            <div class="kpi-label">{"Đơn Đã Thanh Toán"}</div>
                                            <div class="kpi-value">{data.total_orders_paid()}</div>
                                        </div>
                                        <div class="kpi-card">
                                            <div class="kpi-label">{"Đơn Chờ Thu Tiền"}</div>
                                            <div class="kpi-value">{data.total_orders_pending()}</div>
                                        </div>
                                        <div class="kpi-card gold-accent">
                                            <div class="kpi-label">{"Món Sắp Hết Hàng (≤ 5)"}</div>
                                            <div class="kpi-value" style="color: var(--danger);">{low_stock.len()}</div>
                                        </div>
                                    </div>

                                    <section class="panel-card">
                                        <div class="panel-header">
                                            <div class="panel-title-wrap">
                                                <div class="panel-icon">{icon_chart()}</div>
                                                <div>
                                                    <h3>{"Top Bánh Tét Bán Chạy"}</h3>
                                                    <p>{"Thống kê dựa trên các đơn đã hoàn tất thanh toán"}</p>
                                                </div>
                                            </div>
                                        </div>

                                        {
                                            if top_products.is_empty() {
                                                html! { <div class="empty-state">{"Chưa có dữ liệu đơn đã thanh toán để thống kê."}</div> }
                                            } else {
                                                html! {
                                                    <div class="table-wrap">
                                                        <table>
                                                            <thead>
                                                                <tr>
                                                                    <th>{"Món ăn"}</th>
                                                                    <th>{"Số lượng đã bán"}</th>
                                                                    <th>{"Doanh thu"}</th>
                                                                </tr>
                                                            </thead>
                                                            <tbody>
                                                                {
                                                                    for top_products.iter().map(|(name, qty, rev)| html! {
                                                                        <tr>
                                                                            <td><strong>{name}</strong></td>
                                                                            <td><span class="pill pill-green">{qty}</span></td>
                                                                            <td><strong>{format_vnd(*rev)}</strong></td>
                                                                        </tr>
                                                                    })
                                                                }
                                                            </tbody>
                                                        </table>
                                                    </div>
                                                }
                                            }
                                        }
                                    </section>
                                </div>
                            },

                            Tab::Settings => html! {
                                <div class="stack">
                                    <section class="panel-card">
                                        <div class="panel-header">
                                            <div class="panel-title-wrap">
                                                <div class="panel-icon">{icon_cloud()}</div>
                                                <div>
                                                    <h3>{"Kết Nối Google Sheet (Tự Động Lưu Đơn)"}</h3>
                                                    <p>{"Mỗi khi khách đặt xong đơn, hệ thống tự động đẩy 1 dòng dữ liệu về Google Sheet của bạn"}</p>
                                                </div>
                                            </div>
                                        </div>

                                        <form onsubmit={on_save_settings.clone()}>
                                            <div class="field" style="margin-bottom: 12px;">
                                                <label>{"Google Apps Script Web App URL"}</label>
                                                <input
                                                    class="input"
                                                    type="url"
                                                    placeholder="https://script.google.com/macros/s/.../exec"
                                                    value={(*set_sheet_url).clone()}
                                                    oninput={let set_sheet_url = set_sheet_url.clone(); move |e: InputEvent| set_sheet_url.set(input_value(&e))}
                                                />
                                            </div>
                                            <div class="panel-actions" style="margin-bottom: 16px;">
                                                <button type="submit" class="btn btn-green">{"Lưu Kết Nối"}</button>
                                                <button type="button" class="btn btn-gold" onclick={on_test_sheet}>
                                                    {"Gửi Thử 1 Dòng Lên Sheet"}
                                                </button>
                                            </div>
                                        </form>

                                        <div style="background:#f6f9f7; border:1px solid var(--border); border-radius:12px; padding:14px;">
                                            <strong style="font-size:0.9rem; color:var(--leaf-green);">{"Hướng dẫn lấy link trong 1 phút:"}</strong>
                                            <p class="item-sub" style="margin:6px 0 8px;">
                                                {"1. Mở file Google Sheet của bạn -> Tiện ích mở rộng -> Apps Script. 2. Dán đoạn code bên dưới vào và lưu. 3. Bấm Triển khai -> Ứng dụng web -> Quyền truy cập: Bất kỳ ai (Anyone). 4. Dán link /exec vào ô phía trên."}
                                            </p>
                                            <textarea class="textarea" rows="5" readonly=true value={APPS_SCRIPT_SNIPPET} />
                                        </div>
                                    </section>

                                    <section class="panel-card">
                                        <div class="panel-header">
                                            <div class="panel-title-wrap">
                                                <div class="panel-icon">{icon_settings()}</div>
                                                <div>
                                                    <h3>{"Thông Tin Cửa Hàng & Hóa Đơn"}</h3>
                                                    <p>{"Thông tin này sẽ hiển thị ở phần đầu trang và trên hóa đơn in cho khách"}</p>
                                                </div>
                                            </div>
                                        </div>

                                        <form onsubmit={on_save_settings}>
                                            <div class="form-grid">
                                                <div class="field">
                                                    <label>{"Tên tiệm bánh tét"}</label>
                                                    <input class="input" type="text" value={(*set_shop_name).clone()} oninput={let set_shop_name = set_shop_name.clone(); move |e: InputEvent| set_shop_name.set(input_value(&e))} />
                                                </div>
                                                <div class="field">
                                                    <label>{"Tên chủ tiệm / Quản trị"}</label>
                                                    <input class="input" type="text" value={(*set_owner_name).clone()} oninput={let set_owner_name = set_owner_name.clone(); move |e: InputEvent| set_owner_name.set(input_value(&e))} />
                                                </div>
                                                <div class="field">
                                                    <label>{"Số điện thoại tiệm"}</label>
                                                    <input class="input" type="text" value={(*set_phone).clone()} oninput={let set_phone = set_phone.clone(); move |e: InputEvent| set_phone.set(input_value(&e))} />
                                                </div>
                                                <div class="field">
                                                    <label>{"Địa chỉ"}</label>
                                                    <input class="input" type="text" value={(*set_address).clone()} oninput={let set_address = set_address.clone(); move |e: InputEvent| set_address.set(input_value(&e))} />
                                                </div>
                                            </div>
                                            <div class="field" style="margin-bottom: 14px;">
                                                <label>{"Lời cảm ơn cuối hóa đơn"}</label>
                                                <input class="input" type="text" value={(*set_footer).clone()} oninput={let set_footer = set_footer.clone(); move |e: InputEvent| set_footer.set(input_value(&e))} />
                                            </div>
                                            <button type="submit" class="btn btn-green">{"Lưu Cài Đặt"}</button>
                                        </form>
                                    </section>

                                    <section class="panel-card">
                                        <div class="panel-header">
                                            <div class="panel-title-wrap">
                                                <div class="panel-icon">{icon_settings()}</div>
                                                <div>
                                                    <h3>{"Sao Lưu & Khôi Phục Dữ Liệu"}</h3>
                                                    <p>{"Xuất file .json để sao lưu hoặc chuyển dữ liệu sang thiết bị khác"}</p>
                                                </div>
                                            </div>
                                        </div>
                                        <div class="panel-actions">
                                            <button class="btn btn-gold" onclick={on_export_json}>{"Xuất File Sao Lưu (.json)"}</button>
                                            <label class="btn btn-outline file-label">
                                                {"Nhập File Sao Lưu (.json)"}
                                                <input type="file" accept="application/json,.json" onchange={on_import_json} />
                                            </label>
                                            <button class="btn btn-danger" onclick={on_reset_sample}>{"Khôi Phục Dữ Liệu Mẫu"}</button>
                                        </div>
                                    </section>
                                </div>
                            },
                        }
                    }
                </main>
            </div>

            {
                if *show_product_modal {
                    let show_product_modal = show_product_modal.clone();
                    html! {
                        <div class="modal-backdrop">
                            <div class="modal-card">
                                <div class="panel-header" style="margin-bottom: 12px;">
                                    <div class="panel-title-wrap">
                                        <div>
                                            <h3>{if editing_product_id.is_some() { "Chỉnh Sửa Món Ăn & Giá" } else { "Thêm Món Mới" }}</h3>
                                            <p>{"Nhập thông tin bánh tét, giá bán và số lượng tồn"}</p>
                                        </div>
                                    </div>
                                </div>

                                <form onsubmit={on_save_product}>
                                    <div class="stack" style="gap: 10px;">
                                        <div class="field">
                                            <label>{"Tên món ăn"}</label>
                                            <input class="input" type="text" placeholder="Bánh Tét Nhân Thập Cẩm" value={(*prod_name).clone()} oninput={let prod_name = prod_name.clone(); move |e: InputEvent| prod_name.set(input_value(&e))} />
                                        </div>
                                        <div class="form-grid">
                                            <div class="field">
                                                <label>{"Phân loại"}</label>
                                                <input class="input" type="text" value={(*prod_category).clone()} oninput={let prod_category = prod_category.clone(); move |e: InputEvent| prod_category.set(input_value(&e))} />
                                            </div>
                                            <div class="field">
                                                <label>{"Đơn vị"}</label>
                                                <input class="input" type="text" value={(*prod_unit).clone()} oninput={let prod_unit = prod_unit.clone(); move |e: InputEvent| prod_unit.set(input_value(&e))} />
                                            </div>
                                        </div>
                                        <div class="form-grid">
                                            <div class="field">
                                                <label>{"Giá bán (VNĐ)"}</label>
                                                <input class="input" type="number" min="1000" step="1000" value={(*prod_price).clone()} oninput={let prod_price = prod_price.clone(); move |e: InputEvent| prod_price.set(input_value(&e))} />
                                            </div>
                                            <div class="field">
                                                <label>{"Tồn kho"}</label>
                                                <input class="input" type="number" min="0" value={(*prod_stock).clone()} oninput={let prod_stock = prod_stock.clone(); move |e: InputEvent| prod_stock.set(input_value(&e))} />
                                            </div>
                                        </div>
                                    </div>
                                    <div class="panel-actions" style="margin-top: 18px; justify-content: flex-end;">
                                        <button type="button" class="btn btn-outline" onclick={move |_| show_product_modal.set(false)}>{"Hủy"}</button>
                                        <button type="submit" class="btn btn-gold">
                                            {if editing_product_id.is_some() { "Lưu Thay Đổi" } else { "+ Thêm Món" }}
                                        </button>
                                    </div>
                                </form>
                            </div>
                        </div>
                    }
                } else {
                    html! {}
                }
            }

            {
                if let Some(order) = &*receipt_order {
                    let receipt_order = receipt_order.clone();
                    let order_day = if order.order_date.is_empty() { &order.created_at } else { &order.order_date };
                    html! {
                        <div class="modal-backdrop">
                            <div class="modal-card receipt-printable">
                                <div class="receipt-header">
                                    <h3>{&data.settings.shop_name}</h3>
                                    {
                                        if !data.settings.address.is_empty() || !data.settings.phone.is_empty() {
                                            html! { <div class="item-sub">{format!("{} · {}", data.settings.address, data.settings.phone)}</div> }
                                        } else {
                                            html! {}
                                        }
                                    }
                                    <div style="font-size: 0.85rem; font-weight:700; margin-top:4px;">{"HÓA ĐƠN BÁN HÀNG"}</div>
                                </div>

                                <div class="receipt-meta">
                                    <div>{format!("Mã đơn: {}", order.code)}</div>
                                    <div>{format!("Ngày lên đơn: {}", order_day)}</div>
                                    {
                                        if !order.delivery_date.is_empty() || !order.delivery_time.is_empty() {
                                            html! { <div>{format!("Hẹn trả đơn: {} lúc {}", order.delivery_date, order.delivery_time)}</div> }
                                        } else {
                                            html! {}
                                        }
                                    }
                                    <div>{format!("Khách hàng: {}", order.customer_name)}</div>
                                    {if !order.customer_phone.is_empty() { html! { <div>{format!("SĐT: {}", order.customer_phone)}</div> } } else { html! {} }}
                                    {if !order.note.is_empty() { html! { <div>{format!("Ghi chú: {}", order.note)}</div> } } else { html! {} }}
                                    <div>{format!("Trạng thái: {}", order.status.label())}</div>
                                </div>

                                <table style="margin-bottom: 12px;">
                                    <thead>
                                        <tr><th>{"Món"}</th><th>{"SL"}</th><th>{"Thành tiền"}</th></tr>
                                    </thead>
                                    <tbody>
                                        {
                                            for order.items.iter().map(|i| {
                                                let line = i.price.saturating_mul(u64::from(i.quantity));
                                                html! { <tr><td>{&i.name}</td><td>{i.quantity}</td><td>{format_vnd(line)}</td></tr> }
                                            })
                                        }
                                    </tbody>
                                </table>

                                <div class="summary-box">
                                    {
                                        if order.discount > 0 {
                                            html! { <div class="summary-row"><span>{"Giảm giá"}</span><span>{format_vnd(order.discount)}</span></div> }
                                        } else {
                                            html! {}
                                        }
                                    }
                                    <div class="summary-row total"><span>{"TỔNG CỘNG"}</span><span>{format_vnd(order.total)}</span></div>
                                </div>

                                {
                                    if !data.settings.footer_note.is_empty() {
                                        html! { <p style="text-align:center; font-size:0.82rem; color:var(--text-muted); margin-top:12px;">{&data.settings.footer_note}</p> }
                                    } else {
                                        html! {}
                                    }
                                }

                                <div class="panel-actions no-print" style="margin-top: 18px; justify-content: flex-end;">
                                    <button class="btn btn-outline" onclick={move |_| receipt_order.set(None)}>{"Đóng"}</button>
                                    <button class="btn btn-green" onclick={move |_| trigger_print()}>{"In Hóa Đơn"}</button>
                                </div>
                            </div>
                        </div>
                    }
                } else {
                    html! {}
                }
            }
        </div>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
