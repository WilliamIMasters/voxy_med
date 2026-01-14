use std::collections::HashMap;

use glam::{ IVec2, IVec3 };
use noise::{ NoiseFn, Perlin };
use crate::{ block::Block, chunk::{ Chunk, ChunkData }, chunk_manager::{ ChunkColumn, ChunkStatus } };

#[derive(Clone)]
pub struct WorldGenProperties {
    pub seed: u32,
    _terrain_noise: Perlin,
    pub sea_level: i32,
    heightmap_cache: HashMap<IVec2, Vec<i32>>,
}
impl WorldGenProperties {
    pub fn new(seed: u32) -> Self {
        Self { seed, _terrain_noise: Perlin::new(seed), sea_level: 0, heightmap_cache: HashMap::new() }
    }

    pub fn get_heightmap(&mut self, chunk_pos: IVec2) -> &Vec<i32> {
        if !self.heightmap_cache.contains_key(&chunk_pos) {
            let mut map = Vec::with_capacity((Chunk::CHUNK_WIDTH * Chunk::CHUNK_WIDTH) as usize);

            let chunk_size = Chunk::CHUNK_WIDTH as i32;
            let world_x = chunk_pos.x * chunk_size;
            let world_z = chunk_pos.y * chunk_size;

            for x in 0..Chunk::CHUNK_WIDTH {
                let wx = world_x + (x as i32);
                for z in 0..Chunk::CHUNK_WIDTH {
                    let wz = world_z + (z as i32);

                    let h = (self._terrain_noise.get([(wx as f64) * 0.02, (wz as f64) * 0.02]) * 15.0) as i32;

                    map.push(h);
                }
            }

            // Insert before returning
            self.heightmap_cache.insert(chunk_pos, map);
        }

        self.heightmap_cache.get(&chunk_pos).unwrap()
    }
}
fn hm_index(x: usize, z: usize) -> usize {
    x * Chunk::CHUNK_WIDTH + z
}

pub struct WorldGenerator {
    generator: CompositeGenerator,
}

impl WorldGenerator {
    pub fn new(seed: u32) -> Self {
        let properties = WorldGenProperties::new(seed);

        let generator = CompositeGenerator::new(properties)
        .add(TerrainGenerator::new())
        .add(WaterGenerator::new())
        .add(TopGrassGenerator::new());

        Self {
            generator,
        }
    }

    pub fn generate_column_data(&mut self, pos: IVec2) -> HashMap<i32, ChunkData> {
        self.generator.generate_column(pos).chunks
    }
}

pub struct CompositeGenerator {
    pub steps: Vec<Box<dyn WorldGenStep>>,
    props: WorldGenProperties,
}

impl CompositeGenerator {
    pub fn new(props: WorldGenProperties) -> Self {
        Self { steps: Vec::new(), props }
    }

    pub fn add<S: WorldGenStep + 'static>(mut self, step: S) -> Self {
        self.steps.push(Box::new(step));
        self
    }

    pub fn generate_column(&mut self, column_pos: IVec2) -> ColumnChunkData {
        let mut column_data = ColumnChunkData::new();

        for step in &self.steps {
            step.apply(&mut column_data, column_pos, &mut self.props);
        }
        column_data
    }
}

pub trait WorldGenStep {
    fn apply(&self, column: &mut ColumnChunkData, chunk_pos: IVec2, props: &mut WorldGenProperties);
    fn get_name(&self) -> &'static str {
        return std::any::type_name::<Self>();
    }
}

pub struct ColumnChunkData {
    chunks: HashMap<i32, ChunkData>,
}

impl ColumnChunkData {
    pub const MIN_Y: i32 = -8;
    pub const MAX_Y: i32 = 8;

    fn new() -> Self {
        let mut chunks = HashMap::new();

        for y in Self::MIN_Y..=Self::MAX_Y {
            chunks.insert(y, ChunkData::default());
        }

        Self { chunks }
    }

    #[inline]
    pub fn chunk_size() -> i32 {
        Chunk::CHUNK_WIDTH as i32
    }

