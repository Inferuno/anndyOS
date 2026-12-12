//! A command to give directions to the Pico to change the theme

/// The theme options for when the banner is shown
#[derive(Debug, PartialEq)]
pub enum Theme {
    /// The default theme. The dead of the night, near-black colors with blue undertones fading towards [`Dawn`](Theme::Dawn)
    Night,
    /// The first light before sunrise, soft greys fading towards [`Sunrise`](Theme::Sunrise)
    Dawn,
    /// The sun rising from the horizon, warm colors against deep blues fading towards [`Day`](Theme::Day)
    Sunrise,
    /// Full daylight, bright skys and rich colors fading towards [`Sunset`](Theme::Sunset)
    Day,
    /// The sun going down, rich reds and deep oranges fading towards [`Dusk`](Theme::Dusk)
    Sunset,
    /// The blue hour after sunset, deep blues fading towards [`Night`](Theme::Night)
    Dusk,

    /// Dynamically follows the color palettes, moon phase, time, and weather
    Dynamic,
}

/// The theme options when the banner is hidden
#[derive(Debug, PartialEq)]
pub enum PlainTheme {
    /// plain dark mode
    Dark,
    /// plain light mode
    Light,
}

/// The specific errors that the `theme` command can have
#[derive(PartialEq, Debug)]
pub enum ThemeError {
    /// A bad theme, like "PURPLE"
    InvalidTheme,
}
