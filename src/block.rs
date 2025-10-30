

#[derive(Copy, Clone, Default, PartialEq, Eq, Debug)]
pub enum Block {
    #[default]
    Empty,
    Opaque(u16),
    Transparent(u16),
}

impl Block {
    pub fn visibility(&self) -> &BlockVisability {
        match self {
            Self::Empty => &BlockVisability::Empty,
            Self::Opaque(_) => &BlockVisability::Opaque,
            Self::Transparent(_) => &BlockVisability::Transparent,
        }
    }
    pub fn is_opaque(&self) -> bool {
        match self {
            Self::Opaque(_) => true,
            _ => false,
        }
    }
}

pub enum BlockVisability {
    Empty,Opaque,Transparent
}


pub struct BlockData {
    pub(crate) name: &'static str,
    pub(crate) base_colour: [f32;3]
}

pub static BLOCK_REGISTRY: &[BlockData] = &[
    BlockData { name: "Grass", base_colour: [0.0,1.0,0.0]},//(0.0,1.0,0.0).into()},
    BlockData { name: "Stone", base_colour: [0.3,0.3,0.3]},//(0.7,0.7,0.7).into()},
];
