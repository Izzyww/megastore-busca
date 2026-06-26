use megastore_busca::product::Product;
use megastore_busca::search::{SearchEngine, SearchFilters};

#[test]
fn busca_por_nome_encontra_produto() {
    let mut engine = SearchEngine::new();
    engine.add_product(Product::new(
        1,
        "Notebook Dell Inspiron",
        "Dell",
        "Informatica",
        350_000,
    ));

    let results = engine.search("notebook dell");
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].id, 1);
}

#[test]
fn busca_com_varios_termos_usa_intersecao() {
    let mut engine = SearchEngine::new();
    engine.add_product(Product::new(1, "Mouse Gamer", "Logitech", "Informatica", 150_00));
    engine.add_product(Product::new(2, "Teclado Gamer", "Logitech", "Informatica", 250_00));
    engine.add_product(Product::new(3, "Mouse Pad", "Genius", "Informatica", 30_00));

    let results = engine.search("mouse logitech");
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].id, 1);
}

#[test]
fn filtro_por_marca() {
    let mut engine = SearchEngine::new();
    engine.add_product(Product::new(1, "Galaxy S24", "Samsung", "Eletronicos", 400_000));
    engine.add_product(Product::new(2, "iPhone 15", "Apple", "Eletronicos", 700_000));

    let filters = SearchFilters {
        brand: Some("Samsung".into()),
        ..Default::default()
    };

    let results = engine.search_with_filters("galaxy", &filters);
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].brand, "Samsung");
}

#[test]
fn filtro_preco_maximo() {
    let mut engine = SearchEngine::new();
    engine.add_product(Product::new(1, "Produto Barato", "Marca", "Cat", 100_00));
    engine.add_product(Product::new(2, "Produto Caro", "Marca", "Cat", 500_00));

    let filters = SearchFilters {
        max_price_cents: Some(200_00),
        ..Default::default()
    };

    let results = engine.search_with_filters("produto", &filters);
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].id, 1);
}

#[test]
fn cache_retorna_mesmo_resultado() {
    let mut engine = SearchEngine::with_cache_size(10);
    engine.add_product(Product::new(1, "Monitor LG", "LG", "Informatica", 200_000));

    let r1 = engine.search("monitor");
    let cache_antes = engine.cache_size();
    let r2 = engine.search("monitor");

    assert_eq!(r1, r2);
    assert_eq!(cache_antes, 1);
}

#[test]
fn preprocess_remove_acento() {
    let tokens = megastore_busca::preprocess::tokenize("Café Especial");
    assert!(tokens.contains(&"cafe".to_string()));
    assert!(tokens.contains(&"especial".to_string()));
}

#[test]
fn indice_conta_termos() {
    let mut engine = SearchEngine::new();
    engine.add_product(Product::new(1, "Teste A B", "Marca X", "Cat Y", 10));

    assert_eq!(engine.product_count(), 1);
    assert!(engine.index_term_count() > 0);
}

#[test]
fn filtro_por_categoria() {
    let mut engine = SearchEngine::new();
    engine.add_product(Product::new(1, "Camiseta", "Nike", "Vestuario", 100));
    engine.add_product(Product::new(2, "Mouse", "Logitech", "Informatica", 150));

    let filters = SearchFilters {
        category: Some("Informatica".into()),
        ..Default::default()
    };

    let results = engine.search_with_filters("", &filters);
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].id, 2);
}

#[test]
fn busca_vazia_retorna_todos() {
    let mut engine = SearchEngine::new();
    engine.add_product(Product::new(1, "A", "B", "C", 10));
    engine.add_product(Product::new(2, "D", "E", "F", 20));

    assert_eq!(engine.search("").len(), 2);
}
