#[derive(PartialEq, Debug)]
pub enum ThemeError {}

#[derive(Debug, PartialEq)]
pub enum Theme {
    Night,
    Dawn,
    Sunrise,
    Day,
    Sunset,
    Dusk,
    Dynamic,
}
