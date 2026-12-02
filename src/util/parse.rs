use std::fmt::Debug;
use std::str::FromStr;

pub fn split_sep<T: FromStr + Debug>(line: &str, sep: &str) -> impl Iterator<Item = T>
where
    <T as FromStr>::Err: Debug,
{
    line.split(sep).map(|s| s.trim().parse().unwrap())
}

pub fn split_ws<T: FromStr + Debug>(line: &str) -> impl Iterator<Item = T>
where
    <T as FromStr>::Err: Debug,
{
    line.split_whitespace().map(|s| s.trim().parse().unwrap())
}

pub fn parse_u32(text: impl AsRef<str>) -> u32 {
    text.as_ref().parse().unwrap()
}

pub fn parse_u64(text: impl AsRef<str>) -> u64 {
    text.as_ref().parse().unwrap()
}

pub fn parse_i32(text: impl AsRef<str>) -> i32 {
    text.as_ref().parse().unwrap()
}

pub fn parse_i64(text: impl AsRef<str>) -> i64 {
    text.as_ref().parse().unwrap()
}
