use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Product {
    pub id: u32,
    pub name: String,
    pub brand: String,
    pub category: String,
    pub price_cents: u64,
}

impl Product {
    pub fn new(id: u32, name: &str, brand: &str, category: &str, price_cents: u64) -> Self {
        Product {
            id,
            name: name.to_string(),
            brand: brand.to_string(),
            category: category.to_string(),
            price_cents,
        }
    }

    // junta os campos que vao pro indice
    pub fn searchable_text(&self) -> String {
        format!("{} {} {}", self.name, self.brand, self.category)
    }
}

impl fmt::Display for Product {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let reais = self.price_cents as f64 / 100.0;
        write!(
            f,
            "[{}] {} - {} ({}) - R$ {:.2}",
            self.id, self.name, self.brand, self.category, reais
        )
    }
}
