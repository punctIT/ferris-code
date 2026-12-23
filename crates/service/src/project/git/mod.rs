mod program;
mod reading;
mod remote;
mod working;

#[cfg(test)]
mod tests;

pub use reading::read;
pub use working::work;
