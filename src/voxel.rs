use std::fmt;

use wgpu::Color;


#[derive(Copy, Clone, Default, PartialEq, Eq, Debug)]
pub enum Block {
    #[default]
    Empty,
    Opaque(u16),
    Transparent(u16),
}

impl Block {
    fn visibility(&self) -> &BlockVisability {
        match self {
            Self::Empty => &BlockVisability::Empty,
            Self::Opaque(_) => &BlockVisability::Opaque,
            Self::Transparent(_) => &BlockVisability::Transparent,
        }
    }
}

enum BlockVisability {
    Empty,Opaque,Transparent
}


pub struct BlockData {
    pub(crate) name: &'static str,
    pub(crate) base_colour: [f32;3]
}

pub static BLOCK_REGISTRY: &[BlockData] = &[
    BlockData { name: "Grass", base_colour: [0.0,1.0,0.0]},//(0.0,1.0,0.0).into()},
    BlockData { name: "Stone", base_colour: [0.7,0.7,0.7]},//(0.7,0.7,0.7).into()},
];

trait Meshable {
    fn get_mesh(&mut self) -> &QuadGroups;
    fn generate_mesh(&mut self);
}

pub struct Chunk {

    blocks: Box<[Block; 16 * 16 * 16]>,
    mesh: Option<QuadGroups>,
}

impl Chunk {

    const CHUNK_WIDTH: usize = 16;
    const X: usize = Self::CHUNK_WIDTH;
    const Y: usize = Self::CHUNK_WIDTH;
    const Z: usize = Self::CHUNK_WIDTH;

    fn size() -> usize {
        return Self::X * Self::Y * Self::Z;
    }

    fn linearize(x: usize, y: usize, z: usize) -> usize {
        x + y * Self::X + z * Self::X * Self::Y
    }

    fn delinearize(mut index: usize) -> (usize, usize, usize) {
        let z = index / (Self::X * Self::Y);
        index -= z * (Self::X * Self::Y);

        let y = index / Self::X;
        index -= y * Self::X;

        let x = index;

        (x, y, z)
    }

    pub fn get(&self, x: usize, y: usize, z: usize) -> Block {
        return self.blocks[Self::linearize(x, y, z)];
    }

    pub fn generate_data(&mut self){
        self.generate_pyramid();
    }

    pub fn generate_pyramid(&mut self) {
        let size = Self::CHUNK_WIDTH; // Assuming `side()` returns the width (e.g., 16)
        let center_x = size as i32 / 2;
        let center_z = size as i32 / 2;

        for y in 0..size {
            // Each layer shrinks as we go up
            let layer_height = size - y;
            for x in 0..size {
                for z in 0..size {
                    let dx = (x as i32 - center_x).abs();
                    let dz = (z as i32 - center_z).abs();

                    // Inside the pyramid bounds?
                    if dx < layer_height as i32 / 2 && dz < layer_height as i32 / 2 {
                        // Example: use different materials for variety
                        let voxel = if y % 2 == 0 {
                            Block::Opaque(0)
                        } else {
                            Block::Opaque(1)
                        };
                        let i = Self::linearize(x, y, z);
                        self.blocks[i] = voxel;
                    }
                }
            }
        }
    }
}

impl Default for Chunk {
    fn default() -> Self {
        Self { blocks: Box::new([Block::default(); 16 * 16 * 16]), mesh: None }
    }
}

impl Meshable for Chunk {

    fn generate_mesh(&mut self) {
        self.mesh = Some(simple_mesh(&self));
    }
    
    fn get_mesh(&mut self) -> &QuadGroups {
        if self.mesh.is_none() {
            self.generate_mesh();
        }
        match &self.mesh {
            None => panic!("no mesh found after generating!"),
            Some(mesh) => mesh,
        }
    }
}

