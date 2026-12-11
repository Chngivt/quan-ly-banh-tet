use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Product {
    pub id: u64,
    pub name: String,
    pub category: String,
    pub price: u64,
    pub stock: u32,
    pub unit: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CartItem {
    pub product_id: u64,
    pub name: String,
    pub price: u64,
    pub quantity: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OrderStatus {
    Paid,
    Pending,
    Cancelled,
}

impl OrderStatus {
    pub fn label(&self) -> &'static str {
        match self {
            OrderStatus::Paid => "Đã thanh toán",
            OrderStatus::Pending => "Chờ thanh toán",
            OrderStatus::Cancelled => "Đã hủy",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Order {
    pub id: u64,
    pub code: String,
    pub created_at: String,
    #[serde(default)]
    pub order_date: String,
    #[serde(default)]
    pub delivery_date: String,
    #[serde(default)]
    pub delivery_time: String,
    pub customer_name: String,
    pub customer_phone: String,
    pub note: String,
    pub items: Vec<CartItem>,
    pub discount: u64,
    pub total: u64,
    pub status: OrderStatus,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShopSettings {
    pub shop_name: String,
    pub owner_name: String,
    pub phone: String,
    pub address: String,
    pub footer_note: String,
}

impl Default for ShopSettings {
    fn default() -> Self {
        Self {
            shop_name: "Tiệm Bánh Tét Truyền Thống".to_string(),
            owner_name: "Chủ Tiệm".to_string(),
            phone: "0909 123 456".to_string(),
            address: "123 Đường Lê Lợi, Q.1, TP.HCM".to_string(),
            footer_note: "Cảm ơn quý khách đã ủng hộ tiệm!".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppData {
    pub products: Vec<Product>,
    pub orders: Vec<Order>,
    pub next_product_id: u64,
    pub next_order_id: u64,
    #[serde(default)]
    pub settings: ShopSettings,
}

impl Default for AppData {
    fn default() -> Self {
        Self::default_seeded()
    }
}

impl AppData {
    /// Creates initial realistic Bánh Tét catalog for first-time store launch.
    pub fn default_seeded() -> Self {
        Self {
            products: vec![
                Product {
                    id: 1,
                    name: "Bánh Tét Nhân Thịt Trứng Muối".to_string(),
                    category: "Bánh Tét Mặn".to_string(),
                    price: 135_000,
                    stock: 40,
                    unit: "đòn".to_string(),
                },
                Product {
                    id: 2,
                    name: "Bánh Tét Lá Cẩm Đặc Biệt".to_string(),
                    category: "Đặc Sản".to_string(),
                    price: 155_000,
                    stock: 25,
                    unit: "đòn".to_string(),
                },
                Product {
                    id: 3,
                    name: "Bánh Tét Chuối".to_string(),
                    category: "Bánh Tét Ngọt".to_string(),
                    price: 85_000,
                    stock: 35,
                    unit: "đòn".to_string(),
                },
                Product {
                    id: 4,
                    name: "Bánh Tét Nhân Đậu Xanh Chay".to_string(),
                    category: "Bánh Tét Chay".to_string(),
                    price: 95_000,
                    stock: 30,
                    unit: "đòn".to_string(),
                },
                Product {
                    id: 5,
                    name: "Hộp Quà Tết 2 Đòn Ngũ Sắc".to_string(),
                    category: "Combo Quà Tết".to_string(),
                    price: 320_000,
                    stock: 15,
                    unit: "hộp".to_string(),
                },
            ],
            orders: vec![],
            next_product_id: 6,
            next_order_id: 1,
            settings: ShopSettings::default(),
        }
    }

    pub fn add_product(
        &mut self,
        name: String,
        category: String,
        price: u64,
        stock: u32,
        unit: String,
    ) -> Result<u64, String> {
        let trimmed_name = name.trim();
        if trimmed_name.is_empty() {
            return Err("Tên sản phẩm không được để trống.".to_string());
        }
        if price == 0 {
            return Err("Giá bán phải lớn hơn 0.".to_string());
        }
        let id = self.next_product_id;
        self.next_product_id += 1;
        self.products.push(Product {
            id,
            name: trimmed_name.to_string(),
            category: if category.trim().is_empty() {
                "Bánh Tét".to_string()
            } else {
                category.trim().to_string()
            },
            price,
            stock,
            unit: if unit.trim().is_empty() {
                "đòn".to_string()
            } else {
                unit.trim().to_string()
            },
        });
        Ok(id)
    }

    pub fn update_product(
        &mut self,
        id: u64,
        name: String,
        category: String,
        price: u64,
        stock: u32,
        unit: String,
    ) -> Result<(), String> {
        let trimmed_name = name.trim();
        if trimmed_name.is_empty() {
            return Err("Tên sản phẩm không được để trống.".to_string());
        }
        if price == 0 {
            return Err("Giá bán phải lớn hơn 0.".to_string());
        }
        let product = self
            .products
            .iter_mut()
            .find(|p| p.id == id)
            .ok_or_else(|| "Không tìm thấy sản phẩm cần sửa.".to_string())?;
        product.name = trimmed_name.to_string();
        product.category = if category.trim().is_empty() {
            "Bánh Tét".to_string()
        } else {
            category.trim().to_string()
        };
        product.price = price;
        product.stock = stock;
        product.unit = if unit.trim().is_empty() {
            "đòn".to_string()
        } else {
            unit.trim().to_string()
        };
        Ok(())
    }

    pub fn delete_product(&mut self, id: u64) {
        self.products.retain(|p| p.id != id);
    }

    /// Validates stock, deducts inventory, computes total after discount, and records the order.
    #[allow(clippy::too_many_arguments)]
    pub fn create_order(
        &mut self,
        items: Vec<CartItem>,
        customer_name: String,
        customer_phone: String,
        note: String,
        discount: u64,
        status: OrderStatus,
        created_at: String,
        order_date: String,
        delivery_date: String,
        delivery_time: String,
    ) -> Result<Order, String> {
        if items.is_empty() {
            return Err("Giỏ hàng đang trống.".to_string());
        }

        // Check stock for all requested items before mutating anything.
        for item in &items {
            if item.quantity == 0 {
                return Err(format!("Số lượng của '{}' phải lớn hơn 0.", item.name));
            }
            let product = self
                .products
                .iter()
                .find(|p| p.id == item.product_id)
                .ok_or_else(|| format!("Sản phẩm '{}' không còn tồn tại.", item.name))?;
            if product.stock < item.quantity {
                return Err(format!(
                    "Sản phẩm '{}' chỉ còn {} {}, không đủ bán {} {}.",
                    product.name, product.stock, product.unit, item.quantity, product.unit
                ));
            }
        }

        // Deduct stock if order is active (Paid or Pending).
        if status != OrderStatus::Cancelled {
            for item in &items {
                if let Some(product) = self.products.iter_mut().find(|p| p.id == item.product_id) {
                    product.stock -= item.quantity;
                }
            }
        }

        let subtotal: u64 = items
            .iter()
            .map(|i| i.price.saturating_mul(u64::from(i.quantity)))
            .sum();
        let total = subtotal.saturating_sub(discount);

        let id = self.next_order_id;
        self.next_order_id += 1;
        let order = Order {
            id,
            code: format!("BT-{id:04}"),
            created_at,
            order_date: order_date.trim().to_string(),
            delivery_date: delivery_date.trim().to_string(),
            delivery_time: delivery_time.trim().to_string(),
            customer_name: if customer_name.trim().is_empty() {
                "Khách lẻ".to_string()
            } else {
                customer_name.trim().to_string()
            },
            customer_phone: customer_phone.trim().to_string(),
            note: note.trim().to_string(),
            items,
            discount,
            total,
            status,
        };

        self.orders.insert(0, order.clone());
        Ok(order)
    }

    pub fn mark_order_paid(&mut self, order_id: u64) -> Result<(), String> {
        let order = self
            .orders
            .iter_mut()
            .find(|o| o.id == order_id)
            .ok_or_else(|| "Không tìm thấy đơn hàng.".to_string())?;
        if order.status == OrderStatus::Cancelled {
            return Err("Đơn đã hủy không thể chuyển sang đã thanh toán.".to_string());
        }
        order.status = OrderStatus::Paid;
        Ok(())
    }

    /// Cancels an active order and restores its item quantities back into product stock.
    pub fn cancel_order(&mut self, order_id: u64) -> Result<(), String> {
        let pos = self
            .orders
            .iter()
            .position(|o| o.id == order_id)
            .ok_or_else(|| "Không tìm thấy đơn hàng.".to_string())?;

        if self.orders[pos].status == OrderStatus::Cancelled {
            return Err("Đơn hàng này đã được hủy trước đó.".to_string());
        }

        let items = self.orders[pos].items.clone();
        for item in items {
            if let Some(product) = self.products.iter_mut().find(|p| p.id == item.product_id) {
                product.stock = product.stock.saturating_add(item.quantity);
            }
        }
        self.orders[pos].status = OrderStatus::Cancelled;
        Ok(())
    }

    /// Permanently removes an order from local storage (restoring stock first if not already cancelled).
    pub fn delete_order(&mut self, order_id: u64) -> Result<(), String> {
        let pos = self
            .orders
            .iter()
            .position(|o| o.id == order_id)
            .ok_or_else(|| "Không tìm thấy đơn hàng để xóa.".to_string())?;

        if self.orders[pos].status != OrderStatus::Cancelled {
            let items = self.orders[pos].items.clone();
            for item in items {
                if let Some(product) = self.products.iter_mut().find(|p| p.id == item.product_id) {
                    product.stock = product.stock.saturating_add(item.quantity);
                }
            }
        }
        self.orders.remove(pos);
        Ok(())
    }

    pub fn total_revenue(&self) -> u64 {
        self.orders
            .iter()
            .filter(|o| o.status == OrderStatus::Paid)
            .map(|o| o.total)
            .sum()
    }

    pub fn total_orders_paid(&self) -> usize {
        self.orders
            .iter()
            .filter(|o| o.status == OrderStatus::Paid)
            .count()
    }

    pub fn total_orders_pending(&self) -> usize {
        self.orders
            .iter()
            .filter(|o| o.status == OrderStatus::Pending)
            .count()
    }

    pub fn low_stock_products(&self, threshold: u32) -> Vec<&Product> {
        self.products
            .iter()
            .filter(|p| p.stock <= threshold)
            .collect()
    }

    /// Returns top selling products sorted by revenue descending: (name, qty_sold, revenue).
    pub fn top_selling_products(&self) -> Vec<(String, u32, u64)> {
        let mut map: HashMap<String, (u32, u64)> = HashMap::new();
        for order in self.orders.iter().filter(|o| o.status == OrderStatus::Paid) {
            for item in &order.items {
                let entry = map.entry(item.name.clone()).or_insert((0, 0));
                entry.0 += item.quantity;
                entry.1 += item.price.saturating_mul(u64::from(item.quantity));
            }
        }
        let mut list: Vec<(String, u32, u64)> = map
            .into_iter()
            .map(|(name, (qty, rev))| (name, qty, rev))
            .collect();
        list.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| b.1.cmp(&a.1)));
        list
    }

    /// Exports all recorded orders into an Excel-compatible UTF-8 `.xls` HTML workbook table.
    pub fn export_orders_excel_html(&self) -> String {
        let mut rows = String::new();
        for ord in &self.orders {
            let items_text = ord
                .items
                .iter()
                .map(|i| format!("{} (x{})", i.name, i.quantity))
                .collect::<Vec<_>>()
                .join(", ");
            let order_date = if ord.order_date.is_empty() {
                ord.created_at.as_str()
            } else {
                ord.order_date.as_str()
            };
            rows.push_str(&format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                escape_html(&ord.code),
                escape_html(order_date),
                escape_html(&ord.delivery_date),
                escape_html(&ord.delivery_time),
                escape_html(&ord.created_at),
                escape_html(&ord.customer_name),
                escape_html(&ord.customer_phone),
                escape_html(&items_text),
                ord.discount,
                ord.total,
                escape_html(ord.status.label()),
                escape_html(&ord.note),
                escape_html(&self.settings.shop_name),
            ));
        }

        format!(
            "<html xmlns:o=\"urn:schemas-microsoft-com:office:office\" xmlns:x=\"urn:schemas-microsoft-com:office:excel\" xmlns=\"http://www.w3.org/TR/REC-html40\">\
            <head><meta charset=\"UTF-8\"><!--[if gte mso 9]><xml><x:ExcelWorkbook><x:ExcelWorksheets><x:ExcelWorksheet><x:Name>DanhSachDonHang</x:Name><x:WorksheetOptions><x:DisplayGridlines/></x:WorksheetOptions></x:ExcelWorksheet></x:ExcelWorksheets></x:ExcelWorkbook></xml><![endif]--></head>\
            <body><table border=\"1\" cellspacing=\"0\" cellpadding=\"5\">\
            <thead><tr style=\"background:#165b33;color:#ffffff;font-weight:bold;\">\
            <th>Mã đơn</th><th>Ngày lên đơn</th><th>Ngày trả đơn</th><th>Giờ trả đơn</th><th>Thời gian tạo</th><th>Tên khách hàng</th><th>SĐT</th><th>Danh sách món</th><th>Giảm giá (VNĐ)</th><th>Tổng tiền (VNĐ)</th><th>Trạng thái</th><th>Ghi chú</th><th>Cửa hàng</th>\
            </tr></thead>\
            <tbody>{rows}</tbody></table></body></html>"
        )
    }
}

fn escape_html(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Formats integer amount in Vietnamese Dong with dot thousand separators, e.g. `135.000 ₫`.
pub fn format_vnd(amount: u64) -> String {
    let s = amount.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3 + 4);
    for (idx, ch) in s.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            out.push('.');
        }
        out.push(ch);
    }
    let formatted: String = out.chars().rev().collect();
    format!("{formatted} ₫")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_vnd() {
        assert_eq!(format_vnd(0), "0 ₫");
        assert_eq!(format_vnd(950), "950 ₫");
        assert_eq!(format_vnd(85_000), "85.000 ₫");
        assert_eq!(format_vnd(1_250_000), "1.250.000 ₫");
    }

    #[test]
    fn test_create_order_deducts_stock_and_computes_total() {
        let mut data = AppData::default_seeded();
        let initial_stock = data.products[0].stock;

        let items = vec![CartItem {
            product_id: 1,
            name: data.products[0].name.clone(),
            price: 135_000,
            quantity: 2,
        }];

        let order = data
            .create_order(
                items,
                "Chị Lan".to_string(),
                "0909123456".to_string(),
                "Giao chiều".to_string(),
                20_000,
                OrderStatus::Paid,
                "2026-12-11 10:00".to_string(),
                "2026-12-11".to_string(),
                "2026-12-12".to_string(),
                "17:30".to_string(),
            )
            .expect("order should succeed");

        assert_eq!(order.code, "BT-0001");
        assert_eq!(order.total, 250_000);
        assert_eq!(order.order_date, "2026-12-11");
        assert_eq!(order.delivery_date, "2026-12-12");
        assert_eq!(order.delivery_time, "17:30");
        assert_eq!(data.products[0].stock, initial_stock - 2);
        assert_eq!(data.total_revenue(), 250_000);
        assert_eq!(data.total_orders_paid(), 1);
    }

    #[test]
    fn test_create_order_fails_when_insufficient_stock() {
        let mut data = AppData::default_seeded();
        let over_qty = data.products[0].stock + 10;

        let items = vec![CartItem {
            product_id: 1,
            name: data.products[0].name.clone(),
            price: 135_000,
            quantity: over_qty,
        }];

        let result = data.create_order(
            items,
            "".to_string(),
            "".to_string(),
            "".to_string(),
            0,
            OrderStatus::Paid,
            "2026-12-11 10:00".to_string(),
            "2026-12-11".to_string(),
            "2026-12-11".to_string(),
            "16:00".to_string(),
        );

        assert!(result.is_err());
        assert_eq!(data.orders.len(), 0);
    }

    #[test]
    fn test_cancel_order_restores_stock() {
        let mut data = AppData::default_seeded();
        let initial_stock = data.products[2].stock;

        let items = vec![CartItem {
            product_id: 3,
            name: data.products[2].name.clone(),
            price: 85_000,
            quantity: 4,
        }];

        let order = data
            .create_order(
                items,
                "Anh Minh".to_string(),
                "".to_string(),
                "".to_string(),
                0,
                OrderStatus::Paid,
                "2026-12-11 11:00".to_string(),
                "2026-12-11".to_string(),
                "2026-12-11".to_string(),
                "18:00".to_string(),
            )
            .unwrap();

        assert_eq!(data.products[2].stock, initial_stock - 4);
        data.cancel_order(order.id).unwrap();
        assert_eq!(data.products[2].stock, initial_stock);
        assert_eq!(data.total_revenue(), 0);
        assert_eq!(data.total_orders_paid(), 0);
    }

    #[test]
    fn test_low_stock_and_top_selling() {
        let mut data = AppData::default_seeded();
        data.products[4].stock = 3; // threshold 5
        let low = data.low_stock_products(5);
        assert_eq!(low.len(), 1);
        assert_eq!(low[0].id, 5);

        data.create_order(
            vec![
                CartItem {
                    product_id: 1,
                    name: data.products[0].name.clone(),
                    price: 135_000,
                    quantity: 3,
                },
                CartItem {
                    product_id: 3,
                    name: data.products[2].name.clone(),
                    price: 85_000,
                    quantity: 1,
                },
            ],
            "Khách A".to_string(),
            "".to_string(),
            "".to_string(),
            0,
            OrderStatus::Paid,
            "2026-12-11 12:00".to_string(),
            "2026-12-11".to_string(),
            "2026-12-11".to_string(),
            "19:00".to_string(),
        )
        .unwrap();

        let top = data.top_selling_products();
        assert_eq!(top[0].0, "Bánh Tét Nhân Thịt Trứng Muối");
        assert_eq!(top[0].1, 3);
        assert_eq!(top[0].2, 405_000);
    }

    #[test]
    fn test_app_data_deserializes_without_settings() {
        let legacy_json = r#"{"products":[],"orders":[],"next_product_id":1,"next_order_id":1}"#;
        let parsed: AppData = serde_json::from_str(legacy_json).expect("legacy json should parse");
        assert_eq!(parsed.settings.shop_name, "Tiệm Bánh Tét Truyền Thống");
    }

    #[test]
    fn test_delete_order_removes_permanently_and_restores_stock() {
        let mut data = AppData::default_seeded();
        let initial_stock = data.products[0].stock;
        let items = vec![CartItem {
            product_id: 1,
            name: data.products[0].name.clone(),
            price: 135_000,
            quantity: 2,
        }];
        let order = data
            .create_order(
                items,
                "Khách Test".to_string(),
                "".to_string(),
                "".to_string(),
                0,
                OrderStatus::Paid,
                "2026-12-11 10:00".to_string(),
                "2026-12-11".to_string(),
                "2026-12-11".to_string(),
                "17:00".to_string(),
            )
            .unwrap();

        assert_eq!(data.orders.len(), 1);
        assert_eq!(data.products[0].stock, initial_stock - 2);
        data.delete_order(order.id).unwrap();
        assert_eq!(data.orders.len(), 0);
        assert_eq!(data.products[0].stock, initial_stock);
    }

    #[test]
    fn test_export_orders_excel_html_contains_headers_and_escaped_order() {
        let mut data = AppData::default_seeded();
        data.create_order(
            vec![CartItem {
                product_id: 1,
                name: data.products[0].name.clone(),
                price: 135_000,
                quantity: 2,
            }],
            "Chị <Lan>".to_string(),
            "0909123456".to_string(),
            "Ghi chú & test".to_string(),
            10_000,
            OrderStatus::Paid,
            "2026-12-11 10:00".to_string(),
            "2026-12-11".to_string(),
            "2026-12-12".to_string(),
            "17:00".to_string(),
        )
        .unwrap();

        let html = data.export_orders_excel_html();
        assert!(html.contains("<th>Mã đơn</th>"));
        assert!(html.contains("<td>BT-0001</td>"));
        assert!(html.contains("<td>Chị &lt;Lan&gt;</td>"));
        assert!(html.contains("<td>Ghi chú &amp; test</td>"));
        assert!(html.contains("<td>260000</td>"));
    }
}
