use std::time::Instant;

use megastore_busca::product::Product;
use megastore_busca::search::SearchEngine;

fn gerar_catalogo_grande(qtd: u32) -> Vec<Product> {
    let marcas = ["Samsung", "Apple", "LG", "Dell", "Sony"];
    let categorias = ["Eletronicos", "Informatica", "Vestuario", "Moveis"];

    (1..=qtd)
        .map(|id| {
            let marca = marcas[id as usize % marcas.len()];
            let cat = categorias[id as usize % categorias.len()];
            Product::new(
                id,
                &format!("Produto {} Premium", id),
                marca,
                cat,
                10_000 + (id as u64 * 100),
            )
        })
        .collect()
}

#[test]
fn busca_em_catalogo_grande_rapida() {
    let produtos = gerar_catalogo_grande(10_000);
    let mut engine = SearchEngine::new();

    let t_index = Instant::now();
    engine.load_catalog(produtos);
    let index_ms = t_index.elapsed().as_millis();

    let t_busca = Instant::now();
    for i in 0..1000 {
        let _ = engine.search(&format!("produto {}", i % 500 + 1));
    }
    let busca_ms = t_busca.elapsed().as_millis();

    println!("indexou 10000 produtos em {} ms", index_ms);
    println!("1000 buscas em {} ms", busca_ms);

    assert!(index_ms < 5000, "indexacao demorou demais: {} ms", index_ms);
    assert!(busca_ms < 3000, "buscas demoraram demais: {} ms", busca_ms);
}

#[test]
fn cache_acelera_busca_repetida() {
    let mut engine = SearchEngine::new();
    engine.load_catalog(gerar_catalogo_grande(1000));

    engine.search("produto samsung");
    let com_cache = engine.cache_size();

    engine.search("produto samsung");
    assert_eq!(com_cache, 1);
}