pub fn simple_mesh(chunk: &Chunk) -> QuadGroups {
    assert!(Chunk::X >= 2);
    assert!(Chunk::Y >= 2);
    assert!(Chunk::Z >= 2);

    let mut buffer = QuadGroups::default();

    for i in 0..Chunk::size() {
        let (x, y, z) = Chunk::delinearize(i);

        if x > 0 && x < Chunk::X - 1 && y > 0 && y < Chunk::Y - 1 && z > 0 && z < Chunk::Z - 1 {
            let voxel = chunk.get(x, y, z);

            match voxel.visibility() {
                BlockVisability::Empty => {
                    continue;
                }
                visibility => {
                    let neighbors = [
                        chunk.get(x - 1, y, z),
                        chunk.get(x + 1, y, z),
                        chunk.get(x, y - 1, z),
                        chunk.get(x, y + 1, z),
                        chunk.get(x, y, z - 1),
                        chunk.get(x, y, z + 1),
                    ];

                    for (i, neighbor) in neighbors.into_iter().enumerate() {
                        let other = neighbor.visibility();

                        let generate = match (visibility, other) {
                            (BlockVisability::Opaque, BlockVisability::Empty) 
                            | (BlockVisability::Opaque, BlockVisability::Transparent) 
                            | (BlockVisability::Transparent, BlockVisability::Empty) => true,

                            (BlockVisability::Transparent, BlockVisability::Transparent) => { voxel != neighbor }

                            (_, _) => false,
                        };

                        if generate {
                            buffer.groups[i].push(Quad {
                                voxel: [x, y, z],
                                block: voxel,
                                width: 1,
                                height: 1,
                            });
                        }
                    }
                }
            }
        }
    }
    buffer
}




// Move to Quad file

#[derive(Copy, Clone, Debug)]
pub struct Quad {
    pub voxel: [usize; 3],
    pub block: Block,
    pub width: u32,
    pub height: u32,
}

#[derive(Default)]
pub struct QuadGroups {
    pub groups: [Vec<Quad>; 6],
}



#[derive(Debug)]
pub enum Axis {
    X,
    Y,
    Z,
}

impl fmt::Display for Axis {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}", self)
        // or, alternatively:
        // fmt::Debug::fmt(self, f)
    }
}

pub struct Side {
    pub axis: Axis,
    pub positive: bool,
}

impl Side {
    pub fn new(axis: Axis, positive: bool) -> Self {
        Self { axis, positive }
    }

    pub fn normal(&self) -> [f32; 3] {
        match (&self.axis, &self.positive) {
            (Axis::X, true) => [1.0, 0.0, 0.0], // X+
            (Axis::X, false) => [-1.0, 0.0, 0.0], // X-
            (Axis::Y, true) => [0.0, 1.0, 0.0], // Y+
            (Axis::Y, false) => [0.0, -1.0, 0.0], // Y-
            (Axis::Z, true) => [0.0, 0.0, 1.0], // Z+
            (Axis::Z, false) => [0.0, 0.0, -1.0], // Z-
        }
    }

    pub fn normals(&self) -> [[f32; 3]; 4] {
        [self.normal(), self.normal(), self.normal(), self.normal()]
    }
}

pub struct Face<'a> {
    pub(crate) side: Side,
    quad: &'a Quad,
}

impl<'a> Face<'a> {
    pub fn indices(&self, start: u32) -> [u32; 6] {
        [start, start + 2, start + 1, start + 1, start + 2, start + 3]
    }

