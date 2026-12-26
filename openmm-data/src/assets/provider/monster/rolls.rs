//! MM6.exe 0x4AE22B. Each encounter stream advances in spawn-point order.
pub(super) struct Rolls(pub u32);
impl Rolls {
    fn draw(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(0x343fd).wrapping_add(0x269ec3);
        (self.0 >> 16) & 0x7fff
    }
    pub(super) fn count(&mut self, min: u8, max: u8) -> usize {
        usize::from(min) + (self.draw() % (u32::from(max - min) + 1)) as usize
    }
    pub(super) fn percent(&mut self) -> u8 {
        (self.draw() % 100) as u8
    }
    pub(super) fn angle(&mut self) -> u16 {
        (self.draw() & 2047) as u16
    }
}

#[test]
fn msvc_draw_order() {
    let mut stream = Rolls(1);
    assert_eq!(
        std::array::from_fn::<_, 5, _>(|_| stream.draw()),
        [41, 18467, 6334, 26500, 19169]
    );
}
