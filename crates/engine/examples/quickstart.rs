//! Library quickstart: `cargo run -p edgedb-engine --example quickstart`

fn main() {
    let src = "select 1 + 2; select {1, 2} * 10; select 'graph' ++ '-relational';";
    match edgedb_engine::run(src) {
        Ok(results) => {
            for r in results {
                println!("{r}  # {} [{:?}]", r.ty, r.card);
            }
        }
        Err(e) => {
            eprintln!("{}", e.render(src));
            std::process::exit(1);
        }
    }
}