    pub fn positions(&self, voxel_size: f32) -> [[f32; 3]; 4] {
        let positions = match (&self.side.axis, &self.side.positive) {
            (Axis::X, false) =>
                [
                    [0.0, 0.0, 1.0],
                    [0.0, 0.0, 0.0],
                    [0.0, 1.0, 1.0],
                    [0.0, 1.0, 0.0],
                ],
            (Axis::X, true) =>
                [
                    [1.0, 0.0, 0.0],
                    [1.0, 0.0, 1.0],
                    [1.0, 1.0, 0.0],
                    [1.0, 1.0, 1.0],
                ],
            (Axis::Y, false) =>
                [
                    [0.0, 0.0, 1.0],
                    [1.0, 0.0, 1.0],
                    [0.0, 0.0, 0.0],
                    [1.0, 0.0, 0.0],
                ],
            (Axis::Y, true) =>
                [
                    [0.0, 1.0, 1.0],
                    [0.0, 1.0, 0.0],
                    [1.0, 1.0, 1.0],
                    [1.0, 1.0, 0.0],
                ],
            (Axis::Z, false) =>
                [
                    [0.0, 0.0, 0.0],
                    [1.0, 0.0, 0.0],
                    [0.0, 1.0, 0.0],
                    [1.0, 1.0, 0.0],
                ],
            (Axis::Z, true) =>
                [
                    [1.0, 0.0, 1.0],
                    [0.0, 0.0, 1.0],
                    [1.0, 1.0, 1.0],
                    [0.0, 1.0, 1.0],
                ],
        };

        let (x, y, z) = (
            (self.quad.voxel[0] - 1) as f32,
            (self.quad.voxel[1] - 1) as f32,
            (self.quad.voxel[2] - 1) as f32,
        );

        [
            [
                x * voxel_size + positions[0][0] * voxel_size,
                y * voxel_size + positions[0][1] * voxel_size,
                z * voxel_size + positions[0][2] * voxel_size,
            ],
            [
                x * voxel_size + positions[1][0] * voxel_size,
                y * voxel_size + positions[1][1] * voxel_size,
                z * voxel_size + positions[1][2] * voxel_size,
            ],
            [
                x * voxel_size + positions[2][0] * voxel_size,
                y * voxel_size + positions[2][1] * voxel_size,
                z * voxel_size + positions[2][2] * voxel_size,
            ],
            [
                x * voxel_size + positions[3][0] * voxel_size,
                y * voxel_size + positions[3][1] * voxel_size,
                z * voxel_size + positions[3][2] * voxel_size,
            ],
        ]
    }

    pub fn normals(&self) -> [[f32; 3]; 4] {
        self.side.normals()
    }

    pub fn uvs(&self, flip_u: bool, flip_v: bool) -> [[f32; 2]; 4] {
        match (flip_u, flip_v) {
            (true, true) =>
                [
                    [1.0, 1.0],
                    [0.0, 1.0],
                    [1.0, 0.0],
                    [0.0, 0.0],
                ],
            (true, false) =>
                [
                    [1.0, 0.0],
                    [0.0, 0.0],
                    [1.0, 1.0],
                    [0.0, 1.0],
                ],
            (false, true) =>
                [
                    [0.0, 1.0],
                    [1.0, 1.0],
                    [0.0, 0.0],
                    [1.0, 0.0],
                ],
            (false, false) =>
                [
                    [0.0, 0.0],
                    [1.0, 0.0],
                    [0.0, 1.0],
                    [1.0, 1.0],
                ],
        }
    }

    pub fn voxel(&self) -> [usize; 3] {
        self.quad.voxel
    }

    pub fn block(&self) -> Block {
        self.quad.block
    }

    pub fn block_data(&self) -> &BlockData {
        match self.block() {
            Block::Empty => todo!(),
            Block::Opaque(id) => &BLOCK_REGISTRY[id as usize],
            Block::Transparent(id) => &BLOCK_REGISTRY[id as usize],
        }
    }
}

impl From<usize> for Side {
    fn from(value: usize) -> Self {
        match value {
            0 => Self::new(Axis::X, false), // X-
            1 => Self::new(Axis::X, true), // X+
            2 => Self::new(Axis::Y, false), // Y-
            3 => Self::new(Axis::Y, true), // Y+
            4 => Self::new(Axis::Z, false), // Z-
            5 => Self::new(Axis::Z, true), // Z+
            _ => unreachable!(),
        }
    }
}

impl QuadGroups {
    pub fn iter(&self) -> impl Iterator<Item = Face> {
        self.groups
            .iter()
            .enumerate()
            .flat_map(|(index, quads)| quads.iter().map(move |quad| (index, quad)))
            .map(|(index, quad)| Face {
                side: index.into(),
                quad,
            })
    }
}




