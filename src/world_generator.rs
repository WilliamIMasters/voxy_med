use std::collections::HashMap;

use glam::{ IVec2, IVec3 };
use noise::{ NoiseFn, Perlin };
use crate::{ block::Block, chunk::Chunk, chunk_manager::ChunkManager };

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
            /*seed,
            terrain_noise: Perlin::new(seed),
            tree_noise: Perlin::new(seed + 1),*/
        }
    }

    pub fn generate_chunk(&mut self, chunk_pos: (i32, i32, i32), chunk: &mut Chunk) {
        let pos = IVec3::new(chunk_pos.0, chunk_pos.1, chunk_pos.2);
        self.generator.generate_chunk(chunk, pos);
    }
}

/*impl WorldGenerator {
    pub fn new(seed: u32) -> Self {
        Self {
            seed,
            terrain_noise: Perlin::new(seed),
            tree_noise: Perlin::new(seed + 1),
        }
    }

    pub fn generate_chunk(&self, chunk_pos: (i32, i32, i32), chunk: &mut Chunk) {
        let chunk_size = Chunk::CHUNK_WIDTH;
        let world_x = chunk_pos.0 * (chunk_size as i32);
        let world_y = chunk_pos.1 * (chunk_size as i32);
        let world_z = chunk_pos.2 * (chunk_size as i32);

        let sea_level = 0; // Sea level at world Y = 0

        for x in 0..chunk_size {
            for z in 0..chunk_size {
                let wx = world_x + (x as i32);
                let wz = world_z + (z as i32);

                // Generate a heightmap centered around 0
                // Adjust amplitude (height variation) and base elevation
                let height = (self.terrain_noise.get([(wx as f64) * 0.02, (wz as f64) * 0.02]) * 15.0) as i32;

                //let tree_value = self.tree_noise.get([(wx as f64) * 0.1, (wz as f64) * 0.1]); // lower frequency = spaced trees

                //let should_spawn_tree = tree_value > 0.6 && height > 1;

                for y in 0..chunk_size {
                    let wy = world_y + (y as i32);
                    let i = Chunk::linearize(x, y, z);

                    /*if (wy as i32) == height && should_spawn_tree {
                        self.place_tree(chunk_pos, chunk, x, y + 1, z);
                    }*/

                    if (wy as i32) == height {
                        // Surface
                        if wy < 0 {
                            chunk.data.blocks[i] = Block::dirt();
                        } else {
                            chunk.data.blocks[i] = Block::grass();
                        }
                    } else if (wy as i32) < height {
                        // Underground
                        chunk.data.blocks[i] = Block::stone();
                    } else if wy <= sea_level {
                        // Below sea level and not filled — water
                        chunk.data.blocks[i] = Block::water();
                    } else {
                        // Above ground/sea
                        chunk.data.blocks[i] = Block::Empty;
                    }
                }
            }
        }
    }

    fn place_tree(&self, chunk_pos: (i32, i32, i32), chunk: &mut Chunk, x: usize, y: usize, z: usize) {
        //let i = Chunk::linearize(x, y, z1);
        let trunk_height = 1; // + (fastrand::i32(..2)); // randomize height a bit
        println!("Placing tree");
        for dy in 0..trunk_height {
            let i = Chunk::linearize(x, y + dy, z);

            chunk.data.blocks[i] = Block::birch_log();
        }

        /*let leaf_start = y + trunk_height - 2;
        for lx: in -2..=2 {
            for lz in -2..=2 {
                for ly in 0..3 {
                    let wx = x + lx;
                    let wy = leaf_start + ly;
                    let wz = z + lz;
                    let dist = lx.abs() + lz.abs() + ly.abs();

                    let i = Chunk::linearize(x, dy, z);
                    
                    if dist < 4 {
                        chunk.data.blocks[i] = Block::birch_leaves();
                    }
                }
            }
        }*/
    }
}*/

