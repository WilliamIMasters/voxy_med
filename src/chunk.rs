use std::{fmt, sync::Arc};

use glam::{IVec3, Vec3};

use crate::{
    block::{ BLOCK_REGISTRY, Block, BlockData, BlockVisability },
    chunk_manager::{ ChunkWithNeighbours, NeighbourChunks },
};

#[allow(dead_code)]
pub struct Chunk {
    pos: (i32, i32, i32),
    pub data: Arc<ChunkData>,
}

pub struct ChunkData {
    pub blocks: [Block; 16 * 16 * 16],
}
impl ChunkData {
    pub fn get(&self, x: usize, y: usize, z: usize) -> Block {
        let index = x + y * 16 + z * 16 * 16;
        self.blocks[index]
    }

    pub fn generate_quadgroup(&self, neighbours: &NeighbourChunks) -> QuadGroups{
        simple_mesh(&self, neighbours)
    }
}
impl Default for ChunkData {
    fn default() -> Self {
        Self { blocks: [Block::default(); 16 * 16 * 16] }
    }
}

impl Chunk {
    pub const CHUNK_WIDTH: usize = 16;
    pub const CHUNK_HEIGHT: usize = 16;
    pub const X: usize = Self::CHUNK_WIDTH;
    pub const Y: usize = Self::CHUNK_WIDTH;
    pub const Z: usize = Self::CHUNK_WIDTH;

    pub fn new(pos: (i32, i32, i32)) -> Self {
        //Self { pos, blocks: Box::new([Block::default(); 16 * 16 * 16]), mesh: None }
        Self { pos, data: Arc::new(ChunkData::default()) }
    }

    fn size() -> usize {
        return Self::X * Self::Y * Self::Z;
    }

    pub fn linearize(x: usize, y: usize, z: usize) -> usize {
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
        return self.data.blocks[Self::linearize(x, y, z)];
    }
    pub fn get_lin(&self, i: usize) -> Block {
        return self.data.blocks[i];
    }

    /*pub fn generate_data(&mut self) {
        match (self.pos.0 + self.pos.1 + self.pos.2) % 3 {
            0 => generate_pyramid(self),
            1 => generate_pyramid2(self),
            2 => generate_as_flat(self),
            _ => generate_as_flat(self),
        }
        //generate_pyramid(self);
    }*/

    pub fn clone_data(&self) -> ChunkData {
        ChunkData { blocks: self.data.blocks.clone() }
    }

    pub fn set_block(&mut self, i: usize, block: Block) {
        // self.data.blocks[i] = block;
        let mut data = self.clone_data();
        data.blocks[i] = block;
        self.data = Arc::new(data);
        
    }

}

impl Chunk {
    

    /*pub fn get_mesh(&mut self, neighbours: &NeighbourChunks) -> &QuadGroups {
        if self.mesh.is_none() {
            self.generate_mesh(neighbours);
        }
        match &self.mesh {
            None => panic!("no mesh found after generating!"),
            Some(mesh) => mesh,
        }
    }*/
}

fn get_neigboring_blocks(pos: (usize, usize, usize), chunk: &ChunkData, neighbours: &NeighbourChunks) -> [Block; 6] {
    /*let x = pos.0;
    let y = pos.1;
    let z = pos.2;


    let neighbors = [
        chunk.get(x - 1, y, z),
        chunk.get(x + 1, y, z),
        chunk.get(x, y - 1, z),
        chunk.get(x, y + 1, z),
        chunk.get(x, y, z - 1),
        chunk.get(x, y, z + 1),
    ];

    neighbors*/

    let x = pos.0;
    let y = pos.1;
    let z = pos.2;

    let neighbors = [
        // Negative X direction
        if x == 0 {
            neighbours.neg_x
                .as_ref()
                .and_then(|c| Some(c.get(15, y, z)))
                .unwrap_or(Block::default()) // or whatever your default block is
        } else {
            chunk.get(x - 1, y, z)
        },

        // Positive X direction
        if x == 15 {
            neighbours.pos_x
                .as_ref()
                .and_then(|c| Some(c.get(0, y, z)))
                .unwrap_or(Block::default())
        } else {
            chunk.get(x + 1, y, z)
        },

        // Negative Y direction
        if y == 0 {
            neighbours.neg_y
                .as_ref()
                .and_then(|c| Some(c.get(x, 15, z)))
                .unwrap_or(Block::default())
        } else {
            chunk.get(x, y - 1, z)
        },

        // Positive Y direction
        if y == 15 {
            neighbours.pos_y
                .as_ref()
                .and_then(|c| Some(c.get(x, 0, z)))
                .unwrap_or(Block::default())
        } else {
            chunk.get(x, y + 1, z)
        },

        // Negative Z direction
        if z == 0 {
            neighbours.neg_z
                .as_ref()
                .and_then(|c| Some(c.get(x, y, 15)))
                .unwrap_or(Block::default())
        } else {
            chunk.get(x, y, z - 1)
        },

        // Positive Z direction
        if z == 15 {
            neighbours.pos_z
                .as_ref()
                .and_then(|c| Some(c.get(x, y, 0)))
                .unwrap_or(Block::default())
        } else {
            chunk.get(x, y, z + 1)
        },
    ];

    neighbors
}