/*#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visibility {
    Empty,
    Transparent,
    Opaque,
}

pub trait Voxel: Eq {
    fn visibility(&self) -> Visibility;
}

pub trait Chunk {
    type Output;

    const X: usize;
    const Y: usize;
    const Z: usize;

    fn size() -> usize {
        return Self::X * Self::Y * Self::Z;
    }

    fn linearize(x: usize, y: usize, z: usize) -> usize {
        x + y * Self::X + z * Self::X * Self::Y
    }

    fn delinearize(mut index: usize) -> (usize, usize, usize) {
        let z = index / (Self::X * Self::Y);
        index -= z * (Self::X * Self::Y);

        let y = index / Self::X;
        index -= y * Self::X;

        let x = index;

        (x, y, z)
    }

    fn get(&self, x: usize, y: usize, z: usize) -> Self::Output;
}

#[derive(Copy, Clone, Debug)]
pub struct Quad {
    pub voxel: [usize; 3],
    pub width: u32,
    pub height: u32,
}

#[derive(Default)]
pub struct QuadGroups {
    pub groups: [Vec<Quad>; 6],
}

pub fn generate_mesh<C, T>(chunk: &C) -> QuadGroups where C: Chunk<Output = T>, T: Voxel {
    simple_mesh(chunk)
}

pub const EMPTY: Visibility = Visibility::Empty;
pub const OPAQUE: Visibility = Visibility::Opaque;
pub const TRANSPARENT: Visibility = Visibility::Transparent;

pub fn test_mesh<C, T>(chunk: &C) -> QuadGroups where C: Chunk<Output = T>, T: Voxel {
    assert!(C::X >= 2);
    assert!(C::Y >= 2);
    assert!(C::Z >= 2);

    let mut buffer = QuadGroups::default();

    for i in 0..C::size() {
        let (x, y, z) = C::delinearize(i);

        if x > 0 && x < C::X - 1 && y > 0 && y < C::Y - 1 && z > 0 && z < C::Z - 1 {
            let voxel = chunk.get(x, y, z);

            match voxel.visibility() {
                EMPTY => {
                    continue;
                }
                visibility => {

                    if(visibility == Visibility::Opaque) {
                        for i in (0..6) {
                            buffer.groups[i].push(Quad { voxel: [x,y,z], width: 1, height: 1 });

                        }
                        //buffer.groups[1].push(Quad { voxel: [x,y,z], width: 1, height: 1 });

                    }

                    /*let neighbors = [
                        chunk.get(x - 1, y, z),
                        chunk.get(x + 1, y, z),
                        chunk.get(x, y - 1, z),
                        chunk.get(x, y + 1, z),
                        chunk.get(x, y, z - 1),
                        chunk.get(x, y, z + 1),
                    ];

                    for (i, neighbor) in neighbors.into_iter().enumerate() {
                        let other = neighbor.visibility();

                        let generate = match (visibility, other) {
                            (OPAQUE, EMPTY) | (OPAQUE, TRANSPARENT) | (TRANSPARENT, EMPTY) => true,

                            (TRANSPARENT, TRANSPARENT) => { voxel != neighbor }

                            (_, _) => false,
                        };

                        if generate {
                            buffer.groups[i].push(Quad {
                                voxel: [x, y, z],
                                width: 1,
                                height: 1,
                            });
                        }
                    }*/
                }
            }
        }
    }

    buffer
}

pub fn simple_mesh<C, T>(chunk: &C) -> QuadGroups where C: Chunk<Output = T>, T: Voxel {
    assert!(C::X >= 2);
    assert!(C::Y >= 2);
    assert!(C::Z >= 2);

    let mut buffer = QuadGroups::default();

    for i in 0..C::size() {
        let (x, y, z) = C::delinearize(i);

        if x > 0 && x < C::X - 1 && y > 0 && y < C::Y - 1 && z > 0 && z < C::Z - 1 {
            let voxel = chunk.get(x, y, z);

            match voxel.visibility() {
                EMPTY => {
                    continue;
                }
                visibility => {
                    let neighbors = [
                        chunk.get(x - 1, y, z),
                        chunk.get(x + 1, y, z),
                        chunk.get(x, y - 1, z),
                        chunk.get(x, y + 1, z),
                        chunk.get(x, y, z - 1),
                        chunk.get(x, y, z + 1),
                    ];

                    for (i, neighbor) in neighbors.into_iter().enumerate() {
                        let other = neighbor.visibility();

                        let generate = match (visibility, other) {
                            (OPAQUE, EMPTY) | (OPAQUE, TRANSPARENT) | (TRANSPARENT, EMPTY) => true,

                            (TRANSPARENT, TRANSPARENT) => { voxel != neighbor }

                            (_, _) => false,
                        };

                        if generate {
                            buffer.groups[i].push(Quad {
                                voxel: [x, y, z],
                                width: 1,
                                height: 1,
                            });
                        }
                    }
                }
            }
        }
    }
    buffer
}
#[derive(Copy, Clone, Default, PartialEq, Eq)]
pub enum MyVoxel {
    #[default]
    Empty,
    Opaque(u16),
    Transparent(u16),
}

