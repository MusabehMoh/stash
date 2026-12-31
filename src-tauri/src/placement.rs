//! Where the window goes and how large it is. Remembers what the user changed.

/// Sizes in CSS pixels, including the see-through edge that holds the shadow.
const DEFAULT: (f64, f64) = (832.0, 572.0);
pub const MIN: (f64, f64) = (656.0, 424.0);

/// In screen pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct Screen {
    pub area: Rect,
    /// Without the taskbar.
    pub work: Rect,
    /// Windows' own scaling: 1.25 for 125%.
    pub scale: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placed {
    pub rect: Rect,
    /// Screen pixels per CSS pixel.
    pub zoom: f64,
}

/// What the user chose. Nothing until they resize or move the window.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Placement {
    size: Option<(f64, f64)>,
    corner: Option<(i32, i32)>,
}

impl Placement {
    /// Reads what `to_text` wrote. Skips lines that make no sense.
    pub fn parse(text: &str) -> Placement {
        let mut placement = Placement::default();
        for line in text.lines() {
            let words: Vec<&str> = line.split(' ').collect();
            match words[..] {
                ["size", width, height] => {
                    if let (Ok(width), Ok(height)) = (width.parse(), height.parse()) {
                        if f64::is_finite(width) && f64::is_finite(height) {
                            placement.size = Some((width, height));
                        }
                    }
                }
                ["corner", x, y] => {
                    if let (Ok(x), Ok(y)) = (x.parse(), y.parse()) {
                        placement.corner = Some((x, y));
                    }
                }
                _ => {}
            }
        }
        placement
    }

    pub fn to_text(&self) -> String {
        let size = self.size.map(|(width, height)| format!("size {width} {height}\n"));
        let corner = self.corner.map(|(x, y)| format!("corner {x} {y}\n"));
        size.unwrap_or_default() + &corner.unwrap_or_default()
    }

    /// Where to open: where the user left it, or else in the middle of the screen the
    /// pointer is on. `None` if there is no screen.
    pub fn place(&self, screens: &[Screen], pointer: (i32, i32)) -> Option<Placed> {
        let (width, height) = self.size.unwrap_or(DEFAULT);
        let zoom = |screen: &Screen| whole_pixel_zoom(screen.scale, screen.work);
        // Enough of the top bar has to be in sight, or the user could not drag the window back.
        let bar_in_sight = |screen: &&Screen| {
            let Some((x, y)) = self.corner else { return false };
            let zoom = zoom(screen);
            let bar = Rect { x, y, width: (width * zoom) as u32, height: (84.0 * zoom) as u32 };
            let (across, down) = bar.overlap(&screen.work);
            f64::from(across) >= 100.0 * zoom && f64::from(down) >= 40.0 * zoom
        };
        let own = screens.iter().find(bar_in_sight);
        let screen = own
            .or_else(|| screens.iter().find(|screen| screen.area.contains(pointer)))
            .or(screens.first())?;
        let (area, zoom) = (screen.work, zoom(screen));
        let width = ((width.max(MIN.0) * zoom).round() as u32).min(area.width);
        let height = ((height.max(MIN.1) * zoom).round() as u32).min(area.height);
        let (x, y) = match (own, self.corner) {
            (Some(_), Some(corner)) => corner,
            _ => (
                area.x + (area.width - width) as i32 / 2,
                area.y + (area.height - height) as i32 / 2,
            ),
        };
        Some(Placed { rect: Rect { x, y, width, height }, zoom })
    }

    /// Compares where the window was put with where it is `now`, and remembers what the
    /// user changed. A size can be off by one from rounding.
    pub fn learn(&mut self, placed: Placed, now: Placed) {
        let (was, is) = (placed.rect, now.rect);
        if was.width.abs_diff(is.width) > 1 || was.height.abs_diff(is.height) > 1 {
            self.size = Some((f64::from(is.width) / now.zoom, f64::from(is.height) / now.zoom));
        }
        if (was.x, was.y) != (is.x, is.y) {
            self.corner = Some((is.x, is.y));
        }
    }
}

impl Rect {
    fn contains(&self, (x, y): (i32, i32)) -> bool {
        (self.x..self.x + self.width as i32).contains(&x)
            && (self.y..self.y + self.height as i32).contains(&y)
    }

    /// How far two rectangles overlap, across and down. Not above 0 if they do not.
    fn overlap(&self, other: &Rect) -> (i32, i32) {
        let shared = |a: i32, a_length: u32, b: i32, b_length: u32| {
            (a + a_length as i32).min(b + b_length as i32) - a.max(b)
        };
        (
            shared(self.x, self.width, other.x, other.width),
            shared(self.y, self.height, other.y, other.height),
        )
    }
}

/// Art pixels are 2 CSS pixels wide, so they stay sharp at 1x, 1.5x, 2x and so on.
/// Takes the step nearest to the screen's own scaling that still fits on the screen.
pub fn whole_pixel_zoom(scale: f64, screen: Rect) -> f64 {
    let mut zoom = ((scale * 2.0).round() / 2.0).max(1.0);
    while zoom > 1.0
        && (DEFAULT.0 * zoom > f64::from(screen.width)
            || DEFAULT.1 * zoom > f64::from(screen.height))
    {
        zoom -= 0.5;
    }
    zoom
}
