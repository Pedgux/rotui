// uhh let's put helpers here that will be used in > 1 files.

#[inline]
pub(crate) fn in_bounds(x: u16, y: u16, width: u16, height: u16) -> bool {
    x < width && y < height
}
