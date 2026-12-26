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
    OrderList,
    EditMenu,
    Reports,
    Settings,
}

impl Tab {
    const ALL: [Tab; 5] = [Tab::Home, Tab::OrderList, Tab::EditMenu, Tab::Reports, Tab::Settings];

    fn label(self) -> &'static str {
        match self {
            Tab::Home => "Trang chủ",
            Tab::OrderList => "Danh sách đơn",
            Tab::EditMenu => "Chỉnh sửa món ăn",
            Tab::Reports => "Báo cáo",
            Tab::Settings => "Cài đặt",
        }
    }

    fn short_label(self) -> &'static str {
        match self {
            Tab::Home => "Bán hàng",
            Tab::OrderList => "Đơn",
            Tab::EditMenu => "Món ăn",
            Tab::Reports => "Báo cáo",
            Tab::Settings => "Cài đặt",
        }
    }

    fn icon(self) -> Html {
        match self {
            Tab::Home => icon_home(),
            Tab::OrderList => icon_orders(),
            Tab::EditMenu => icon_edit_menu(),
            Tab::Reports => icon_chart(),
            Tab::Settings => icon_settings(),
        }
    }

    fn subtitle(self) -> &'static str {
        match self {
            Tab::Home => "Lên đơn nhanh tại quầy, hẹn ngày giờ trả và in hóa đơn",
            Tab::OrderList => "Theo dõi đơn khách đã đặt, thu tiền và xuất file Excel",
            Tab::EditMenu => "Thêm món mới, bỏ món, chỉnh giá bán và tồn kho",
            Tab::Reports => "Doanh thu, đơn chờ thu và những món bán chạy nhất",
            Tab::Settings => "Thông tin cửa hàng, xuất Excel và sao lưu dữ liệu",
        }
    }
}

#[derive(Clone, PartialEq)]
struct BannerMessage {
    seq: u32,
    is_error: bool,
    text: String,
}

/// Các thao tác cần hỏi lại trước khi làm (không hoàn tác được hoặc ảnh hưởng tồn kho).
#[derive(Clone, PartialEq)]
enum ConfirmAction {
    CancelOrder { id: u64, code: String },
    DeleteOrder { id: u64, code: String },
    DeleteProduct { id: u64, name: String },
    ResetSample,
}

impl ConfirmAction {
    fn title(&self) -> String {
        match self {
            ConfirmAction::CancelOrder { code, .. } => format!("Hủy đơn {code}?"),
            ConfirmAction::DeleteOrder { code, .. } => format!("Xóa đơn {code} khỏi máy?"),
            ConfirmAction::DeleteProduct { name, .. } => format!("Bỏ món \"{name}\"?"),
            ConfirmAction::ResetSample => "Khôi phục dữ liệu mẫu?".to_string(),
        }
    }

    fn detail(&self) -> &'static str {
        match self {
            ConfirmAction::CancelOrder { .. } => "Đơn sẽ chuyển sang Đã hủy và số bánh trong đơn được trả lại vào kho.",
            ConfirmAction::DeleteOrder { .. } => "Đơn sẽ bị xóa vĩnh viễn khỏi máy này và không khôi phục lại được.",
            ConfirmAction::DeleteProduct { .. } => "Món sẽ biến mất khỏi thực đơn. Các đơn cũ đã có món này vẫn giữ nguyên.",
            ConfirmAction::ResetSample => {
                "Toàn bộ món ăn, đơn hàng và cài đặt hiện tại sẽ bị thay bằng dữ liệu mẫu. Nên xuất file sao lưu trước."
            }
        }
    }

    fn confirm_label(&self) -> &'static str {
        match self {
            ConfirmAction::CancelOrder { .. } => "Hủy đơn & hoàn kho",
            ConfirmAction::DeleteOrder { .. } => "Xóa vĩnh viễn",
            ConfirmAction::DeleteProduct { .. } => "Bỏ món",
            ConfirmAction::ResetSample => "Khôi phục mẫu",
        }
    }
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
fn pretty_today() -> String {
    storage::pretty_today_str()
}
#[cfg(not(target_arch = "wasm32"))]
fn pretty_today() -> String {
    "Thứ Năm, 11/12/2026".to_string()
}

#[cfg(target_arch = "wasm32")]
fn schedule_timeout(ms: i32, f: impl FnOnce() + 'static) -> Option<i32> {
    storage::set_timeout(ms, f)
}
#[cfg(not(target_arch = "wasm32"))]
fn schedule_timeout(_ms: i32, _f: impl FnOnce() + 'static) -> Option<i32> {
    None
}

#[cfg(target_arch = "wasm32")]
fn cancel_timeout(id: i32) {
    storage::clear_timeout(id);
}
#[cfg(not(target_arch = "wasm32"))]
fn cancel_timeout(_id: i32) {}

#[cfg(target_arch = "wasm32")]
fn scroll_to(id: &str) {
    storage::scroll_to_id(id);
}
#[cfg(not(target_arch = "wasm32"))]
fn scroll_to(_id: &str) {}

