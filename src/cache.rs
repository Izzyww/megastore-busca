use std::collections::{HashMap, VecDeque};

use crate::product::Product;

// cache simples pras buscas que repetem
pub struct SearchCache {
    map: HashMap<String, Vec<Product>>,
    order: VecDeque<String>,
    max_entries: usize,
}

impl SearchCache {
    pub fn new(max_entries: usize) -> Self {
        SearchCache {
            map: HashMap::new(),
            order: VecDeque::new(),
            max_entries,
        }
    }

    pub fn get(&self, key: &str) -> Option<&Vec<Product>> {
        self.map.get(key)
    }

    pub fn put(&mut self, key: String, results: Vec<Product>) {
        if self.map.contains_key(&key) {
            self.order.retain(|k| k != &key);
        } else if self.map.len() >= self.max_entries {
            if let Some(oldest) = self.order.pop_front() {
                self.map.remove(&oldest);
            }
        }

        self.order.push_back(key.clone());
        self.map.insert(key, results);
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn clear(&mut self) {
        self.map.clear();
        self.order.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::product::Product;

    #[test]
    fn guarda_e_recupera() {
        let mut cache = SearchCache::new(5);
        let produtos = vec![Product::new(1, "Teste", "Marca", "Cat", 100)];
        cache.put("abc".into(), produtos);

        assert!(cache.get("abc").is_some());
        assert!(cache.get("xyz").is_none());
    }

    #[test]
    fn remove_mais_antigo_quando_cheio() {
        let mut cache = SearchCache::new(2);
        cache.put("a".into(), vec![]);
        cache.put("b".into(), vec![]);
        cache.put("c".into(), vec![]);

        assert_eq!(cache.len(), 2);
        assert!(cache.get("a").is_none());
    }
}
