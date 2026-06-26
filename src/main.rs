use megastore_busca::product::Product;
use megastore_busca::search::{SearchEngine, SearchFilters};

fn sample_catalog() -> Vec<Product> {
    vec![
        Product::new(1, "Smartphone Galaxy S24", "Samsung", "Eletronicos", 459_990),
        Product::new(2, "iPhone 15 Pro", "Apple", "Eletronicos", 799_990),
        Product::new(3, "Notebook IdeaPad", "Lenovo", "Informatica", 329_990),
        Product::new(4, "Fone Bluetooth WH-1000", "Sony", "Eletronicos", 189_990),
        Product::new(5, "Camiseta Basica Algodao", "Hering", "Vestuario", 49_90),
        Product::new(6, "Tenis Running Ultraboost", "Adidas", "Vestuario", 899_90),
        Product::new(7, "Cadeira Gamer RGB", "Pichau", "Moveis", 899_00),
        Product::new(8, "Monitor 27 polegadas 4K", "LG", "Informatica", 219_990),
        Product::new(9, "Cafe em Graos Especial", "Melitta", "Alimentos", 39_90),
        Product::new(10, "Liquidificador Turbo", "Philips", "Eletrodomesticos", 249_90),
        Product::new(11, "Tablet Galaxy Tab A9", "Samsung", "Eletronicos", 129_990),
        Product::new(12, "Mouse Gamer Sem Fio", "Logitech", "Informatica", 299_90),
        Product::new(13, "Jaqueta Corta Vento", "Nike", "Vestuario", 349_90),
        Product::new(14, "Smart TV 55 4K", "Samsung", "Eletronicos", 289_990),
        Product::new(15, "Teclado Mecanico ABNT2", "Redragon", "Informatica", 199_90),
    ]
}

fn print_help() {
    println!("MegaStore - sistema de busca");
    println!();
    println!("comandos:");
    println!("  buscar <termo>              busca por palavras-chave");
    println!("  buscar <termo> --marca X    filtra por marca");
    println!("  buscar <termo> --cat X      filtra por categoria");
    println!("  buscar <termo> --max N      preco maximo em reais");
    println!("  listar                      mostra todo catalogo");
    println!("  stats                       info do indice");
    println!("  ajuda                       essa msg");
    println!("  sair                        encerra");
}

fn main() {
    let mut engine = SearchEngine::new();
    engine.load_catalog(sample_catalog());

    println!("MegaStore busca carregada ({} produtos)", engine.product_count());
    print_help();

    let args: Vec<String> = std::env::args().skip(1).collect();

    // modo rapido: cargo run -- buscar smartphone
    if !args.is_empty() {
        run_command(&mut engine, &args);
        return;
    }

    // modo interativo
    loop {
        print!("> ");
        use std::io::{self, Write};
        io::stdout().flush().unwrap();

        let mut line = String::new();
        if io::stdin().read_line(&mut line).is_err() {
            break;
        }

        let parts: Vec<&str> = line.trim().split_whitespace().collect();
        if parts.is_empty() {
            continue;
        }

        let owned: Vec<String> = parts.iter().map(|s| s.to_string()).collect();
        if owned[0] == "sair" || owned[0] == "exit" {
            break;
        }

        run_command(&mut engine, &owned);
    }
}

fn run_command(engine: &mut SearchEngine, parts: &[String]) {
    match parts[0].as_str() {
        "ajuda" | "help" => print_help(),

        "listar" | "list" => {
            let all = engine.search("");
            for p in all {
                println!("{}", p);
            }
            println!("total: {}", engine.product_count());
        }

        "stats" => {
            println!("produtos: {}", engine.product_count());
            println!("termos no indice: {}", engine.index_term_count());
            println!("entradas no cache: {}", engine.cache_size());
        }

        "buscar" | "search" => {
            if parts.len() < 2 {
                println!("uso: buscar <termo> [--marca X] [--cat X] [--max N]");
                return;
            }

            let mut query_parts = Vec::new();
            let mut filters = SearchFilters::default();
            let mut i = 1;

            while i < parts.len() {
                match parts[i].as_str() {
                    "--marca" | "-m" => {
                        if i + 1 < parts.len() {
                            filters.brand = Some(parts[i + 1].clone());
                            i += 2;
                        } else {
                            i += 1;
                        }
                    }
                    "--cat" | "-c" => {
                        if i + 1 < parts.len() {
                            filters.category = Some(parts[i + 1].clone());
                            i += 2;
                        } else {
                            i += 1;
                        }
                    }
                    "--max" | "-p" => {
                        if i + 1 < parts.len() {
                            if let Ok(reais) = parts[i + 1].parse::<f64>() {
                                filters.max_price_cents = Some((reais * 100.0) as u64);
                            }
                            i += 2;
                        } else {
                            i += 1;
                        }
                    }
                    _ => {
                        query_parts.push(parts[i].as_str());
                        i += 1;
                    }
                }
            }

            let query = query_parts.join(" ");
            let results = engine.search_with_filters(&query, &filters);

            if results.is_empty() {
                println!("nenhum produto encontrado para \"{}\"", query);
            } else {
                for p in &results {
                    println!("{}", p);
                }
                println!("{} resultado(s)", results.len());
            }
        }

        _ => println!("comando desconhecido, digite ajuda"),
    }
}
