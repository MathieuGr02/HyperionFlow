#[cfg(test)]
mod compiler {
    use hyperion_cypher::compiler::CypherQueryCompiler;
    use hyperion_lang::ast::LogicalPlan;
    use neo4rs::Query;
    use rstest::rstest;

    //   #[rstest]
    //   #[case("", "")]
    //   pub fn cypher_unary_function(#[case] project: &str, #[case] expected: &str) {}

    #[rstest]
    #[case("", "")]
    pub fn cypher_project(#[case] project: &str, #[case] expected: &str) {
        let res = LogicalPlan::parse(&format!(
            "FROM CYPHER(person) PROJECT {project} INTO CYPHER(people)"
        ));

        if let Err(e) = res {
            panic!("{}", e);
        }

        let plan = res.unwrap();

        let res = plan.fold(&mut CypherQueryCompiler);

        if let Err(e) = res {
            panic!("{}", e)
        }

        let query = res.unwrap();

        let s = query.build();

        let q = Query::new(expected.to_string());
        assert_eq!(aggregate, q);
    }
}