pub fn simple_mesh(chunk_data: &ChunkData, neighbours: &NeighbourChunks) -> QuadGroups {
    assert!(Chunk::X >= 2);
    assert!(Chunk::Y >= 2);
    assert!(Chunk::Z >= 2);

    let mut buffer = QuadGroups::default();

    for i in 0..Chunk::size() {
        let (x, y, z) = Chunk::delinearize(i);

        //if x > 0 && x < Chunk::X - 1 && y > 0 && y < Chunk::Y - 1 && z > 0 && z < Chunk::Z - 1 {
        let voxel = chunk_data.get(x, y, z);

        match voxel.visibility() {
            BlockVisability::Empty => {
                continue;
            }
            visibility => {
                let neighbors = get_neigboring_blocks((x, y, z), chunk_data, neighbours);

                for (i, neighbor) in neighbors.into_iter().enumerate() {
                    let other = neighbor.visibility();

                    let generate = match (visibility, other) {
                        | (BlockVisability::Opaque, BlockVisability::Empty)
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
        //}
    }
    buffer
}

/*fn generate_as_flat(chunk: &mut Chunk) {
    let size = Chunk::CHUNK_WIDTH as i32;
    let y = 1;
    for x in 0..size {
        for z in 0..size {
            let voxel = if x % 2 == 0 { Block::Opaque(0) } else { Block::Opaque(1) };
            let i = Chunk::linearize(x as usize, y as usize, z as usize);
            chunk.data.blocks[i] = voxel;
        }
    }
}*/

/*pub fn generate_pyramid2(chunk: &mut Chunk) {
    let size = Chunk::CHUNK_WIDTH; // Assuming `side()` returns the width (e.g., 16)
    let center_x = (size as i32) / 2;
    let center_z = (size as i32) / 2;

    for y in 0..size {
        // Each layer shrinks as we go up
        let layer_height = size - y;
        for x in 0..size {
            for z in 0..size {
                let dx = ((x as i32) - center_x).abs();
                let dz = ((z as i32) - center_z).abs();

                // Inside the pyramid bounds?
                if dx < (layer_height as i32) / 2 && dz < (layer_height as i32) / 2 {
                    // Example: use different materials for variety
                    let voxel = if y % 2 == 0 { Block::Opaque(0) } else { Block::Opaque(1) };
                    let i = Chunk::linearize(x, y, z);
                    chunk.data.blocks[i] = voxel;
                }
            }
        }
    }
}*/

/*pub fn generate_pyramid(chunk: &mut Chunk) {
    let size = Chunk::CHUNK_WIDTH as i32; // e.g., 16
    let center_x = size / 2;
    let center_z = size / 2;

    for y in 0..size {
        // Shrink one block per side as we go up
        let half_extent = size / 2 - y;

        for x in 0..size {
            for z in 0..size {
                let dx = (x - center_x).abs();
                let dz = (z - center_z).abs();

                // Within current layer bounds
                if dx <= half_extent && dz <= half_extent {
                    let voxel = if y % 2 == 0 { Block::Opaque(0) } else { Block::Opaque(1) };
                    let i = Chunk::linearize(x as usize, y as usize, z as usize);
                    chunk.data.blocks[i] = voxel;
                }
            }
        }

        // Stop early if the next layer would be empty
        if half_extent <= 0 {
            break;
        }
    }
}*/

// Move to Quad file
#[derive(Copy, Clone, Debug)]
pub struct Quad {
    pub voxel: [usize; 3],
    pub block: Block,
    pub width: u32,
    pub height: u32,
}

#[derive(Default, Clone)]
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

    pub fn from_direction(dir: Vec3) -> Self {
        let abs = dir.abs();

        if abs.x > abs.y && abs.x > abs.z {
            // X-axis dominant
            Self {
                axis: Axis::X,
                positive: dir.x > 0.0,
            }
        } else if abs.y > abs.z {
            // Y-axis dominant
            Self {
                axis: Axis::Y,
                positive: dir.y > 0.0,
            }
        } else {
            // Z-axis dominant
            Self {
                axis: Axis::Z,
                positive: dir.z > 0.0,
            }
        }
    }

    pub fn to_vec3(&self) -> IVec3 {
        match (&self.axis, self.positive) {
            (Axis::X, true) => IVec3::new(1, 0, 0),
            (Axis::X, false) => IVec3::new(-1, 0, 0),
            (Axis::Y, true) => IVec3::new(0, 1, 0),
            (Axis::Y, false) => IVec3::new(0, -1, 0),
            (Axis::Z, true) => IVec3::new(0, 0, 1),
            (Axis::Z, false) => IVec3::new(0, 0, -1),
        }
    }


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
    pub(crate) aos: [u32; 4],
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
            // (self.quad.voxel[0] - 1) as f32,
            // (self.quad.voxel[1] - 1) as f32,
            // (self.quad.voxel[2] - 1) as f32,
            self.quad.voxel[0] as f32,
            self.quad.voxel[1] as f32,
            self.quad.voxel[2] as f32,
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

    pub fn is_transparent(&self) -> bool {
        match self.block() {
            Block::Empty => true,
            Block::Opaque(_) => false,
            Block::Transparent(_) => true,
        }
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
    pub fn iter(&'_ self) -> impl Iterator<Item = Face<'_>> {
        self.groups
            .iter()
            .enumerate()
            .flat_map(|(index, quads)| quads.iter().map(move |quad| (index, quad)))
            .map(|(index, quad)| Face {
                side: index.into(),
                quad,
                aos: [0; 4],
            })
    }

    pub fn iter_with_ao(&'_ self, chunk: &ChunkWithNeighbours) -> impl Iterator<Item = Face<'_>> {
        self.iter().map(|face| {
            let aos = face_aos(&face, chunk);
            //face.aos = aos;
            //face
            Face { side: face.side, quad: face.quad, aos }
        })
    }
}

fn face_aos(face: &Face, chunk: &ChunkWithNeighbours) -> [u32;4] {
    let [x, y, z] = face.voxel();
    
    let x :i32= x.try_into().unwrap();
    let y :i32= y.try_into().unwrap();
    let z :i32= z.try_into().unwrap();

    match (&face.side.axis, face.side.positive) {
        (Axis::X, false) => side_aos([
            chunk.get(x - 1, y, z + 1),
            chunk.get(x - 1, y - 1, z + 1),
            chunk.get(x - 1, y - 1, z),
            chunk.get(x - 1, y - 1, z - 1),
            chunk.get(x - 1, y, z - 1),
            chunk.get(x - 1, y + 1, z - 1),
            chunk.get(x - 1, y + 1, z),
            chunk.get(x - 1, y + 1, z + 1),
        ]),
        (Axis::X, true)  => side_aos([
            chunk.get(x + 1, y, z - 1),
            chunk.get(x + 1, y - 1, z - 1),
            chunk.get(x + 1, y - 1, z),
            chunk.get(x + 1, y - 1, z + 1),
            chunk.get(x + 1, y, z + 1),
            chunk.get(x + 1, y + 1, z + 1),
            chunk.get(x + 1, y + 1, z),
            chunk.get(x + 1, y + 1, z - 1),
        ]),
        (Axis::Y, false)  => side_aos([
            chunk.get(x - 1, y - 1, z),
            chunk.get(x - 1, y - 1, z + 1),
            chunk.get(x, y - 1, z + 1),
            chunk.get(x + 1, y - 1, z + 1),
            chunk.get(x + 1, y - 1, z),
            chunk.get(x + 1, y - 1, z - 1),
            chunk.get(x, y - 1, z - 1),
            chunk.get(x - 1, y - 1, z - 1),
        ]),
        (Axis::Y, true)  => side_aos([
            chunk.get(x, y + 1, z + 1),
            chunk.get(x - 1, y + 1, z + 1),
            chunk.get(x - 1, y + 1, z),
            chunk.get(x - 1, y + 1, z - 1),
            chunk.get(x, y + 1, z - 1),
            chunk.get(x + 1, y + 1, z - 1),
            chunk.get(x + 1, y + 1, z),
            chunk.get(x + 1, y + 1, z + 1),
        ]),
        (Axis::Z, false)  => side_aos([
            chunk.get(x - 1, y, z - 1),
            chunk.get(x - 1, y - 1, z - 1),
            chunk.get(x, y - 1, z - 1),
            chunk.get(x + 1, y - 1, z - 1),
            chunk.get(x + 1, y, z - 1),
            chunk.get(x + 1, y + 1, z - 1),
            chunk.get(x, y + 1, z - 1),
            chunk.get(x - 1, y + 1, z - 1),
        ]),
        (Axis::Z, true)  => side_aos([
            chunk.get(x + 1, y, z + 1),
            chunk.get(x + 1, y - 1, z + 1),
            chunk.get(x, y - 1, z + 1),
            chunk.get(x - 1, y - 1, z + 1),
            chunk.get(x - 1, y, z + 1),
            chunk.get(x - 1, y + 1, z + 1),
            chunk.get(x, y + 1, z + 1),
            chunk.get(x + 1, y + 1, z + 1),
        ]),
    }
}
fn side_aos(neighbors: [Block; 8]) -> [u32; 4] {
    let ns = [
        neighbors[0].is_opaque(),
        neighbors[1].is_opaque(),
        neighbors[2].is_opaque(),
        neighbors[3].is_opaque(),
        neighbors[4].is_opaque(),
        neighbors[5].is_opaque(),
        neighbors[6].is_opaque(),
        neighbors[7].is_opaque(),
    ];

    [
        ao_value(ns[0], ns[1], ns[2]),
        ao_value(ns[2], ns[3], ns[4]),
        ao_value(ns[6], ns[7], ns[0]),
        ao_value(ns[4], ns[5], ns[6]),
    ]
}
fn ao_value(side1: bool, corner: bool, side2: bool) -> u32 {
    match (side1, corner, side2) {
        (true, _, true) => 0,
        (true, true, false) | (false, true, true) => 1,
        (false, false, false) => 3,
        _ => 2,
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
