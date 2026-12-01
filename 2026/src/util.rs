use std::fmt::Debug;
use std::str::{FromStr, Split};

pub fn lines(input: &str) -> Split<'_, char> {
    input.trim().split('\n')
}

pub fn numbers<T>(input: &str) -> impl Iterator<Item = T> + '_
where
    T: FromStr,
    T::Err: Debug,
{
    lines(input).map(|ln| ln.parse::<T>().unwrap())
}
