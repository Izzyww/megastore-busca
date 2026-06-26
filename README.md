# Sistema de Busca Otimizado para Catálogo de Produtos - MegaStore

Projeto desenvolvido para o estudo de caso da disciplina **Data Structures Strategy and Implementation**. A ideia é substituir buscas lentas no catálogo da MegaStore por um sistema indexado em memória, usando tabelas hash em Rust.

## Descrição

A MegaStore tem milhões de produtos e o sistema antigo demorava demais pra achar coisa relevante. Essa solução indexa produtos por palavras-chave (nome, marca, categoria), normaliza o texto da busca e guarda resultados frequentes em cache.

Funcionalidades principais:

- Indexação de produtos com `HashMap` (índice invertido)
- Pré-processamento de texto (lowercase, acentos, stop words)
- Cache de buscas repetidas
- Filtros por marca, categoria e preço máximo
- CLI interativa para testar consultas

## Tecnologias utilizadas

| Tecnologia | Uso |
|---|---|
| [Rust](https://www.rust-lang.org/) | Linguagem principal |
| `std::collections::HashMap` | Índice de termos e cache |
| `std::collections::HashSet` | Conjuntos de IDs por termo |
| `cargo` / `cargo test` | Build e testes |

Sem dependências externas — só a std library, o que deixa o projeto leve e fácil de rodar.

## Pré-requisitos

- [Rust](https://www.rust-lang.org/tools/install) 1.70 ou superior (`rustc --version`)
- Git (para clonar o repositório)

## Como executar

Clone o repositório e entre na pasta:

```bash
git clone https://github.com/SEU_USUARIO/megastore-busca.git
cd megastore-busca
```

Compilar e rodar:

```bash
cargo build --release
cargo run
```

Modo interativo — digite comandos no prompt `>`:

```bash
cargo run
> buscar samsung
> buscar notebook --marca Lenovo
> stats
> sair
```

Executar uma busca direto pela linha de comando:

```bash
cargo run -- buscar samsung
cargo run -- buscar notebook --marca Lenovo --max 4000
cargo run -- listar
cargo run -- stats
```

## Como executar os testes

Testes unitários (dentro de `src/`) e de integração (`tests/`):

```bash
cargo test
```

Rodar só os testes de integração:

```bash
cargo test --test integration_test
```

Teste de desempenho (verifica busca em catálogo grande):

```bash
cargo test --test performance_test -- --nocapture
```

Saída esperada: todos os testes passando (`ok`).

## Exemplos de uso

### Busca simples

```bash
cargo run -- buscar galaxy
```

Retorna produtos cujo nome/marca/categoria contenham "galaxy".

### Busca com filtros

```bash
# só produtos Samsung
cargo run -- buscar tv --marca Samsung

# só categoria Informatica
cargo run -- buscar mouse --cat Informatica

# preço máximo de R$ 500,00
cargo run -- buscar tenis --max 500
```

### Uso como biblioteca

```rust
use megastore_busca::product::Product;
use megastore_busca::search::{SearchEngine, SearchFilters};

let mut engine = SearchEngine::new();
engine.add_product(Product::new(
    1, "Notebook IdeaPad", "Lenovo", "Informatica", 329_990,
));

let results = engine.search("notebook lenovo");
println!("{} produto(s) encontrado(s)", results.len());
```

## Arquitetura do sistema

```
┌─────────────┐     ┌──────────────┐     ┌─────────────────┐
│   CLI       │────▶│ SearchEngine │────▶│  SearchCache    │
│  (main.rs)  │     │ (search.rs)  │     │  (cache.rs)     │
└─────────────┘     └──────┬───────┘     └─────────────────┘
                           │
                    ┌──────▼───────┐     ┌─────────────────┐
                    │ ProductIndex │────▶│  preprocess     │
                    │ (index.rs)   │     │ (preprocess.rs) │
                    └──────┬───────┘     └─────────────────┘
                           │
                    ┌──────▼───────┐
                    │   Product    │
                    │ (product.rs) │
                    └──────────────┘
```

### Módulos

| Arquivo | Responsabilidade |
|---|---|
| `product.rs` | Struct `Product` com id, nome, marca, categoria e preço |
| `preprocess.rs` | Normalização e tokenização do texto |
| `index.rs` | Índice invertido (`HashMap<String, HashSet<u32>>`) |
| `cache.rs` | Cache LRU simples para resultados de busca |
| `search.rs` | Orquestra indexação, busca, filtros e cache |
| `main.rs` | Interface de linha de comando |

## Algoritmos e estruturas de dados

### Tabela hash (HashMap)

O núcleo do sistema é um **índice invertido** implementado com `HashMap`:

- **Chave:** termo normalizado (ex: `"samsung"`, `"marca:samsung"`, `"cat:eletronicos"`)
- **Valor:** `HashSet<u32>` com IDs dos produtos que contêm aquele termo

Complexidade média: **O(1)** para inserir e consultar um termo.

### Pré-processamento

Antes de indexar ou buscar, o texto passa por:

1. Conversão para minúsculas
2. Remoção de acentos (`café` → `cafe`)
3. Tokenização (split por espaço)
4. Remoção de stop words (`de`, `da`, `para`, etc.)

### Busca por interseção

Quando o usuário busca `"mouse logitech"`, o sistema:

1. Tokeniza a query → `["mouse", "logitech"]`
2. Busca cada termo no HashMap
3. Faz a **interseção** dos conjuntos de IDs (produto precisa bater com todos os termos)

### Cache

Consultas repetidas são armazenadas em outro `HashMap`. Quando o cache enche (limite padrão: 100 entradas), a entrada mais antiga é removida (FIFO).

## Desempenho e escalabilidade

| Operação | Complexidade média |
|---|---|
| Inserir produto | O(k) — k = número de tokens |
| Buscar termo | O(1) por token |
| Buscar query com t termos | O(t) + interseção |
| Cache hit | O(1) |

O teste em `tests/performance_test.rs` indexa **10.000 produtos** e executa 1.000 buscas. Na maioria das máquinas isso roda em menos de 2 segundos.

Pontos de escalabilidade:

- HashMap escala bem enquanto couber na RAM
- Cache reduz carga em buscas populares (ex: "iphone", "samsung")
- Índice separado por marca/categoria acelera filtros
- Para catálogos ainda maiores, daria pra persistir o índice em disco ou distribuir entre nós

## Estrutura do repositório

```
megastore-busca/
├── src/
│   ├── lib.rs
│   ├── main.rs
│   ├── product.rs
│   ├── preprocess.rs
│   ├── index.rs
│   ├── cache.rs
│   └── search.rs
├── tests/
│   ├── integration_test.rs
│   └── performance_test.rs
├── Cargo.toml
├── LICENSE
└── README.md
```

## Contribuições

1. Faça um fork do repositório
2. Crie uma branch (`git checkout -b minha-feature`)
3. Commit suas alterações (`git commit -m "descricao"`)
4. Push para a branch (`git push origin minha-feature`)
5. Abra um Pull Request

Sugestões de melhoria: stemming em português, persistência do índice, API HTTP.

## Licença

Este projeto está sob a licença MIT. Veja o arquivo [LICENSE](LICENSE) para mais detalhes.
