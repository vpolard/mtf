pub(crate) mod tools;
pub(crate) mod parser;
pub(crate) mod store;
pub(crate) mod error;

pub(crate) use parser::Parser;
pub use error::Error;
pub use store::Store;

pub fn parse(path: &str) -> Result<Store, Error> {
    tools::check_file_ext(path)?;
    let bytes = std::fs::read(path)?;
    let mut parser = Parser::new(bytes);
    parser.parse()?;
    Ok(Store::from(parser))
}
