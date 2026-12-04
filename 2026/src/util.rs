use std::fmt::Debug;
use std::str::FromStr;

pub fn numbers<T>(input: &str) -> impl Iterator<Item = T> + '_
where
    T: FromStr,
    T::Err: Debug,
{
    input.lines().map(|ln| ln.parse::<T>().unwrap())
}