#[cfg(target_arch = "wasm32")]
fn download_json(filename: &str, content: &str) -> Result<(), String> {
    storage::trigger_json_download(filename, content)
}
#[cfg(not(target_arch = "wasm32"))]
fn download_json(_filename: &str, _content: &str) -> Result<(), String> {
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn download_excel(filename: &str, content: &str) -> Result<(), String> {
    storage::trigger_excel_download(filename, content)
}
#[cfg(not(target_arch = "wasm32"))]
fn download_excel(_filename: &str, _content: &str) -> Result<(), String> {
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

/// "2026-12-26" -> "26/12/2026" (giữ nguyên nếu không đúng định dạng).
fn vn_date(iso: &str) -> String {
    let d = iso.get(..10).unwrap_or(iso);
    let parts: Vec<&str> = d.split('-').collect();
    if parts.len() == 3 && parts[0].len() == 4 {
        format!("{}/{}/{}", parts[2], parts[1], parts[0])
    } else {
        iso.to_string()
    }
}

/// Ngày khách lên đơn, rơi về ngày tạo nếu đơn cũ chưa có trường này.
fn order_day(o: &Order) -> &str {
    if o.order_date.is_empty() {
        o.created_at.get(..10).unwrap_or(&o.created_at)
    } else {
        &o.order_date
    }
}

/// Chọn một tông màu ổn định theo tên phân loại để thẻ món dễ phân biệt.
fn tone_for(category: &str) -> &'static str {
    let sum: u32 = category.chars().map(|c| c as u32).sum();
    match sum % 4 {
        0 => "tone-green",
        1 => "tone-gold",
        2 => "tone-red",
        _ => "tone-teal",
    }
}

fn initials(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    let picked: String = match words.len() {
        0 => "?".to_string(),
        1 => words[0].chars().take(2).collect(),
        _ => words
            .iter()
            .rev()
            .take(2)
            .rev()
            .filter_map(|w| w.chars().next())
            .collect(),
    };
    picked.to_uppercase()
}

macro_rules! svg_icon {
    ($name:ident, $($body:tt)*) => {
        fn $name() -> Html {
            html! {
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    $($body)*
                </svg>
            }
        }
    };
}

svg_icon!(icon_home, <path d="M3 10.5 12 3l9 7.5V20a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1v-9.5Z" />);
svg_icon!(icon_orders,
    <path d="M9 5H7a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V7a2 2 0 0 0-2-2h-2" />
    <rect x="9" y="3" width="6" height="4" rx="1" />
    <path d="M9 12h6M9 16h4" />
);
svg_icon!(icon_edit_menu, <path d="M12 20h9" /><path d="M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4Z" />);
svg_icon!(icon_chart, <path d="M3 20h18M7 16v-5M12 16V7M17 16v-8" />);
svg_icon!(icon_settings,
    <circle cx="12" cy="12" r="3" />
    <path d="M19.4 15a1.7 1.7 0 0 0 .3 1.9l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.9-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1-1.5 1.7 1.7 0 0 0-1.9.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.9 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1 1.7 1.7 0 0 0-.3-1.9l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.9.3h.1a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.9-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.9v.1a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1Z" />
);
svg_icon!(icon_trash, <path d="M3 6h18M8 6V4h8v2M19 6l-1 14H6L5 6M10 11v6M14 11v6" />);
svg_icon!(icon_print,
    <path d="M6 9V3h12v6M6 18H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2" />
    <rect x="6" y="14" width="12" height="7" />
);
svg_icon!(icon_check, <path d="m5 13 4 4L19 7" />);
svg_icon!(icon_x, <path d="M18 6 6 18M6 6l12 12" />);
svg_icon!(icon_plus, <path d="M12 5v14M5 12h14" />);
svg_icon!(icon_minus, <path d="M5 12h14" />);
svg_icon!(icon_search, <circle cx="11" cy="11" r="7" /><path d="m20 20-3.5-3.5" />);
svg_icon!(icon_cart,
    <circle cx="9" cy="20" r="1.4" /><circle cx="18" cy="20" r="1.4" />
    <path d="M2.5 3h2.6l2.4 11.2a2 2 0 0 0 2 1.6h7.9a2 2 0 0 0 2-1.5L21 7H6" />
);
svg_icon!(icon_leaf,
    <path d="M5 19c0-8 5.5-14 15-15-0.5 9.5-6.5 15-14 15H5Z" />
    <path d="M5 19 13 11" />
);
svg_icon!(icon_money,
    <rect x="2.5" y="6" width="19" height="12" rx="2" /><circle cx="12" cy="12" r="2.6" />
    <path d="M6 9.5v.01M18 14.5v.01" />
);
svg_icon!(icon_clock, <circle cx="12" cy="12" r="9" /><path d="M12 7v5l3 2" />);
svg_icon!(icon_alert,
    <path d="M10.3 3.9 1.8 18a2 2 0 0 0 1.7 3h17a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0Z" />
    <path d="M12 9v4M12 17h.01" />
);
svg_icon!(icon_download, <path d="M12 3v12M7 10l5 5 5-5M4 21h16" />);
svg_icon!(icon_upload, <path d="M12 21V9M7 14l5-5 5 5M4 3h16" />);
svg_icon!(icon_calendar,
    <rect x="3" y="5" width="18" height="16" rx="2" /><path d="M16 3v4M8 3v4M3 10h18" />
);
svg_icon!(icon_store, <path d="M3 9 4.5 4h15L21 9M3 9v11h18V9M3 9h18M9 20v-6h6v6" />);
svg_icon!(icon_box,
    <path d="M21 8 12 3 3 8v8l9 5 9-5V8Z" /><path d="m3 8 9 5 9-5M12 13v8" />
);
svg_icon!(icon_trophy,
    <path d="M8 21h8M12 17v4M7 4h10v5a5 5 0 0 1-10 0V4Z" />
    <path d="M17 6h3v2a3 3 0 0 1-3 3M7 6H4v2a3 3 0 0 0 3 3" />
);

fn empty_state(icon: Html, title: &str, hint: &str) -> Html {
    html! {
        <div class="empty-state">
            <div class="empty-icon">{icon}</div>
            <strong>{title.to_string()}</strong>
            <span>{hint.to_string()}</span>
        </div>
    }
}

fn status_pill(status: OrderStatus) -> Html {
    let class = match status {
        OrderStatus::Paid => "pill pill-green",
        OrderStatus::Pending => "pill pill-gold",
        OrderStatus::Cancelled => "pill pill-red",
    };
    html! { <span class={class}><span class="dot"></span>{status.label()}</span> }
}

#[function_component(App)]
fn app() -> Html {
    let data = use_state(load_initial_data);
    let active_tab = use_state(|| Tab::Home);
    let banner = use_state(|| Option::<BannerMessage>::None);
    let toast_seq = use_mut_ref(|| 0u32);
    let confirm = use_state(|| Option::<ConfirmAction>::None);
    let today = today_str();

    // Chỉnh sửa món ăn
    let menu_search = use_state(String::new);
    let menu_cat_filter = use_state(|| "Tất cả".to_string());
    let show_product_modal = use_state(|| false);
    let editing_product_id = use_state(|| Option::<u64>::None);
    let prod_name = use_state(String::new);
    let prod_category = use_state(|| "Bánh Tét Mặn".to_string());
    let prod_price = use_state(|| "120000".to_string());
    let prod_stock = use_state(|| "20".to_string());
    let prod_unit = use_state(|| "đòn".to_string());

    // Trang chủ -> Tạo đơn khách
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

    // Bộ lọc danh sách đơn
    let order_search = use_state(String::new);
    let order_status_filter = use_state(|| "Tất cả".to_string());

    // Cài đặt
    let set_shop_name = use_state(|| data.settings.shop_name.clone());
    let set_owner_name = use_state(|| data.settings.owner_name.clone());
    let set_phone = use_state(|| data.settings.phone.clone());
    let set_address = use_state(|| data.settings.address.clone());
    let set_footer = use_state(|| data.settings.footer_note.clone());

    // Thông báo nổi (toast) tự ẩn sau vài giây.
    {
        let banner = banner.clone();
        use_effect_with((*banner).clone(), move |msg| {
            let handle = if let Some(m) = msg {
                let ms = if m.is_error { 4500 } else { 2800 };
                let banner = banner.clone();
                schedule_timeout(ms, move || banner.set(None))
            } else {
                None
            };
            move || {
                if let Some(h) = handle {
                    cancel_timeout(h);
                }
            }
        });
    }

    let set_msg = {
        let banner = banner.clone();
        let toast_seq = toast_seq.clone();
        move |is_error: bool, text: String| {
            let seq = {
                let mut n = toast_seq.borrow_mut();
                *n = n.wrapping_add(1);
                *n
            };
            banner.set(Some(BannerMessage { seq, is_error, text }));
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
                set_msg(true, format!("\"{}\" đã hết hàng.", product.name));
                return;
            }
            let mut next = (*cart).clone();
            if let Some(existing) = next.iter_mut().find(|i| i.product_id == product.id) {
                if existing.quantity >= product.stock {
                    set_msg(
                        true,
                        format!("\"{}\" chỉ còn {} {} trong kho.", product.name, product.stock, product.unit),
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
    let cart_count: u32 = cart.iter().map(|i| i.quantity).sum();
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
                    update_and_save(next_data);
                    cart.set(vec![]);
                    customer_name.set(String::new());
                    customer_phone.set(String::new());
                    discount_input.set("0".to_string());
                    order_note.set(String::new());
                    receipt_order.set(Some(order.clone()));
                    set_msg(false, format!("Đã tạo đơn {} thành công!", order.code));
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
            };
            update_and_save(next_data);
            set_msg(false, "Đã lưu cài đặt cửa hàng!".to_string());
        })
    };

    let on_export_excel = {
        let data = data.clone();
        let set_msg = set_msg.clone();
        Callback::from(move |_: MouseEvent| {
            if data.orders.is_empty() {
                set_msg(true, "Chưa có đơn hàng nào để xuất file Excel.".to_string());
                return;
            }
            let excel_html = data.export_orders_excel_html();
            if let Err(err) = download_excel("danh-sach-don-banh-tet.xls", &excel_html) {
                set_msg(true, err);
            } else {
                set_msg(false, "Đã xuất file Excel (.xls) danh sách đơn hàng!".to_string());
            }
        })
    };

    let on_export_json = {
        let data = data.clone();
        let set_msg = set_msg.clone();
        Callback::from(move |_: MouseEvent| match serde_json::to_string_pretty(&*data) {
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

    // Thực hiện thao tác sau khi người dùng bấm xác nhận trong hộp hỏi lại.
    let on_confirm = {
        let data = data.clone();
        let confirm = confirm.clone();
        let cart = cart.clone();
        let update_and_save = update_and_save.clone();
        let set_shop_name = set_shop_name.clone();
        let set_owner_name = set_owner_name.clone();
        let set_phone = set_phone.clone();
        let set_address = set_address.clone();
        let set_footer = set_footer.clone();
        let set_msg = set_msg.clone();
        Callback::from(move |_: MouseEvent| {
            let Some(action) = (*confirm).clone() else { return };
            confirm.set(None);
            let mut next = (*data).clone();
            match action {
                ConfirmAction::CancelOrder { id, code } => match next.cancel_order(id) {
                    Ok(()) => {
                        update_and_save(next);
                        set_msg(false, format!("Đã hủy đơn {code} và hoàn tồn kho."));
                    }
                    Err(e) => set_msg(true, e),
                },
                ConfirmAction::DeleteOrder { id, code } => match next.delete_order(id) {
                    Ok(()) => {
                        update_and_save(next);
                        set_msg(false, format!("Đã xóa đơn {code} khỏi máy."));
                    }
                    Err(e) => set_msg(true, e),
                },
                ConfirmAction::DeleteProduct { id, name } => {
                    next.delete_product(id);
                    update_and_save(next);
                    let mut c = (*cart).clone();
                    c.retain(|i| i.product_id != id);
                    cart.set(c);
                    set_msg(false, format!("Đã bỏ \"{name}\" khỏi thực đơn."));
                }
                ConfirmAction::ResetSample => {
                    let seeded = AppData::default_seeded();
                    set_shop_name.set(seeded.settings.shop_name.clone());
                    set_owner_name.set(seeded.settings.owner_name.clone());
                    set_phone.set(seeded.settings.phone.clone());
                    set_address.set(seeded.settings.address.clone());
                    set_footer.set(seeded.settings.footer_note.clone());
                    update_and_save(seeded);
                    cart.set(vec![]);
                    set_msg(false, "Đã khôi phục dữ liệu mẫu ban đầu.".to_string());
                }
            }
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
        Callback::from(move |_: MouseEvent| {
            editing_product_id.set(None);
            prod_name.set(String::new());
            prod_category.set("Bánh Tét Mặn".to_string());
            prod_price.set("120000".to_string());
            prod_stock.set("20".to_string());
            prod_unit.set("đòn".to_string());
            show_product_modal.set(true);
        })
    };

    // Số liệu nhanh cho hôm nay
    let due_today = data
        .orders
        .iter()
        .filter(|o| o.status != OrderStatus::Cancelled && o.delivery_date == today)
        .count();
    let revenue_today: u64 = data
        .orders
        .iter()
        .filter(|o| o.status == OrderStatus::Paid && order_day(o) == today)
        .map(|o| o.total)
        .sum();
    let pending_count = data.total_orders_pending();
    let pending_amount: u64 = data
        .orders
        .iter()
        .filter(|o| o.status == OrderStatus::Pending)
        .map(|o| o.total)
        .sum();

    let low_stock = data.low_stock_products(5);
    let top_products = data.top_selling_products();
    let tab = *active_tab;

    let nav_button = |t: Tab, mobile: bool| -> Html {
        let active_tab = active_tab.clone();
        let class = if mobile { "bottom-item" } else { "nav-item" };
        html! {
            <button
                type="button"
                class={classes!(class, (tab == t).then_some("active"))}
                aria-current={(tab == t).then_some("page")}
                onclick={move |_| active_tab.set(t)}
            >
                {t.icon()}
                <span>{if mobile { t.short_label() } else { t.label() }}</span>
            </button>
        }
    };

    let page = match tab {
        // TRANG CHỦ = TẠO ĐƠN KHÁCH MỚI
        Tab::Home => {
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
                <div class="stack">
                    <div class="quick-stats">
                        <div class="quick-stat">
                            <div class="qs-icon ic-green">{icon_calendar()}</div>
                            <div><span>{"Đơn trả hôm nay"}</span><strong>{due_today}</strong></div>
                        </div>
                        <div class="quick-stat">
                            <div class="qs-icon ic-gold">{icon_clock()}</div>
                            <div><span>{"Đơn chờ thu"}</span><strong>{format!("{} · {}", pending_count, format_vnd(pending_amount))}</strong></div>
                        </div>
                        <div class="quick-stat">
                            <div class="qs-icon ic-teal">{icon_money()}</div>
                            <div><span>{"Đã thu hôm nay"}</span><strong>{format_vnd(revenue_today)}</strong></div>
                        </div>
                    </div>

                    <div class="pos-layout">
                        <section class="panel-card">
                            <div class="panel-header">
                                <div class="panel-title-wrap">
                                    <div class="panel-icon">{icon_leaf()}</div>
                                    <div>
                                        <h3>{"Chọn món cho khách"}</h3>
                                        <p>{"Bấm vào món để thêm vào giỏ, bấm tiếp để tăng số lượng"}</p>
                                    </div>
                                </div>
                                <div class="panel-actions">
                                    <button
                                        type="button"
                                        class="btn btn-outline"
                                        onclick={let active_tab = active_tab.clone(); move |_| active_tab.set(Tab::OrderList)}
                                    >
                                        {icon_orders()}
                                        {format!("Danh sách đơn ({})", data.orders.len())}
                                    </button>
                                </div>
                            </div>

                            <div class="toolbar">
                                <div class="search-box">
                                    {icon_search()}
                                    <input
                                        class="input"
                                        type="search"
                                        placeholder="Tìm bánh tét..."
                                        value={(*pos_search).clone()}
                                        oninput={let pos_search = pos_search.clone(); move |e: InputEvent| pos_search.set(input_value(&e))}
                                    />
                                </div>
                            </div>
                            <div class="chip-row">
                                {
                                    for categories.iter().map(|c| {
                                        let pos_cat_filter = pos_cat_filter.clone();
                                        let value = c.clone();
                                        html! {
                                            <button
                                                type="button"
                                                class={classes!("chip", (*pos_cat_filter == *c).then_some("active"))}
                                                onclick={move |_| pos_cat_filter.set(value.clone())}
                                            >
                                                {c}
                                            </button>
                                        }
                                    })
                                }
                            </div>

                            {
                                if pos_items.is_empty() {
                                    empty_state(icon_search(), "Không tìm thấy món nào", "Thử từ khóa khác hoặc chọn phân loại Tất cả.")
                                } else {
                                    html! {
                                        <div class="product-grid">
                                            {
                                                for pos_items.iter().map(|product| {
                                                    let p_clone = product.clone();
                                                    let on_add = on_add_to_cart.clone();
                                                    let out = product.stock == 0;
                                                    let low = !out && product.stock <= 5;
                                                    let in_cart = cart
                                                        .iter()
                                                        .find(|i| i.product_id == product.id)
                                                        .map(|i| i.quantity)
                                                        .unwrap_or(0);
                                                    html! {
                                                        <button
                                                            type="button"
                                                            class={classes!("product-card", out.then_some("out-of-stock"), (in_cart > 0).then_some("in-cart"))}
                                                            disabled={out}
                                                            onclick={move |_| on_add.emit(p_clone.clone())}
                                                        >
                                                            {
                                                                if in_cart > 0 {
                                                                    html! { <span class="cart-badge">{format!("×{in_cart}")}</span> }
                                                                } else {
                                                                    html! {}
                                                                }
                                                            }
                                                            <div class={classes!("product-thumb", tone_for(&product.category))}>
                                                                {initials(&product.name)}
                                                            </div>
                                                            <div class="product-body">
                                                                <span class="product-cat">{&product.category}</span>
                                                                <div class="product-name">{&product.name}</div>
                                                            </div>
                                                            <div class="product-meta">
                                                                <span class="product-price">{format_vnd(product.price)}</span>
                                                                <span class={classes!("stock-tag", out.then_some("out"), low.then_some("low"))}>
                                                                    {if out { "Hết hàng".to_string() } else { format!("Còn {} {}", product.stock, product.unit) }}
                                                                </span>
                                                            </div>
                                                        </button>
                                                    }
                                                })
                                            }
                                        </div>
                                    }
                                }
                            }
                        </section>

                        <aside class="cart-box" id="cart-box">
                            <div class="cart-head">
                                <div class="cart-title">
                                    {icon_cart()}
                                    <strong>{"Giỏ hàng"}</strong>
                                    {
                                        if cart_count > 0 {
                                            html! { <span class="count-badge">{cart_count}</span> }
                                        } else {
                                            html! {}
                                        }
                                    }
                                </div>
                                {
                                    if !cart.is_empty() {
                                        html! {
                                            <button type="button" class="link-btn" onclick={let cart = cart.clone(); move |_| cart.set(vec![])}>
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
                                    empty_state(icon_cart(), "Giỏ hàng đang trống", "Chọn món bên cạnh để bắt đầu lên đơn.")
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
                                                            <div class="cart-item-info">
                                                                <div class="cart-item-name">{&item.name}</div>
                                                                <div class="item-sub">{format!("{} × {}", format_vnd(item.price), item.quantity)}</div>
                                                            </div>
                                                            <div class="qty-controls">
                                                                <button type="button" class="qty-btn" aria-label="Bớt một" onclick={let on_qty = on_qty.clone(); move |_| on_qty.emit((pid, -1))}>{icon_minus()}</button>
                                                                <span class="qty-value">{item.quantity}</span>
                                                                <button type="button" class="qty-btn" aria-label="Thêm một" onclick={move |_| on_qty.emit((pid, 1))}>{icon_plus()}</button>
                                                            </div>
                                                            <div class="cart-line">{format_vnd(line)}</div>
                                                        </div>
                                                    }
                                                })
                                            }
                                        </div>
                                    }
                                }
                            }

                            <form onsubmit={on_checkout} class="checkout-form">
                                <div class="form-section-title">{"Thông tin khách"}</div>
                                <div class="form-grid two">
                                    <div class="field">
                                        <label>{"Tên khách hàng"}</label>
                                        <input class="input" type="text" placeholder="Khách lẻ" value={(*customer_name).clone()} oninput={let customer_name = customer_name.clone(); move |e: InputEvent| customer_name.set(input_value(&e))} />
                                    </div>
                                    <div class="field">
                                        <label>{"Số điện thoại"}</label>
                                        <input class="input" type="tel" inputmode="tel" placeholder="09xx..." value={(*customer_phone).clone()} oninput={let customer_phone = customer_phone.clone(); move |e: InputEvent| customer_phone.set(input_value(&e))} />
                                    </div>
                                </div>

                                <div class="form-section-title">{"Ngày giờ"}</div>
                                <div class="form-grid three">
                                    <div class="field">
                                        <label>{"Ngày lên đơn"}</label>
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

                                <div class="form-section-title">{"Thanh toán"}</div>
                                <div class="segmented">
                                    <button
                                        type="button"
                                        class={classes!("seg", (*order_status_select == OrderStatus::Paid).then_some("active"))}
                                        onclick={let s = order_status_select.clone(); move |_| s.set(OrderStatus::Paid)}
                                    >
                                        {icon_check()}{"Đã thanh toán"}
                                    </button>
                                    <button
                                        type="button"
                                        class={classes!("seg", "seg-gold", (*order_status_select == OrderStatus::Pending).then_some("active"))}
                                        onclick={let s = order_status_select.clone(); move |_| s.set(OrderStatus::Pending)}
                                    >
                                        {icon_clock()}{"Đặt trước / Chờ thu"}
                                    </button>
                                </div>
                                <div class="form-grid">
                                    <div class="field">
                                        <label>{"Giảm giá (VNĐ)"}</label>
                                        <input class="input" type="number" inputmode="numeric" min="0" step="1000" value={(*discount_input).clone()} oninput={let discount_input = discount_input.clone(); move |e: InputEvent| discount_input.set(input_value(&e))} />
                                    </div>
                                </div>
                                <div class="field" style="margin-bottom: 12px;">
                                    <label>{"Ghi chú giao / nhận"}</label>
                                    <textarea class="textarea" rows="2" placeholder="Cắt sẵn, giao tận nơi..." value={(*order_note).clone()} oninput={let order_note = order_note.clone(); move |e: InputEvent| order_note.set(textarea_value(&e))} />
                                </div>
                                <div class="summary-box">
                                    <div class="summary-row"><span>{"Tạm tính"}</span><span>{format_vnd(subtotal)}</span></div>
                                    {
                                        if discount_val > 0 {
                                            html! { <div class="summary-row discount"><span>{"Giảm giá"}</span><span>{format!("−{}", format_vnd(discount_val))}</span></div> }
                                        } else {
                                            html! {}
                                        }
                                    }
                                    <div class="summary-row total"><span>{"Thành tiền"}</span><span>{format_vnd(final_total)}</span></div>
                                </div>
                                <button type="submit" class="btn btn-gold btn-lg btn-block" disabled={cart.is_empty()}>
                                    {icon_check()}
                                    {"Hoàn tất & lưu đơn"}
                                </button>
                            </form>
                        </aside>
                    </div>

                    {
                        if cart_count > 0 {
                            html! {
                                <button type="button" class="mobile-cart-bar no-print" onclick={|_| scroll_to("cart-box")}>
                                    <span class="mcb-left">{icon_cart()}{format!("{cart_count} món")}</span>
                                    <strong>{format_vnd(final_total)}</strong>
                                    <span class="mcb-go">{"Xem giỏ"}</span>
                                </button>
                            }
                        } else {
                            html! {}
                        }
                    }
                </div>
            }
        }

        Tab::OrderList => {
            let oq = order_search.trim().to_lowercase();
            let count_of = |s: Option<OrderStatus>| match s {
                Some(st) => data.orders.iter().filter(|o| o.status == st).count(),
                None => data.orders.len(),
            };
            let filtered_orders: Vec<Order> = data
                .orders
                .iter()
                .rev()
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

            let filters: [(&str, &str, Option<OrderStatus>); 4] = [
                ("Tất cả", "Tất cả", None),
                ("Pending", "Chờ thu", Some(OrderStatus::Pending)),
                ("Paid", "Đã thanh toán", Some(OrderStatus::Paid)),
                ("Cancelled", "Đã hủy", Some(OrderStatus::Cancelled)),
            ];

            html! {
                <section class="panel-card">
                    <div class="panel-header">
                        <div class="panel-title-wrap">
                            <div class="panel-icon">{icon_orders()}</div>
                            <div>
                                <h3>{"Danh sách đơn khách"}</h3>
                                <p>{"Đơn mới nhất ở trên cùng. Bấm Xuất Excel khi cần tổng hợp."}</p>
                            </div>
                        </div>
                        <div class="panel-actions">
                            <span class="count-pill">{format!("Số đơn: {}", data.orders.len())}</span>
                            <button type="button" class="btn btn-green" onclick={on_export_excel.clone()}>
                                {icon_download()}{"Xuất Excel (.xls)"}
                            </button>
                            <button
                                type="button"
                                class="btn btn-gold"
                                onclick={let active_tab = active_tab.clone(); move |_| active_tab.set(Tab::Home)}
                            >
                                {icon_plus()}{"Tạo đơn mới"}
                            </button>
                        </div>
                    </div>

                    <div class="toolbar">
                        <div class="search-box">
                            {icon_search()}
                            <input
                                class="input"
                                type="search"
                                placeholder="Tìm mã đơn (BT-0001), tên khách, SĐT..."
                                value={(*order_search).clone()}
                                oninput={let order_search = order_search.clone(); move |e: InputEvent| order_search.set(input_value(&e))}
                            />
                        </div>
                    </div>
                    <div class="chip-row">
                        {
                            for filters.iter().map(|(key, label, st)| {
                                let f = order_status_filter.clone();
                                let key_s = key.to_string();
                                let n = count_of(*st);
                                html! {
                                    <button
                                        type="button"
                                        class={classes!("chip", (*order_status_filter == *key).then_some("active"))}
                                        onclick={move |_| f.set(key_s.clone())}
                                    >
                                        {*label}<span class="chip-count">{n}</span>
                                    </button>
                                }
                            })
                        }
                    </div>

                    {
                        if filtered_orders.is_empty() {
                            if data.orders.is_empty() {
                                empty_state(icon_orders(), "Chưa có đơn nào", "Đơn khách bạn tạo ở Trang chủ sẽ hiện ở đây.")
                            } else {
                                empty_state(icon_search(), "Không có đơn nào khớp", "Thử tìm theo mã đơn, tên khách hoặc số điện thoại khác.")
                            }
                        } else {
                            html! {
                                <div class="table-wrap">
                                    <table class="data-table orders-table">
                                        <thead>
                                            <tr>
                                                <th>{"Khách hàng"}</th>
                                                <th>{"Món đã đặt"}</th>
                                                <th>{"Ngày lên / trả"}</th>
                                                <th class="num">{"Tổng tiền"}</th>
                                                <th>{"Trạng thái"}</th>
                                                <th class="actions-col">{"Thao tác"}</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {
                                                for filtered_orders.iter().map(|ord| {
                                                    let oid = ord.id;
                                                    let ord_print = ord.clone();
                                                    let receipt_order = receipt_order.clone();
                                                    let data_paid = data.clone();
                                                    let update_paid = update_and_save.clone();
                                                    let msg_paid = set_msg.clone();
                                                    let confirm_cancel = confirm.clone();
                                                    let confirm_del = confirm.clone();
                                                    let code_cancel = ord.code.clone();
                                                    let code_del = ord.code.clone();
                                                    let cancelled = ord.status == OrderStatus::Cancelled;
                                                    let due_now = !cancelled && ord.delivery_date == today;
                                                    let overdue = ord.status == OrderStatus::Pending
                                                        && !ord.delivery_date.is_empty()
                                                        && ord.delivery_date.as_str() < today.as_str();

                                                    let return_info = match (ord.delivery_date.is_empty(), ord.delivery_time.is_empty()) {
                                                        (false, false) => format!("Trả {} · {}", vn_date(&ord.delivery_date), ord.delivery_time),
                                                        (false, true) => format!("Trả {}", vn_date(&ord.delivery_date)),
                                                        (true, false) => format!("Trả lúc {}", ord.delivery_time),
                                                        (true, true) => "Giao ngay".to_string(),
                                                    };

                                                    html! {
                                                        <tr class={classes!(cancelled.then_some("row-cancelled"))}>
                                                            <td data-label="Khách hàng">
                                                                <div class="item-cell">
                                                                    <div class="avatar">{initials(&ord.customer_name)}</div>
                                                                    <div>
                                                                        <strong>{&ord.customer_name}</strong>
                                                                        <div class="item-sub">
                                                                            <span class="mono">{&ord.code}</span>
                                                                            {if ord.customer_phone.is_empty() { String::new() } else { format!(" · {}", ord.customer_phone) }}
                                                                        </div>
                                                                    </div>
                                                                </div>
                                                            </td>
                                                            <td data-label="Món đã đặt">
                                                                <div class="cell-stack">
                                                                <div class="item-tags">
                                                                    {
                                                                        for ord.items.iter().map(|i| html! {
                                                                            <span class="item-tag">{format!("{} ×{}", i.name, i.quantity)}</span>
                                                                        })
                                                                    }
                                                                </div>
                                                                {
                                                                    if !ord.note.is_empty() {
                                                                        html! { <div class="item-sub note-line">{format!("Ghi chú: {}", ord.note)}</div> }
                                                                    } else {
                                                                        html! {}
                                                                    }
                                                                }
                                                                </div>
                                                            </td>
                                                            <td data-label="Ngày lên / trả">
                                                                <div class="cell-stack">
                                                                <div class="date-main">{format!("Lên {}", vn_date(order_day(ord)))}</div>
                                                                <div class="item-sub">
                                                                    {return_info}
                                                                    {
                                                                        if due_now {
                                                                            html! { <span class="tag-today">{"Hôm nay"}</span> }
                                                                        } else if overdue {
                                                                            html! { <span class="tag-overdue">{"Quá hẹn"}</span> }
                                                                        } else {
                                                                            html! {}
                                                                        }
                                                                    }
                                                                </div>
                                                                </div>
                                                            </td>
                                                            <td data-label="Tổng tiền" class="num"><strong>{format_vnd(ord.total)}</strong></td>
                                                            <td data-label="Trạng thái">{status_pill(ord.status)}</td>
                                                            <td data-label="Thao tác" class="actions-col">
                                                                <div class="icon-actions">
                                                                    <button type="button" class="circle-btn gold" title="Xem / In hóa đơn" aria-label="Xem / In hóa đơn" onclick={move |_| receipt_order.set(Some(ord_print.clone()))}>
                                                                        {icon_print()}
                                                                    </button>
                                                                    {
                                                                        if ord.status == OrderStatus::Pending {
                                                                            html! {
                                                                                <button type="button" class="circle-btn edit" title="Xác nhận thu tiền" aria-label="Xác nhận thu tiền" onclick={move |_| {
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
                                                                        if !cancelled {
                                                                            html! {
                                                                                <button type="button" class="circle-btn warn" title="Hủy đơn & hoàn kho" aria-label="Hủy đơn & hoàn kho" onclick={move |_| confirm_cancel.set(Some(ConfirmAction::CancelOrder { id: oid, code: code_cancel.clone() }))}>
                                                                                    {icon_x()}
                                                                                </button>
                                                                            }
                                                                        } else {
                                                                            html! {}
                                                                        }
                                                                    }
                                                                    <button type="button" class="circle-btn delete" title="Xóa đơn khỏi máy" aria-label="Xóa đơn khỏi máy" onclick={move |_| confirm_del.set(Some(ConfirmAction::DeleteOrder { id: oid, code: code_del.clone() }))}>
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
                            }
                        }
                    }
                </section>
            }
        }

        // CHỈNH SỬA MÓN ĂN: Thêm, bỏ món, chỉnh giá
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
                                <h3>{"Chỉnh sửa món ăn"}</h3>
                                <p>{format!("{} món trong thực đơn · {} món sắp hết", data.products.len(), low_stock.len())}</p>
                            </div>
                        </div>
                        <div class="panel-actions">
                            <button type="button" class="btn btn-gold" onclick={open_add_product_modal}>
                                {icon_plus()}{"Thêm món mới"}
                            </button>
                        </div>
                    </div>

                    <div class="toolbar">
                        <div class="search-box">
                            {icon_search()}
                            <input
                                class="input"
                                type="search"
                                placeholder="Tìm tên món ăn để chỉnh giá hoặc bỏ món..."
                                value={(*menu_search).clone()}
                                oninput={let menu_search = menu_search.clone(); move |e: InputEvent| menu_search.set(input_value(&e))}
                            />
                        </div>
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

                    {
                        if filtered.is_empty() {
                            empty_state(icon_box(), "Không có món nào", "Bấm Thêm món mới để đưa bánh vào thực đơn.")
                        } else {
                            html! {
                                <div class="table-wrap">
                                    <table class="data-table">
                                        <thead>
                                            <tr>
                                                <th>{"Món ăn"}</th>
                                                <th>{"Phân loại"}</th>
                                                <th class="num">{"Giá bán"}</th>
                                                <th>{"Tồn kho"}</th>
                                                <th class="actions-col">{"Thao tác"}</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {
                                                for filtered.iter().map(|p| {
                                                    let p_edit = p.clone();
                                                    let pid = p.id;
                                                    let pname = p.name.clone();
                                                    let show_product_modal = show_product_modal.clone();
                                                    let editing_product_id = editing_product_id.clone();
                                                    let prod_name = prod_name.clone();
                                                    let prod_category = prod_category.clone();
                                                    let prod_price = prod_price.clone();
                                                    let prod_stock = prod_stock.clone();
                                                    let prod_unit = prod_unit.clone();
                                                    let confirm_del = confirm.clone();

                                                    let stock_pill = if p.stock == 0 {
                                                        "pill pill-red"
                                                    } else if p.stock <= 5 {
                                                        "pill pill-gold"
                                                    } else {
                                                        "pill pill-green"
                                                    };

                                                    html! {
                                                        <tr>
                                                            <td data-label="Món ăn">
                                                                <div class="item-cell">
                                                                    <div class={classes!("product-thumb", "sm", tone_for(&p.category))}>{initials(&p.name)}</div>
                                                                    <div>
                                                                        <strong>{&p.name}</strong>
                                                                        <div class="item-sub mono">{format!("BT-{:03}", p.id)}</div>
                                                                    </div>
                                                                </div>
                                                            </td>
                                                            <td data-label="Phân loại"><span class="pill pill-muted">{&p.category}</span></td>
                                                            <td data-label="Giá bán" class="num"><strong>{format_vnd(p.price)}</strong></td>
                                                            <td data-label="Tồn kho"><span class={stock_pill}>{format!("{} {}", p.stock, p.unit)}</span></td>
                                                            <td data-label="Thao tác" class="actions-col">
                                                                <div class="icon-actions">
                                                                    <button
                                                                        type="button"
                                                                        class="circle-btn edit"
                                                                        title="Sửa món & giá"
                                                                        aria-label="Sửa món & giá"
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
                                                                        type="button"
                                                                        class="circle-btn delete"
                                                                        title="Bỏ món"
                                                                        aria-label="Bỏ món"
                                                                        onclick={move |_| confirm_del.set(Some(ConfirmAction::DeleteProduct { id: pid, name: pname.clone() }))}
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
                            }
                        }
                    }
                </section>
            }
        }

        Tab::Reports => {
            let max_qty = top_products.iter().map(|(_, q, _)| *q).max().unwrap_or(1).max(1);
            html! {
                <div class="stack">
                    <div class="kpi-grid">
                        <div class="kpi-card">
                            <div class="kpi-icon ic-green">{icon_money()}</div>
                            <div class="kpi-label">{"Doanh thu đã thu"}</div>
                            <div class="kpi-value">{format_vnd(data.total_revenue())}</div>
                        </div>
                        <div class="kpi-card">
                            <div class="kpi-icon ic-teal">{icon_check()}</div>
                            <div class="kpi-label">{"Đơn đã thanh toán"}</div>
                            <div class="kpi-value">{data.total_orders_paid()}</div>
                        </div>
                        <div class="kpi-card">
                            <div class="kpi-icon ic-gold">{icon_clock()}</div>
                            <div class="kpi-label">{"Đơn chờ thu tiền"}</div>
                            <div class="kpi-value">{pending_count}</div>
                            <div class="kpi-foot">{format!("Còn phải thu {}", format_vnd(pending_amount))}</div>
                        </div>
                        <div class="kpi-card">
                            <div class="kpi-icon ic-red">{icon_alert()}</div>
                            <div class="kpi-label">{"Món sắp hết (≤ 5)"}</div>
                            <div class={classes!("kpi-value", (!low_stock.is_empty()).then_some("danger"))}>{low_stock.len()}</div>
                        </div>
                    </div>

                    <div class="report-grid">
                        <section class="panel-card">
                            <div class="panel-header">
                                <div class="panel-title-wrap">
                                    <div class="panel-icon">{icon_trophy()}</div>
                                    <div>
                                        <h3>{"Top bánh tét bán chạy"}</h3>
                                        <p>{"Tính trên các đơn đã thanh toán"}</p>
                                    </div>
                                </div>
                            </div>
                            {
                                if top_products.is_empty() {
                                    empty_state(icon_chart(), "Chưa có số liệu", "Khi có đơn đã thanh toán, món bán chạy sẽ hiện ở đây.")
                                } else {
                                    html! {
                                        <div class="rank-list">
                                            {
                                                for top_products.iter().enumerate().map(|(idx, (name, qty, rev))| {
                                                    let pct = (*qty as f64 / max_qty as f64 * 100.0).round();
                                                    html! {
                                                        <div class="rank-row">
                                                            <div class={classes!("rank-no", (idx == 0).then_some("first"))}>{idx + 1}</div>
                                                            <div class="rank-body">
                                                                <div class="rank-top">
                                                                    <strong>{name}</strong>
                                                                    <span>{format_vnd(*rev)}</span>
                                                                </div>
                                                                <div class="bar"><div class="bar-fill" style={format!("width: {pct}%")}></div></div>
                                                                <div class="item-sub">{format!("Đã bán {qty}")}</div>
                                                            </div>
                                                        </div>
                                                    }
                                                })
                                            }
                                        </div>
                                    }
                                }
                            }
                        </section>

                        <section class="panel-card">
                            <div class="panel-header">
                                <div class="panel-title-wrap">
                                    <div class="panel-icon warn">{icon_alert()}</div>
                                    <div>
                                        <h3>{"Món sắp hết hàng"}</h3>
                                        <p>{"Còn từ 5 trở xuống, nên gói thêm"}</p>
                                    </div>
                                </div>
                            </div>
                            {
                                if low_stock.is_empty() {
                                    empty_state(icon_box(), "Kho còn đủ", "Không có món nào dưới 5.")
                                } else {
                                    html! {
                                        <div class="low-list">
                                            {
                                                for low_stock.iter().map(|p| html! {
                                                    <div class="low-row">
                                                        <div class={classes!("product-thumb", "sm", tone_for(&p.category))}>{initials(&p.name)}</div>
                                                        <div class="low-name">
                                                            <strong>{&p.name}</strong>
                                                            <div class="item-sub">{&p.category}</div>
                                                        </div>
                                                        <span class={if p.stock == 0 { "pill pill-red" } else { "pill pill-gold" }}>
                                                            {if p.stock == 0 { "Hết hàng".to_string() } else { format!("Còn {} {}", p.stock, p.unit) }}
                                                        </span>
                                                    </div>
                                                })
                                            }
                                        </div>
                                    }
                                }
                            }
                        </section>
                    </div>
                </div>
            }
        }

        Tab::Settings => html! {
            <div class="stack">
                <section class="panel-card">
                    <div class="panel-header">
                        <div class="panel-title-wrap">
                            <div class="panel-icon">{icon_store()}</div>
                            <div>
                                <h3>{"Thông tin cửa hàng & hóa đơn"}</h3>
                                <p>{"Hiển thị ở đầu trang và trên hóa đơn in cho khách"}</p>
                            </div>
                        </div>
                    </div>

                    <form onsubmit={on_save_settings}>
                        <div class="form-grid two">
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
                                <input class="input" type="tel" value={(*set_phone).clone()} oninput={let set_phone = set_phone.clone(); move |e: InputEvent| set_phone.set(input_value(&e))} />
                            </div>
                            <div class="field">
                                <label>{"Địa chỉ"}</label>
                                <input class="input" type="text" value={(*set_address).clone()} oninput={let set_address = set_address.clone(); move |e: InputEvent| set_address.set(input_value(&e))} />
                            </div>
                        </div>
                        <div class="field" style="margin-bottom: 16px;">
                            <label>{"Lời cảm ơn cuối hóa đơn"}</label>
                            <input class="input" type="text" value={(*set_footer).clone()} oninput={let set_footer = set_footer.clone(); move |e: InputEvent| set_footer.set(input_value(&e))} />
                        </div>
                        <button type="submit" class="btn btn-green">{icon_check()}{"Lưu cài đặt"}</button>
                    </form>
                </section>

                <section class="panel-card">
                    <div class="panel-header">
                        <div class="panel-title-wrap">
                            <div class="panel-icon">{icon_download()}</div>
                            <div>
                                <h3>{"Xuất Excel & sao lưu dữ liệu"}</h3>
                                <p>{"Dữ liệu chỉ nằm trên máy này. Nên sao lưu file .json thường xuyên."}</p>
                            </div>
                        </div>
                    </div>
                    <div class="action-tiles">
                        <button type="button" class="action-tile" onclick={on_export_excel}>
                            <div class="at-icon ic-green">{icon_download()}</div>
                            <strong>{"Xuất đơn hàng (.xls)"}</strong>
                            <span>{"Mở bằng Excel để tổng hợp"}</span>
                        </button>
                        <button type="button" class="action-tile" onclick={on_export_json}>
                            <div class="at-icon ic-gold">{icon_download()}</div>
                            <strong>{"Xuất file sao lưu (.json)"}</strong>
                            <span>{"Giữ an toàn hoặc chuyển sang máy khác"}</span>
                        </button>
                        <label class="action-tile file-label">
                            <div class="at-icon ic-teal">{icon_upload()}</div>
                            <strong>{"Nhập file sao lưu (.json)"}</strong>
                            <span>{"Khôi phục dữ liệu đã xuất trước đó"}</span>
                            <input type="file" accept="application/json,.json" onchange={on_import_json} />
                        </label>
                    </div>

                    <div class="danger-zone">
                        <div>
                            <strong>{"Khôi phục dữ liệu mẫu"}</strong>
                            <span>{"Xóa toàn bộ dữ liệu hiện tại và nạp lại thực đơn mẫu."}</span>
                        </div>
                        <button type="button" class="btn btn-danger-outline" onclick={let c = confirm.clone(); move |_| c.set(Some(ConfirmAction::ResetSample))}>
                            {"Khôi phục mẫu"}
                        </button>
                    </div>
                </section>
            </div>
        },
    };

    html! {
        <div class="admin-layout">
            <aside class="sidebar no-print">
                <div>
                    <div class="sidebar-brand">
                        <div class="brand-icon">{icon_leaf()}</div>
                        <div class="brand-text">
                            <h1>{"Bánh Tét POS"}</h1>
                            <span>{"Quản lý bán hàng"}</span>
                        </div>
                    </div>

                    <nav class="sidebar-nav">
                        { for Tab::ALL.iter().map(|t| nav_button(*t, false)) }
                    </nav>
                </div>

                <div class="sidebar-footer">
                    <div class="user-avatar">{initials(&data.settings.owner_name)}</div>
                    <div class="user-meta">
                        <strong>{&data.settings.owner_name}</strong>
                        <span>{"Quản trị cửa hàng"}</span>
                    </div>
                </div>
            </aside>

            <div class="workspace">
                <header class="top-header no-print">
                    <div class="header-title">
                        <span class="header-eyebrow">{tab.label()}</span>
                        <h2>{&data.settings.shop_name}</h2>
                        <p>{tab.subtitle()}</p>
                    </div>
                    <div class="time-pill">
                        {icon_calendar()}
                        <span>{pretty_today()}</span>
                    </div>
                </header>

                <main class="page-body" key={format!("{}", tab as u8)}>
                    {page}
                </main>
            </div>

            <nav class="bottom-nav no-print">
                { for Tab::ALL.iter().map(|t| nav_button(*t, true)) }
            </nav>

            {
                if let Some(msg) = &*banner {
                    html! {
                        <div class="toast-wrap no-print" role="status" aria-live="polite">
                            <div key={msg.seq.to_string()} class={classes!("toast", if msg.is_error { "error" } else { "success" })}>
                                <span class="toast-icon">{if msg.is_error { icon_alert() } else { icon_check() }}</span>
                                <span class="toast-text">{&msg.text}</span>
                                <button type="button" class="toast-close" aria-label="Đóng" onclick={let banner = banner.clone(); move |_| banner.set(None)}>{icon_x()}</button>
                            </div>
                        </div>
                    }
                } else {
                    html! {}
                }
            }

            {
                if let Some(action) = &*confirm {
                    let close = { let c = confirm.clone(); move |_: MouseEvent| c.set(None) };
                    let danger = !matches!(action, ConfirmAction::CancelOrder { .. });
                    html! {
                        <div class="modal-backdrop no-print" onclick={close.clone()}>
                            <div class="modal-card confirm-card" role="alertdialog" aria-modal="true" onclick={|e: MouseEvent| e.stop_propagation()}>
                                <div class={classes!("confirm-icon", danger.then_some("danger"))}>{if danger { icon_trash() } else { icon_alert() }}</div>
                                <h3>{action.title()}</h3>
                                <p>{action.detail()}</p>
                                <div class="modal-actions">
                                    <button type="button" class="btn btn-outline" onclick={close}>{"Quay lại"}</button>
                                    <button type="button" class={if danger { "btn btn-danger" } else { "btn btn-gold" }} onclick={on_confirm}>
                                        {action.confirm_label()}
                                    </button>
                                </div>
                            </div>
                        </div>
                    }
                } else {
                    html! {}
                }
            }

            {
                if *show_product_modal {
                    let close = { let s = show_product_modal.clone(); move |_: MouseEvent| s.set(false) };
                    html! {
                        <div class="modal-backdrop no-print" onclick={close.clone()}>
                            <div class="modal-card" role="dialog" aria-modal="true" onclick={|e: MouseEvent| e.stop_propagation()}>
                                <div class="modal-head">
                                    <div class="panel-icon">{if editing_product_id.is_some() { icon_edit_menu() } else { icon_plus() }}</div>
                                    <div>
                                        <h3>{if editing_product_id.is_some() { "Chỉnh sửa món & giá" } else { "Thêm món mới" }}</h3>
                                        <p>{"Nhập tên bánh, giá bán và số lượng tồn"}</p>
                                    </div>
                                    <button type="button" class="modal-x" aria-label="Đóng" onclick={close.clone()}>{icon_x()}</button>
                                </div>

                                <form onsubmit={on_save_product}>
                                    <div class="stack" style="gap: 12px;">
                                        <div class="field">
                                            <label>{"Tên món ăn"}</label>
                                            <input class="input" type="text" placeholder="Bánh Tét Nhân Thập Cẩm" value={(*prod_name).clone()} oninput={let prod_name = prod_name.clone(); move |e: InputEvent| prod_name.set(input_value(&e))} />
                                        </div>
                                        <div class="form-grid two">
                                            <div class="field">
                                                <label>{"Phân loại"}</label>
                                                <input class="input" type="text" list="category-options" value={(*prod_category).clone()} oninput={let prod_category = prod_category.clone(); move |e: InputEvent| prod_category.set(input_value(&e))} />
                                                <datalist id="category-options">
                                                    { for categories.iter().skip(1).map(|c| html! { <option value={c.clone()} /> }) }
                                                </datalist>
                                            </div>
                                            <div class="field">
                                                <label>{"Đơn vị"}</label>
                                                <input class="input" type="text" value={(*prod_unit).clone()} oninput={let prod_unit = prod_unit.clone(); move |e: InputEvent| prod_unit.set(input_value(&e))} />
                                            </div>
                                            <div class="field">
                                                <label>{"Giá bán (VNĐ)"}</label>
                                                <input class="input" type="number" inputmode="numeric" min="1000" step="1000" value={(*prod_price).clone()} oninput={let prod_price = prod_price.clone(); move |e: InputEvent| prod_price.set(input_value(&e))} />
                                            </div>
                                            <div class="field">
                                                <label>{"Tồn kho"}</label>
                                                <input class="input" type="number" inputmode="numeric" min="0" value={(*prod_stock).clone()} oninput={let prod_stock = prod_stock.clone(); move |e: InputEvent| prod_stock.set(input_value(&e))} />
                                            </div>
                                        </div>
                                    </div>
                                    <div class="modal-actions">
                                        <button type="button" class="btn btn-outline" onclick={close}>{"Hủy"}</button>
                                        <button type="submit" class="btn btn-gold">
                                            {if editing_product_id.is_some() { "Lưu thay đổi" } else { "Thêm món" }}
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
                    let close = { let r = receipt_order.clone(); move |_: MouseEvent| r.set(None) };
                    let subtotal: u64 = order.items.iter().map(|i| i.price.saturating_mul(u64::from(i.quantity))).sum();
                    let count: u32 = order.items.iter().map(|i| i.quantity).sum();
                    html! {
                        <div class="modal-backdrop receipt-backdrop" onclick={close.clone()}>
                            <div class="modal-card receipt-card" role="dialog" aria-modal="true" onclick={|e: MouseEvent| e.stop_propagation()}>
                                <div class="receipt-printable">
                                    <div class="receipt-header">
                                        <div class="receipt-logo">{icon_leaf()}</div>
                                        <h3>{&data.settings.shop_name}</h3>
                                        { if !data.settings.address.is_empty() { html! { <div class="receipt-small">{&data.settings.address}</div> } } else { html! {} } }
                                        { if !data.settings.phone.is_empty() { html! { <div class="receipt-small">{format!("ĐT: {}", data.settings.phone)}</div> } } else { html! {} } }
                                        <div class="receipt-title">{"HÓA ĐƠN BÁN HÀNG"}</div>
                                        <div class="receipt-code">{&order.code}</div>
                                    </div>

                                    <div class="receipt-meta">
                                        <div><span>{"Khách hàng"}</span><strong>{&order.customer_name}</strong></div>
                                        { if !order.customer_phone.is_empty() { html! { <div><span>{"SĐT"}</span><strong>{&order.customer_phone}</strong></div> } } else { html! {} } }
                                        <div><span>{"Ngày lên đơn"}</span><strong>{vn_date(order_day(order))}</strong></div>
                                        {
                                            if !order.delivery_date.is_empty() || !order.delivery_time.is_empty() {
                                                let when = match (order.delivery_date.is_empty(), order.delivery_time.is_empty()) {
                                                    (false, false) => format!("{} lúc {}", vn_date(&order.delivery_date), order.delivery_time),
                                                    (false, true) => vn_date(&order.delivery_date),
                                                    _ => order.delivery_time.clone(),
                                                };
                                                html! { <div><span>{"Hẹn trả"}</span><strong>{when}</strong></div> }
                                            } else {
                                                html! {}
                                            }
                                        }
                                        <div><span>{"Trạng thái"}</span><strong>{order.status.label()}</strong></div>
                                        { if !order.note.is_empty() { html! { <div class="meta-note"><span>{"Ghi chú"}</span><strong>{&order.note}</strong></div> } } else { html! {} } }
                                    </div>

                                    <table class="receipt-table">
                                        <thead>
                                            <tr><th>{"Món"}</th><th class="num">{"SL"}</th><th class="num">{"Đơn giá"}</th><th class="num">{"Thành tiền"}</th></tr>
                                        </thead>
                                        <tbody>
                                            {
                                                for order.items.iter().map(|i| {
                                                    let line = i.price.saturating_mul(u64::from(i.quantity));
                                                    html! {
                                                        <tr>
                                                            <td>{&i.name}</td>
                                                            <td class="num">{i.quantity}</td>
                                                            <td class="num">{format_vnd(i.price)}</td>
                                                            <td class="num">{format_vnd(line)}</td>
                                                        </tr>
                                                    }
                                                })
                                            }
                                        </tbody>
                                    </table>

                                    <div class="receipt-summary">
                                        <div class="summary-row"><span>{format!("Tạm tính ({count} món)")}</span><span>{format_vnd(subtotal)}</span></div>
                                        {
                                            if order.discount > 0 {
                                                html! { <div class="summary-row"><span>{"Giảm giá"}</span><span>{format!("−{}", format_vnd(order.discount))}</span></div> }
                                            } else {
                                                html! {}
                                            }
                                        }
                                        <div class="summary-row grand"><span>{"TỔNG CỘNG"}</span><span>{format_vnd(order.total)}</span></div>
                                    </div>

                                    {
                                        if !data.settings.footer_note.is_empty() {
                                            html! { <p class="receipt-footer">{&data.settings.footer_note}</p> }
                                        } else {
                                            html! {}
                                        }
                                    }
                                </div>

                                <div class="modal-actions no-print">
                                    <button type="button" class="btn btn-outline" onclick={close}>{"Đóng"}</button>
                                    <button type="button" class="btn btn-green" onclick={|_| trigger_print()}>{icon_print()}{"In hóa đơn"}</button>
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
    // Gắn app vào #app (thay màn hình chờ); nếu không có thì gắn vào body.
    let root = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id("app"));
    match root {
        Some(el) => yew::Renderer::<App>::with_root(el).render(),
        None => yew::Renderer::<App>::new().render(),
    };
}

#[cfg(test)]
mod ui_helper_tests {
    use super::*;

    #[test]
    fn vn_date_formats_iso_dates() {
        assert_eq!(vn_date("2026-12-26"), "26/12/2026");
        assert_eq!(vn_date("2026-12-26 08:30"), "26/12/2026");
        assert_eq!(vn_date(""), "");
    }

    #[test]
    fn initials_pick_last_two_words() {
        assert_eq!(initials("Bánh Tét Chuối"), "TC");
        assert_eq!(initials("Khách"), "KH");
        assert_eq!(initials(""), "?");
    }
}
