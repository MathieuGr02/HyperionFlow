#[cfg(test)]
mod pipeline {
    use hyperion_lang::pipeline::LogicalPipeline;

    #[test]
    fn composit() {
        let s = r#"FROM SQL(users)
            |> FILTER SQL(age < 100)
            |> {
                PROJECT age
                FILTER SQL(age > 25)
            }
            |> PROJECT EXP(age) AS age
            INTO SQL(people)"#;

        let ast = LogicalPipeline::parse(s);

        if let Err(e) = ast {
            panic!("{}", e);
        }

        let ast = ast.unwrap();
    }
}
