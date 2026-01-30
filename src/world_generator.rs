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
            .add(TopGrassGenerator::new())
            .add(TreeGenerator::new());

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

    pub fn new() -> Self {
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

    pub fn set_block_world(&mut self, world_x: i32, world_y: i32, world_z: i32, block: Block) {
        // Convert world coords -> local coords within THIS column
        let cs = Chunk::CHUNK_WIDTH as i32;

        let col_x = world_x.div_euclid(cs);
        let col_z = world_z.div_euclid(cs);

        // This step is generating ONE column at a time, so we only allow writes
        // if the target x/z is in the current column footprint.
        // You'll pass the current column_pos into the step to check this.
        // (We'll do that in the tree step.)

        let chunk_y = world_y.div_euclid(cs);
        let ly = world_y.rem_euclid(cs) as usize;

        let lx = world_x.rem_euclid(cs) as usize;
        let lz = world_z.rem_euclid(cs) as usize;

        let Some(chunk) = self.chunks.get_mut(&chunk_y) else { return; };
        let i = Chunk::linearize(lx, ly, lz);
        chunk.blocks[i] = block;
    }

    pub fn get_block_world(&self, world_x: i32, world_y: i32, world_z: i32) -> Option<Block> {
        let cs = Chunk::CHUNK_WIDTH as i32;
        let chunk_y = world_y.div_euclid(cs);
        let ly = world_y.rem_euclid(cs) as usize;
        let lx = world_x.rem_euclid(cs) as usize;
        let lz = world_z.rem_euclid(cs) as usize;

        let chunk = self.chunks.get(&chunk_y)?;
        let i = Chunk::linearize(lx, ly, lz);
        Some(chunk.blocks[i])
    }
}

pub struct TerrainGenerator;
impl TerrainGenerator {
    pub fn new() -> Self {
        Self
    }
}
impl WorldGenStep for TerrainGenerator {
    fn apply(&self, column: &mut ColumnChunkData, column_pos: IVec2, props: &mut WorldGenProperties) {
        let cs = Chunk::CHUNK_WIDTH;
        let heightmap = props.get_heightmap(column_pos);

        for x in 0..cs {
            for z in 0..cs {
                let height = heightmap[hm_index(x, z)];

                for chunk_y in ColumnChunkData::MIN_Y..=ColumnChunkData::MAX_Y {
                    let chunk = column.chunks.get_mut(&chunk_y).unwrap();

                    for ly in 0..cs {
                        let wy = chunk_y * (cs as i32) + (ly as i32);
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
    pub fn new() -> Self {
        Self
    }
}
impl WorldGenStep for WaterGenerator {
    fn apply(&self, column: &mut ColumnChunkData, _column_pos: IVec2, props: &mut WorldGenProperties) {
        let cs = Chunk::CHUNK_WIDTH;

        for chunk_y in ColumnChunkData::MIN_Y..=ColumnChunkData::MAX_Y {
            let chunk = column.chunks.get_mut(&chunk_y).unwrap();

            for x in 0..cs {
                for z in 0..cs {
                    for ly in 0..cs {
                        let wy = chunk_y * (cs as i32) + (ly as i32);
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
    pub fn new() -> Self {
        Self
    }
}
impl WorldGenStep for TopGrassGenerator {
    fn apply(&self, column: &mut ColumnChunkData, column_pos: IVec2, props: &mut WorldGenProperties) {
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

pub struct TreeGenerator {
    pub density_per_256: u32, // e.g. 6 => ~6/256 chance per (x,z)
    pub max_leaf_radius: i32, // e.g. 4
}
impl TreeGenerator {
    pub fn new() -> Self {
        Self { density_per_256: 6, max_leaf_radius: 4 }
    }
}

impl WorldGenStep for TreeGenerator {
    fn apply(&self, column: &mut ColumnChunkData, column_pos: IVec2, props: &mut WorldGenProperties) {
        let cs = Chunk::CHUNK_WIDTH as i32;

        let base_x = column_pos.x * cs;
        let base_z = column_pos.y * cs;

        let pad = self.max_leaf_radius;

        for dx in -pad..(cs + pad) {
            for dz in -pad..(cs + pad) {
                let wx = base_x + dx;
                let wz = base_z + dz;

                // deterministic "rng"
                let h = hash2(props.seed, wx, wz);

                // spawn chance
                if (h & 0xFF) >= self.density_per_256 {
                    continue;
                }

                // pick height/radius
                let trunk_h = 4 + ((h >> 8) % 4) as i32;      // 4..7
                let leaf_r  = 2 + ((h >> 16) % 3) as i32;     // 2..4

                // find ground height using the correct column heightmap
                let root_col = IVec2::new(wx.div_euclid(cs), wz.div_euclid(cs));
                let hm = props.get_heightmap(root_col);
                let lx = wx.rem_euclid(cs) as usize;
                let lz = wz.rem_euclid(cs) as usize;
                let ground_y = hm[lx * (cs as usize) + lz];

                // don't plant underwater
                if ground_y < props.sea_level {
                    continue;
                }

                // only plant on grass (optional)
                // NOTE: this only works if TopGrassGenerator already ran before TreeGenerator.
                if let Some(b) = column.get_block_world(wx, ground_y, wz) {
                    if b != Block::grass() {
                        continue;
                    }
                } else {
                    continue;
                }

                // trunk
                for dy in 1..=trunk_h {
                    let wy = ground_y + dy;
                    try_set_in_this_column(column, column_pos, wx, wy, wz, Block::birch_log());
                }

                // leaves blob around the top
                let top_y = ground_y + trunk_h;
                for ox in -leaf_r..=leaf_r {
                    for oy in -leaf_r..=leaf_r {
                        for oz in -leaf_r..=leaf_r {
                            // cheap sphere-ish
                            if ox*ox + oy*oy + oz*oz > leaf_r*leaf_r {
                                continue;
                            }
                            let x2 = wx + ox;
                            let y2 = top_y + oy;
                            let z2 = wz + oz;

                            // don't overwrite solid trunk
                            // and don't overwrite non-empty blocks (optional)
                            // check current
                            if let Some(existing) = column.get_block_world(x2, y2, z2) {
                                if existing != Block::Empty && existing != Block::water() {
                                    continue;
                                }
                            }

                            try_set_in_this_column(column, column_pos, x2, y2, z2, Block::birch_leaves());
                        }
                    }
                }
            }
        }
    }
}

// Only write if x/z is inside the column we are generating
fn try_set_in_this_column(column: &mut ColumnChunkData, column_pos: IVec2, wx: i32, wy: i32, wz: i32, block: Block) {
    let cs = Chunk::CHUNK_WIDTH as i32;
    let cx = wx.div_euclid(cs);
    let cz = wz.div_euclid(cs);
    if cx == column_pos.x && cz == column_pos.y {
        column.set_block_world(wx, wy, wz, block);
    }
}

// deterministic hash
fn hash2(seed: u32, x: i32, z: i32) -> u32 {
    let mut h = seed ^ (x as u32).wrapping_mul(374761393) ^ (z as u32).wrapping_mul(668265263);
    h ^= h >> 13;
    h = h.wrapping_mul(1274126177);
    h ^= h >> 16;
    h
}
