//! The home page's room, drawn at build time from one camera: a desk against the wall, seen from
//! the chair. Her card is pinned to the wall, the city shows through a long window above the
//! desk, the projects stand on the desk as a monitor, and the desk's front holds the drawers.
//! Like garage.rs, everything is a point in the room in metres put in the picture by `at`, and
//! turntable.js draws the 3D props (a plant, a pencil cup, books, a lamp) from the same camera,
//! read from `room()`. A flat thing facing the camera (the card, the monitor, the tablet, the
//! drawers) keeps its shape in one-point perspective, so the page's panels sit on it exactly.

pub const W: f64 = 1440.0;
pub const H: f64 = 940.0;
const F: f64 = 1000.0;
const VP: (f64, f64) = (720.0, 270.0);
/// The eye's height, the desk top's, the wall's distance, and the desk's front edge.
const EYE: f64 = 1.5;
const DESK: f64 = 0.76;
const BACK: f64 = 3.4;
const FRONT: f64 = 2.1;
/// The monitor, in the picture (left, top, right, bottom), and how far away it stands.
pub const MONITOR: (f64, f64, f64, f64) = (620.0, 200.0, 1200.0, 482.0);
const MONITOR_Z: f64 = 2.55;

fn at(x: f64, y: f64, z: f64) -> (f64, f64) {
    (VP.0 + F * x / z, VP.1 - F * (y - EYE) / z)
}