impl Voxel for MyVoxel {
    fn visibility(&self) -> Visibility {
        match self {
            Self::Empty => Visibility::Empty,
            Self::Opaque(_) => Visibility::Opaque,
            Self::Transparent(_) => Visibility::Transparent,
        }
    }
}

pub struct MyChunk {
    pub(crate) voxels: Box<[MyVoxel; 16 * 16 * 16]>,
}

impl MyChunk {
    pub fn generate_pyramid() -> Self {
        let mut chunk = MyChunk::default();
        let size = 16; // Assuming `side()` returns the width (e.g., 16)
        let center_x = size as i32 / 2;
        let center_z = size as i32 / 2;

        for y in 0..size {
            // Each layer shrinks as we go up
            let layer_height = size - y;
            for x in 0..size {
                for z in 0..size {
                    let dx = (x as i32 - center_x).abs();
                    let dz = (z as i32 - center_z).abs();

                    // Inside the pyramid bounds?
                    if dx < layer_height as i32 / 2 && dz < layer_height as i32 / 2 {
                        // Example: use different materials for variety
                        let voxel = if y % 2 == 0 {
                            MyVoxel::Opaque(1)
                        } else {
                            MyVoxel::Opaque(2)
                        };
                        let i = Self::linearize(x, y, z);
                        chunk.voxels[i] = voxel;
                    }
                }
            }
        }

        chunk
    }
}

impl Default for MyChunk {
    fn default() -> Self {
        Self { voxels: Box::new([MyVoxel::default(); 16 * 16 * 16]) }
    }
}

impl Chunk for MyChunk {
    type Output = MyVoxel;

    const X: usize = 16;
    const Y: usize = 16;
    const Z: usize = 16;

    fn get(&self, x: usize, y: usize, z: usize) -> Self::Output {
        self.voxels[Self::linearize(x, y, z)]
    }
}
#[derive(Debug)]
pub enum Axis {
    X,
    Y,
    Z,
}

impl fmt::Display for Axis {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}", self)
        // or, alternatively:
        // fmt::Debug::fmt(self, f)
    }
}

pub struct Side {
    pub axis: Axis,
    pub positive: bool,
}

impl Side {
    pub fn new(axis: Axis, positive: bool) -> Self {
        Self { axis, positive }
    }

    pub fn normal(&self) -> [f32; 3] {
        match (&self.axis, &self.positive) {
            (Axis::X, true) => [1.0, 0.0, 0.0], // X+
            (Axis::X, false) => [-1.0, 0.0, 0.0], // X-
            (Axis::Y, true) => [0.0, 1.0, 0.0], // Y+
            (Axis::Y, false) => [0.0, -1.0, 0.0], // Y-
            (Axis::Z, true) => [0.0, 0.0, 1.0], // Z+
            (Axis::Z, false) => [0.0, 0.0, -1.0], // Z-
        }
    }

    pub fn normals(&self) -> [[f32; 3]; 4] {
        [self.normal(), self.normal(), self.normal(), self.normal()]
    }
}

pub struct Face<'a> {
    pub(crate) side: Side,
    quad: &'a Quad,
}

impl<'a> Face<'a> {
    pub fn indices(&self, start: u32) -> [u32; 6] {
        [start, start + 2, start + 1, start + 1, start + 2, start + 3]
    }

