//! A one-dimensional renderer that stores an affine map from world units to pixels.
//! Run with `cargo run --offline --example anchored_zoom`.

use morph::LogScale;

#[derive(Clone, Copy, Debug)]
struct View {
    pixels_per_unit: f64,
    offset_px: f64,
}

impl View {
    fn zoom_at(self, anchor_px: f64, step: LogScale) -> Result<Self, &'static str> {
        let pixels_per_unit = step
            .apply(self.pixels_per_unit)
            .ok_or("renderer scale is out of range")?;
        // The pixel under the cursor must stay fixed as every offset from it scales.
        let offset_px = anchor_px
            + step
                .apply(self.offset_px - anchor_px)
                .ok_or("renderer offset is out of range")?;
        if !offset_px.is_finite() {
            return Err("renderer offset is out of range");
        }
        Ok(Self {
            pixels_per_unit,
            offset_px,
        })
    }

    fn to_pixel(self, world: f64) -> f64 {
        self.pixels_per_unit.mul_add(world, self.offset_px)
    }

    fn to_world(self, pixel: f64) -> f64 {
        (pixel - self.offset_px) / self.pixels_per_unit
    }
}

fn main() -> Result<(), &'static str> {
    let initial = View {
        pixels_per_unit: 1.0,
        offset_px: 0.0,
    };
    let first = LogScale::from_factor(2.0).unwrap();
    let second = LogScale::from_factor(1.5).unwrap();
    let world = 175.3;

    let once = initial.zoom_at(100.0, first)?;
    let twice = once.zoom_at(300.0, second)?;
    assert!((once.to_world(100.0) - initial.to_world(100.0)).abs() < 1e-12);
    assert!((twice.to_world(300.0) - once.to_world(300.0)).abs() < 1e-12);

    let reordered = initial.zoom_at(300.0, second)?.zoom_at(100.0, first)?;
    let pixel = twice.to_pixel(world);
    assert_eq!(twice.pixels_per_unit, reordered.pixels_per_unit);
    assert!((pixel - reordered.to_pixel(world) - 100.0).abs() < 1e-12);
    println!("Zoom at 100 then 300 maps world {world} to {pixel:.3} px");
    println!(
        "Zoom at 300 then 100 with the same two steps gives {:.3} px",
        reordered.to_pixel(world)
    );

    let restored = twice
        .zoom_at(300.0, second.inverse())?
        .zoom_at(100.0, first.inverse())?;
    assert!((restored.to_pixel(world) - initial.to_pixel(world)).abs() < 1e-12);
    assert!((twice.to_world(pixel) - world).abs() < 1e-12);
    let rounded = pixel.round();
    println!(
        "Undo at the original anchors restores {:.3} px",
        restored.to_pixel(world)
    );
    println!(
        "Rendered pixel {rounded:.0} maps back to world {:.6}",
        twice.to_world(rounded)
    );
    assert!((twice.to_world(rounded) - world).abs() > 0.03);

    // A valid Morph coordinate can still exceed this renderer's matrix range.
    let error = initial
        .zoom_at(100.0, LogScale::from_ln(800.0).unwrap())
        .unwrap_err();
    println!("A log step of 800 returns '{error}'");
    Ok(())
}
