use crate::{
    algebra::{Aggregate, Filter, Print, Project, Scan, Window},
    arena_tree::Ref,
};

#[derive(Debug)]
pub enum UnaryAlgebra {
    Filter(Filter),
    Project(Project),
    Window(Window),
    Aggregate(Aggregate),
}

#[derive(Debug)]
pub enum BinaryAlgebra {
    Join(Join),
}

#[derive(Debug)]
pub struct Join {}

#[derive(Debug)]
pub enum Algebra {
    /// Root node algebra.
    /// Represents the "printing" of data to a specific store
    Print {
        print: Print,
        input: Ref,
    },
    /// Leaf node algebra.
    /// Represents the "scanning" of a specific store, i.e. the location of the data
    Scan(Scan),
    // Inner node unary algebra
    // Represents the algebra:
    // A
    // |
    // B
    Unary {
        alg: UnaryAlgebra,
        input: Ref,
    },
    // Inner node binary algebra
    // Represents the algebra:
    //  A
    // / \
    // B  C
    Binary {
        alg: BinaryAlgebra,
        left: Ref,
        right: Ref,
    },
}
