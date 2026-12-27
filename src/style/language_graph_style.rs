use iced::{Color, Theme};

pub fn language_colors(theme: &Theme) -> [Color; 8] {
    let primary = theme.palette().primary;
    let background = theme.palette().background;

    let (hue, _, _) = rgb_to_hsl(primary);

    let brightness = background.r * 0.299 + background.g * 0.587 + background.b * 0.114;

    let saturation = 0.72;

    let lightness = if brightness > 0.5 { 0.47 } else { 0.68 };

    let offsets = [0.0, 42.0, 85.0, 135.0, 180.0, 225.0, 270.0, 315.0];

    std::array::from_fn(|index| {
        let rotated_hue = (hue + offsets[index]) % 360.0;

        hsl_to_rgb(rotated_hue, saturation, lightness)
    })
}

fn rgb_to_hsl(color: Color) -> (f32, f32, f32) {
    let max = color.r.max(color.g).max(color.b);
    let min = color.r.min(color.g).min(color.b);

    let delta = max - min;
    let lightness = (max + min) / 2.0;

    if delta == 0.0 {
        return (0.0, 0.0, lightness);
    }

    let saturation = delta / (1.0 - (2.0 * lightness - 1.0).abs());

    let hue = if max == color.r {
        60.0 * (((color.g - color.b) / delta) % 6.0)
    } else if max == color.g {
        60.0 * ((color.b - color.r) / delta + 2.0)
    } else {
        60.0 * ((color.r - color.g) / delta + 4.0)
    };

    (
        if hue < 0.0 { hue + 360.0 } else { hue },
        saturation,
        lightness,
    )
}

fn hsl_to_rgb(hue: f32, saturation: f32, lightness: f32) -> Color {
    let chroma = (1.0 - (2.0 * lightness - 1.0).abs()) * saturation;

    let x = chroma * (1.0 - ((hue / 60.0) % 2.0 - 1.0).abs());

    let m = lightness - chroma / 2.0;

    let (r, g, b) = match hue {
        h if h < 60.0 => (chroma, x, 0.0),
        h if h < 120.0 => (x, chroma, 0.0),
        h if h < 180.0 => (0.0, chroma, x),
        h if h < 240.0 => (0.0, x, chroma),
        h if h < 300.0 => (x, 0.0, chroma),
        _ => (chroma, 0.0, x),
    };

    Color::from_rgb(r + m, g + m, b + m)
}
