use super::{STRIDE, Scene, push};

pub(super) type Vector = [f64; 3];
type Color = [f32; 3];

pub(super) fn xyz(v: Vector) -> [f32; 3] {
    v.map(|x| x as f32)
}

pub(super) fn point(scene: &mut Scene, at: Vector, color: Color, width: f32) {
    let [x, y, z] = xyz(at);
    push(&mut scene.points, x, y, z, color);
    scene.sizes.push(width);
}

pub(super) fn strip(scene: &mut Scene, points: impl IntoIterator<Item = Vector>, color: Color) {
    let start = scene.lines.len() / STRIDE;
    for at in points {
        let [x, y, z] = xyz(at);
        push(&mut scene.lines, x, y, z, color);
    }
    scene.strips.push(start..scene.lines.len() / STRIDE);
}
