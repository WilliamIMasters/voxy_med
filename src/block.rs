use crate::chunk::Axis;

#[derive(Copy, Clone, Default, PartialEq, Eq, Debug)]
pub enum Block {
    #[default]
    Empty,
    Opaque(u16),
    Cutout(u16),
    Transparent(u16),
}

impl Block {
    pub fn visibility(&self) -> &BlockVisability {
        match self {
            Self::Empty => &BlockVisability::Empty,
            Self::Opaque(_) => &BlockVisability::Opaque,
            Self::Cutout(_) => &BlockVisability::Transparent,
            Self::Transparent(_) => &BlockVisability::Transparent,
        }
    }
    pub fn is_opaque(&self) -> bool {
        match self {
            Self::Opaque(_) => true,
            _ => false,
        }
    }
    pub fn is_solid(&self) -> bool {
        match self {
            Self::Empty => false,
            _ => true,
        }
    }

    pub fn get_block_data(&self) -> Option<&BlockData> {
        match self {
            Block::Empty => None,
            Block::Opaque(i) => Some(&BLOCK_REGISTRY[*i as usize]),
            Block::Cutout(i) => Some(&BLOCK_REGISTRY[*i as usize]),
            Block::Transparent(i) => Some(&BLOCK_REGISTRY[*i as usize]),
        }
    }
}

// Opaque Blocks
impl Block {
    pub fn grass() -> Self {
        Self::Opaque(0)
    }
    pub fn dirt() -> Self {
        Self::Opaque(1)
    }
    pub fn stone() -> Self {
        Self::Opaque(2)
    }
    pub fn birch_log() -> Self {
        Self::Opaque(3)
    }
}

// Cutout Blocks
impl Block {
    pub fn birch_leaves() -> Self {
        Self::Cutout(4)
    }
    pub fn lead_glass() -> Self {
        Self::Cutout(5)
    }
}

// transparent Blocks
impl Block {
    pub fn water() -> Self {
        Self::Transparent(6)
    }
}

pub enum BlockVisability {
    Empty,
    Opaque,
    Transparent,
}

pub struct BlockData {
    pub(crate) name: &'static str,
    pub(crate) base_colour: [f32; 3],
    pub(crate) sprite_index: [usize; 3],
}

impl BlockData {
    pub fn get_sprite_tex_coords(&self) -> [[[f32; 2]; 4]; 3] {
        let tile_offset = 1.0 / 4.0; //(16.0*4.0);

        self.sprite_index.map(|index| {
            let x = (index % 4) as f32;
            let y = (index / 4) as f32;

            [
                [x * tile_offset, (y + 1.0) * tile_offset],
                [(x + 1.0) * tile_offset, (y + 1.0) * tile_offset],
                [x * tile_offset, y * tile_offset],
                [(x + 1.0) * tile_offset, y * tile_offset],
            ].into()
        })
    }

    pub fn get_block_name(block: Block) -> &'static str {
        match block {
            Block::Opaque(i) => BLOCK_REGISTRY[i as usize].name,
            Block::Cutout(i) => BLOCK_REGISTRY[i as usize].name,
            Block::Transparent(i) => BLOCK_REGISTRY[i as usize].name,
            Block::Empty => "",
        }
    }

    pub fn get_face_tex_coords(&self, axis: &Axis, is_pos: &bool) -> [[f32; 2]; 4] {
        let block_coords = self.get_sprite_tex_coords();
        //return block_coords[0];
        match (axis, is_pos) {
            (Axis::X, true) => block_coords[2],
            (Axis::X, false) => block_coords[2],
            (Axis::Y, true) => block_coords[0],
            (Axis::Y, false) => block_coords[1],
            (Axis::Z, true) => block_coords[2],
            (Axis::Z, false) => block_coords[2],
        }
    }

    pub fn get_block_base_colour(block: Block) -> [f32; 3] {
        match block {
            Block::Opaque(i) => BLOCK_REGISTRY[i as usize].base_colour,
            Block::Cutout(i) => BLOCK_REGISTRY[i as usize].base_colour,
            Block::Transparent(i) => BLOCK_REGISTRY[i as usize].base_colour,
            Block::Empty => [0.0, 0.0, 0.0],
        }
    }
}

pub static BLOCK_REGISTRY: &[BlockData] = &[
    BlockData { name: "Grass", base_colour: [0.54, 0.69, 0.38], sprite_index: [0, 1, 2] },
    BlockData { name: "Dirt", base_colour: [0.65, 0.48, 0.36], sprite_index: [1, 1, 1] },
    BlockData { name: "Stone", base_colour: [0.72, 0.71, 0.73], sprite_index: [3, 3, 3] },
    BlockData { name: "Birch Log", base_colour: [0.95, 0.94, 0.9], sprite_index: [5, 5, 4] },
    BlockData { name: "Birch Leaves", base_colour: [0.54, 0.69, 0.38], sprite_index: [6, 6, 6] },
    BlockData { name: "Lead Glass", base_colour: [1.0, 1.0, 1.0], sprite_index: [7, 7, 7] },
    BlockData { name: "Water", base_colour: [0.0, 0.0, 1.0], sprite_index: [8, 8, 8] },
];
