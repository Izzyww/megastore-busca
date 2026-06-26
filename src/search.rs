use std::collections::HashSet;

use crate::cache::SearchCache;
use crate::index::ProductIndex;
use crate::preprocess::{normalize, tokenize, tokens_to_key};
use crate::product::Product;

pub struct SearchFilters {
    pub brand: Option<String>,
    pub category: Option<String>,
    pub max_price_cents: Option<u64>,
}

impl Default for SearchFilters {
    fn default() -> Self {
        SearchFilters {
            brand: None,
            category: None,
            max_price_cents: None,
        }
    }
}

pub struct SearchEngine {
    index: ProductIndex,
    cache: SearchCache,
}

impl SearchEngine {
    pub fn new() -> Self {
        SearchEngine {
            index: ProductIndex::new(),
            cache: SearchCache::new(100),
        }
    }

    pub fn with_cache_size(cache_size: usize) -> Self {
        SearchEngine {
            index: ProductIndex::new(),
            cache: SearchCache::new(cache_size),
        }
    }

    pub fn add_product(&mut self, product: Product) {
        self.index.insert(product);
        self.cache.clear(); // limpa cache quando muda o catalogo
    }

    pub fn load_catalog(&mut self, products: Vec<Product>) {
        for p in products {
            self.index.insert(p);
        }
    }

    pub fn product_count(&self) -> usize {
        self.index.product_count()
    }

    pub fn index_term_count(&self) -> usize {
        self.index.term_count()
    }

    pub fn cache_size(&self) -> usize {
        self.cache.len()
    }

    pub fn search(&mut self, query: &str) -> Vec<Product> {
        self.search_with_filters(query, &SearchFilters::default())
    }

    pub fn search_with_filters(
        &mut self,
        query: &str,
        filters: &SearchFilters,
    ) -> Vec<Product> {
        let cache_key = build_cache_key(query, filters);

        if let Some(cached) = self.cache.get(&cache_key) {
            return cached.clone();
        }

        let mut ids = self.find_matching_ids(query);

        // filtro por marca
        if let Some(brand) = &filters.brand {
            let key = format!("marca:{}", normalize(brand));
            if let Some(brand_ids) = self.index.lookup_term(&key) {
                ids.retain(|id| brand_ids.contains(id));
            } else {
                ids.clear();
            }
        }

        if let Some(cat) = &filters.category {
            let key = format!("cat:{}", normalize(cat));
            if let Some(cat_ids) = self.index.lookup_term(&key) {
                ids.retain(|id| cat_ids.contains(id));
            } else {
                ids.clear();
            }
        }

        let mut results: Vec<Product> = ids
            .into_iter()
            .filter_map(|id| self.index.get_product(id).cloned())
            .filter(|p| {
                filters
                    .max_price_cents
                    .map(|max| p.price_cents <= max)
                    .unwrap_or(true)
            })
            .collect();

        results.sort_by_key(|p| p.id);

        self.cache.put(cache_key, results.clone());
        results
    }

    fn find_matching_ids(&self, query: &str) -> HashSet<u32> {
        let tokens = tokenize(query);

        if tokens.is_empty() {
            return self.index.all_products().map(|p| p.id).collect();
        }

        let mut sets: Vec<HashSet<u32>> = Vec::new();

        for token in &tokens {
            if let Some(ids) = self.index.lookup_term(token) {
                sets.push(ids.clone());
            }
        }

        if sets.is_empty() {
            return HashSet::new();
        }

        // intersecao - produto precisa bater com todos os termos
        let mut result = sets[0].clone();
        for s in sets.iter().skip(1) {
            result = result.intersection(s).copied().collect();
        }

        result
    }
}

fn build_cache_key(query: &str, filters: &SearchFilters) -> String {
    let tokens = tokenize(query);
    let mut key = tokens_to_key(&tokens);

    if let Some(b) = &filters.brand {
        key.push_str("|b:");
        key.push_str(&normalize(b));
    }
    if let Some(c) = &filters.category {
        key.push_str("|c:");
        key.push_str(&normalize(c));
    }
    if let Some(p) = filters.max_price_cents {
        key.push_str("|p:");
        key.push_str(&p.to_string());
    }

    key
}

impl Default for SearchEngine {
    fn default() -> Self {
        Self::new()
    }
}