pub trait WorldGenStep {
    fn apply(&self, chunk: &mut Chunk, chunk_pos: IVec3, props: &mut WorldGenProperties);
    fn get_name(&self) -> &'static str {
        return std::any::type_name::<Self>();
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

    pub fn generate_chunk(&mut self, chunk: &mut Chunk, chunk_pos: IVec3) {
        for step in &self.steps {
            step.apply(chunk, chunk_pos, &mut self.props);
        }
    }
}

pub struct TerrainGenerator;
impl TerrainGenerator {
    pub fn new() -> Self {
        Self
    }
}
impl WorldGenStep for TerrainGenerator {
    fn apply(&self, chunk: &mut Chunk, chunk_pos: IVec3, props: &mut WorldGenProperties) {
        let chunk_size = Chunk::CHUNK_WIDTH;
        let world_x = chunk_pos.x * (chunk_size as i32);
        let world_y = chunk_pos.y * (chunk_size as i32);
        let world_z = chunk_pos.z * (chunk_size as i32);

        let heightmap = props.get_heightmap(IVec2 { x: chunk_pos.x, y: chunk_pos.z });

        for x in 0..chunk_size {
            let wx = world_x + (x as i32);
            for z in 0..chunk_size {
                let wz = world_z + (z as i32);

                // Generate a heightmap centered around 0
                // Adjust amplitude (height variation) and base elevation
                //let height = (props.terrain_noise.get([(wx as f64) * 0.02, (wz as f64) * 0.02]) * 15.0) as i32;
                let height = heightmap[x * chunk_size + z];

                for y in 0..chunk_size {
                    let wy = world_y + (y as i32);
                    let i = Chunk::linearize(x, y, z);

                    if wy == height {
                        chunk.data.blocks[i] = Block::dirt();
                    } else if wy < height {
                        // Underground
                        chunk.data.blocks[i] = Block::stone();
                    } else {
                        // Above ground/sea
                        chunk.data.blocks[i] = Block::Empty;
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
    fn apply(&self, chunk: &mut Chunk, chunk_pos: IVec3, props: &mut WorldGenProperties) {
        let chunk_size = Chunk::CHUNK_WIDTH;
        let world_x = chunk_pos.x * (chunk_size as i32);
        let world_y = chunk_pos.y * (chunk_size as i32);
        let world_z = chunk_pos.z * (chunk_size as i32);

        for x in 0..chunk_size {
            for z in 0..chunk_size {
                for y in 0..chunk_size {
                    let wy = world_y + (y as i32);
                    let i = Chunk::linearize(x, y, z);

                    if wy <= props.sea_level && chunk.data.blocks[i] == Block::Empty {
                        chunk.data.blocks[i] = Block::water();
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
    fn apply(&self, chunk: &mut Chunk, chunk_pos: IVec3, props: &mut WorldGenProperties) {
        let chunk_size = Chunk::CHUNK_WIDTH;
        let world_x = chunk_pos.x * (chunk_size as i32);
        let world_y = chunk_pos.y * (chunk_size as i32);
        let world_z = chunk_pos.z * (chunk_size as i32);

        let sea_level = props.sea_level;
        let heightmap = props.get_heightmap(IVec2 { x: chunk_pos.x, y: chunk_pos.z });

        for x in 0..chunk_size {
            let wx = world_x + (x as i32);
            for z in 0..chunk_size {
                let wz = world_z + (z as i32);

                // Generate a heightmap centered around 0
                // Adjust amplitude (height variation) and base elevation
                let height = heightmap[x * chunk_size + z];

                let local_y = height - world_y;

                if local_y >= 0 && local_y < (Chunk::CHUNK_HEIGHT as i32) {
                    let ly = local_y as usize;

                    let i = Chunk::linearize(x, ly, z);
                    // Only convert dirt→grass
                    //let block_above = chunk_manager.get_block_global(wx,height+1, wz);
                    if chunk.data.blocks[i] == Block::dirt() && height >= sea_level {
                        chunk.data.blocks[i] = Block::grass();
                    }
                }
            }
        }
    }
}
