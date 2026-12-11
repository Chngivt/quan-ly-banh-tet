mod models;
#[cfg(target_arch = "wasm32")]
mod storage;

use models::{format_vnd, AppData, CartItem, Order, OrderStatus, Product};
use wasm_bindgen::JsCast;
use web_sys::{Event, FileReader, HtmlInputElement, HtmlSelectElement, HtmlTextAreaElement, ProgressEvent};
use yew::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Pos,
    Inventory,
    Orders,
    Reports,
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

#[function_component(App)]
fn app() -> Html {
    let data = use_state(load_initial_data);
    let active_tab = use_state(|| Tab::Pos);
    let banner = use_state(|| Option::<BannerMessage>::None);

    // POS state
    let search_query = use_state(String::new);
    let category_filter = use_state(|| "Tất cả".to_string());
    let cart = use_state(Vec::<CartItem>::new);
    let customer_name = use_state(String::new);
    let customer_phone = use_state(String::new);
    let discount_input = use_state(|| "0".to_string());
    let order_note = use_state(String::new);
    let order_status_select = use_state(|| OrderStatus::Paid);
    let receipt_order = use_state(|| Option::<Order>::None);

    // Inventory form state
    let editing_product_id = use_state(|| Option::<u64>::None);
    let prod_name = use_state(String::new);
    let prod_category = use_state(|| "Bánh Tét Mặn".to_string());
    let prod_price = use_state(|| "120000".to_string());
    let prod_stock = use_state(|| "20".to_string());
    let prod_unit = use_state(|| "đòn".to_string());

    // Orders search state
    let order_search = use_state(String::new);
    let order_status_filter = use_state(|| "Tất cả".to_string());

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

    // Categories available in catalog
    let mut categories: Vec<String> = vec!["Tất cả".to_string()];
    for p in &data.products {
        if !categories.contains(&p.category) {
            categories.push(p.category.clone());
        }
    }

    // Filtered products for POS
    let q_lower = search_query.trim().to_lowercase();
    let filtered_products: Vec<Product> = data
        .products
        .iter()
        .filter(|p| {
            let match_cat = *category_filter == "Tất cả" || p.category == *category_filter;
            let match_q = q_lower.is_empty()
                || p.name.to_lowercase().contains(&q_lower)
                || p.category.to_lowercase().contains(&q_lower);
            match_cat && match_q
        })
        .cloned()
        .collect();

    // Add item to cart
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
                        format!(
                            "'{}' chỉ còn {} {} trong kho.",
                            product.name, product.stock, product.unit
                        ),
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
                let current = next[idx].quantity as i32;
                let updated = current + delta;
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

    let subtotal: u64 = cart
        .iter()
        .map(|i| i.price.saturating_mul(u64::from(i.quantity)))
        .sum();
    let discount_val: u64 = discount_input.trim().parse::<u64>().unwrap_or(0);
    let final_total = subtotal.saturating_sub(discount_val);

    let on_checkout = {
        let data = data.clone();
        let cart = cart.clone();
        let customer_name = customer_name.clone();
        let customer_phone = customer_phone.clone();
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
                Err(err) => {
                    set_msg(true, err);
                }
            }
        })
    };

    // Inventory form submit
    let on_save_product = {
        let data = data.clone();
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
            let price = match prod_price.trim().parse::<u64>() {
                Ok(v) => v,
                Err(_) => {
                    set_msg(true, "Giá bán phải là số nguyên dương.".to_string());
                    return;
                }
            };
            let stock = match prod_stock.trim().parse::<u32>() {
                Ok(v) => v,
                Err(_) => {
                    set_msg(true, "Số lượng tồn kho phải là số nguyên không âm.".to_string());
                    return;
                }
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
                    prod_name.set(String::new());
                    prod_category.set("Bánh Tét Mặn".to_string());
                    prod_price.set("120000".to_string());
                    prod_stock.set("20".to_string());
                    prod_unit.set("đòn".to_string());
                    set_msg(
                        false,
                        if was_edit {
                            "Đã cập nhật sản phẩm!".to_string()
                        } else {
                            "Đã thêm sản phẩm mới!".to_string()
                        },
                    );
                }
                Err(err) => set_msg(true, err),
            }
        })
    };

    // Export JSON backup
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
            Err(_) => set_msg(true, "Không thể chuyển đổi dữ liệu sang JSON.".to_string()),
        })
    };

    // Import JSON backup
    let on_import_json = {
        let update_and_save = update_and_save.clone();
        let set_msg = set_msg.clone();
        Callback::from(move |e: Event| {
            let input: Option<HtmlInputElement> =
                e.target().and_then(|t| t.dyn_into::<HtmlInputElement>().ok());
            let Some(input) = input else { return };
            let Some(files) = input.files() else { return };
            let Some(file) = files.get(0) else { return };

            let Ok(reader) = FileReader::new() else {
                set_msg(true, "Trình duyệt không hỗ trợ đọc file.".to_string());
                return;
            };

            let reader_clone = reader.clone();
            let update_and_save = update_and_save.clone();
            let set_msg = set_msg.clone();

            let onload = wasm_bindgen::closure::Closure::wrap(Box::new(move |_: ProgressEvent| {
                if let Ok(result) = reader_clone.result() {
                    if let Some(text) = result.as_string() {
                        match serde_json::from_str::<AppData>(&text) {
                            Ok(parsed) => {
                                update_and_save(parsed);
                                set_msg(false, "Đã khôi phục dữ liệu từ file JSON!".to_string());
                            }
                            Err(_) => {
                                set_msg(true, "File JSON không đúng định dạng phần mềm.".to_string());
                            }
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

    // Reset sample data
    let on_reset_sample = {
        let update_and_save = update_and_save.clone();
        let cart = cart.clone();
        let set_msg = set_msg.clone();
        Callback::from(move |_| {
            update_and_save(AppData::default_seeded());
            cart.set(vec![]);
            set_msg(false, "Đã khôi phục dữ liệu mẫu ban đầu.".to_string());
        })
    };

    html! {
        <div class="app-shell">
            <header class="topbar no-print">
                <div class="brand">
                    <div class="brand-badge">{"BT"}</div>
                    <div>
                        <h1>{"Tiệm Bánh Tét - Quản Lý Bán Hàng"}</h1>
                        <p>{"Rust + WebAssembly POS · Lưu tự động trên trình duyệt"}</p>
                    </div>
                </div>

                <nav class="nav-tabs">
                    <button
                        class={classes!("nav-btn", (*active_tab == Tab::Pos).then_some("active"))}
                        onclick={let active_tab = active_tab.clone(); move |_| active_tab.set(Tab::Pos)}
                    >
                        {"Bán Hàng (POS)"}
                    </button>
                    <button
                        class={classes!("nav-btn", (*active_tab == Tab::Inventory).then_some("active"))}
                        onclick={let active_tab = active_tab.clone(); move |_| active_tab.set(Tab::Inventory)}
                    >
                        {format!("Sản Phẩm & Kho ({})", data.products.len())}
                    </button>
                    <button
                        class={classes!("nav-btn", (*active_tab == Tab::Orders).then_some("active"))}
                        onclick={let active_tab = active_tab.clone(); move |_| active_tab.set(Tab::Orders)}
                    >
                        {format!("Đơn Hàng ({})", data.orders.len())}
                    </button>
                    <button
                        class={classes!("nav-btn", (*active_tab == Tab::Reports).then_some("active"))}
                        onclick={let active_tab = active_tab.clone(); move |_| active_tab.set(Tab::Reports)}
                    >
                        {"Báo Cáo & Sao Lưu"}
                    </button>
                </nav>
            </header>

            <main class="main-content">
                {
                    if let Some(msg) = &*banner {
                        html! {
                            <div class={classes!("banner", if msg.is_error { "error" } else { "success" }, "no-print")}>
                                <span>{&msg.text}</span>
                                <button class="banner-close" onclick={let banner = banner.clone(); move |_| banner.set(None)}>
                                    {"×"}
                                </button>
                            </div>
                        }
                    } else {
                        html! {}
                    }
                }

                {
                    match *active_tab {
                        Tab::Pos => html! {
                            <div class="pos-layout">
                                <section class="card">
                                    <div class="card-title">
                                        <span>{"Danh sách Bánh Tét"}</span>
                                        <span style="font-size: 0.85rem; color: var(--text-muted);">
                                            {format!("Hiển thị {} món", filtered_products.len())}
                                        </span>
                                    </div>

                                    <div class="toolbar">
                                        <input
                                            class="input"
                                            type="text"
                                            placeholder="Tìm tên bánh tét, combo..."
                                            value={(*search_query).clone()}
                                            oninput={let search_query = search_query.clone(); move |e: InputEvent| search_query.set(input_value(&e))}
                                        />
                                        <select
                                            class="select"
                                            value={(*category_filter).clone()}
                                            onchange={let category_filter = category_filter.clone(); move |e: Event| category_filter.set(select_value(&e))}
                                        >
                                            {
                                                for categories.iter().map(|c| {
                                                    html! {
                                                        <option value={c.clone()} selected={*category_filter == *c}>{c}</option>
                                                    }
                                                })
                                            }
                                        </select>
                                    </div>

                                    {
                                        if filtered_products.is_empty() {
                                            html! { <div class="empty-state">{"Không tìm thấy sản phẩm nào khớp bộ lọc."}</div> }
                                        } else {
                                            html! {
                                                <div class="product-grid">
                                                    {
                                                        for filtered_products.iter().map(|product| {
                                                            let p_clone = product.clone();
                                                            let on_add = on_add_to_cart.clone();
                                                            let out = product.stock == 0;
                                                            html! {
                                                                <div class={classes!("product-card", out.then_some("out-of-stock"))}>
                                                                    <div>
                                                                        <span class="product-cat">{&product.category}</span>
                                                                        <div class="product-name" style="margin-top: 8px;">{&product.name}</div>
                                                                    </div>
                                                                    <div>
                                                                        <div class="product-meta">
                                                                            <span class="product-price">{format_vnd(product.price)}</span>
                                                                            <span>{format!("Còn: {} {}", product.stock, product.unit)}</span>
                                                                        </div>
                                                                        <button
                                                                            class="btn btn-primary"
                                                                            style="width: 100%; margin-top: 10px;"
                                                                            disabled={out}
                                                                            onclick={move |_| on_add.emit(p_clone.clone())}
                                                                        >
                                                                            {if out { "Hết hàng" } else { "+ Thêm vào giỏ" }}
                                                                        </button>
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

                                <aside class="card cart-panel">
                                    <div class="card-title">
                                        <span>{"Giỏ Hàng & Thanh Toán"}</span>
                                        {
                                            if !cart.is_empty() {
                                                html! {
                                                    <button
                                                        type="button"
                                                        class="btn btn-outline btn-sm"
                                                        onclick={let cart = cart.clone(); move |_| cart.set(vec![])}
                                                    >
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
                                            html! {
                                                <div class="empty-state">
                                                    {"Chưa có sản phẩm nào trong giỏ. Chọn bánh bên trái để lên đơn."}
                                                </div>
                                            }
                                        } else {
                                            html! {
                                                <div class="cart-list">
                                                    {
                                                        for cart.iter().map(|item| {
                                                            let pid = item.product_id;
                                                            let on_qty = on_change_qty.clone();
                                                            let line_total = item.price.saturating_mul(u64::from(item.quantity));
                                                            html! {
                                                                <div class="cart-item">
                                                                    <div class="cart-item-info">
                                                                        <div class="cart-item-name">{&item.name}</div>
                                                                        <div class="cart-item-sub">
                                                                            {format!("{} × {} = {}", format_vnd(item.price), item.quantity, format_vnd(line_total))}
                                                                        </div>
                                                                    </div>
                                                                    <div class="qty-controls">
                                                                        <button
                                                                            type="button"
                                                                            class="qty-btn"
                                                                            onclick={let on_qty = on_qty.clone(); move |_| on_qty.emit((pid, -1))}
                                                                        >{"-"}</button>
                                                                        <span style="min-width: 20px; text-align: center; font-weight: 700;">{item.quantity}</span>
                                                                        <button
                                                                            type="button"
                                                                            class="qty-btn"
                                                                            onclick={move |_| on_qty.emit((pid, 1))}
                                                                        >{"+"}</button>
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
                                                <input
                                                    class="input"
                                                    type="text"
                                                    placeholder="Khách lẻ"
                                                    value={(*customer_name).clone()}
                                                    oninput={let customer_name = customer_name.clone(); move |e: InputEvent| customer_name.set(input_value(&e))}
                                                />
                                            </div>
                                            <div class="field">
                                                <label>{"Số điện thoại"}</label>
                                                <input
                                                    class="input"
                                                    type="text"
                                                    placeholder="09xx..."
                                                    value={(*customer_phone).clone()}
                                                    oninput={let customer_phone = customer_phone.clone(); move |e: InputEvent| customer_phone.set(input_value(&e))}
                                                />
                                            </div>
                                        </div>

                                        <div class="form-grid">
                                            <div class="field">
                                                <label>{"Giảm giá (VNĐ)"}</label>
                                                <input
                                                    class="input"
                                                    type="number"
                                                    min="0"
                                                    step="1000"
                                                    value={(*discount_input).clone()}
                                                    oninput={let discount_input = discount_input.clone(); move |e: InputEvent| discount_input.set(input_value(&e))}
                                                />
                                            </div>
                                            <div class="field">
                                                <label>{"Trạng thái đơn"}</label>
                                                <select
                                                    class="select"
                                                    onchange={let order_status_select = order_status_select.clone(); move |e: Event| {
                                                        match select_value(&e).as_str() {
                                                            "Pending" => order_status_select.set(OrderStatus::Pending),
                                                            _ => order_status_select.set(OrderStatus::Paid),
                                                        }
                                                    }}
                                                >
                                                    <option value="Paid" selected={*order_status_select == OrderStatus::Paid}>{"Đã thanh toán"}</option>
                                                    <option value="Pending" selected={*order_status_select == OrderStatus::Pending}>{"Đặt trước / Chờ thu"}</option>
                                                </select>
                                            </div>
                                        </div>

                                        <div class="field" style="margin-bottom: 10px;">
                                            <label>{"Ghi chú giao hàng"}</label>
                                            <textarea
                                                class="textarea"
                                                rows="2"
                                                placeholder="Ví dụ: Cắt sẵn, giao 17h chiều..."
                                                value={(*order_note).clone()}
                                                oninput={let order_note = order_note.clone(); move |e: InputEvent| order_note.set(textarea_value(&e))}
                                            />
                                        </div>

                                        <div class="summary-box">
                                            <div class="summary-row">
                                                <span>{"Tạm tính"}</span>
                                                <span>{format_vnd(subtotal)}</span>
                                            </div>
                                            <div class="summary-row">
                                                <span>{"Giảm giá"}</span>
                                                <span>{format_vnd(discount_val)}</span>
                                            </div>
                                            <div class="summary-row total">
                                                <span>{"Thành tiền"}</span>
                                                <span>{format_vnd(final_total)}</span>
                                            </div>
                                        </div>

                                        <button
                                            type="submit"
                                            class="btn btn-gold"
                                            style="width: 100%; margin-top: 14px; padding: 12px;"
                                            disabled={cart.is_empty()}
                                        >
                                            {"Hoàn Tất & Xuất Hóa Đơn"}
                                        </button>
                                    </form>
                                </aside>
                            </div>
                        },

                        Tab::Inventory => html! {
                            <div class="stack">
                                <section class="card">
                                    <div class="card-title">
                                        <span>
                                            {if editing_product_id.is_some() { "Chỉnh Sửa Sản Phẩm" } else { "Thêm Bánh Tét / Sản Phẩm Mới" }}
                                        </span>
                                        {
                                            if editing_product_id.is_some() {
                                                html! {
                                                    <button
                                                        type="button"
                                                        class="btn btn-outline btn-sm"
                                                        onclick={
                                                            let editing_product_id = editing_product_id.clone();
                                                            let prod_name = prod_name.clone();
                                                            let prod_category = prod_category.clone();
                                                            let prod_price = prod_price.clone();
                                                            let prod_stock = prod_stock.clone();
                                                            let prod_unit = prod_unit.clone();
                                                            move |_| {
                                                                editing_product_id.set(None);
                                                                prod_name.set(String::new());
                                                                prod_category.set("Bánh Tét Mặn".to_string());
                                                                prod_price.set("120000".to_string());
                                                                prod_stock.set("20".to_string());
                                                                prod_unit.set("đòn".to_string());
                                                            }
                                                        }
                                                    >
                                                        {"Hủy sửa"}
                                                    </button>
                                                }
                                            } else {
                                                html! {}
                                            }
                                        }
                                    </div>

                                    <form onsubmit={on_save_product}>
                                        <div class="form-grid">
                                            <div class="field">
                                                <label>{"Tên sản phẩm"}</label>
                                                <input
                                                    class="input"
                                                    type="text"
                                                    placeholder="Bánh Tét Nhân Thập Cẩm"
                                                    value={(*prod_name).clone()}
                                                    oninput={let prod_name = prod_name.clone(); move |e: InputEvent| prod_name.set(input_value(&e))}
                                                />
                                            </div>
                                            <div class="field">
                                                <label>{"Phân loại"}</label>
                                                <input
                                                    class="input"
                                                    type="text"
                                                    placeholder="Bánh Tét Mặn"
                                                    value={(*prod_category).clone()}
                                                    oninput={let prod_category = prod_category.clone(); move |e: InputEvent| prod_category.set(input_value(&e))}
                                                />
                                            </div>
                                            <div class="field">
                                                <label>{"Giá bán (VNĐ)"}</label>
                                                <input
                                                    class="input"
                                                    type="number"
                                                    min="1000"
                                                    step="1000"
                                                    value={(*prod_price).clone()}
                                                    oninput={let prod_price = prod_price.clone(); move |e: InputEvent| prod_price.set(input_value(&e))}
                                                />
                                            </div>
                                            <div class="field">
                                                <label>{"Tồn kho"}</label>
                                                <input
                                                    class="input"
                                                    type="number"
                                                    min="0"
                                                    value={(*prod_stock).clone()}
                                                    oninput={let prod_stock = prod_stock.clone(); move |e: InputEvent| prod_stock.set(input_value(&e))}
                                                />
                                            </div>
                                            <div class="field">
                                                <label>{"Đơn vị"}</label>
                                                <input
                                                    class="input"
                                                    type="text"
                                                    placeholder="đòn / hộp"
                                                    value={(*prod_unit).clone()}
                                                    oninput={let prod_unit = prod_unit.clone(); move |e: InputEvent| prod_unit.set(input_value(&e))}
                                                />
                                            </div>
                                        </div>
                                        <button type="submit" class="btn btn-primary">
                                            {if editing_product_id.is_some() { "Lưu Thay Đổi" } else { "+ Thêm Sản Phẩm" }}
                                        </button>
                                    </form>
                                </section>

                                <section class="card">
                                    <div class="card-title">
                                        <span>{"Kho Hàng Hiện Tại"}</span>
                                    </div>
                                    <div class="table-wrap">
                                        <table>
                                            <thead>
                                                <tr>
                                                    <th>{"Tên sản phẩm"}</th>
                                                    <th>{"Loại"}</th>
                                                    <th>{"Giá bán"}</th>
                                                    <th>{"Tồn kho"}</th>
                                                    <th>{"Thao tác"}</th>
                                                </tr>
                                            </thead>
                                            <tbody>
                                                {
                                                    for data.products.iter().map(|p| {
                                                        let p_edit = p.clone();
                                                        let pid = p.id;
                                                        let editing_product_id = editing_product_id.clone();
                                                        let prod_name = prod_name.clone();
                                                        let prod_category = prod_category.clone();
                                                        let prod_price = prod_price.clone();
                                                        let prod_stock = prod_stock.clone();
                                                        let prod_unit = prod_unit.clone();

                                                        let data_del = data.clone();
                                                        let update_and_save_del = update_and_save.clone();
                                                        let set_msg_del = set_msg.clone();

                                                        html! {
                                                            <tr>
                                                                <td><strong>{&p.name}</strong></td>
                                                                <td>{&p.category}</td>
                                                                <td>{format_vnd(p.price)}</td>
                                                                <td>
                                                                    {format!("{} {}", p.stock, p.unit)}
                                                                    {
                                                                        if p.stock <= 5 {
                                                                            html! { <span class="badge badge-low" style="margin-left: 8px;">{"Sắp hết"}</span> }
                                                                        } else {
                                                                            html! {}
                                                                        }
                                                                    }
                                                                </td>
                                                                <td>
                                                                    <div class="row-actions">
                                                                        <button
                                                                            class="btn btn-outline btn-sm"
                                                                            onclick={move |_| {
                                                                                editing_product_id.set(Some(p_edit.id));
                                                                                prod_name.set(p_edit.name.clone());
                                                                                prod_category.set(p_edit.category.clone());
                                                                                prod_price.set(p_edit.price.to_string());
                                                                                prod_stock.set(p_edit.stock.to_string());
                                                                                prod_unit.set(p_edit.unit.clone());
                                                                            }}
                                                                        >
                                                                            {"Sửa"}
                                                                        </button>
                                                                        <button
                                                                            class="btn btn-danger btn-sm"
                                                                            onclick={move |_| {
                                                                                let mut next = (*data_del).clone();
                                                                                next.delete_product(pid);
                                                                                update_and_save_del(next);
                                                                                set_msg_del(false, "Đã xóa sản phẩm khỏi kho.".to_string());
                                                                            }}
                                                                        >
                                                                            {"Xóa"}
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
                            </div>
                        },

                        Tab::Orders => {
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
                                <section class="card">
                                    <div class="card-title">
                                        <span>{"Lịch Sử Đơn Hàng"}</span>
                                    </div>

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
                                            html! { <div class="empty-state">{"Chưa có đơn hàng nào."}</div> }
                                        } else {
                                            html! {
                                                <div class="table-wrap">
                                                    <table>
                                                        <thead>
                                                            <tr>
                                                                <th>{"Mã đơn"}</th>
                                                                <th>{"Thời gian"}</th>
                                                                <th>{"Khách hàng"}</th>
                                                                <th>{"Chi tiết"}</th>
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
                                                                    let receipt_order = receipt_order.clone();

                                                                    let data_paid = data.clone();
                                                                    let update_paid = update_and_save.clone();
                                                                    let msg_paid = set_msg.clone();

                                                                    let data_cancel = data.clone();
                                                                    let update_cancel = update_and_save.clone();
                                                                    let msg_cancel = set_msg.clone();

                                                                    let badge_cls = match ord.status {
                                                                        OrderStatus::Paid => "badge badge-paid",
                                                                        OrderStatus::Pending => "badge badge-pending",
                                                                        OrderStatus::Cancelled => "badge badge-cancelled",
                                                                    };

                                                                    let items_summary = ord
                                                                        .items
                                                                        .iter()
                                                                        .map(|i| format!("{} (×{})", i.name, i.quantity))
                                                                        .collect::<Vec<_>>()
                                                                        .join(", ");

                                                                    html! {
                                                                        <tr>
                                                                            <td><strong>{&ord.code}</strong></td>
                                                                            <td>{&ord.created_at}</td>
                                                                            <td>
                                                                                <div>{&ord.customer_name}</div>
                                                                                {
                                                                                    if !ord.customer_phone.is_empty() {
                                                                                        html! { <div style="font-size: 0.8rem; color: var(--text-muted);">{&ord.customer_phone}</div> }
                                                                                    } else {
                                                                                        html! {}
                                                                                    }
                                                                                }
                                                                            </td>
                                                                            <td style="max-width: 280px;">{items_summary}</td>
                                                                            <td><strong>{format_vnd(ord.total)}</strong></td>
                                                                            <td><span class={badge_cls}>{ord.status.label()}</span></td>
                                                                            <td>
                                                                                <div class="row-actions">
                                                                                    <button
                                                                                        class="btn btn-outline btn-sm"
                                                                                        onclick={move |_| receipt_order.set(Some(ord_print.clone()))}
                                                                                    >
                                                                                        {"Xem / In"}
                                                                                    </button>
                                                                                    {
                                                                                        if ord.status == OrderStatus::Pending {
                                                                                            html! {
                                                                                                <button
                                                                                                    class="btn btn-primary btn-sm"
                                                                                                    onclick={move |_| {
                                                                                                        let mut next = (*data_paid).clone();
                                                                                                        match next.mark_order_paid(oid) {
                                                                                                            Ok(()) => {
                                                                                                                update_paid(next);
                                                                                                                msg_paid(false, "Đã xác nhận thanh toán!".to_string());
                                                                                                            }
                                                                                                            Err(e) => msg_paid(true, e),
                                                                                                        }
                                                                                                    }}
                                                                                                >
                                                                                                    {"Thu tiền"}
                                                                                                </button>
                                                                                            }
                                                                                        } else {
                                                                                            html! {}
                                                                                        }
                                                                                    }
                                                                                    {
                                                                                        if ord.status != OrderStatus::Cancelled {
                                                                                            html! {
                                                                                                <button
                                                                                                    class="btn btn-danger btn-sm"
                                                                                                    onclick={move |_| {
                                                                                                        let mut next = (*data_cancel).clone();
                                                                                                        match next.cancel_order(oid) {
                                                                                                            Ok(()) => {
                                                                                                                update_cancel(next);
                                                                                                                msg_cancel(false, "Đã hủy đơn và hoàn tồn kho.".to_string());
                                                                                                            }
                                                                                                            Err(e) => msg_cancel(true, e),
                                                                                                        }
                                                                                                    }}
                                                                                                >
                                                                                                    {"Hủy đơn"}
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
                                </section>
                            }
                        }

                        Tab::Reports => {
                            let low_stock = data.low_stock_products(5);
                            let top_products = data.top_selling_products();
                            html! {
                                <div class="stack">
                                    <div class="kpi-grid">
                                        <div class="kpi-card">
                                            <div class="kpi-label">{"Tổng Doanh Thu (Đã Thu)"}</div>
                                            <div class="kpi-value">{format_vnd(data.total_revenue())}</div>
                                        </div>
                                        <div class="kpi-card">
                                            <div class="kpi-label">{"Đơn Đã Thanh Toán"}</div>
                                            <div class="kpi-value">{data.total_orders_paid()}</div>
                                        </div>
                                        <div class="kpi-card">
                                            <div class="kpi-label">{"Đơn Chờ Thu Tiền"}</div>
                                            <div class="kpi-value">{data.total_orders_pending()}</div>
                                        </div>
                                        <div class="kpi-card">
                                            <div class="kpi-label">{"Món Sắp Hết Hàng (≤ 5)"}</div>
                                            <div class="kpi-value" style="color: var(--danger);">{low_stock.len()}</div>
                                        </div>
                                    </div>

                                    <section class="card">
                                        <div class="card-title">{"Top Bánh Tét Bán Chạy"}</div>
                                        {
                                            if top_products.is_empty() {
                                                html! { <div class="empty-state">{"Chưa có dữ liệu đơn đã thanh toán để thống kê."}</div> }
                                            } else {
                                                html! {
                                                    <div class="table-wrap">
                                                        <table>
                                                            <thead>
                                                                <tr>
                                                                    <th>{"Sản phẩm"}</th>
                                                                    <th>{"Số lượng đã bán"}</th>
                                                                    <th>{"Doanh thu"}</th>
                                                                </tr>
                                                            </thead>
                                                            <tbody>
                                                                {
                                                                    for top_products.iter().map(|(name, qty, rev)| {
                                                                        html! {
                                                                            <tr>
                                                                                <td><strong>{name}</strong></td>
                                                                                <td>{qty}</td>
                                                                                <td>{format_vnd(*rev)}</td>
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

                                    <section class="card">
                                        <div class="card-title">{"Sao Lưu & Khôi Phục Dữ Liệu"}</div>
                                        <p style="font-size: 0.9rem; color: var(--text-muted); margin-bottom: 14px;">
                                            {"Vì ứng dụng chạy trực tiếp trên GitHub Pages (WebAssembly), toàn bộ dữ liệu được lưu an toàn trong trình duyệt của bạn. Hãy xuất file JSON định kỳ để sao lưu hoặc chuyển sang máy khác."}
                                        </p>
                                        <div class="row-actions">
                                            <button class="btn btn-primary" onclick={on_export_json}>
                                                {"Xuất File Sao Lưu (.json)"}
                                            </button>
                                            <label class="btn btn-outline file-label">
                                                {"Nhập File Sao Lưu (.json)"}
                                                <input type="file" accept="application/json,.json" onchange={on_import_json} />
                                            </label>
                                            <button class="btn btn-danger" onclick={on_reset_sample}>
                                                {"Khôi Phục Dữ Liệu Mẫu"}
                                            </button>
                                        </div>
                                    </section>
                                </div>
                            }
                        }
                    }
                }
            </main>

            {
                if let Some(order) = &*receipt_order {
                    let receipt_order = receipt_order.clone();
                    html! {
                        <div class="modal-backdrop">
                            <div class="modal-card receipt-printable">
                                <div class="receipt-header">
                                    <h3>{"TIỆM BÁNH TÉT"}</h3>
                                    <div style="font-size: 0.85rem; color: var(--text-muted);">{"HÓA ĐƠN BÁN HÀNG"}</div>
                                </div>

                                <div class="receipt-meta">
                                    <div>{format!("Mã đơn: {}", order.code)}</div>
                                    <div>{format!("Ngày giờ: {}", order.created_at)}</div>
                                    <div>{format!("Khách hàng: {}", order.customer_name)}</div>
                                    {
                                        if !order.customer_phone.is_empty() {
                                            html! { <div>{format!("SĐT: {}", order.customer_phone)}</div> }
                                        } else {
                                            html! {}
                                        }
                                    }
                                    {
                                        if !order.note.is_empty() {
                                            html! { <div>{format!("Ghi chú: {}", order.note)}</div> }
                                        } else {
                                            html! {}
                                        }
                                    }
                                    <div>{format!("Trạng thái: {}", order.status.label())}</div>
                                </div>

                                <table style="margin-bottom: 12px;">
                                    <thead>
                                        <tr>
                                            <th>{"Món"}</th>
                                            <th>{"SL"}</th>
                                            <th>{"Thành tiền"}</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {
                                            for order.items.iter().map(|i| {
                                                let line = i.price.saturating_mul(u64::from(i.quantity));
                                                html! {
                                                    <tr>
                                                        <td>{&i.name}</td>
                                                        <td>{i.quantity}</td>
                                                        <td>{format_vnd(line)}</td>
                                                    </tr>
                                                }
                                            })
                                        }
                                    </tbody>
                                </table>

                                <div class="summary-box">
                                    {
                                        if order.discount > 0 {
                                            html! {
                                                <div class="summary-row">
                                                    <span>{"Giảm giá"}</span>
                                                    <span>{format_vnd(order.discount)}</span>
                                                </div>
                                            }
                                        } else {
                                            html! {}
                                        }
                                    }
                                    <div class="summary-row total">
                                        <span>{"TỔNG CỘNG"}</span>
                                        <span>{format_vnd(order.total)}</span>
                                    </div>
                                </div>

                                <div class="row-actions no-print" style="margin-top: 18px; justify-content: flex-end;">
                                    <button class="btn btn-outline" onclick={move |_| receipt_order.set(None)}>
                                        {"Đóng"}
                                    </button>
                                    <button class="btn btn-primary" onclick={move |_| trigger_print()}>
                                        {"In Hóa Đơn"}
                                    </button>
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
