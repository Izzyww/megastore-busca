use std::collections::{HashMap, HashSet};

use crate::preprocess::tokenize;
use crate::product::Product;

// indice invertido com hash map - termo -> ids dos produtos
pub struct ProductIndex {
    by_term: HashMap<String, HashSet<u32>>,
    products: HashMap<u32, Product>,
}

impl ProductIndex {
    pub fn new() -> Self {
        ProductIndex {
            by_term: HashMap::new(),
            products: HashMap::new(),
        }
    }

    pub fn insert(&mut self, product: Product) {
        let id = product.id;
        let tokens = tokenize(&product.searchable_text());

        for token in tokens {
            self.by_term.entry(token).or_default().insert(id);
        }

        // indexa marca e categoria separado tb
        let brand = crate::preprocess::normalize(&product.brand);
        if !brand.is_empty() {
            self.by_term
                .entry(format!("marca:{}", brand))
                .or_default()
                .insert(id);
        }

        let category = crate::preprocess::normalize(&product.category);
        if !category.is_empty() {
            self.by_term
                .entry(format!("cat:{}", category))
                .or_default()
                .insert(id);
        }

        self.products.insert(id, product);
    }

    pub fn get_product(&self, id: u32) -> Option<&Product> {
        self.products.get(&id)
    }

    pub fn product_count(&self) -> usize {
        self.products.len()
    }

    pub fn term_count(&self) -> usize {
        self.by_term.len()
    }

    pub fn lookup_term(&self, term: &str) -> Option<&HashSet<u32>> {
        self.by_term.get(term)
    }

    pub fn all_products(&self) -> impl Iterator<Item = &Product> {
        self.products.values()
    }
}

impl Default for ProductIndex {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insere_e_busca_termo() {
        let mut index = ProductIndex::new();
        index.insert(Product::new(1, "Mouse Gamer", "Logitech", "Informatica", 100));

        let ids = index.lookup_term("mouse").unwrap();
        assert!(ids.contains(&1));
    }

    #[test]
    fn indice_marca_funciona() {
        let mut index = ProductIndex::new();
        index.insert(Product::new(2, "Galaxy", "Samsung", "Eletronicos", 500));

        let ids = index.lookup_term("marca:samsung").unwrap();
        assert!(ids.contains(&2));
    }
}
