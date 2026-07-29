pub fn convert_fahrenheit(f: f32) -> f32 {
    const RATIO: f32 = 32.0;
    const MULN: f32 = 5.0 / 9.0;

    (f - RATIO) * MULN
}