fn poly(class: &str, ps: &[(f64, f64, f64)]) -> String {
    let p: Vec<String> = ps.iter().map(|&(x, y, z)| { let (a, b) = at(x, y, z); format!("{a:.1},{b:.1}") }).collect();
    format!(r#"<polygon class="{class}" points="{}"/>"#, p.join(" "))
}

/// The desk top's perspective at (x, z), for something flat lying on it drawn in its own
/// metres: u across, v toward the camera.
fn on_desk(x: f64, z: f64) -> String {
    let (px, py) = at(x, DESK, z);
    format!("matrix({:.2},0,{:.2},{:.2},{px:.1},{py:.1})", F / z, F * x / (z * z), F * (EYE - DESK) / (z * z))
}

/// The room.
pub fn svg() -> String {
    let mut s = format!(
        r#"<svg class="study-art" viewBox="0 0 {W} {H}" preserveAspectRatio="xMidYMid slice" aria-hidden="true" focusable="false"><defs>
<radialGradient id="lamp-glow"><stop offset="0" class="s-glow"/><stop offset="1" class="s-glow s-glow-end"/></radialGradient></defs>
<rect class="s-wall" width="{W}" height="{H}"/>"#
    );
    // The wall: a rail at chair height, and the lamp's light on it.
    s += &poly("s-rail", &[(-5.0, 0.98, BACK), (5.0, 0.98, BACK), (5.0, 1.0, BACK), (-5.0, 1.0, BACK)]);
    let (lx, ly) = at(1.7, 1.25, BACK);
    s += &format!(r#"<ellipse fill="url(#lamp-glow)" cx="{lx:.0}" cy="{ly:.0}" rx="330" ry="250"/>"#);
    // The desk: its top running back to the wall, with the grain of its boards; its front lip.
    s += &poly("s-top", &[(-5.0, DESK, FRONT), (5.0, DESK, FRONT), (5.0, DESK, BACK), (-5.0, DESK, BACK)]);
    for i in -8..=8 {
        let x = f64::from(i) * 0.36;
        let ((x1, y1), (x2, y2)) = (at(x, DESK, FRONT), at(x, DESK, BACK));
        s += &format!(r#"<line class="s-grain" x1="{x1:.1}" y1="{y1:.1}" x2="{x2:.1}" y2="{y2:.1}"/>"#);
    }
    s += &format!(r#"<ellipse class="s-pool" rx="1.1" ry="0.45" transform="{}"/>"#, on_desk(1.6, 2.5));
    s += &poly("s-lip", &[(-5.0, DESK, FRONT), (5.0, DESK, FRONT), (5.0, DESK - 0.05, FRONT), (-5.0, DESK - 0.05, FRONT)]);
    let (_, lip) = at(0.0, DESK - 0.05, FRONT);
    s += &format!(r#"<rect class="s-front" y="{lip:.1}" width="{W}" height="{:.1}"/>"#, H - lip);
    // The monitor's stand: a neck from the screen down to the desk, and its foot.
    let (l, _, r, b) = MONITOR;
    let cx = (l + r) / 2.0;
    let (_, foot) = at(0.0, DESK, MONITOR_Z);
    s += &format!(r#"<ellipse class="s-foot" rx="0.24" ry="0.13" transform="{}"/>"#, on_desk((cx - VP.0) * MONITOR_Z / F, MONITOR_Z));
    s += &format!(r#"<rect class="s-neck" x="{:.1}" y="{b:.1}" width="36" height="{:.1}"/>"#, cx - 18.0, foot - b);
    s + "</svg>"
}

/// The camera and the room, for turntable.js: the picture's size, focal length, vanishing
/// point, half width, eye height, (no ceiling), the wall, the desk's height and front edge.
pub fn room() -> String {
    format!("{W} {H} {F} {} {} 5 {EYE} 0 {BACK} {DESK} {FRONT}", VP.0, VP.1)
}

/// A 3D prop on the desk, from the brand kit's Library: its file, where it stands (metres across
/// and away), its turn (radians), and its scale (the Furniture Kit is half size, and the desk is
/// drawn a little larger than life, around a monitor big enough to read).
pub struct Prop {
    pub file: &'static str,
    pub x: f64,
    pub z: f64,
    pub turn: f64,
    pub scale: f64,
}

/// The plant against the wall between her card and the monitor (the clay tablet, a page
/// element, stands in front of it); books and the pencil cup under the monitor; the lamp to
/// its right.
pub const PROPS: &[Prop] = &[
    Prop { file: "furniture-kit--pottedplant", x: -0.36, z: 3.25, turn: 0.4, scale: 1.0 },
    Prop { file: "built--pencil-cup", x: 1.08, z: 2.2, turn: 0.6, scale: 0.85 },
    Prop { file: "furniture-kit--books", x: 0.5, z: 2.2, turn: -0.15, scale: 1.6 },
    Prop { file: "furniture-kit--lamproundtable", x: 1.5, z: 2.5, turn: -0.5, scale: 1.7 },
];

/// The props as JSON for turntable.js, each with its Library file's URL under `root`, standing
/// on the desk.
pub fn props_json(root: &str) -> String {
    let items: Vec<String> = PROPS.iter()
        .map(|p| format!(r#"{{"url":"{root}brand/library/{}-model.json","x":{},"y":{DESK},"z":{},"turn":{},"s":{}}}"#, p.file, p.x, p.z, p.turn, p.scale))
        .collect();
    format!("[{}]", items.join(","))
}

/// Where the monitor sits over the picture, as CSS percentages of the room, so the page's
/// projects panel and the stand drawn here meet.
pub fn monitor_spot() -> String {
    let (l, t, r, b) = MONITOR;
    format!("--l:{:.2}%;--t:{:.2}%;--w:{:.2}%;--h:{:.2}%", l / W * 100.0, t / H * 100.0, (r - l) / W * 100.0, (b - t) / H * 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every prop stands on the desk, between its front edge and the wall, inside the picture.
    #[test]
    fn props_stand_on_the_desk() {
        for p in PROPS {
            assert!(p.z > FRONT && p.z < BACK, "{} is off the desk", p.file);
            let (x, _) = at(p.x, DESK, p.z);
            assert!((0.0..W).contains(&x), "{} is out of the picture", p.file);
        }
    }

    /// The monitor stands on the desk: its bottom edge is above where the desk top meets it.
    #[test]
    fn the_monitor_stands_on_the_desk() {
        let (_, foot) = at(0.0, DESK, MONITOR_Z);
        assert!(MONITOR.3 < foot && MONITOR.1 > 0.0 && MONITOR.2 < W);
    }
}
