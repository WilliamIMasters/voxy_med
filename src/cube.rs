#[derive(Debug)]
pub struct Cube {
    pub cube_type: CubeType,
    pub variation: u8
}

impl Cube {
    pub fn new(cube_type: CubeType, variation: u8) -> Self {
        Self { cube_type ,variation}
    }
}

#[derive(Copy, Clone, PartialEq, Debug)]
pub enum CubeType {
   Grass,
   Dirt,
   Stone
}