    pub fn positions(&self, voxel_size: f32) -> [[f32; 3]; 4] {
        let positions = match (&self.side.axis, &self.side.positive) {
            (Axis::X, false) =>
                [
                    [0.0, 0.0, 1.0],
                    [0.0, 0.0, 0.0],
                    [0.0, 1.0, 1.0],
                    [0.0, 1.0, 0.0],
                ],
            (Axis::X, true) =>
                [
                    [1.0, 0.0, 0.0],
                    [1.0, 0.0, 1.0],
                    [1.0, 1.0, 0.0],
                    [1.0, 1.0, 1.0],
                ],
            (Axis::Y, false) =>
                [
                    [0.0, 0.0, 1.0],
                    [1.0, 0.0, 1.0],
                    [0.0, 0.0, 0.0],
                    [1.0, 0.0, 0.0],
                ],
            (Axis::Y, true) =>
                [
                    [0.0, 1.0, 1.0],
                    [0.0, 1.0, 0.0],
                    [1.0, 1.0, 1.0],
                    [1.0, 1.0, 0.0],
                ],
            (Axis::Z, false) =>
                [
                    [0.0, 0.0, 0.0],
                    [1.0, 0.0, 0.0],
                    [0.0, 1.0, 0.0],
                    [1.0, 1.0, 0.0],
                ],
            (Axis::Z, true) =>
                [
                    [1.0, 0.0, 1.0],
                    [0.0, 0.0, 1.0],
                    [1.0, 1.0, 1.0],
                    [0.0, 1.0, 1.0],
                ],
        };

        let (x, y, z) = (
            (self.quad.voxel[0] - 1) as f32,
            (self.quad.voxel[1] - 1) as f32,
            (self.quad.voxel[2] - 1) as f32,
        );

        [
            [
                x * voxel_size + positions[0][0] * voxel_size,
                y * voxel_size + positions[0][1] * voxel_size,
                z * voxel_size + positions[0][2] * voxel_size,
            ],
            [
                x * voxel_size + positions[1][0] * voxel_size,
                y * voxel_size + positions[1][1] * voxel_size,
                z * voxel_size + positions[1][2] * voxel_size,
            ],
            [
                x * voxel_size + positions[2][0] * voxel_size,
                y * voxel_size + positions[2][1] * voxel_size,
                z * voxel_size + positions[2][2] * voxel_size,
            ],
            [
                x * voxel_size + positions[3][0] * voxel_size,
                y * voxel_size + positions[3][1] * voxel_size,
                z * voxel_size + positions[3][2] * voxel_size,
            ],
        ]
    }

    pub fn normals(&self) -> [[f32; 3]; 4] {
        self.side.normals()
    }

    pub fn uvs(&self, flip_u: bool, flip_v: bool) -> [[f32; 2]; 4] {
        match (flip_u, flip_v) {
            (true, true) =>
                [
                    [1.0, 1.0],
                    [0.0, 1.0],
                    [1.0, 0.0],
                    [0.0, 0.0],
                ],
            (true, false) =>
                [
                    [1.0, 0.0],
                    [0.0, 0.0],
                    [1.0, 1.0],
                    [0.0, 1.0],
                ],
            (false, true) =>
                [
                    [0.0, 1.0],
                    [1.0, 1.0],
                    [0.0, 0.0],
                    [1.0, 0.0],
                ],
            (false, false) =>
                [
                    [0.0, 0.0],
                    [1.0, 0.0],
                    [0.0, 1.0],
                    [1.0, 1.0],
                ],
        }
    }

    pub fn voxel(&self) -> [usize; 3] {
        self.quad.voxel
    }
}

impl From<usize> for Side {
    fn from(value: usize) -> Self {
        match value {
            0 => Self::new(Axis::X, false), // X-
            1 => Self::new(Axis::X, true), // X+
            2 => Self::new(Axis::Y, false), // Y-
            3 => Self::new(Axis::Y, true), // Y+
            4 => Self::new(Axis::Z, false), // Z-
            5 => Self::new(Axis::Z, true), // Z+
            _ => unreachable!(),
        }
    }
}

impl QuadGroups {
    pub fn iter(&self) -> impl Iterator<Item = Face> {
        self.groups
            .iter()
            .enumerate()
            .flat_map(|(index, quads)| quads.iter().map(move |quad| (index, quad)))
            .map(|(index, quad)| Face {
                side: index.into(),
                quad,
            })
    }
}
*/