    #[inline]
    pub fn world_xz(column_pos: IVec2, local_x: usize, local_z: usize) -> (i32, i32) {
        let cs = Self::chunk_size();
        let wx = column_pos.x * cs + (local_x as i32);
        let wz = column_pos.y * cs + (local_z as i32);
        (wx, wz)
    }

    #[inline]
    pub fn world_y(chunk_y: i32, local_y: usize) -> i32 {
        let cs = Self::chunk_size();
        chunk_y * cs + (local_y as i32)
    }

    #[inline]
    pub fn chunk_mut(&mut self, chunk_y: i32) -> Option<&mut ChunkData> {
        self.chunks.get_mut(&chunk_y)
    }

    #[inline]
    pub fn chunk(&self, chunk_y: i32) -> Option<&ChunkData> {
        self.chunks.get(&chunk_y)
    }
}

pub struct TerrainGenerator;
impl TerrainGenerator {
    pub fn new() -> Self { Self }
}
impl WorldGenStep for TerrainGenerator {
    fn apply(
        &self,
        column: &mut ColumnChunkData,
        column_pos: IVec2,
        props: &mut WorldGenProperties,
    ) {
        let cs = Chunk::CHUNK_WIDTH;
        let heightmap = props.get_heightmap(column_pos);

        for x in 0..cs {
            for z in 0..cs {
                let height = heightmap[hm_index(x, z)];

                for chunk_y in ColumnChunkData::MIN_Y..=ColumnChunkData::MAX_Y {
                    let chunk = column.chunks.get_mut(&chunk_y).unwrap();

                    for ly in 0..cs {
                        let wy = chunk_y * cs as i32 + ly as i32;
                        let i = Chunk::linearize(x, ly, z);

                        if wy == height {
                            chunk.blocks[i] = Block::dirt();
                        } else if wy < height {
                            chunk.blocks[i] = Block::stone();
                        } else {
                            chunk.blocks[i] = Block::Empty;
                        }
                    }
                }
            }
        }
    }
}

pub struct WaterGenerator;
impl WaterGenerator {
    pub fn new() -> Self { Self }
}
impl WorldGenStep for WaterGenerator {
    fn apply(
        &self,
        column: &mut ColumnChunkData,
        _column_pos: IVec2,
        props: &mut WorldGenProperties,
    ) {
        let cs = Chunk::CHUNK_WIDTH;

        for chunk_y in ColumnChunkData::MIN_Y..=ColumnChunkData::MAX_Y {
            let chunk = column.chunks.get_mut(&chunk_y).unwrap();

            for x in 0..cs {
                for z in 0..cs {
                    for ly in 0..cs {
                        let wy = chunk_y * cs as i32 + ly as i32;
                        let i = Chunk::linearize(x, ly, z);

                        if wy <= props.sea_level && chunk.blocks[i] == Block::Empty {
                            chunk.blocks[i] = Block::water(); // or Block::glass() for now
                        }
                    }
                }
            }
        }
    }
}

pub struct TopGrassGenerator;
impl TopGrassGenerator {
    pub fn new() -> Self { Self }
}
impl WorldGenStep for TopGrassGenerator {
    fn apply(
        &self,
        column: &mut ColumnChunkData,
        column_pos: IVec2,
        props: &mut WorldGenProperties,
    ) {
        let cs = Chunk::CHUNK_WIDTH as i32;
        let sea_level = props.sea_level;
        let heightmap = props.get_heightmap(column_pos);

        for x in 0..Chunk::CHUNK_WIDTH {
            for z in 0..Chunk::CHUNK_WIDTH {
                let height = heightmap[hm_index(x, z)];

                // only grass above sea level (your previous rule)
                if height < sea_level {
                    continue;
                }

                let chunk_y = height.div_euclid(cs);
                let ly = height.rem_euclid(cs) as usize;

                let Some(chunk) = column.chunks.get_mut(&chunk_y) else {
                    continue; // height outside this column range
                };

                let i = Chunk::linearize(x, ly, z);
                if chunk.blocks[i] == Block::dirt() {
                    chunk.blocks[i] = Block::grass();
                }
            }
        }
    }
}

